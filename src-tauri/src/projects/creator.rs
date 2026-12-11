//! Creates a project from an engine template, following the template's own copy rules, without
//! opening Unreal Editor.
//!
//! Everything written is tracked. If creation fails or is cancelled, exactly those files and the
//! folders made for them are removed, so a half-made project is never left behind and nothing
//! that was already on disk is touched.

use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};

use super::templates::{self, Replacement, TemplateDefs};
use crate::app::{AppError, AppResult};
use crate::config::ini::IniDoc;

/// Unreal builds long asset paths under the project folder, so the folder itself must be short.
const MAX_FOLDER_PATH: usize = 160;
const MAX_CPP_NAME: usize = 20;
const MAX_NAME: usize = 64;
const RESERVED_NAMES: [&str; 6] = ["con", "prn", "aux", "nul", "com1", "lpt1"];
const PROGRESS_EVERY_FILES: u64 = 25;
const PROGRESS_EVERY_BYTES: u64 = 8 << 20;

const RENDERER_SECTION: &str = "/Script/Engine.RendererSettings";
const GAME_MAPS_SECTION: &str = "/Script/EngineSettings.GameMapsSettings";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Renderer {
    Deferred,
    Forward,
}

#[derive(Debug, Clone)]
pub struct Spec {
    pub template_dir: PathBuf,
    /// `Templates/TemplateResources`, where shared content packs live.
    pub resources_dir: PathBuf,
    pub template_display_name: String,
    pub engine_association: String,
    pub engine_version: String,
    pub name: String,
    pub dest: PathBuf,
    pub renderer: Renderer,
    pub ray_tracing: bool,
    pub init_git: bool,
    pub write_readme: bool,
    /// The level the editor opens and the game starts on, as `/Game/Folder/Name.Name`. It must
    /// be a level the template has, which is how a template's variants are chosen: each one is
    /// a level that names its own game mode.
    pub start_map: Option<String>,
    /// Written to the descriptor's `TargetPlatforms`. Empty keeps the template's own list.
    pub target_platforms: Vec<String>,
    /// Writes a `.p4ignore`. A depot cannot be created from here.
    pub perforce: bool,
}

/// The names Unreal uses for platforms in a descriptor.
pub const PLATFORMS: [&str; 5] = ["Windows", "Linux", "Android", "IOS", "Mac"];

/// Refuses a choice that is not in the template or not a platform, before anything is written.
fn check_choices(spec: &Spec) -> AppResult<()> {
    if let Some(start) = &spec.start_map
        && !crate::config::service::list_maps(&spec.template_dir).contains(start)
    {
        return Err(AppError::Message(format!(
            "{start} is not a level in this template"
        )));
    }
    if let Some(bad) = spec
        .target_platforms
        .iter()
        .find(|p| !PLATFORMS.contains(&p.as_str()))
    {
        return Err(AppError::Message(format!(
            "{bad} is not a platform Unreal knows"
        )));
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub files_done: u64,
    pub files_total: u64,
    pub bytes_done: u64,
    pub bytes_total: u64,
}

/// Why a name cannot be used, or `Ok` when it can.
pub fn validate_name(name: &str, cpp: bool) -> Result<(), String> {
    let Some(first) = name.chars().next() else {
        return Err("Enter a project name.".into());
    };
    if !first.is_ascii_alphabetic() {
        return Err("Start the name with a letter.".into());
    }
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err("Use only letters, digits and underscores.".into());
    }
    if cpp && name.len() > MAX_CPP_NAME {
        return Err(format!(
            "Keep a C++ project name to {MAX_CPP_NAME} characters or fewer."
        ));
    }
    if name.len() > MAX_NAME {
        return Err(format!("Keep the name to {MAX_NAME} characters or fewer."));
    }
    if RESERVED_NAMES.contains(&name.to_ascii_lowercase().as_str()) {
        return Err("Windows reserves that name. Choose another.".into());
    }
    Ok(())
}

/// Why a project cannot be made at this name and location, or `None` when it can.
pub fn check_target(name: &str, parent: &Path, cpp: bool) -> Option<String> {
    if let Err(problem) = validate_name(name, cpp) {
        return Some(problem);
    }
    if parent.as_os_str().is_empty() || !parent.is_dir() {
        return Some("Choose a location that exists.".into());
    }
    let dest = parent.join(name);
    if dest.to_string_lossy().len() > MAX_FOLDER_PATH {
        return Some(
            "That folder path is too long. Unreal needs room under it for asset paths. Choose a \
             shorter location."
                .into(),
        );
    }
    if dest.is_file() {
        return Some(format!("A file named {name} is already there."));
    }
    if dest.is_dir() && std::fs::read_dir(&dest).is_ok_and(|mut entries| entries.next().is_some()) {
        return Some(format!(
            "A folder named {name} is already there and is not empty."
        ));
    }
    None
}

