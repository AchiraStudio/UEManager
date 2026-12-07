//! Tauri commands. The frontend refers to engines and projects by id and never passes a path to
//! open, except the folder a person picks when adding an engine.

use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use serde::Serialize;
use sqlx::SqlitePool;
use tauri::{AppHandle, Emitter, State};

use super::inspector::{self, EngineStatus, Origin};
use super::repository::{self, EngineRow};
use super::resolve::{self, EngineFacts};
use super::toolchain::Toolchain;
use super::{discovery, launcher, size, toolchain};
use crate::app::{AppError, AppResult, AppState};
use crate::projects::repository as projects;
use crate::projects::scanner::is_descriptor;

const SIZE_PROGRESS_EVENT: &str = "engine-size-progress";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Engine {
    id: i64,
    path: String,
    origin: Origin,
    /// Added by hand, so it stays listed when it is not found automatically.
    custom: bool,
    association_key: Option<String>,
    version: Option<String>,
    branch: Option<String>,
    status: EngineStatus,
    /// The editor executable exists, so projects can be opened with this engine.
    editor_ready: bool,
    problems: Vec<String>,
    size_bytes: Option<i64>,
    size_measured_at: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectEngine {
    project_id: i64,
    /// `None` when the project names an engine that is not in the list, or none at all.
    engine_id: Option<i64>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct SizeProgress {
    engine_id: i64,
    bytes: u64,
    files: u64,
}

/// An engine row joined with what is on disk right now.
struct Loaded {
    engine: Engine,
    facts: EngineFacts,
    editor: Option<PathBuf>,
}

fn load_one(row: EngineRow) -> Loaded {
    let found = inspector::inspect(Path::new(&row.path));
    let major_minor = found.version.map(|v| v.major_minor());
    Loaded {
        facts: EngineFacts {
            id: row.id,
            path: row.path.clone(),
            key: row.association_key.clone(),
            major_minor,
            ready: found.status == EngineStatus::Ready,
            installed: found.origin == Origin::Installed,
        },
        engine: Engine {
            editor_ready: found.editor.is_some(),
            id: row.id,
            path: row.path,
            origin: found.origin,
            custom: row.custom,
            association_key: row.association_key,
            version: found.version.map(|v| v.to_string()),
            branch: found.branch,
            status: found.status,
            problems: found.problems,
            size_bytes: row.size_bytes,
            size_measured_at: row.size_measured_at,
        },
        editor: found.editor,
    }
}

/// Reads each engine folder, which is disk work, so it runs off the async runtime.
async fn load_all(db: &SqlitePool) -> AppResult<Vec<Loaded>> {
    let rows = repository::list(db).await?;
    blocking(move || rows.into_iter().map(load_one).collect()).await
}

async fn blocking<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> AppResult<T> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| AppError::Message(format!("background task failed: {e}")))
}

fn engines_of(loaded: Vec<Loaded>) -> Vec<Engine> {
    loaded.into_iter().map(|l| l.engine).collect()
}

#[tauri::command]
pub async fn list_engines(state: State<'_, AppState>) -> AppResult<Vec<Engine>> {
    Ok(engines_of(load_all(&state.db).await?))
}

/// Looks again at the registry and the install manifest, then returns the updated list.
#[tauri::command]
pub async fn refresh_engines(state: State<'_, AppState>) -> AppResult<Vec<Engine>> {
    let found = blocking(discovery::discover).await?;
    repository::sync(&state.db, &found).await?;
    Ok(engines_of(load_all(&state.db).await?))
}

#[tauri::command]
pub async fn add_engine(state: State<'_, AppState>, path: String) -> AppResult<Vec<Engine>> {
    let folder = PathBuf::from(&path);
    if !folder.join("Engine").is_dir() {
        let hint = if folder
            .file_name()
            .is_some_and(|n| n.eq_ignore_ascii_case("Engine"))
        {
            " Choose the folder that contains it instead."
        } else {
            ""
        };
        return Err(AppError::Message(format!(
            "{path} is not an engine folder. It has no Engine folder inside.{hint}"
        )));
    }
    repository::add_custom(&state.db, &path).await?;
    Ok(engines_of(load_all(&state.db).await?))
}

#[tauri::command]
pub async fn remove_engine(state: State<'_, AppState>, id: i64) -> AppResult<Vec<Engine>> {
    let row = repository::get(&state.db, id).await?;
    if !row.custom {
        return Err(AppError::Message(
            "this engine was found automatically and would be listed again on the next refresh"
                .into(),
        ));
    }
    repository::remove(&state.db, id).await?;
    Ok(engines_of(load_all(&state.db).await?))
}

