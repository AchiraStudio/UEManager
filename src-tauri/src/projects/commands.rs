//! Tauri commands. The frontend refers to projects by id and never passes a path to open.

use std::path::PathBuf;
use std::sync::atomic::Ordering;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State};

use super::repository::{self, Project, ScanRoot};
use super::templates::{self, TemplateInfo};
use super::{
    association, creator, custom_templates, detector, drives, facts, launcher, pictures, recent,
    scanner,
};
use crate::app::{AppError, AppResult, AppState};

const PROGRESS_EVENT: &str = "scan-progress";
const CREATE_PROGRESS_EVENT: &str = "create-progress";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanSummary {
    found: usize,
    added: usize,
    unreadable_folders: u64,
    missing_roots: Vec<String>,
    cancelled: bool,
}

#[tauri::command]
pub async fn list_projects(state: State<'_, AppState>) -> AppResult<Vec<Project>> {
    repository::list(&state.db).await
}

#[tauri::command]
pub async fn list_scan_roots(state: State<'_, AppState>) -> AppResult<Vec<ScanRoot>> {
    repository::list_roots(&state.db).await
}

#[tauri::command]
pub async fn add_scan_root(state: State<'_, AppState>, path: String) -> AppResult<()> {
    if !PathBuf::from(&path).is_dir() {
        return Err(AppError::Message(format!("not a folder: {path}")));
    }
    repository::add_root(&state.db, &path).await
}

#[tauri::command]
pub async fn remove_scan_root(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    repository::remove_root(&state.db, id).await
}

#[tauri::command]
pub async fn scan_projects(app: AppHandle, state: State<'_, AppState>) -> AppResult<ScanSummary> {
    let _guard = state.begin_scan()?;
    let roots: Vec<PathBuf> = repository::list_roots(&state.db)
        .await?
        .into_iter()
        .map(|root| PathBuf::from(root.path))
        .collect();
    let cancel = state.cancel_scan.clone();

    // Disk work runs off the async runtime so the window stays responsive.
    let (outcome, detected) = tauri::async_runtime::spawn_blocking(move || {
        let outcome = scanner::scan(&roots, &cancel, |progress| {
            if let Err(error) = app.emit(PROGRESS_EVENT, progress) {
                tracing::warn!(%error, "could not report scan progress");
            }
        });
        let detected: Vec<_> = outcome.found.iter().map(|f| detector::inspect(f)).collect();
        (outcome, detected)
    })
    .await
    .map_err(|e| AppError::Message(format!("scan failed: {e}")))?;

    let added = repository::upsert(&state.db, &detected).await?;
    tracing::info!(found = detected.len(), added, "scan finished");

    Ok(ScanSummary {
        found: detected.len(),
        added,
        unreadable_folders: outcome.unreadable_folders,
        missing_roots: outcome.missing_roots,
        cancelled: outcome.cancelled,
    })
}

#[tauri::command]
pub fn cancel_scan(state: State<'_, AppState>) {
    state.cancel_scan.store(true, Ordering::SeqCst);
}

#[tauri::command]
pub async fn launch_project(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    let path = repository::path_of(&state.db, id).await?;
    launcher::launch(&path)?;
    repository::mark_launched(&state.db, id).await
}

#[tauri::command]
pub async fn reveal_project(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    let path = repository::path_of(&state.db, id).await?;
    launcher::reveal(&path)
}

#[tauri::command]
pub async fn remove_project(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    repository::remove(&state.db, id).await
}

/// The templates an engine ships, with Blueprint and C++ versions paired.
#[tauri::command]
pub async fn list_templates(
    state: State<'_, AppState>,
    engine_id: i64,
) -> AppResult<Vec<TemplateInfo>> {
    let engine = crate::engines::engine_target(&state.db, engine_id).await?;
    let custom = custom_templates::templates_dir(&state.data_dir);
    tauri::async_runtime::spawn_blocking(move || {
        let mut found = templates::list(&engine.root.join("Templates"));
        found.extend(templates::list_custom(&custom));
        found
    })
    .await
    .map_err(|e| AppError::Message(format!("background task failed: {e}")))
}

