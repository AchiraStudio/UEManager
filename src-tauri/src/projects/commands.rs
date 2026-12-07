//! Tauri commands. The frontend refers to projects by id and never passes a path to open.

use std::path::PathBuf;
use std::sync::atomic::Ordering;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State};

use super::repository::{self, Project, ScanRoot};
use super::templates::{self, TemplateInfo};
use super::{creator, detector, launcher, scanner};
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
    tauri::async_runtime::spawn_blocking(move || templates::list(&engine.root.join("Templates")))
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
    /// Folder name of a template in the engine's `Templates` folder.
    template: String,
    name: String,
    parent_dir: String,
    renderer: creator::Renderer,
    ray_tracing: bool,
    init_git: bool,
    write_readme: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateResult {
    cancelled: bool,
    project_id: Option<i64>,
    path: String,
    warnings: Vec<String>,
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
    let template_dir = templates::resolve(&templates_dir, &request.template)
        .ok_or_else(|| AppError::Message("that template is not in this engine".into()))?;

    let cpp = templates::is_cpp(&template_dir);
    let parent = PathBuf::from(&request.parent_dir);
    if let Some(problem) = creator::check_target(&request.name, &parent, cpp) {
        return Err(AppError::Message(problem));
    }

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
    let Some(warnings) = warnings else {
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
