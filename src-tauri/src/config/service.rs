//! Reading, previewing, applying and restoring settings for one project folder.
//!
//! Nothing here knows about the database or Tauri. Applying is built on the preview: both come
//! from `prepare`, so what is shown is exactly what is written. Every write is preceded by a
//! backup of the files it touches, and a restore is itself backed up first.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::diff::{self, DiffLine};
use super::ini::IniDoc;
use super::registry::{self, Category, ConfigFile, Setting};

#[derive(Debug, Clone, Deserialize)]
pub struct Change {
    pub id: String,
    pub value: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingState {
    #[serde(flatten)]
    pub setting: &'static Setting,
    /// What the project's file says now, or nothing when the key is not set there.
    pub current: Option<String>,
    /// False when the engine the project uses is older than the setting.
    pub applicable: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangePlan {
    pub id: String,
    pub label: &'static str,
    pub category: Category,
    pub file: ConfigFile,
    pub section: &'static str,
    pub key: &'static str,
    pub before: Option<String>,
    pub after: String,
    /// The file already has this value, so nothing is written for it.
    pub unchanged: bool,
    pub restart: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FilePlan {
    pub file: ConfigFile,
    /// The file does not exist yet and would be created.
    pub creates: bool,
    pub diff: Vec<DiffLine>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    pub changes: Vec<ChangePlan>,
    pub files: Vec<FilePlan>,
    /// Things worth knowing before applying. None of them blocks the change.
    pub notes: Vec<String>,
    pub restart_needed: bool,
}

/// A file as it would be after the plan, kept so applying writes exactly what was previewed.
struct Prepared {
    plan: Plan,
    files: Vec<PreparedFile>,
}

struct PreparedFile {
    file: ConfigFile,
    before: Option<String>,
    after: String,
}

/// `5.9` or `5.9.1` as `(5, 9)`. A registered GUID or an empty value has no version.
pub fn parse_version(association: &str) -> Option<(u32, u32)> {
    let mut parts = association.trim().split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    Some((major, minor))
}

fn read_file(project: &Path, file: ConfigFile) -> Result<Option<String>, String> {
    let path = project.join("Config").join(file.file_name());
    match fs::read(&path) {
        Ok(bytes) => String::from_utf8(bytes).map(Some).map_err(|_| {
            format!(
                "{} is not UTF-8 text, so it was left alone",
                file.file_name()
            )
        }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("could not read {}: {e}", file.file_name())),
    }
}

/// Every known setting with its current value in this project. An unreadable file is reported
/// instead of being shown as empty.
pub fn read(project: &Path, version: Option<(u32, u32)>) -> Result<Vec<SettingState>, String> {
    let mut docs: HashMap<&'static str, Option<IniDoc>> = HashMap::new();
    for file in ConfigFile::ALL {
        docs.insert(
            file.file_name(),
            read_file(project, file)?.map(|t| IniDoc::parse(&t)),
        );
    }
    Ok(registry::SETTINGS
        .iter()
        .map(|setting| SettingState {
            setting,
            current: docs[setting.file.file_name()]
                .as_ref()
                .and_then(|doc| doc.get(setting.section, setting.key)),
            applicable: version.is_none_or(|v| v >= setting.since),
        })
        .collect())
}

fn prepare(
    project: &Path,
    version: Option<(u32, u32)>,
    changes: &[Change],
) -> Result<Prepared, String> {
    let mut originals: HashMap<ConfigFile, Option<String>> = HashMap::new();
    let mut docs: HashMap<ConfigFile, IniDoc> = HashMap::new();
    for file in ConfigFile::ALL {
        let text = read_file(project, file)?;
        docs.insert(file, IniDoc::parse(text.as_deref().unwrap_or("")));
        originals.insert(file, text);
    }

    let mut seen = std::collections::HashSet::new();
    let mut plans = Vec::new();
    let mut touched: Vec<ConfigFile> = Vec::new();
    for change in changes {
        let setting = registry::find(&change.id)
            .ok_or_else(|| format!("{} is not a setting UEManager manages", change.id))?;
        if !seen.insert(setting.id) {
            return Err(format!("{} appears twice in one change", setting.label));
        }
        if version.is_some_and(|v| v < setting.since) {
            return Err(format!(
                "{} needs Unreal Engine {}.{} or newer",
                setting.label, setting.since.0, setting.since.1
            ));
        }
        let value = setting
            .kind
            .canonical(&change.value)
            .map_err(|e| format!("{}: {e}", setting.label))?;

        let doc = docs.get_mut(&setting.file).expect("both files are loaded");
        let before = doc.get(setting.section, setting.key);
        let unchanged = before
            .as_deref()
            .is_some_and(|b| setting.kind.same(b, &value));
        if !unchanged {
            let text = setting.kind.written(&value, before.as_deref());
            doc.set(setting.section, setting.key, &text);
            if !touched.contains(&setting.file) {
                touched.push(setting.file);
            }
        }
        plans.push(ChangePlan {
            id: setting.id.to_string(),
            label: setting.label,
            category: setting.category,
            file: setting.file,
            section: setting.section,
            key: setting.key,
            before,
            after: value,
            unchanged,
            restart: setting.restart,
        });
    }

    let value_of = |id: &str| -> Option<String> {
        let setting = registry::find(id)?;
        docs[&setting.file].get(setting.section, setting.key)
    };
    let mut notes = notes(&plans, &value_of);
    notes.extend(missing_map_notes(project, &plans));
    let restart_needed = plans.iter().any(|p| !p.unchanged && p.restart);

    let mut files = Vec::new();
    let mut prepared = Vec::new();
    for file in touched {
        let before = originals[&file].clone();
        let after = docs[&file].to_text();
        files.push(FilePlan {
            file,
            creates: before.is_none(),
            diff: diff::diff(before.as_deref().unwrap_or(""), &after),
        });
        prepared.push(PreparedFile {
            file,
            before,
            after,
        });
    }

    Ok(Prepared {
        plan: Plan {
            changes: plans,
            files,
            notes,
            restart_needed,
        },
        files: prepared,
    })
}

/// A level that is not in the project's Content folder. It may live in a plugin, so this warns
/// and does not refuse.
fn missing_map_notes(project: &Path, plans: &[ChangePlan]) -> Vec<String> {
    plans
        .iter()
        .filter(|p| !p.unchanged)
        .filter(|p| registry::find(&p.id).is_some_and(|s| matches!(s.kind, registry::Kind::Map)))
        .filter_map(|p| {
            let package = p.after.split_once('.')?.0.strip_prefix("/Game/")?;
            let file = project.join("Content").join(format!("{package}.umap"));
            (!file.is_file()).then(|| {
                format!(
                    "{} is not in this project's Content folder, so Unreal may not find it.",
                    p.after
                )
            })
        })
        .collect()
}

/// Every level in the project's Content folder, as `/Game/Folder/Name.Name`.
pub fn list_maps(project: &Path) -> Vec<String> {
    let root = project.join("Content");
    let mut stack = vec![root.clone()];
    let mut found = Vec::new();
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                // External actor folders hold per-actor files, never levels.
                let name = entry.file_name();
                if name != "__ExternalActors__" && name != "__ExternalObjects__" {
                    stack.push(path);
                }
            } else if path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("umap"))
                && let Ok(relative) = path.strip_prefix(&root)
            {
                let package = relative
                    .with_extension("")
                    .to_string_lossy()
                    .replace('\\', "/");
                let name = package.rsplit('/').next().unwrap_or_default().to_string();
                found.push(format!("/Game/{package}.{name}"));
            }
            if found.len() >= 2000 {
                found.sort();
                return found;
            }
        }
    }
    found.sort();
    found
}