/// Why a project cannot be made with this name and location, or null when it can.
#[tauri::command]
pub async fn check_new_project(
    name: String,
    parent_dir: String,
    cpp: bool,
) -> AppResult<Option<String>> {
    tauri::async_runtime::spawn_blocking(move || {
        creator::check_target(&name, &PathBuf::from(parent_dir), cpp)
    })
    .await
    .map_err(|e| AppError::Message(format!("background task failed: {e}")))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateRequest {
    engine_id: i64,
    /// Folder name of a template, in the engine's `Templates` folder or, when `custom`, in the
    /// person's saved templates.
    template: String,
    custom: bool,
    name: String,
    parent_dir: String,
    renderer: creator::Renderer,
    ray_tracing: bool,
    init_git: bool,
    write_readme: bool,
    /// A configuration profile to apply once the project exists. The renderer and ray tracing
    /// choices above win over it.
    #[serde(default)]
    profile: Option<String>,
    #[serde(default)]
    start_map: Option<String>,
    #[serde(default)]
    target_platforms: Vec<String>,
    #[serde(default)]
    perforce: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateResult {
    cancelled: bool,
    project_id: Option<i64>,
    path: String,
    warnings: Vec<String>,
}

/// The levels a template has, which is how its variants are chosen. Each one names its own
/// game mode, so starting on another level changes how the project plays.
#[tauri::command]
pub async fn template_maps(
    state: State<'_, AppState>,
    engine_id: i64,
    template: String,
    custom: bool,
) -> AppResult<Vec<String>> {
    let engine = crate::engines::engine_target(&state.db, engine_id).await?;
    let source = if custom {
        custom_templates::templates_dir(&state.data_dir)
    } else {
        engine.root.join("Templates")
    };
    let dir = templates::resolve(&source, &template)
        .ok_or_else(|| AppError::Message("that template is no longer available".into()))?;
    tauri::async_runtime::spawn_blocking(move || crate::config::service::list_maps(&dir))
        .await
        .map_err(|e| AppError::Message(format!("background task failed: {e}")))
}

#[tauri::command]
pub async fn create_project(
    app: AppHandle,
    state: State<'_, AppState>,
    request: CreateRequest,
) -> AppResult<CreateResult> {
    let _guard = state.begin_create()?;
    let engine = crate::engines::engine_target(&state.db, request.engine_id).await?;
    let templates_dir = engine.root.join("Templates");
    let source_dir = if request.custom {
        custom_templates::templates_dir(&state.data_dir)
    } else {
        templates_dir.clone()
    };
    let template_dir = templates::resolve(&source_dir, &request.template)
        .ok_or_else(|| AppError::Message("that template is no longer available".into()))?;

    let cpp = templates::is_cpp(&template_dir);
    let parent = PathBuf::from(&request.parent_dir);
    if let Some(problem) = creator::check_target(&request.name, &parent, cpp) {
        return Err(AppError::Message(problem));
    }

    let profile = request.profile.clone();
    let association = engine.association.clone();
    let dest = parent.join(&request.name);
    let descriptor = dest.join(format!("{}.uproject", request.name));
    let spec = creator::Spec {
        template_display_name: templates::read_template(&template_dir)
            .map(|d| d.display_name)
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| request.template.clone()),
        template_dir,
        resources_dir: templates_dir.join("TemplateResources"),
        engine_association: engine.association,
        engine_version: engine.version,
        name: request.name,
        dest: dest.clone(),
        renderer: request.renderer,
        ray_tracing: request.ray_tracing,
        init_git: request.init_git,
        write_readme: request.write_readme,
        start_map: request.start_map,
        target_platforms: request.target_platforms,
        perforce: request.perforce,
    };
    let cancel = state.cancel_create.clone();

    // Copying is disk work, so it runs off the async runtime and reports through events.
    let warnings = tauri::async_runtime::spawn_blocking(move || {
        creator::create(&spec, &cancel, |progress| {
            if let Err(error) = app.emit(CREATE_PROGRESS_EVENT, progress) {
                tracing::warn!(%error, "could not report creation progress");
            }
        })
    })
    .await
    .map_err(|e| AppError::Message(format!("creating the project failed: {e}")))??;

    let path = dest.to_string_lossy().into_owned();
    let Some(mut warnings) = warnings else {
        return Ok(CreateResult {
            cancelled: true,
            project_id: None,
            path,
            warnings: Vec::new(),
        });
    };

    let detected = detector::inspect(&descriptor);
    repository::upsert(&state.db, &[detected]).await?;
    let project_id = repository::id_of(&state.db, &descriptor.to_string_lossy()).await?;
    tracing::info!(%path, "project created");

    if let Some(profile) = profile {
        let backups = state
            .data_dir
            .join("config-backups")
            .join(project_id.to_string());
        let project_dir = dest.clone();
        let outcome = tauri::async_runtime::spawn_blocking(move || {
            apply_profile(&project_dir, &backups, &association, &profile)
        })
        .await
        .map_err(|e| AppError::Message(format!("background task failed: {e}")))?;
        if let Err(problem) = outcome {
            warnings.push(format!(
                "The project was created, but the profile was not applied: {problem}"
            ));
        }
    }

    Ok(CreateResult {
        cancelled: false,
        project_id: Some(project_id),
        path,
        warnings,
    })
}

#[tauri::command]
pub fn cancel_create(state: State<'_, AppState>) {
    state.cancel_create.store(true, Ordering::SeqCst);
}

/// Why a project cannot be saved as a template, or null when it can.
#[tauri::command]
pub async fn check_save_template(
    state: State<'_, AppState>,
    project_id: i64,
) -> AppResult<Option<String>> {
    let path = PathBuf::from(repository::path_of(&state.db, project_id).await?);
    tauri::async_runtime::spawn_blocking(move || custom_templates::check(&path).err())
        .await
        .map_err(|e| AppError::Message(format!("background task failed: {e}")))
}

/// Copies a library project into UEManager's saved templates, leaving out what Unreal
/// regenerates. The project itself is only read.
#[tauri::command]
pub async fn save_project_as_template(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: i64,
    display_name: String,
    description: String,
) -> AppResult<CreateResult> {
    let _guard = state.begin_create()?;
    let project_file = PathBuf::from(repository::path_of(&state.db, project_id).await?);
    let templates_dir = custom_templates::templates_dir(&state.data_dir);

    let (name, association) = {
        let file = project_file.clone();
        tauri::async_runtime::spawn_blocking(move || {
            let found = detector::inspect(&file);
            (found.name, found.engine_association)
        })
        .await
        .map_err(|e| AppError::Message(format!("background task failed: {e}")))?
    };
    let display_name = match display_name.trim() {
        "" => name.clone(),
        given => given.to_string(),
    };
    let description = match description.trim() {
        "" if association.is_empty() || association.starts_with('{') => {
            format!("Saved from the project {name}.")
        }
        "" => format!("Saved from the project {name}, made for Unreal Engine {association}."),
        given => given.to_string(),
    };

    let spec = custom_templates::SaveSpec {
        project_file,
        templates_dir: templates_dir.clone(),
        display_name,
        description,
    };
    let cancel = state.cancel_create.clone();
    let saved = tauri::async_runtime::spawn_blocking(move || {
        custom_templates::save(&spec, &cancel, |progress| {
            if let Err(error) = app.emit(CREATE_PROGRESS_EVENT, progress) {
                tracing::warn!(%error, "could not report progress");
            }
        })
    })
    .await
    .map_err(|e| AppError::Message(format!("saving the template failed: {e}")))??;

    Ok(CreateResult {
        cancelled: saved.is_none(),
        project_id: None,
        path: templates_dir.join(&name).to_string_lossy().into_owned(),
        warnings: Vec::new(),
    })
}

#[tauri::command]
pub async fn delete_custom_template(state: State<'_, AppState>, folder: String) -> AppResult<()> {
    let dir = custom_templates::templates_dir(&state.data_dir);
    tauri::async_runtime::spawn_blocking(move || custom_templates::delete(&dir, &folder))
        .await
        .map_err(|e| AppError::Message(format!("background task failed: {e}")))?
}

const SIZE_EVENT: &str = "project-size-progress";

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ProjectSizeProgress {
    project_id: i64,
    bytes: u64,
    files: u64,
}

fn project_dir(path: &str) -> AppResult<PathBuf> {
    let file = PathBuf::from(path);
    if !file.is_file() {
        return Err(AppError::Message("the project file is missing".into()));
    }
    file.parent()
        .map(PathBuf::from)
        .ok_or_else(|| AppError::Message("the project has no folder".into()))
}

/// The project's picture as a data URL, or null when Unreal has not saved one.
#[tauri::command]
pub async fn project_picture(state: State<'_, AppState>, id: i64) -> AppResult<Option<String>> {
    let path = PathBuf::from(repository::path_of(&state.db, id).await?);
    tauri::async_runtime::spawn_blocking(move || pictures::of_project(&path))
        .await
        .map_err(|e| AppError::Message(format!("background task failed: {e}")))
}

/// A template's preview as a data URL, or null when it ships none.
#[tauri::command]
pub async fn template_picture(
    state: State<'_, AppState>,
    engine_id: i64,
    template: String,
    custom: bool,
) -> AppResult<Option<String>> {
    let engine = crate::engines::engine_target(&state.db, engine_id).await?;
    let source = if custom {
        custom_templates::templates_dir(&state.data_dir)
    } else {
        engine.root.join("Templates")
    };
    let Some(dir) = templates::resolve(&source, &template) else {
        return Ok(None);
    };
    tauri::async_runtime::spawn_blocking(move || pictures::of_template(&dir))
        .await
        .map_err(|e| AppError::Message(format!("background task failed: {e}")))
}

/// Renderer, graphics API, packaging configuration, source control and the solution file, read
/// from the project folder.
#[tauri::command]
pub async fn project_facts(state: State<'_, AppState>, id: i64) -> AppResult<facts::Facts> {
    let path = repository::path_of(&state.db, id).await?;
    let dir = project_dir(&path)?;
    let name = PathBuf::from(&path)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    tauri::async_runtime::spawn_blocking(move || facts::read(&dir, &name))
        .await
        .map_err(|e| AppError::Message(format!("background task failed: {e}")))
}

/// Counts the project's files off the async runtime, reports progress, and keeps the total.
#[tauri::command]
pub async fn measure_project(
    app: AppHandle,
    state: State<'_, AppState>,
    id: i64,
) -> AppResult<Vec<Project>> {
    let _guard = state.begin_measure()?;
    let path = repository::path_of(&state.db, id).await?;
    let dir = project_dir(&path)?;
    let cancel = state.cancel_measure.clone();

    let total = tauri::async_runtime::spawn_blocking(move || {
        crate::engines::size::measure(&dir, &cancel, |progress| {
            let payload = ProjectSizeProgress {
                project_id: id,
                bytes: progress.bytes,
                files: progress.files,
            };
            if let Err(error) = app.emit(SIZE_EVENT, payload) {
                tracing::warn!(%error, "could not report size progress");
            }
        })
    })
    .await
    .map_err(|e| AppError::Message(format!("background task failed: {e}")))?;

    if let Some(bytes) = total {
        repository::set_size(&state.db, id, bytes as i64).await?;
    }
    repository::list(&state.db).await
}

/// Opens the project's Visual Studio solution, when one has been generated.
#[tauri::command]
pub async fn open_solution(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    let path = repository::path_of(&state.db, id).await?;
    let dir = project_dir(&path)?;
    let name = PathBuf::from(&path)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let solution = dir.join(format!("{name}.sln"));
    if !solution.is_file() {
        return Err(AppError::Message(
            "this project has no solution yet. Generate Visual Studio project files from Unreal \
             Editor or the project's right-click menu first."
                .into(),
        ));
    }
    tauri_plugin_opener::open_path(solution, None::<&str>)?;
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportSummary {
    found: usize,
    added: usize,
}

/// Adds the projects Unreal Editor remembers opening. Nothing on disk changes.
#[tauri::command]
pub async fn import_recent_projects(state: State<'_, AppState>) -> AppResult<ImportSummary> {
    let detected = tauri::async_runtime::spawn_blocking(|| {
        recent::find()
            .iter()
            .map(|file| detector::inspect(file))
            .collect::<Vec<_>>()
    })
    .await
    .map_err(|e| AppError::Message(format!("background task failed: {e}")))?;
    let added = repository::upsert(&state.db, &detected).await?;
    Ok(ImportSummary {
        found: detected.len(),
        added,
    })
}

/// Drive roots that exist, to offer as scan folders.
#[tauri::command]
pub fn list_drives() -> Vec<String> {
    drives::list()
}

/// The wizard owns these two, so a profile never overrides what was chosen on the form.
const WIZARD_SETTINGS: [&str; 2] = ["r.ForwardShading", "r.RayTracing"];

fn apply_profile(
    project: &std::path::Path,
    backups: &std::path::Path,
    association: &str,
    profile_id: &str,
) -> Result<(), String> {
    use crate::config::{profiles, service};

    let profile = profiles::PROFILES
        .iter()
        .find(|p| p.id == profile_id)
        .ok_or_else(|| "that profile does not exist".to_string())?;
    let version = service::parse_version(association);
    let changes: Vec<service::Change> = profile
        .values
        .iter()
        .filter(|(id, _)| !WIZARD_SETTINGS.contains(id))
        .map(|(id, value)| service::Change {
            id: (*id).into(),
            value: (*value).into(),
        })
        .collect();
    // A new project often already has some of these values. Only write when something differs.
    if service::preview(project, version, &changes)?
        .files
        .is_empty()
    {
        return Ok(());
    }
    service::apply(project, backups, version, &changes).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_profile_changes_the_project_but_not_what_the_wizard_owns() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("Config")).unwrap();
        std::fs::write(
            dir.path().join("Config/DefaultEngine.ini"),
            "[/Script/Engine.RendererSettings]\nr.RayTracing=True\nr.ForwardShading=False\n",
        )
        .unwrap();
        let backups = tempfile::tempdir().unwrap();

        apply_profile(dir.path(), backups.path(), "5.9", "performance").unwrap();

        let text = std::fs::read_to_string(dir.path().join("Config/DefaultEngine.ini")).unwrap();
        // The performance profile turns ray tracing off, but the form chose it on.
        assert!(text.contains("r.RayTracing=True"));
        assert!(text.contains("r.ForwardShading=False"));
        assert!(text.contains("r.DynamicGlobalIlluminationMethod=2"));
        assert!(text.contains("r.Shadow.Virtual.Enable=0"));
    }

    #[test]
    fn an_unknown_profile_is_reported() {
        let dir = tempfile::tempdir().unwrap();
        let backups = tempfile::tempdir().unwrap();
        assert!(apply_profile(dir.path(), backups.path(), "5.9", "nope").is_err());
    }
}

