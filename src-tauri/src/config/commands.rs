//! Tauri commands for the configuration center. The frontend names a project by id. The
//! project's folder, its engine version and the backup folder are all worked out here.

use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::State;

use super::hardware::{self, Hardware, Recommendation};
use super::profiles::{self, Profile};
use super::service::{self, Applied, Backup, Change, FilePlan, Plan, SettingState};
use crate::app::{AppError, AppResult, AppState};
use crate::projects::repository;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    /// The project's `EngineAssociation`, which may be a version or a registered GUID.
    pub engine_association: String,
    /// Read from the association. Empty when it is not a version, and then nothing is hidden.
    pub engine_version: Option<String>,
    pub settings: Vec<SettingState>,
    pub profiles: &'static [Profile],
    /// Levels in the project, for the default level settings.
    pub maps: Vec<String>,
    pub hardware: Hardware,
    pub recommendation: Recommendation,
    /// Unreal Editor is running with this project open.
    pub editor_open: bool,
}

struct Target {
    dir: PathBuf,
    file: PathBuf,
    backups: PathBuf,
    association: String,
}

impl Target {
    fn version(&self) -> Option<(u32, u32)> {
        service::parse_version(&self.association)
    }
}

async fn target(state: &AppState, id: i64) -> AppResult<Target> {
    let path = PathBuf::from(repository::path_of(&state.db, id).await?);
    if !path.is_file() {
        return Err(AppError::Message(
            "the project file is missing, so its configuration cannot be read".into(),
        ));
    }
    let association = repository::associations(&state.db)
        .await?
        .into_iter()
        .find(|(project, _)| *project == id)
        .map(|(_, association)| association)
        .unwrap_or_default();
    let dir = path
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| AppError::Message("the project has no folder".into()))?;
    Ok(Target {
        dir,
        file: path,
        backups: state.data_dir.join("config-backups").join(id.to_string()),
        association,
    })
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> AppResult<T> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| AppError::Message(format!("background task failed: {e}")))?
        .map_err(AppError::Message)
}

/// The profiles, for screens that offer one before a project exists.
#[tauri::command]
pub fn list_config_profiles() -> &'static [Profile] {
    profiles::PROFILES
}

#[tauri::command]
pub async fn config_overview(state: State<'_, AppState>, id: i64) -> AppResult<Overview> {
    let target = target(&state, id).await?;
    let version = target.version();
    let association = target.association.clone();
    let (settings, maps, hardware, editor_open) = blocking(move || {
        let settings = service::read(&target.dir, version)?;
        Ok((
            settings,
            service::list_maps(&target.dir),
            hardware::detect(),
            hardware::editor_has_open(&target.file),
        ))
    })
    .await?;
    let recommendation = hardware::recommend(&hardware);
    Ok(Overview {
        engine_version: version.map(|(major, minor)| format!("{major}.{minor}")),
        engine_association: association,
        settings,
        profiles: profiles::PROFILES,
        maps,
        hardware,
        recommendation,
        editor_open,
    })
}

#[tauri::command]
pub async fn preview_config(
    state: State<'_, AppState>,
    id: i64,
    changes: Vec<Change>,
) -> AppResult<Plan> {
    let target = target(&state, id).await?;
    let version = target.version();
    blocking(move || {
        let mut plan = service::preview(&target.dir, version, &changes)?;
        if !plan.files.is_empty() && hardware::editor_has_open(&target.file) {
            plan.notes.push(
                "Unreal Editor has this project open. It may overwrite these files when it \
                 saves, so close it before applying."
                    .into(),
            );
        }
        Ok(plan)
    })
    .await
}

#[tauri::command]
pub async fn apply_config(
    state: State<'_, AppState>,
    id: i64,
    changes: Vec<Change>,
) -> AppResult<Applied> {
    let target = target(&state, id).await?;
    let version = target.version();
    blocking(move || service::apply(&target.dir, &target.backups, version, &changes)).await
}

#[tauri::command]
pub async fn list_config_backups(state: State<'_, AppState>, id: i64) -> AppResult<Vec<Backup>> {
    let target = target(&state, id).await?;
    blocking(move || Ok(service::list_backups(&target.backups))).await
}

#[tauri::command]
pub async fn preview_config_restore(
    state: State<'_, AppState>,
    id: i64,
    backup_id: String,
) -> AppResult<Vec<FilePlan>> {
    let target = target(&state, id).await?;
    blocking(move || service::preview_restore(&target.dir, &target.backups, &backup_id)).await
}

#[tauri::command]
pub async fn restore_config(
    state: State<'_, AppState>,
    id: i64,
    backup_id: String,
) -> AppResult<Applied> {
    let target = target(&state, id).await?;
    blocking(move || service::restore(&target.dir, &target.backups, &backup_id)).await
}

#[tauri::command]
pub async fn delete_config_backup(
    state: State<'_, AppState>,
    id: i64,
    backup_id: String,
) -> AppResult<()> {
    let target = target(&state, id).await?;
    blocking(move || service::delete_backup(&target.backups, &backup_id)).await
}