fn expand(text: &str, template: &str, project: &str) -> String {
    text.replace("%TEMPLATENAME_UPPERCASE%", &template.to_uppercase())
        .replace("%TEMPLATENAME_LOWERCASE%", &template.to_lowercase())
        .replace("%TEMPLATENAME%", template)
        .replace("%PROJECTNAME_UPPERCASE%", &project.to_uppercase())
        .replace("%PROJECTNAME_LOWERCASE%", &project.to_lowercase())
        .replace("%PROJECTNAME%", project)
}

fn replace_text(text: &str, from: &str, to: &str, case_sensitive: bool) -> String {
    if from.is_empty() {
        return text.to_string();
    }
    if case_sensitive {
        return text.replace(from, to);
    }
    // ASCII lowercasing keeps every byte offset, so matches map straight back onto `text`.
    let haystack = text.to_ascii_lowercase();
    let needle = from.to_ascii_lowercase();
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for (at, _) in haystack.match_indices(&needle) {
        out.push_str(&text[last..at]);
        out.push_str(to);
        last = at + needle.len();
    }
    out.push_str(&text[last..]);
    out
}

fn extension(file: &str) -> String {
    Path::new(file)
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

fn apply(reps: &[Replacement], text: &str, ext: &str) -> String {
    reps.iter()
        .filter(|r| r.extensions.iter().any(|e| e.eq_ignore_ascii_case(ext)))
        .fold(text.to_string(), |acc, r| {
            replace_text(&acc, &r.from, &r.to, r.case_sensitive)
        })
}

/// The template's rules with the template and project names filled in.
struct Rules {
    folders_to_ignore: HashSet<String>,
    files_to_ignore: HashSet<String>,
    folder_renames: Vec<(String, String)>,
    filename_replacements: Vec<Replacement>,
    content_replacements: Vec<Replacement>,
}

fn normalized(path: &str) -> String {
    path.replace('\\', "/").trim_matches('/').to_lowercase()
}

fn compile(defs: &TemplateDefs, template: &str, project: &str) -> Rules {
    let fill = |text: &String| expand(text, template, project);
    let fill_all = |reps: &[Replacement]| -> Vec<Replacement> {
        reps.iter()
            .map(|r| Replacement {
                from: fill(&r.from),
                to: fill(&r.to),
                ..r.clone()
            })
            .collect()
    };
    Rules {
        folders_to_ignore: defs
            .folders_to_ignore
            .iter()
            .map(|f| normalized(&fill(f)))
            .collect(),
        files_to_ignore: defs
            .files_to_ignore
            .iter()
            .map(|f| normalized(&fill(f)))
            .collect(),
        folder_renames: defs
            .folder_renames
            .iter()
            .map(|(from, to)| (fill(from).replace('\\', "/"), fill(to).replace('\\', "/")))
            .collect(),
        filename_replacements: fill_all(&defs.filename_replacements),
        content_replacements: fill_all(&defs.replacements_in_files),
    }
}

struct Item {
    src: PathBuf,
    /// Path inside the new project, with `/` separators.
    dst: String,
    size: u64,
    /// The file's text gets the template's replacements.
    rewrite: bool,
}

fn rename_folders(dir: &str, renames: &[(String, String)]) -> String {
    let lower = dir.to_lowercase();
    for (from, to) in renames {
        let from_lower = from.to_lowercase();
        let whole = lower == from_lower;
        let prefix = lower.starts_with(&format!("{from_lower}/"));
        if whole || prefix {
            return format!("{to}{}", dir.get(from.len()..).unwrap_or(""));
        }
    }
    dir.to_string()
}

fn destination(rel: &str, rules: &Rules) -> String {
    let (dir, file) = rel.rsplit_once('/').unwrap_or(("", rel));
    let file = apply(&rules.filename_replacements, file, &extension(file));
    let dir = rename_folders(dir, &rules.folder_renames);
    if dir.is_empty() {
        file
    } else {
        format!("{dir}/{file}")
    }
}

fn rewrites(rules: &Rules, file: &str) -> bool {
    let ext = extension(file);
    rules
        .content_replacements
        .iter()
        .any(|r| r.extensions.iter().any(|e| e.eq_ignore_ascii_case(&ext)))
}

/// Walks the template, skipping what it says to ignore.
fn plan_template(root: &Path, rules: &Rules) -> io::Result<Vec<Item>> {
    let mut items = Vec::new();
    let mut stack = vec![(root.to_path_buf(), String::new())];
    while let Some((dir, rel_dir)) = stack.pop() {
        for entry in std::fs::read_dir(&dir)?.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let rel = if rel_dir.is_empty() {
                name.clone()
            } else {
                format!("{rel_dir}/{name}")
            };
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                if !rules.folders_to_ignore.contains(&normalized(&rel)) {
                    stack.push((entry.path(), rel));
                }
            } else if kind.is_file() {
                let is_descriptor = rel_dir.is_empty() && extension(&name) == "uproject";
                if is_descriptor || rules.files_to_ignore.contains(&normalized(&rel)) {
                    continue;
                }
                items.push(Item {
                    size: entry.metadata().map_or(0, |m| m.len()),
                    dst: destination(&rel, rules),
                    rewrite: rewrites(rules, &name),
                    src: entry.path(),
                });
            }
        }
    }
    Ok(items)
}