fn notes(plans: &[ChangePlan], value_of: &dyn Fn(&str) -> Option<String>) -> Vec<String> {
    let is = |id: &str, want: &str| value_of(id).is_some_and(|v| v.eq_ignore_ascii_case(want));
    let touches = |ids: &[&str]| {
        plans
            .iter()
            .any(|p| !p.unchanged && ids.contains(&p.id.as_str()))
    };
    let mut notes = Vec::new();

    let lumen = is("r.DynamicGlobalIlluminationMethod", "1") || is("r.ReflectionMethod", "1");
    if lumen
        && touches(&[
            "r.DynamicGlobalIlluminationMethod",
            "r.ReflectionMethod",
            "r.GenerateMeshDistanceFields",
            "r.RayTracing",
        ])
        && is("r.GenerateMeshDistanceFields", "False")
        && !is("r.RayTracing", "True")
    {
        notes.push(
            "Lumen needs Generate mesh distance fields or hardware ray tracing, and both are \
             off, so Lumen will not render."
                .into(),
        );
    }
    if is("r.AntiAliasingMethod", "3")
        && touches(&["r.AntiAliasingMethod", "r.ForwardShading"])
        && !is("r.ForwardShading", "True")
    {
        notes.push("MSAA only works with the forward renderer, which is not turned on.".into());
    }
    if touches(&["MaxSubstepDeltaTime", "MaxSubsteps"]) && !is("bSubstepping", "True") {
        notes.push(
            "The substep settings are only used while physics substepping is on, and it is not."
                .into(),
        );
    }
    if plans.iter().any(|p| !p.unchanged && p.restart) {
        notes.push(
            "Restart the editor for these to take effect. Shaders may recompile the next time \
             the project opens."
                .into(),
        );
    }
    notes
}

