//! Saving a project as a template of the person's own.
//!
//! A saved template lives in UEManager's data folder in the same layout as the templates Epic
//! ships, with a generated `Config/TemplateDefs.ini`. Creating a project from it therefore goes
//! through exactly the same code as an engine template.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use super::creator::{Created, Progress, io_error};
use super::templates;
use crate::app::{AppError, AppResult};
use crate::config::ini::IniDoc;

const PROGRESS_EVERY_FILES: u64 = 25;
const PROGRESS_EVERY_BYTES: u64 = 8 << 20;

/// Folders at the top of a project that Unreal and the build regenerate.
const GENERATED_FOLDERS: [&str; 7] = [
    "binaries",
    "intermediate",
    "saved",
    "deriveddatacache",
    ".git",
    ".vs",
    ".idea",
];
/// IDE files that sit at the project root.
const ROOT_IDE_EXTENSIONS: [&str; 4] = ["sln", "suo", "opensdf", "sdf"];

/// A C++ project's name is replaced throughout its source. A common word would also hit engine
/// names (`Game` inside `GameMode`), so such names are not accepted.
const COMMON_WORDS: [&str; 16] = [
    "game",
    "project",
    "engine",
    "player",
    "character",
    "actor",
    "pawn",
    "level",
    "world",
    "input",
    "module",
    "editor",
    "runtime",
    "plugin",
    "main",
    "test",
];
const MIN_CPP_NAME: usize = 5;

pub fn templates_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("templates")
}

#[derive(Debug, Clone)]
pub struct SaveSpec {
    pub project_file: PathBuf,
    pub templates_dir: PathBuf,
    pub display_name: String,
    pub description: String,
}

/// The project's name, or why it cannot be saved as a template.
pub fn check(project_file: &Path) -> Result<String, String> {
    let name = project_file
        .file_stem()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let dir = project_file
        .parent()
        .ok_or("The project folder is not known.")?;
    if name.is_empty() || !project_file.is_file() {
        return Err("The project file is not there.".into());
    }
    if templates::is_cpp(dir) {
        let generic =
            name.len() < MIN_CPP_NAME || COMMON_WORDS.contains(&name.to_lowercase().as_str());
        if generic {
            return Err(format!(
                "\"{name}\" is too common a name for a C++ template. Its name is replaced \
                 throughout the source, so it would also change engine names. Rename the \
                 project to something distinctive first."
            ));
        }
    }
    Ok(name)
}

/// Whether a path inside the project is left out of the template.
fn is_generated(rel: &str, is_dir: bool) -> bool {
    let parts: Vec<String> = rel.split('/').map(str::to_lowercase).collect();
    if is_dir {
        let top = parts.len() == 1 && GENERATED_FOLDERS.contains(&parts[0].as_str());
        let in_plugin = parts.len() == 3
            && parts[0] == "plugins"
            && (parts[2] == "binaries" || parts[2] == "intermediate");
        return top || in_plugin;
    }
    // Only the IDE's own files. A `.db` or `.user` in Content is the person's.
    let name = parts.last().map_or("", String::as_str);
    let ext = name.rsplit_once('.').map_or("", |(_, ext)| ext);
    let root = parts.len() == 1;
    root && (ROOT_IDE_EXTENSIONS.contains(&ext)
        || name.ends_with(".vc.db")
        || name.ends_with(".vc.opendb")
        || ext == "user")
}

struct Entry {
    src: PathBuf,
    rel: String,
    size: u64,
}

fn plan(root: &Path) -> io::Result<Vec<Entry>> {
    let mut entries = Vec::new();
    let mut stack = vec![(root.to_path_buf(), String::new())];
    while let Some((dir, rel_dir)) = stack.pop() {
        for entry in std::fs::read_dir(&dir)?.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let rel = if rel_dir.is_empty() {
                name
            } else {
                format!("{rel_dir}/{name}")
            };
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                if !is_generated(&rel, true) {
                    stack.push((entry.path(), rel));
                }
            } else if kind.is_file() && !is_generated(&rel, false) {
                entries.push(Entry {
                    size: entry.metadata().map_or(0, |m| m.len()),
                    src: entry.path(),
                    rel,
                });
            }
        }
    }
    Ok(entries)
}