// Repairing an engine association. Each step shows its change, and every write is backed up.

struct AssociationTarget {
    file: PathBuf,
    backups: PathBuf,
    value: String,
}

async fn association_target(
    state: &AppState,
    project_id: i64,
    engine_id: Option<i64>,
) -> AppResult<AssociationTarget> {
    let file = PathBuf::from(repository::path_of(&state.db, project_id).await?);
    let value = match engine_id {
        Some(id) => {
            crate::engines::engine_target(&state.db, id)
                .await?
                .association
        }
        None => String::new(),
    };
    Ok(AssociationTarget {
        file,
        backups: state
            .data_dir
            .join("association-backups")
            .join(project_id.to_string()),
        value,
    })
}

async fn off_runtime<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> AppResult<T> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| AppError::Message(format!("background task failed: {e}")))?
        .map_err(AppError::Message)
}

#[tauri::command]
pub async fn preview_association(
    state: State<'_, AppState>,
    project_id: i64,
    engine_id: i64,
) -> AppResult<association::Preview> {
    let t = association_target(&state, project_id, Some(engine_id)).await?;
    off_runtime(move || association::preview(&t.file, &t.value)).await
}

/// Backs up the descriptor, points it at the engine, and refreshes the library entry.
#[tauri::command]
pub async fn apply_association(
    state: State<'_, AppState>,
    project_id: i64,
    engine_id: i64,
) -> AppResult<String> {
    let t = association_target(&state, project_id, Some(engine_id)).await?;
    let file = t.file.clone();
    let id = off_runtime(move || association::apply(&t.file, &t.backups, &t.value)).await?;
    refresh_descriptor(&state, file).await?;
    Ok(id)
}