/// Each shared content pack goes into `Content/<mount>`. Assets refer to each other by that path,
/// such as `/Game/Input/Actions/IA_Move`, so anywhere else leaves Blueprints with missing assets.
fn plan_packs(resources: &Path, defs: &TemplateDefs) -> io::Result<Vec<Item>> {
    let mut items = Vec::new();
    for pack in &defs.shared_packs {
        let Some(content) = pack
            .levels
            .iter()
            .map(|level| resources.join(level).join(&pack.mount).join("Content"))
            .find(|dir| dir.is_dir())
        else {
            continue;
        };
        let mut stack = vec![(content, format!("Content/{}", pack.mount))];
        while let Some((dir, rel_dir)) = stack.pop() {
            for entry in std::fs::read_dir(&dir)?.flatten() {
                let rel = format!("{rel_dir}/{}", entry.file_name().to_string_lossy());
                let Ok(kind) = entry.file_type() else {
                    continue;
                };
                if kind.is_dir() {
                    stack.push((entry.path(), rel));
                } else if kind.is_file() {
                    items.push(Item {
                        size: entry.metadata().map_or(0, |m| m.len()),
                        src: entry.path(),
                        dst: rel,
                        rewrite: false,
                    });
                }
            }
        }
    }
    Ok(items)
}

/// Everything created so far, so it can be undone.
#[derive(Default)]
pub(super) struct Created {
    pub(super) files: Vec<PathBuf>,
    pub(super) dirs: Vec<PathBuf>,
    known_dirs: HashSet<PathBuf>,
}

impl Created {
    pub(super) fn ensure_dir(&mut self, dir: &Path) -> io::Result<()> {
        if self.known_dirs.contains(dir) || dir.is_dir() {
            return Ok(());
        }
        if let Some(parent) = dir.parent() {
            self.ensure_dir(parent)?;
        }
        std::fs::create_dir(dir)?;
        self.known_dirs.insert(dir.to_path_buf());
        self.dirs.push(dir.to_path_buf());
        Ok(())
    }

    pub(super) fn write(&mut self, file: &Path, content: &[u8]) -> io::Result<()> {
        if let Some(parent) = file.parent() {
            self.ensure_dir(parent)?;
        }
        std::fs::write(file, content)?;
        self.files.push(file.to_path_buf());
        Ok(())
    }

    pub(super) fn rollback(&mut self) {
        for file in self.files.drain(..) {
            let _ = std::fs::remove_file(file);
        }
        // Deepest first. A folder that still holds anything else is left alone.
        for dir in self.dirs.drain(..).rev() {
            let _ = std::fs::remove_dir(dir);
        }
    }
}

/// `Ok(None)` means cancelled, with everything undone. `Ok(Some)` carries non-fatal warnings.
pub fn create(
    spec: &Spec,
    cancel: &AtomicBool,
    mut on_progress: impl FnMut(Progress),
) -> AppResult<Option<Vec<String>>> {
    let mut created = Created::default();
    let outcome = run(spec, cancel, &mut on_progress, &mut created);
    if !matches!(outcome, Ok(Some(_))) {
        created.rollback();
    }
    outcome
}

pub(super) fn io_error(context: &str, error: io::Error) -> AppError {
    AppError::Message(format!("{context}: {error}"))
}