fn escape(text: &str) -> String {
    text.replace('\r', "")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

fn defs_text(display_name: &str, description: &str, cpp: bool) -> String {
    let mut text = format!(
        "[/Script/GameProjectGeneration.TemplateProjectDefs]\n\n\
         Categories=Custom\n\
         LocalizedDisplayNames=(Language=\"en\",Text=\"{}\")\n\
         LocalizedDescriptions=(Language=\"en\",Text=\"{}\")\n\n\
         FilesToIgnore=\"%TEMPLATENAME%.uproject\"\n\
         FilesToIgnore=\"Config/TemplateDefs.ini\"\n\n",
        escape(display_name),
        escape(description),
    );
    if cpp {
        // Case sensitive, so only the project's own spelling is replaced.
        let exts = "Extensions=(\"cpp\",\"h\",\"ini\",\"cs\")";
        text.push_str(
            "FolderRenames=(From=\"Source/%TEMPLATENAME%\",To=\"Source/%PROJECTNAME%\")\n\
             FolderRenames=(From=\"Source/%TEMPLATENAME%Editor\",To=\"Source/%PROJECTNAME%Editor\")\n",
        );
        for kind in ["FilenameReplacements", "ReplacementsInFiles"] {
            for (from, to) in [
                ("%TEMPLATENAME_UPPERCASE%", "%PROJECTNAME_UPPERCASE%"),
                ("%TEMPLATENAME%", "%PROJECTNAME%"),
            ] {
                text.push_str(&format!(
                    "{kind}=({exts},From=\"{from}\",To=\"{to}\",bCaseSensitive=true)\n"
                ));
            }
        }
    } else {
        text.push_str(
            "ReplacementsInFiles=(Extensions=(\"ini\"),From=\"GameName=%TEMPLATENAME%\",To=\"GameName=%PROJECTNAME%\",bCaseSensitive=true)\n",
        );
    }
    text
}

/// `Ok(None)` means cancelled, with everything undone.
pub fn save(
    spec: &SaveSpec,
    cancel: &AtomicBool,
    mut on_progress: impl FnMut(Progress),
) -> AppResult<Option<()>> {
    let name = check(&spec.project_file).map_err(AppError::Message)?;
    let mut created = Created::default();
    let outcome = run(spec, &name, cancel, &mut on_progress, &mut created);
    if !matches!(outcome, Ok(Some(()))) {
        created.rollback();
    }
    outcome
}

fn run(
    spec: &SaveSpec,
    name: &str,
    cancel: &AtomicBool,
    on_progress: &mut impl FnMut(Progress),
    created: &mut Created,
) -> AppResult<Option<()>> {
    let source = spec
        .project_file
        .parent()
        .ok_or_else(|| AppError::Message("the project folder is not known".into()))?;
    let dest = spec.templates_dir.join(name);
    if dest.exists() {
        return Err(AppError::Message(format!(
            "There is already a template named {name}. Delete it first."
        )));
    }

    let entries = plan(source).map_err(|e| io_error("could not read the project", e))?;
    let mut progress = Progress {
        files_done: 0,
        files_total: entries.len() as u64,
        bytes_done: 0,
        bytes_total: entries.iter().map(|e| e.size).sum(),
    };
    on_progress(progress);

    created
        .ensure_dir(&dest)
        .map_err(|e| io_error("could not create the template folder", e))?;

    let mut reported = 0;
    for entry in &entries {
        if cancel.load(Ordering::SeqCst) {
            return Ok(None);
        }
        let target = entry
            .rel
            .split('/')
            .fold(dest.clone(), |path, part| path.join(part));
        copy_entry(entry, &target, created)
            .map_err(|e| io_error(&format!("could not copy {}", entry.rel), e))?;
        progress.files_done += 1;
        progress.bytes_done += entry.size;
        if progress.files_done.is_multiple_of(PROGRESS_EVERY_FILES)
            || progress.bytes_done - reported >= PROGRESS_EVERY_BYTES
        {
            reported = progress.bytes_done;
            on_progress(progress);
        }
    }
    on_progress(progress);

    let cpp = templates::is_cpp(source);
    created
        .write(
            &dest.join("Config").join("TemplateDefs.ini"),
            defs_text(&spec.display_name, &spec.description, cpp).as_bytes(),
        )
        .map_err(|e| io_error("could not write the template description", e))?;
    Ok(Some(()))
}

/// Copies one file. The project's unique id is not carried over, so projects made from the
/// template each get their own when Unreal first opens them.
fn copy_entry(entry: &Entry, target: &Path, created: &mut Created) -> io::Result<()> {
    if entry.rel.eq_ignore_ascii_case("Config/DefaultGame.ini")
        && let Ok(text) = std::fs::read_to_string(&entry.src)
    {
        let mut doc = IniDoc::parse(&text);
        doc.remove("/Script/EngineSettings.GeneralProjectSettings", "ProjectID");
        return created.write(target, doc.to_text().as_bytes());
    }
    if let Some(parent) = target.parent() {
        created.ensure_dir(parent)?;
    }
    std::fs::copy(&entry.src, target)?;
    created.files.push(target.to_path_buf());
    Ok(())
}

/// Removes a saved template. Only a folder that is a template is removed, and only from the
/// templates folder, never anything of the project it was made from.
pub fn delete(templates_dir: &Path, folder: &str) -> AppResult<()> {
    let dir = templates::resolve(templates_dir, folder)
        .ok_or_else(|| AppError::Message("that template is no longer saved".into()))?;
    std::fs::remove_dir_all(dir).map_err(|e| io_error("could not delete the template", e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::projects::creator::{self, Renderer, Spec};

    /// A C++ project with generated folders and an IDE file that must stay out of a template.
    fn project(root: &Path, name: &str, cpp: bool) -> PathBuf {
        let dir = root.join("projects").join(name);
        for sub in [
            "Config",
            "Content",
            "Binaries/Win64",
            "Intermediate",
            "Saved/Logs",
            "Plugins/Tool/Binaries",
            "Plugins/Tool/Source",
        ] {
            std::fs::create_dir_all(dir.join(sub)).unwrap();
        }
        let write = |rel: &str, text: &str| std::fs::write(dir.join(rel), text).unwrap();
        write(
            &format!("{name}.uproject"),
            &format!(
                "{{\"FileVersion\":3,\"EngineAssociation\":\"5.8\",\"Modules\":[{}],\"Plugins\":[{{\"Name\":\"{name}Graph\",\"Enabled\":true}}]}}",
                if cpp {
                    format!("{{\"Name\":\"{name}\"}}")
                } else {
                    String::new()
                }
            ),
        );
        write(
            "Config/DefaultEngine.ini",
            &format!("[URL]\nGameName={name}\n"),
        );
        write(
            "Config/DefaultGame.ini",
            "[/Script/EngineSettings.GeneralProjectSettings]\nProjectID=ABC123\nCompanyName=Me\n",
        );
        write("Content/Map.umap", "map");
        write("Binaries/Win64/x.dll", "dll");
        write("Intermediate/x", "tmp");
        write("Saved/Logs/log.txt", "log");
        write("Plugins/Tool/Binaries/t.dll", "dll");
        write("Plugins/Tool/Source/t.cpp", "keep");
        write(&format!("{name}.sln"), "sln");
        if cpp {
            std::fs::create_dir_all(dir.join(format!("Source/{name}"))).unwrap();
            write(
                &format!("Source/{name}/{name}.cpp"),
                &format!(
                    "class {}_API A{name}Mode {{}};\n// {name}\n",
                    name.to_uppercase()
                ),
            );
            write(
                &format!("Source/{name}.Target.cs"),
                &format!("class {name}Target {{}}"),
            );
        }
        dir.join(format!("{name}.uproject"))
    }

    fn spec(root: &Path, project_file: PathBuf) -> SaveSpec {
        SaveSpec {
            project_file,
            templates_dir: root.join("templates"),
            display_name: "My \"best\" shooter".into(),
            description: "Line one.\nLine two.".into(),
        }
    }

    #[test]
    fn leaves_out_what_unreal_regenerates() {
        let root = tempfile::tempdir().unwrap();
        let file = project(root.path(), "MyShooter", true);
        save(&spec(root.path(), file), &AtomicBool::new(false), |_| {})
            .unwrap()
            .unwrap();

        let t = root.path().join("templates/MyShooter");
        assert!(t.join("MyShooter.uproject").is_file());
        assert!(t.join("Content/Map.umap").is_file());
        assert!(t.join("Plugins/Tool/Source/t.cpp").is_file());
        for gone in [
            "Binaries",
            "Intermediate",
            "Saved",
            "Plugins/Tool/Binaries",
            "MyShooter.sln",
        ] {
            assert!(!t.join(gone).exists(), "{gone} should not be saved");
        }
        let game = std::fs::read_to_string(t.join("Config/DefaultGame.ini")).unwrap();
        assert_eq!(
            game,
            "[/Script/EngineSettings.GeneralProjectSettings]\nCompanyName=Me\n"
        );
    }

    #[test]
    fn the_description_survives_quotes_and_newlines() {
        let root = tempfile::tempdir().unwrap();
        let file = project(root.path(), "MyShooter", false);
        save(&spec(root.path(), file), &AtomicBool::new(false), |_| {})
            .unwrap()
            .unwrap();
        let listed = templates::list_custom(&root.path().join("templates"));
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].display_name, "My \"best\" shooter");
        assert_eq!(listed[0].description, "Line one.\nLine two.");
        assert_eq!(listed[0].blueprint.as_deref(), Some("MyShooter"));
        assert!(listed[0].custom && listed[0].cpp.is_none());
    }

    fn make_from(root: &Path, template: &str, name: &str) -> Spec {
        Spec {
            template_dir: root.join("templates").join(template),
            resources_dir: root.join("none"),
            template_display_name: "Saved".into(),
            engine_association: "5.9".into(),
            engine_version: "5.9.0".into(),
            name: name.into(),
            dest: root.join("out").join(name),
            renderer: Renderer::Deferred,
            ray_tracing: false,
            init_git: false,
            write_readme: false,
            start_map: None,
            target_platforms: Vec::new(),
            perforce: false,
        }
    }

    #[test]
    fn a_cpp_template_makes_a_renamed_project() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("out")).unwrap();
        let file = project(root.path(), "MyShooter", true);
        save(&spec(root.path(), file), &AtomicBool::new(false), |_| {})
            .unwrap()
            .unwrap();

        let made = make_from(root.path(), "MyShooter", "Arena");
        creator::create(&made, &AtomicBool::new(false), |_| {})
            .unwrap()
            .unwrap();
        let d = &made.dest;

        let source = std::fs::read_to_string(d.join("Source/Arena/Arena.cpp")).unwrap();
        assert_eq!(source, "class ARENA_API AArenaMode {};\n// Arena\n");
        assert!(d.join("Source/Arena.Target.cs").is_file());
        let descriptor = std::fs::read_to_string(d.join("Arena.uproject")).unwrap();
        assert!(descriptor.contains("\"Name\": \"Arena\""), "{descriptor}");
        // The plugin that shares the old name's prefix keeps its name.
        assert!(descriptor.contains("MyShooterGraph"));
        let ini = std::fs::read_to_string(d.join("Config/DefaultEngine.ini")).unwrap();
        assert!(ini.contains("GameName=Arena"));
        assert!(ini.contains("OldGameName=\"MyShooter\",NewGameName=\"/Script/Arena\""));
        assert!(!d.join("Config/TemplateDefs.ini").exists());
    }

    #[test]
    fn a_blueprint_template_only_renames_the_game() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("out")).unwrap();
        let file = project(root.path(), "Zone", false);
        save(&spec(root.path(), file), &AtomicBool::new(false), |_| {})
            .unwrap()
            .unwrap();

        let made = make_from(root.path(), "Zone", "Arena");
        creator::create(&made, &AtomicBool::new(false), |_| {})
            .unwrap()
            .unwrap();
        let ini = std::fs::read_to_string(made.dest.join("Config/DefaultEngine.ini")).unwrap();
        assert_eq!(ini, "[URL]\nGameName=Arena\n");
        // "Zone" is a prefix of the plugin name, which must not change.
        let descriptor = std::fs::read_to_string(made.dest.join("Arena.uproject")).unwrap();
        assert!(descriptor.contains("ZoneGraph"));
    }

    #[test]
    fn common_names_are_refused_for_cpp_but_fine_for_blueprint() {
        let root = tempfile::tempdir().unwrap();
        assert!(check(&project(root.path(), "Game", true)).is_err());
        assert!(check(&project(root.path(), "Tiny", true)).is_err());
        assert!(check(&project(root.path(), "MyShooter", true)).is_ok());

        let other = tempfile::tempdir().unwrap();
        assert!(check(&project(other.path(), "Game", false)).is_ok());
    }

    #[test]
    fn saving_over_an_existing_template_is_refused() {
        let root = tempfile::tempdir().unwrap();
        let file = project(root.path(), "MyShooter", false);
        let s = spec(root.path(), file);
        save(&s, &AtomicBool::new(false), |_| {}).unwrap().unwrap();
        assert!(save(&s, &AtomicBool::new(false), |_| {}).is_err());
        assert!(
            root.path()
                .join("templates/MyShooter/Content/Map.umap")
                .is_file()
        );
    }

    #[test]
    fn a_cancelled_save_leaves_no_template_behind() {
        let root = tempfile::tempdir().unwrap();
        let file = project(root.path(), "MyShooter", false);
        let cancel = AtomicBool::new(false);
        let outcome = save(&spec(root.path(), file), &cancel, |_| {
            cancel.store(true, Ordering::SeqCst)
        })
        .unwrap();
        assert!(outcome.is_none());
        assert!(!root.path().join("templates/MyShooter").exists());
    }

    #[test]
    fn deleting_removes_only_the_template() {
        let root = tempfile::tempdir().unwrap();
        let file = project(root.path(), "MyShooter", false);
        save(
            &spec(root.path(), file.clone()),
            &AtomicBool::new(false),
            |_| {},
        )
        .unwrap()
        .unwrap();
        let dir = root.path().join("templates");
        assert!(delete(&dir, "..").is_err());
        delete(&dir, "MyShooter").unwrap();
        assert!(!dir.join("MyShooter").exists());
        assert!(file.is_file());
    }
}