pub fn preview(
    project: &Path,
    version: Option<(u32, u32)>,
    changes: &[Change],
) -> Result<Plan, String> {
    prepare(project, version, changes).map(|p| p.plan)
}

// Backups

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackedUpFile {
    pub name: String,
    /// False when the file was not there, so a restore removes it again.
    pub existed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Backup {
    #[serde(default)]
    pub id: String,
    /// Milliseconds since the Unix epoch.
    pub created_at: i64,
    /// `apply` or `restore`.
    pub reason: String,
    /// Plain-language lines about the change that followed this backup.
    pub summary: Vec<String>,
    pub files: Vec<BackedUpFile>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Applied {
    pub backup_id: String,
    pub plan: Plan,
}

fn config_path(project: &Path, name: &str) -> PathBuf {
    project.join("Config").join(name)
}

fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

fn io(what: &str, e: std::io::Error) -> String {
    format!("{what}: {e}")
}

/// Copies the named config files into a new backup folder and records which existed.
fn make_backup(
    project: &Path,
    backups: &Path,
    names: &[&str],
    reason: &str,
    summary: Vec<String>,
) -> Result<Backup, String> {
    fs::create_dir_all(backups).map_err(|e| io("could not create the backup folder", e))?;
    let created_at = now_millis();
    // Two backups in one millisecond get distinct folders.
    let mut id = created_at.to_string();
    let mut counter = 1;
    while backups.join(&id).exists() {
        id = format!("{created_at}-{counter}");
        counter += 1;
    }
    let dir = backups.join(&id);
    fs::create_dir(&dir).map_err(|e| io("could not create the backup folder", e))?;

    let result = (|| {
        let mut files = Vec::new();
        for name in names {
            let source = config_path(project, name);
            let existed = source.is_file();
            if existed {
                fs::copy(&source, dir.join(name))
                    .map_err(|e| io(&format!("could not back up {name}"), e))?;
            }
            files.push(BackedUpFile {
                name: (*name).to_string(),
                existed,
            });
        }
        let backup = Backup {
            id: id.clone(),
            created_at,
            reason: reason.into(),
            summary,
            files,
        };
        let manifest = serde_json::to_string_pretty(&backup).map_err(|e| e.to_string())?;
        fs::write(dir.join("manifest.json"), manifest)
            .map_err(|e| io("could not write the backup record", e))?;
        Ok(backup)
    })();
    if result.is_err() {
        // A partial backup is worse than none: it would look restorable.
        let _ = fs::remove_dir_all(&dir);
    }
    result
}

/// Writes through a temporary file so a failure cannot leave a half-written config.
fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| io("could not create the Config folder", e))?;
    }
    let temp = path.with_extension("ini.uemanager-tmp");
    fs::write(&temp, text).map_err(|e| io("could not write the file", e))?;
    fs::rename(&temp, path).map_err(|e| {
        let _ = fs::remove_file(&temp);
        io("could not replace the file", e)
    })
}