#[tauri::command]
pub async fn list_association_backups(
    state: State<'_, AppState>,
    project_id: i64,
) -> AppResult<Vec<association::Backup>> {
    let t = association_target(&state, project_id, None).await?;
    off_runtime(move || Ok(association::list(&t.backups))).await
}

#[tauri::command]
pub async fn preview_association_restore(
    state: State<'_, AppState>,
    project_id: i64,
    backup_id: String,
) -> AppResult<association::Preview> {
    let t = association_target(&state, project_id, None).await?;
    off_runtime(move || association::preview_restore(&t.file, &t.backups, &backup_id)).await
}

#[tauri::command]
pub async fn restore_association(
    state: State<'_, AppState>,
    project_id: i64,
    backup_id: String,
) -> AppResult<String> {
    let t = association_target(&state, project_id, None).await?;
    let file = t.file.clone();
    let id = off_runtime(move || association::restore(&t.file, &t.backups, &backup_id)).await?;
    refresh_descriptor(&state, file).await?;
    Ok(id)
}

/// The library keeps what the descriptor said, so it is read again after a change.
async fn refresh_descriptor(state: &AppState, file: PathBuf) -> AppResult<()> {
    let detected = tauri::async_runtime::spawn_blocking(move || detector::inspect(&file))
        .await
        .map_err(|e| AppError::Message(format!("background task failed: {e}")))?;
    repository::upsert(&state.db, &[detected]).await?;
    Ok(())
}