/// Adds up the engine's files. Reports progress through events and can be cancelled.
#[tauri::command]
pub async fn measure_engine(
    app: AppHandle,
    state: State<'_, AppState>,
    id: i64,
) -> AppResult<Vec<Engine>> {
    let _guard = state.begin_measure()?;
    let row = repository::get(&state.db, id).await?;
    if !Path::new(&row.path).is_dir() {
        return Err(AppError::Message("the engine folder is not there".into()));
    }
    let cancel = state.cancel_measure.clone();
    let root = PathBuf::from(&row.path);

    let total = blocking(move || {
        size::measure(&root, &cancel, |progress| {
            let payload = SizeProgress {
                engine_id: id,
                bytes: progress.bytes,
                files: progress.files,
            };
            if let Err(error) = app.emit(SIZE_PROGRESS_EVENT, payload) {
                tracing::warn!(%error, "could not report size progress");
            }
        })
    })
    .await?;

    if let Some(bytes) = total {
        repository::set_size(&state.db, id, bytes as i64).await?;
    }
    Ok(engines_of(load_all(&state.db).await?))
}

#[tauri::command]
pub async fn reveal_engine(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    let row = repository::get(&state.db, id).await?;
    if !Path::new(&row.path).is_dir() {
        return Err(AppError::Message("the engine folder is not there".into()));
    }
    tauri_plugin_opener::reveal_item_in_dir(&row.path)?;
    Ok(())
}

#[tauri::command]
pub fn cancel_measure(state: State<'_, AppState>) {
    state.cancel_measure.store(true, Ordering::SeqCst);
}

/// Which engine each project in the library points at.
#[tauri::command]
pub async fn project_engines(state: State<'_, AppState>) -> AppResult<Vec<ProjectEngine>> {
    let facts: Vec<EngineFacts> = load_all(&state.db)
        .await?
        .into_iter()
        .map(|l| l.facts)
        .collect();
    Ok(projects::associations(&state.db)
        .await?
        .into_iter()
        .map(|(project_id, association)| ProjectEngine {
            project_id,
            engine_id: resolve::resolve(&association, &facts),
        })
        .collect())
}

/// Opens a project in a chosen engine by running that engine's editor.
#[tauri::command]
pub async fn launch_project_with_engine(
    state: State<'_, AppState>,
    project_id: i64,
    engine_id: i64,
) -> AppResult<()> {
    let project = PathBuf::from(projects::path_of(&state.db, project_id).await?);
    if !is_descriptor(&project) || !project.is_file() {
        return Err(AppError::Message(format!(
            "project file not found: {}",
            project.display()
        )));
    }

    let row = repository::get(&state.db, engine_id).await?;
    let loaded = blocking(move || load_one(row)).await?;
    let editor = loaded.editor.ok_or_else(|| {
        let reason = loaded
            .engine
            .problems
            .first()
            .map_or("The editor was not found.", String::as_str);
        AppError::Message(format!("this engine cannot open projects. {reason}"))
    })?;

    blocking(move || launcher::open_project(&editor, &project)).await??;
    projects::mark_launched(&state.db, project_id).await
}

#[tauri::command]
pub async fn detect_toolchain() -> AppResult<Toolchain> {
    blocking(toolchain::detect).await
}

/// Whether a project can be opened with an engine, and what to know first.
#[tauri::command]
pub async fn check_compatibility(
    state: State<'_, AppState>,
    project_id: i64,
    engine_id: i64,
) -> AppResult<super::compat::Compatibility> {
    let project = projects::list(&state.db)
        .await?
        .into_iter()
        .find(|p| p.id == project_id)
        .ok_or_else(|| AppError::Message("project is no longer in the library".into()))?;
    let row = repository::get(&state.db, engine_id).await?;
    let is_cpp = project.kind == "cpp";
    let association = project.engine_association;

    blocking(move || {
        let engine = inspector::inspect(Path::new(&row.path))
            .version
            .map(|v| v.major_minor());
        // Visual Studio is only looked for when the answer matters.
        let cpp_tools = is_cpp.then(|| {
            toolchain::detect()
                .visual_studio
                .iter()
                .any(|vs| vs.has_cpp_tools)
        });
        super::compat::check(&super::compat::Facts {
            project: crate::config::service::parse_version(&association),
            project_is_cpp: is_cpp,
            engine,
            cpp_tools,
        })
    })
    .await
}

/// Starts one of an engine's own programs: the editor with no project, or Unreal Frontend.
#[tauri::command]
pub async fn launch_engine_tool(
    state: State<'_, AppState>,
    engine_id: i64,
    tool: String,
) -> AppResult<()> {
    let row = repository::get(&state.db, engine_id).await?;
    let root = PathBuf::from(&row.path);
    let program = match tool.as_str() {
        "editor" => blocking(move || inspector::inspect(&root).editor)
            .await?
            .ok_or_else(|| AppError::Message("this engine has no editor to start".into()))?,
        "frontend" => root.join("Engine/Binaries/Win64/UnrealFrontend.exe"),
        _ => return Err(AppError::Message("unknown tool".into())),
    };
    blocking(move || launcher::start(&program, None)).await?
}