/// Backs up, then writes. Nothing is written when there is nothing to change.
pub fn apply(
    project: &Path,
    backups: &Path,
    version: Option<(u32, u32)>,
    changes: &[Change],
) -> Result<Applied, String> {
    let prepared = prepare(project, version, changes)?;
    if prepared.files.is_empty() {
        return Err("every one of these settings already has the chosen value".into());
    }

    let names: Vec<&str> = prepared.files.iter().map(|f| f.file.file_name()).collect();
    let summary = prepared
        .plan
        .changes
        .iter()
        .filter(|c| !c.unchanged)
        .map(|c| {
            format!(
                "{}: {} to {}",
                c.label,
                c.before.as_deref().unwrap_or("not set"),
                c.after
            )
        })
        .collect();
    let backup = make_backup(project, backups, &names, "apply", summary)?;

    for file in &prepared.files {
        // The backup holds the original, but never write over a file that changed since the
        // preview was built.
        let now = read_file(project, file.file)?;
        if now != file.before {
            return Err(format!(
                "{} changed while this was being prepared. Nothing was written. Review it again.",
                file.file.file_name()
            ));
        }
        write_atomic(&config_path(project, file.file.file_name()), &file.after)?;
    }

    Ok(Applied {
        backup_id: backup.id,
        plan: prepared.plan,
    })
}

fn valid_backup_id(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|c| c.is_ascii_digit() || c == '-')
}

fn load_backup(backups: &Path, id: &str) -> Result<Backup, String> {
    if !valid_backup_id(id) {
        return Err("that is not a backup".into());
    }
    let text = fs::read_to_string(backups.join(id).join("manifest.json"))
        .map_err(|_| "that backup is no longer there".to_string())?;
    let mut backup: Backup =
        serde_json::from_str(&text).map_err(|_| "that backup record is damaged".to_string())?;
    backup.id = id.to_string();
    // Only the two files this feature writes can be named, whatever the record says.
    if backup
        .files
        .iter()
        .any(|f| !ConfigFile::ALL.iter().any(|c| c.file_name() == f.name))
    {
        return Err("that backup record is damaged".into());
    }
    Ok(backup)
}

/// Newest first. A folder without a readable record is skipped.
pub fn list_backups(backups: &Path) -> Vec<Backup> {
    let Ok(entries) = fs::read_dir(backups) else {
        return Vec::new();
    };
    let mut found: Vec<Backup> = entries
        .flatten()
        .filter_map(|e| load_backup(backups, e.file_name().to_str()?).ok())
        .collect();
    found.sort_by(|a, b| b.created_at.cmp(&a.created_at).then(b.id.cmp(&a.id)));
    found
}

/// Removes one backup. The id is checked, so nothing outside the backup folder can go.
pub fn delete_backup(backups: &Path, id: &str) -> Result<(), String> {
    load_backup(backups, id)?;
    fs::remove_dir_all(backups.join(id)).map_err(|e| io("could not delete the backup", e))
}

/// What a restore would do to each file.
pub fn preview_restore(project: &Path, backups: &Path, id: &str) -> Result<Vec<FilePlan>, String> {
    let backup = load_backup(backups, id)?;
    let mut plans = Vec::new();
    for entry in &backup.files {
        let current = fs::read_to_string(config_path(project, &entry.name)).ok();
        let saved = saved_text(backups, &backup, entry)?;
        if current == saved {
            continue;
        }
        plans.push(FilePlan {
            file: file_of(&entry.name)?,
            creates: current.is_none(),
            diff: diff::diff(
                current.as_deref().unwrap_or(""),
                saved.as_deref().unwrap_or(""),
            ),
        });
    }
    Ok(plans)
}