fn run(
    spec: &Spec,
    cancel: &AtomicBool,
    on_progress: &mut impl FnMut(Progress),
    created: &mut Created,
) -> AppResult<Option<Vec<String>>> {
    check_choices(spec)?;
    let template_name = spec
        .template_dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let defs = templates::read_template(&spec.template_dir)
        .ok_or_else(|| AppError::Message("the template could not be read".into()))?;
    let rules = compile(&defs, &template_name, &spec.name);

    let mut items = plan_template(&spec.template_dir, &rules)
        .map_err(|e| io_error("could not read the template", e))?;
    items.extend(
        plan_packs(&spec.resources_dir, &defs)
            .map_err(|e| io_error("could not read shared content", e))?,
    );
    // A file the template itself provides wins over a shared pack's.
    let mut seen = HashSet::new();
    items.retain(|item| seen.insert(item.dst.to_lowercase()));

    let mut progress = Progress {
        files_done: 0,
        files_total: items.len() as u64,
        bytes_done: 0,
        bytes_total: items.iter().map(|i| i.size).sum(),
    };
    on_progress(progress);

    created
        .ensure_dir(&spec.dest)
        .map_err(|e| io_error("could not create the project folder", e))?;

    let mut reported = 0;
    for item in &items {
        if cancel.load(Ordering::SeqCst) {
            return Ok(None);
        }
        let target = item
            .dst
            .split('/')
            .fold(spec.dest.clone(), |path, part| path.join(part));
        copy_item(item, &target, &rules, created)
            .map_err(|e| io_error(&format!("could not write {}", item.dst), e))?;
        progress.files_done += 1;
        progress.bytes_done += item.size;
        if progress.files_done.is_multiple_of(PROGRESS_EVERY_FILES)
            || progress.bytes_done - reported >= PROGRESS_EVERY_BYTES
        {
            reported = progress.bytes_done;
            on_progress(progress);
        }
    }
    on_progress(progress);

    // A template without content still gets the folder, as Unreal Editor's own dialog makes it,
    // so the editor has something to watch.
    created
        .ensure_dir(&spec.dest.join("Content"))
        .map_err(|e| io_error("could not create the Content folder", e))?;
    write_descriptor(spec, &template_name, created)?;
    let mut warnings = Vec::new();
    apply_settings(spec, &template_name, created, &mut warnings);
    if spec.write_readme {
        write_extra(
            created,
            &spec.dest.join("README.md"),
            readme(spec).as_bytes(),
            &mut warnings,
        );
    }
    if spec.init_git {
        write_extra(
            created,
            &spec.dest.join(".gitignore"),
            GITIGNORE.as_bytes(),
            &mut warnings,
        );
        if let Err(problem) = git_init(&spec.dest) {
            warnings.push(format!("Git was not set up: {problem}"));
        }
    }
    if spec.perforce {
        write_extra(
            created,
            &spec.dest.join(".p4ignore"),
            P4IGNORE.as_bytes(),
            &mut warnings,
        );
        warnings.push(
            "Perforce: .p4ignore was written. UEManager cannot create a depot, so add the              project to yours, and run `p4 set P4IGNORE=.p4ignore` so Perforce reads it."
                .into(),
        );
    }
    Ok(Some(warnings))
}

fn copy_item(item: &Item, target: &Path, rules: &Rules, created: &mut Created) -> io::Result<()> {
    if let Some(parent) = target.parent() {
        created.ensure_dir(parent)?;
    }
    if item.rewrite
        && let Ok(bytes) = std::fs::read(&item.src)
        && let Ok(text) = String::from_utf8(bytes)
    {
        let (bom, body) = match text.strip_prefix('\u{feff}') {
            Some(rest) => ("\u{feff}", rest),
            None => ("", text.as_str()),
        };
        let replaced = apply(&rules.content_replacements, body, &extension(&item.dst));
        return created.write(target, format!("{bom}{replaced}").as_bytes());
    }
    std::fs::copy(&item.src, target)?;
    created.files.push(target.to_path_buf());
    Ok(())
}

/// Writes `<Name>.uproject` from the template's descriptor, pointing at the chosen engine.
fn write_descriptor(spec: &Spec, template_name: &str, created: &mut Created) -> AppResult<()> {
    let source = spec.template_dir.join(format!("{template_name}.uproject"));
    let bytes = std::fs::read(&source)
        .map_err(|e| io_error("could not read the template descriptor", e))?;
    let text = String::from_utf8_lossy(&bytes);
    let text = text.trim_start_matches('\u{feff}');
    let crlf = text.contains("\r\n");
    let mut descriptor: serde_json::Value = serde_json::from_str(text).map_err(|e| {
        AppError::Message(format!("the template descriptor is not valid JSON: {e}"))
    })?;
    descriptor["EngineAssociation"] = serde_json::Value::String(spec.engine_association.clone());
    rename_modules(&mut descriptor, template_name, &spec.name);
    if !spec.target_platforms.is_empty() {
        descriptor["TargetPlatforms"] = serde_json::Value::Array(
            spec.target_platforms
                .iter()
                .map(|p| serde_json::Value::String(p.clone()))
                .collect(),
        );
    }

    // Unreal writes descriptors with tab indentation.
    let mut out = Vec::new();
    let formatter = serde_json::ser::PrettyFormatter::with_indent(b"\t");
    let mut serializer = serde_json::Serializer::with_formatter(&mut out, formatter);
    serde::Serialize::serialize(&descriptor, &mut serializer)
        .map_err(|e| AppError::Message(e.to_string()))?;
    let mut json = String::from_utf8(out).map_err(|e| AppError::Message(e.to_string()))?;
    if crlf {
        json = json.replace('\n', "\r\n");
    }

    created
        .write(
            &spec.dest.join(format!("{}.uproject", spec.name)),
            json.as_bytes(),
        )
        .map_err(|e| io_error("could not write the project descriptor", e))
}