/// Groups of library projects that share a project id, which is what a copied folder keeps.
#[tauri::command]
pub async fn find_copies(state: State<'_, AppState>) -> AppResult<Vec<Vec<i64>>> {
    let all = repository::list(&state.db).await?;
    let found = tauri::async_runtime::spawn_blocking(move || {
        let mut groups: std::collections::BTreeMap<String, Vec<i64>> = Default::default();
        for project in all {
            let Some(dir) = PathBuf::from(&project.path).parent().map(PathBuf::from) else {
                continue;
            };
            if let Some(id) = facts::project_id(&dir) {
                groups.entry(id).or_default().push(project.id);
            }
        }
        groups
            .into_values()
            .filter(|ids| ids.len() > 1)
            .collect::<Vec<_>>()
    })
    .await
    .map_err(|e| AppError::Message(format!("background task failed: {e}")))?;
    Ok(found)
}

/// Opens the project in a code editor that was found on this machine.
#[tauri::command]
pub async fn open_in_ide(state: State<'_, AppState>, id: i64, ide: String) -> AppResult<()> {
    let path = repository::path_of(&state.db, id).await?;
    let dir = project_dir(&path)?;
    let name = PathBuf::from(&path)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let solution = dir.join(format!("{name}.sln"));
    let chosen = super::ide::detect()
        .into_iter()
        .find(|candidate| candidate.id == ide)
        .ok_or_else(|| AppError::Message("that editor was not found on this machine".into()))?;
    super::ide::open(&chosen, &dir, &solution).map_err(AppError::Message)
}