fn file_of(name: &str) -> Result<ConfigFile, String> {
    ConfigFile::ALL
        .into_iter()
        .find(|c| c.file_name() == name)
        .ok_or_else(|| "that backup record is damaged".to_string())
}

fn saved_text(
    backups: &Path,
    backup: &Backup,
    entry: &BackedUpFile,
) -> Result<Option<String>, String> {
    if !entry.existed {
        return Ok(None);
    }
    fs::read_to_string(backups.join(&backup.id).join(&entry.name))
        .map(Some)
        .map_err(|_| format!("the backup of {} is missing or unreadable", entry.name))
}

/// Puts the files back as they were. The current state is backed up first, so a restore can be
/// undone from the list like any other change.
pub fn restore(project: &Path, backups: &Path, id: &str) -> Result<Applied, String> {
    let backup = load_backup(backups, id)?;
    // Read everything first, so a missing backup file stops the restore before any write.
    let mut saved = Vec::new();
    for entry in &backup.files {
        saved.push((entry.clone(), saved_text(backups, &backup, entry)?));
    }
    let plans = preview_restore(project, backups, id)?;
    if plans.is_empty() {
        return Err("the files already match that backup".into());
    }

    let names: Vec<&str> = backup.files.iter().map(|f| f.name.as_str()).collect();
    let safety = make_backup(
        project,
        backups,
        &names,
        "restore",
        vec![format!(
            "Before restoring the backup from {}",
            backup.created_at
        )],
    )?;

    for (entry, text) in saved {
        let path = config_path(project, &entry.name);
        match text {
            Some(text) => write_atomic(&path, &text)?,
            None => match fs::remove_file(&path) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(io(&format!("could not remove {}", entry.name), e)),
            },
        }
    }

    Ok(Applied {
        backup_id: safety.id,
        plan: Plan {
            changes: Vec::new(),
            files: plans,
            notes: Vec::new(),
            restart_needed: false,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENGINE: &str = "; project notes\r\n[/Script/EngineSettings.GameMapsSettings]\r\nGameDefaultMap=/Game/Main\r\n\r\n[/Script/Engine.RendererSettings]\r\n; keep me\r\nr.ForwardShading=False\r\nr.CustomUnknown=7\r\nr.Shadow.Virtual.Enable=1\r\n";

    fn project(engine: Option<&str>) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("Config")).unwrap();
        if let Some(text) = engine {
            fs::write(dir.path().join("Config/DefaultEngine.ini"), text).unwrap();
        }
        dir
    }

    fn change(id: &str, value: &str) -> Change {
        Change {
            id: id.into(),
            value: value.into(),
        }
    }

    fn engine_text(dir: &tempfile::TempDir) -> String {
        fs::read_to_string(dir.path().join("Config/DefaultEngine.ini")).unwrap()
    }

    #[test]
    fn reads_current_values_and_marks_what_is_missing() {
        let dir = project(Some(ENGINE));
        let states = read(dir.path(), Some((5, 9))).unwrap();
        let get = |id: &str| states.iter().find(|s| s.setting.id == id).unwrap();
        assert_eq!(get("r.ForwardShading").current.as_deref(), Some("False"));
        assert_eq!(get("r.Shadow.Virtual.Enable").current.as_deref(), Some("1"));
        assert_eq!(get("r.RayTracing").current, None);
        assert_eq!(get("UsePakFile").current, None);
    }

    #[test]
    fn apply_changes_only_the_asked_lines_and_keeps_everything_else() {
        let dir = project(Some(ENGINE));
        let backups = tempfile::tempdir().unwrap();
        apply(
            dir.path(),
            backups.path(),
            Some((5, 9)),
            &[
                change("r.ForwardShading", "true"),
                change("r.RayTracing", "True"),
            ],
        )
        .unwrap();
        let text = engine_text(&dir);
        assert!(text.contains("r.ForwardShading=True\r\n"));
        assert!(text.contains("r.RayTracing=True\r\n"));
        assert!(text.contains("; project notes\r\n"));
        assert!(text.contains("; keep me\r\n"));
        assert!(text.contains("r.CustomUnknown=7\r\n"));
        assert!(text.contains("GameDefaultMap=/Game/Main\r\n"));
        assert!(!text.contains("\r\r") && !text.replace("\r\n", "").contains('\r'));
    }

    #[test]
    fn a_boolean_keeps_the_digits_style_the_file_uses() {
        let dir = project(Some(ENGINE));
        let backups = tempfile::tempdir().unwrap();
        apply(
            dir.path(),
            backups.path(),
            None,
            &[change("r.Shadow.Virtual.Enable", "False")],
        )
        .unwrap();
        assert!(engine_text(&dir).contains("r.Shadow.Virtual.Enable=0\r\n"));
    }

    #[test]
    fn the_preview_diff_matches_what_is_written() {
        let dir = project(Some(ENGINE));
        let backups = tempfile::tempdir().unwrap();
        let changes = [change("r.ForwardShading", "True")];
        let plan = preview(dir.path(), None, &changes).unwrap();
        assert_eq!(plan.files.len(), 1);
        let removed: Vec<_> = plan.files[0]
            .diff
            .iter()
            .filter(|l| l.kind == diff::LineKind::Removed)
            .map(|l| l.text.as_str())
            .collect();
        assert_eq!(removed, ["r.ForwardShading=False"]);
        // Previewing wrote nothing.
        assert_eq!(engine_text(&dir), ENGINE);

        let applied = apply(dir.path(), backups.path(), None, &changes).unwrap();
        assert_eq!(applied.plan.files[0].diff, plan.files[0].diff);
    }

    #[test]
    fn a_value_the_file_already_has_is_not_a_change() {
        let dir = project(Some(ENGINE));
        let backups = tempfile::tempdir().unwrap();
        let plan = preview(
            dir.path(),
            None,
            &[change("r.Shadow.Virtual.Enable", "true")],
        )
        .unwrap();
        assert!(plan.files.is_empty());
        assert!(plan.changes[0].unchanged);
        let err = apply(
            dir.path(),
            backups.path(),
            None,
            &[change("r.Shadow.Virtual.Enable", "True")],
        );
        assert!(err.is_err());
        assert!(list_backups(backups.path()).is_empty());
        assert_eq!(engine_text(&dir), ENGINE);
    }

    #[test]
    fn bad_input_is_refused_before_anything_is_written() {
        let dir = project(Some(ENGINE));
        let backups = tempfile::tempdir().unwrap();
        for bad in [
            vec![change("nope", "1")],
            vec![change("MaxSubsteps", "99")],
            vec![change("r.AntiAliasingMethod", "9")],
            vec![change("r.RayTracing", "maybe")],
            vec![
                change("r.RayTracing", "True"),
                change("r.RayTracing", "False"),
            ],
        ] {
            assert!(apply(dir.path(), backups.path(), None, &bad).is_err());
        }
        assert_eq!(engine_text(&dir), ENGINE);
        assert!(list_backups(backups.path()).is_empty());
    }

    #[test]
    fn a_setting_newer_than_the_project_engine_is_refused() {
        let dir = project(Some(ENGINE));
        let err =
            preview(dir.path(), Some((4, 27)), &[change("r.RayTracing", "True")]).unwrap_err();
        assert!(err.contains("5.0"));
        let states = read(dir.path(), Some((4, 27))).unwrap();
        assert!(states.iter().all(|s| !s.applicable));
    }

    #[test]
    fn versions_are_read_from_associations() {
        assert_eq!(parse_version("5.9"), Some((5, 9)));
        assert_eq!(parse_version("5.8.4"), Some((5, 8)));
        assert_eq!(parse_version("{A1B2-C3D4}"), None);
        assert_eq!(parse_version(""), None);
    }

    #[test]
    fn restore_returns_the_exact_original_bytes() {
        let dir = project(Some(ENGINE));
        let backups = tempfile::tempdir().unwrap();
        let applied = apply(
            dir.path(),
            backups.path(),
            None,
            &[change("r.ForwardShading", "True")],
        )
        .unwrap();
        assert_ne!(engine_text(&dir), ENGINE);

        let preview = preview_restore(dir.path(), backups.path(), &applied.backup_id).unwrap();
        assert_eq!(preview.len(), 1);
        restore(dir.path(), backups.path(), &applied.backup_id).unwrap();
        assert_eq!(engine_text(&dir), ENGINE);

        // The change that was undone can be brought back from the safety backup.
        let backups_now = list_backups(backups.path());
        assert_eq!(backups_now.len(), 2);
        assert_eq!(backups_now[0].reason, "restore");
        restore(dir.path(), backups.path(), &backups_now[0].id).unwrap();
        assert!(engine_text(&dir).contains("r.ForwardShading=True"));
    }

    #[test]
    fn restoring_removes_a_file_the_apply_created() {
        let dir = project(None);
        let backups = tempfile::tempdir().unwrap();
        let applied = apply(
            dir.path(),
            backups.path(),
            None,
            &[
                change("UsePakFile", "False"),
                change("r.RayTracing", "True"),
            ],
        )
        .unwrap();
        assert!(dir.path().join("Config/DefaultEngine.ini").is_file());
        assert!(dir.path().join("Config/DefaultGame.ini").is_file());
        assert!(applied.plan.files.iter().all(|f| f.creates));
        restore(dir.path(), backups.path(), &applied.backup_id).unwrap();
        assert!(!dir.path().join("Config/DefaultEngine.ini").exists());
        assert!(!dir.path().join("Config/DefaultGame.ini").exists());
    }

    #[test]
    fn a_backup_id_cannot_point_outside_the_backup_folder() {
        let dir = project(Some(ENGINE));
        let backups = tempfile::tempdir().unwrap();
        for id in ["..", "../x", "a/b", "", "1\\2", "abc"] {
            assert!(restore(dir.path(), backups.path(), id).is_err(), "{id}");
            assert!(
                preview_restore(dir.path(), backups.path(), id).is_err(),
                "{id}"
            );
        }
    }

    #[test]
    fn a_damaged_backup_listing_does_not_break_the_list() {
        let backups = tempfile::tempdir().unwrap();
        fs::create_dir(backups.path().join("123")).unwrap();
        fs::write(backups.path().join("123/manifest.json"), "{ nope").unwrap();
        fs::create_dir(backups.path().join("not-a-backup")).unwrap();
        assert!(list_backups(backups.path()).is_empty());
    }

    #[test]
    fn a_file_that_is_not_utf8_is_left_alone() {
        let dir = project(None);
        fs::write(
            dir.path().join("Config/DefaultEngine.ini"),
            [0xff, 0xfe, b'[', 0],
        )
        .unwrap();
        let backups = tempfile::tempdir().unwrap();
        let err = apply(
            dir.path(),
            backups.path(),
            None,
            &[change("r.RayTracing", "True")],
        )
        .unwrap_err();
        assert!(err.contains("not UTF-8"));
        assert_eq!(
            fs::read(dir.path().join("Config/DefaultEngine.ini")).unwrap(),
            [0xff, 0xfe, b'[', 0]
        );
    }

    #[test]
    fn warns_when_lumen_is_chosen_without_anything_to_trace_against() {
        let dir = project(Some(
            "[/Script/Engine.RendererSettings]\nr.GenerateMeshDistanceFields=False\n",
        ));
        let plan = preview(
            dir.path(),
            None,
            &[change("r.DynamicGlobalIlluminationMethod", "1")],
        )
        .unwrap();
        assert!(plan.notes.iter().any(|n| n.contains("Lumen")));
        let ok = preview(
            dir.path(),
            None,
            &[
                change("r.DynamicGlobalIlluminationMethod", "1"),
                change("r.GenerateMeshDistanceFields", "True"),
            ],
        )
        .unwrap();
        assert!(!ok.notes.iter().any(|n| n.contains("Lumen")));
    }

    #[test]
    fn restart_is_reported_only_for_settings_that_need_it() {
        let dir = project(Some(ENGINE));
        let live = preview(dir.path(), None, &[change("r.AntiAliasingMethod", "2")]).unwrap();
        assert!(!live.restart_needed);
        let needs = preview(dir.path(), None, &[change("r.RayTracing", "True")]).unwrap();
        assert!(needs.restart_needed);
        assert!(needs.notes.iter().any(|n| n.contains("Restart")));
    }

    #[test]
    fn lists_levels_and_skips_external_actor_folders() {
        let dir = project(None);
        for file in [
            "Content/Maps/Entry.umap",
            "Content/ThirdPerson/Lvl_ThirdPerson.umap",
            "Content/__ExternalActors__/Maps/Entry/0A.umap",
        ] {
            let path = dir.path().join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "").unwrap();
        }
        assert_eq!(
            list_maps(dir.path()),
            [
                "/Game/Maps/Entry.Entry",
                "/Game/ThirdPerson/Lvl_ThirdPerson.Lvl_ThirdPerson"
            ]
        );
    }

    #[test]
    fn a_level_is_validated_and_a_missing_one_is_noted() {
        let dir = project(Some(ENGINE));
        assert!(preview(dir.path(), None, &[change("GameDefaultMap", "/Game/x")]).is_err());
        assert!(preview(dir.path(), None, &[change("GameDefaultMap", "/Game/A/B.C")]).is_err());
        assert!(
            preview(
                dir.path(),
                None,
                &[change("GameDefaultMap", "/Game/../B.B")]
            )
            .is_err()
        );
        let plan = preview(
            dir.path(),
            None,
            &[change("GameDefaultMap", "/Game/Maps/Gone.Gone")],
        )
        .unwrap();
        assert!(plan.notes.iter().any(|n| n.contains("Content folder")));

        let level = dir.path().join("Content/Maps/Real.umap");
        fs::create_dir_all(level.parent().unwrap()).unwrap();
        fs::write(level, "").unwrap();
        let plan = preview(
            dir.path(),
            None,
            &[change("GameDefaultMap", "/Game/Maps/Real.Real")],
        )
        .unwrap();
        assert!(!plan.notes.iter().any(|n| n.contains("Content folder")));
    }

    #[test]
    fn editor_settings_go_to_their_own_file() {
        let dir = project(Some(ENGINE));
        let backups = tempfile::tempdir().unwrap();
        apply(
            dir.path(),
            backups.path(),
            None,
            &[change("bTransparentBoxSelection", "True")],
        )
        .unwrap();
        let text = fs::read_to_string(dir.path().join("Config/DefaultEditor.ini")).unwrap();
        assert!(text.contains("[/Script/UnrealEd.LevelEditorViewportSettings]"));
        assert!(text.contains("bTransparentBoxSelection=True"));
        assert_eq!(engine_text(&dir), ENGINE);
    }

    #[test]
    fn a_backup_can_be_deleted_and_only_a_backup() {
        let dir = project(Some(ENGINE));
        let backups = tempfile::tempdir().unwrap();
        let applied = apply(
            dir.path(),
            backups.path(),
            None,
            &[change("r.RayTracing", "True")],
        )
        .unwrap();
        assert!(delete_backup(backups.path(), "..").is_err());
        assert!(delete_backup(backups.path(), "999").is_err());
        delete_backup(backups.path(), &applied.backup_id).unwrap();
        assert!(list_backups(backups.path()).is_empty());
        assert!(backups.path().exists());
    }
}
