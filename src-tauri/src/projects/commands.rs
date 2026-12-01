//! Tauri commands. The frontend refers to projects by id and never passes a path to open.

use std::path::PathBuf;
use std::sync::atomic::Ordering;

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use super::repository::{self, Project, ScanRoot};
use super::{detector, launcher, scanner};
use crate::app::{AppError, AppResult, AppState};

const PROGRESS_EVENT: &str = "scan-progress";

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