/// Module names carry the template's name (`TP_FirstPerson`, `TP_FirstPersonEditor`). Only
/// those are renamed. A text replacement over the whole file would also hit plugin names.
fn rename_modules(descriptor: &mut serde_json::Value, template: &str, project: &str) {
    let Some(modules) = descriptor.get_mut("Modules").and_then(|m| m.as_array_mut()) else {
        return;
    };
    for module in modules {
        let renamed = module
            .get("Name")
            .and_then(|n| n.as_str())
            .and_then(|name| name.strip_prefix(template))
            .map(|rest| format!("{project}{rest}"));
        if let Some(name) = renamed {
            module["Name"] = serde_json::Value::String(name);
        }
    }
}

/// Renderer and ray tracing choices go into `DefaultEngine.ini`, changing only those keys.
fn apply_settings(
    spec: &Spec,
    template_name: &str,
    created: &mut Created,
    warnings: &mut Vec<String>,
) {
    // Blueprints made from native classes name the module they came from. A renamed module needs
    // a redirect, or those Blueprints lose their parent classes. Unreal Editor writes the same.
    let redirect = templates::is_cpp(&spec.template_dir) && template_name != spec.name;
    if spec.renderer == Renderer::Deferred
        && !spec.ray_tracing
        && !redirect
        && spec.start_map.is_none()
    {
        return;
    }
    let file = spec.dest.join("Config").join("DefaultEngine.ini");
    let text = match std::fs::read(&file) {
        Ok(bytes) => {
            match String::from_utf8(bytes) {
                Ok(text) => text,
                Err(_) => {
                    warnings.push("DefaultEngine.ini is not UTF-8, so the rendering options were not applied.".into());
                    return;
                }
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(error) => {
            warnings.push(format!("DefaultEngine.ini could not be read: {error}"));
            return;
        }
    };

    let mut doc = IniDoc::parse(&text);
    if spec.renderer == Renderer::Forward {
        doc.set(RENDERER_SECTION, "r.ForwardShading", "True");
    }
    if spec.ray_tracing {
        doc.set(RENDERER_SECTION, "r.RayTracing", "True");
        doc.set(RENDERER_SECTION, "r.SkinCache.CompileShaders", "True");
    }
    if let Some(map) = &spec.start_map {
        doc.set(GAME_MAPS_SECTION, "EditorStartupMap", map);
        doc.set(GAME_MAPS_SECTION, "GameDefaultMap", map);
    }
    if redirect {
        for old in [
            template_name.to_string(),
            format!("/Script/{template_name}"),
        ] {
            doc.add_array(
                "/Script/Engine.Engine",
                "ActiveGameNameRedirects",
                &format!(
                    "(OldGameName=\"{old}\",NewGameName=\"/Script/{}\")",
                    spec.name
                ),
            );
        }
    }
    if let Err(error) = created.write(&file, doc.to_text().as_bytes()) {
        warnings.push(format!("DefaultEngine.ini could not be updated: {error}"));
    }
}

fn write_extra(created: &mut Created, file: &Path, content: &[u8], warnings: &mut Vec<String>) {
    if file.exists() {
        return;
    }
    if let Err(error) = created.write(file, content) {
        warnings.push(format!("{} was not written: {error}", file.display()));
    }
}

fn readme(spec: &Spec) -> String {
    format!(
        "# {name}\n\nAn Unreal Engine {version} project, started from the {template} template with \
         UEManager.\n\n## Opening\n\nOpen `{name}.uproject` with Unreal Engine {version}.\n",
        name = spec.name,
        version = spec.engine_version,
        template = spec.template_display_name,
    )
}

const GITIGNORE: &str = "\
# Generated by Unreal and the build. Everything here can be regenerated.
Binaries/
DerivedDataCache/
Intermediate/
Saved/
Plugins/*/Binaries/
Plugins/*/Intermediate/

# IDE files
.vs/
.idea/
*.sln
*.suo
*.opensdf
*.sdf
*.VC.db
*.VC.opendb
*.DotSettings.user
";

const P4IGNORE: &str = "# Generated by Unreal and the build. Everything here can be regenerated.
Binaries
DerivedDataCache
Intermediate
Saved
.vs
.idea
*.sln
*.suo
*.opensdf
*.sdf
*.VC.db
*.VC.opendb
*.DotSettings.user
";

fn git_init(dest: &Path) -> Result<(), String> {
    let mut command = Command::new("git");
    command
        .args(["init", "--quiet"])
        .current_dir(dest)
        .stdin(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let output = command.output().map_err(|e| {
        if e.kind() == io::ErrorKind::NotFound {
            "Git was not found. Install Git and run git init in the project folder.".to_string()
        } else {
            e.to_string()
        }
    })?;
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEFS: &str = "\u{feff}Categories=Games
LocalizedDisplayNames=(Language=\"en\",Text=\"Game\")
FoldersToIgnore=Media
FilesToIgnore=\"%TEMPLATENAME%.uproject\"
FilesToIgnore=\"Config/TemplateDefs.ini\"
FolderRenames=(From=\"Source/%TEMPLATENAME%\",To=\"Source/%PROJECTNAME%\")
FilenameReplacements=(Extensions=(\"cpp\",\"h\",\"ini\",\"cs\"),From=\"%TEMPLATENAME_UPPERCASE%\",To=\"%PROJECTNAME_UPPERCASE%\",bCaseSensitive=true)
FilenameReplacements=(Extensions=(\"cpp\",\"h\",\"ini\",\"cs\"),From=\"%TEMPLATENAME%\",To=\"%PROJECTNAME%\",bCaseSensitive=false)
ReplacementsInFiles=(Extensions=(\"cpp\",\"h\",\"ini\",\"cs\"),From=\"%TEMPLATENAME_UPPERCASE%\",To=\"%PROJECTNAME_UPPERCASE%\",bCaseSensitive=true)
ReplacementsInFiles=(Extensions=(\"cpp\",\"h\",\"ini\",\"cs\"),From=\"%TEMPLATENAME%\",To=\"%PROJECTNAME%\",bCaseSensitive=false)
SharedContentPacks=(MountName=\"Pack\",DetailLevels=(\"High\"))
";

    /// A small C++ template and a shared pack, laid out like the engine's.
    fn fixture() -> (tempfile::TempDir, Spec) {
        let root = tempfile::tempdir().unwrap();
        let t = root.path().join("Templates/TP_Game");
        for dir in ["Config", "Media", "Source/TP_Game", "Content"] {
            std::fs::create_dir_all(t.join(dir)).unwrap();
        }
        let write = |path: &str, text: &str| std::fs::write(t.join(path), text).unwrap();
        write(
            "TP_Game.uproject",
            "{\r\n\t\"FileVersion\": 3,\r\n\t\"EngineAssociation\": \"\",\r\n\t\"Modules\": [{\"Name\": \"TP_Game\"}]\r\n}",
        );
        write("Config/TemplateDefs.ini", DEFS);
        write(
            "Config/DefaultEngine.ini",
            "[URL]\nGameName=TP_Game\n\n[/Script/Engine.RendererSettings]\nr.Shadow.Virtual.Enable=1\n",
        );
        write("Source/TP_Game.Target.cs", "class TP_GameTarget {}");
        write(
            "Source/TP_Game/TP_Game.cpp",
            "// TP_Game\nclass TP_GAME_API ATP_GameMode {};\n",
        );
        write("Content/Map.umap", "bytes");
        write("Media/Preview.png", "png");

        let pack = root
            .path()
            .join("Templates/TemplateResources/High/Pack/Content");
        std::fs::create_dir_all(&pack).unwrap();
        std::fs::write(pack.join("Shared.uasset"), "shared").unwrap();

        let dest = root.path().join("out/MyGame");
        std::fs::create_dir(root.path().join("out")).unwrap();
        let spec = Spec {
            template_dir: t,
            resources_dir: root.path().join("Templates/TemplateResources"),
            template_display_name: "Game".into(),
            engine_association: "5.9".into(),
            engine_version: "5.9.0".into(),
            name: "MyGame".into(),
            dest,
            renderer: Renderer::Forward,
            ray_tracing: true,
            init_git: false,
            write_readme: true,
            start_map: None,
            target_platforms: Vec::new(),
            perforce: false,
        };
        (root, spec)
    }

    fn read(spec: &Spec, path: &str) -> String {
        std::fs::read_to_string(spec.dest.join(path)).unwrap()
    }

    #[test]
    fn names_follow_unreals_rules() {
        assert!(validate_name("My_Game2", true).is_ok());
        assert!(validate_name("", false).is_err());
        assert!(validate_name("2Fast", false).is_err());
        assert!(validate_name("My Game", false).is_err());
        assert!(validate_name("Café", false).is_err());
        assert!(validate_name("Nul", false).is_err());
        assert!(validate_name(&"A".repeat(21), true).is_err());
        assert!(validate_name(&"A".repeat(21), false).is_ok());
    }

    #[test]
    fn case_insensitive_replacement_keeps_unmatched_text() {
        assert_eq!(
            replace_text("TP_game and TP_GAME", "tp_Game", "X", false),
            "X and X"
        );
        assert_eq!(
            replace_text("TP_game and TP_GAME", "TP_GAME", "X", true),
            "TP_game and X"
        );
    }

    #[test]
    fn a_target_must_exist_and_be_empty() {
        let dir = tempfile::tempdir().unwrap();
        assert!(check_target("Game", dir.path(), false).is_none());
        assert!(check_target("Game", &dir.path().join("nope"), false).is_some());
        std::fs::create_dir(dir.path().join("Game")).unwrap();
        assert!(check_target("Game", dir.path(), false).is_none());
        std::fs::write(dir.path().join("Game/x"), "").unwrap();
        assert!(check_target("Game", dir.path(), false).is_some());
    }

    #[test]
    fn builds_a_renamed_project_from_a_template() {
        let (_root, spec) = fixture();
        let warnings = create(&spec, &AtomicBool::new(false), |_| {})
            .unwrap()
            .unwrap();
        assert!(warnings.is_empty(), "{warnings:?}");

        let descriptor = read(&spec, "MyGame.uproject");
        assert!(descriptor.contains("\"EngineAssociation\": \"5.9\""));
        assert!(descriptor.contains("\"Name\": \"MyGame\""));
        assert!(descriptor.contains('\t') && descriptor.contains("\r\n"));
        assert!(!spec.dest.join("TP_Game.uproject").exists());

        // Folders and files are renamed, and class names and macros follow.
        let source = read(&spec, "Source/MyGame/MyGame.cpp");
        assert!(source.contains("MYGAME_API") && source.contains("// MyGame"));
        assert!(spec.dest.join("Source/MyGame.Target.cs").is_file());
        assert!(read(&spec, "Config/DefaultEngine.ini").contains("GameName=MyGame"));

        // Ignored items stay out, content and shared packs come in.
        assert!(!spec.dest.join("Media").exists());
        assert!(!spec.dest.join("Config/TemplateDefs.ini").exists());
        assert!(spec.dest.join("Content/Map.umap").is_file());
        // A pack mounts under its own name. Its assets refer to each other as /Game/Pack/...
        assert_eq!(read(&spec, "Content/Pack/Shared.uasset"), "shared");
        assert!(!spec.dest.join("Content/Shared.uasset").exists());
        assert!(read(&spec, "README.md").contains("# MyGame"));
    }

    #[test]
    fn a_project_always_has_a_content_folder() {
        let (_root, spec) = fixture();
        std::fs::remove_dir_all(spec.template_dir.join("Content")).unwrap();
        create(&spec, &AtomicBool::new(false), |_| {})
            .unwrap()
            .unwrap();
        assert!(spec.dest.join("Content").is_dir());
    }

    #[test]
    fn a_start_level_from_the_template_sets_both_default_maps() {
        let (_root, mut spec) = fixture();
        std::fs::write(spec.template_dir.join("Content/Variant.umap"), "").unwrap();
        spec.start_map = Some("/Game/Variant.Variant".into());
        create(&spec, &AtomicBool::new(false), |_| {})
            .unwrap()
            .unwrap();
        let ini = read(&spec, "Config/DefaultEngine.ini");
        assert!(ini.contains("[/Script/EngineSettings.GameMapsSettings]"));
        assert!(ini.contains("EditorStartupMap=/Game/Variant.Variant"));
        assert!(ini.contains("GameDefaultMap=/Game/Variant.Variant"));
    }

    #[test]
    fn a_start_level_the_template_lacks_is_refused_before_anything_is_written() {
        let (_root, mut spec) = fixture();
        spec.start_map = Some("/Game/Nope.Nope".into());
        assert!(create(&spec, &AtomicBool::new(false), |_| {}).is_err());
        assert!(!spec.dest.exists());
    }

    #[test]
    fn target_platforms_go_into_the_descriptor_and_only_real_ones() {
        let (_root, mut spec) = fixture();
        spec.target_platforms = vec!["Windows".into(), "Linux".into()];
        create(&spec, &AtomicBool::new(false), |_| {})
            .unwrap()
            .unwrap();
        let descriptor: serde_json::Value =
            serde_json::from_str(&read(&spec, "MyGame.uproject")).unwrap();
        assert_eq!(
            descriptor["TargetPlatforms"],
            serde_json::json!(["Windows", "Linux"])
        );

        let (_other, mut bad) = fixture();
        bad.target_platforms = vec!["Playstation9".into()];
        assert!(create(&bad, &AtomicBool::new(false), |_| {}).is_err());
        assert!(!bad.dest.exists());
    }

    #[test]
    fn perforce_writes_an_ignore_file_and_says_what_is_left_to_do() {
        let (_root, mut spec) = fixture();
        spec.perforce = true;
        let warnings = create(&spec, &AtomicBool::new(false), |_| {})
            .unwrap()
            .unwrap();
        assert!(read(&spec, ".p4ignore").contains("Intermediate"));
        assert!(warnings.iter().any(|w| w.contains("P4IGNORE")));
    }

    #[test]
    fn rendering_options_change_only_their_own_keys() {
        let (_root, spec) = fixture();
        create(&spec, &AtomicBool::new(false), |_| {})
            .unwrap()
            .unwrap();
        let ini = read(&spec, "Config/DefaultEngine.ini");
        assert_eq!(
            ini,
            "[URL]\nGameName=MyGame\n\n[/Script/Engine.RendererSettings]\nr.Shadow.Virtual.Enable=1\n\
             r.ForwardShading=True\nr.RayTracing=True\nr.SkinCache.CompileShaders=True\n\n\
             [/Script/Engine.Engine]\n\
             +ActiveGameNameRedirects=(OldGameName=\"TP_Game\",NewGameName=\"/Script/MyGame\")\n\
             +ActiveGameNameRedirects=(OldGameName=\"/Script/TP_Game\",NewGameName=\"/Script/MyGame\")\n"
        );
    }

    #[test]
    fn a_blueprint_template_with_default_options_leaves_the_ini_alone() {
        let (_root, mut spec) = fixture();
        spec.renderer = Renderer::Deferred;
        spec.ray_tracing = false;
        std::fs::remove_dir_all(spec.template_dir.join("Source")).unwrap();
        create(&spec, &AtomicBool::new(false), |_| {})
            .unwrap()
            .unwrap();
        assert_eq!(
            read(&spec, "Config/DefaultEngine.ini"),
            "[URL]\nGameName=MyGame\n\n[/Script/Engine.RendererSettings]\nr.Shadow.Virtual.Enable=1\n"
        );
    }

    #[test]
    fn only_module_names_are_renamed_in_the_descriptor() {
        let mut descriptor: serde_json::Value = serde_json::from_str(
            r#"{"Modules":[{"Name":"Zone"},{"Name":"ZoneEditor"},{"Name":"Other"}],
                "Plugins":[{"Name":"ZoneGraph"}]}"#,
        )
        .unwrap();
        rename_modules(&mut descriptor, "Zone", "Arena");
        assert_eq!(descriptor["Modules"][0]["Name"], "Arena");
        assert_eq!(descriptor["Modules"][1]["Name"], "ArenaEditor");
        assert_eq!(descriptor["Modules"][2]["Name"], "Other");
        assert_eq!(descriptor["Plugins"][0]["Name"], "ZoneGraph");
    }

    #[test]
    fn a_cancelled_creation_leaves_nothing_behind() {
        let (root, spec) = fixture();
        let cancel = AtomicBool::new(false);
        // The first report comes before any file is copied, after the plan is made.
        let outcome = create(&spec, &cancel, |_| cancel.store(true, Ordering::SeqCst)).unwrap();
        assert!(outcome.is_none());
        assert!(!spec.dest.exists());
        assert!(root.path().join("out").is_dir());
    }

    #[test]
    fn an_existing_empty_folder_is_kept_after_a_failure() {
        let (root, mut spec) = fixture();
        std::fs::create_dir_all(&spec.dest).unwrap();
        // A descriptor that is not JSON makes creation fail after files were copied.
        std::fs::write(spec.template_dir.join("TP_Game.uproject"), "not json").unwrap();
        spec.write_readme = false;
        assert!(create(&spec, &AtomicBool::new(false), |_| {}).is_err());
        assert!(spec.dest.is_dir());
        assert_eq!(std::fs::read_dir(&spec.dest).unwrap().count(), 0);
        drop(root);
    }

    #[test]
    fn git_gets_a_gitignore_and_a_repository() {
        let (_root, mut spec) = fixture();
        spec.init_git = true;
        let warnings = create(&spec, &AtomicBool::new(false), |_| {})
            .unwrap()
            .unwrap();
        assert!(read(&spec, ".gitignore").contains("Intermediate/"));
        // Git may be absent on a build machine, in which case the warning says so.
        assert!(spec.dest.join(".git").is_dir() || warnings.iter().any(|w| w.contains("Git")));
    }
}
