//! What other features need to know about an engine to build something for it.

use std::path::PathBuf;

use sqlx::SqlitePool;

use super::inspector::{self, Origin};
use super::repository;
use crate::app::{AppError, AppResult};

pub struct EngineTarget {
    pub root: PathBuf,
    /// What a project's `EngineAssociation` must say to find this engine.
    pub association: String,
    /// Like `5.9.0`.
    pub version: String,
}

/// Looks an engine up by id. Fails with a reason a person can act on.
pub async fn engine_target(db: &SqlitePool, id: i64) -> AppResult<EngineTarget> {
    let row = repository::get(db, id).await?;
    let root = PathBuf::from(&row.path);
    let found = {
        let root = root.clone();
        tauri::async_runtime::spawn_blocking(move || inspector::inspect(&root))
            .await
            .map_err(|e| AppError::Message(format!("background task failed: {e}")))?
    };

    let version = found.version.ok_or_else(|| {
        AppError::Message(
            "this engine has no readable version, so projects cannot be made for it".into(),
        )
    })?;
    // A registered key is exact. A prebuilt engine without one is found by its version.
    let association = match (&row.association_key, found.origin) {
        (Some(key), _) => key.clone(),
        (None, Origin::Installed) => format!("{}.{}", version.major, version.minor),
        (None, _) => {
            return Err(AppError::Message(
                "this source build is not registered, so a project could not find it again. Run \
                 GenerateProjectFiles.bat or Setup.bat in the engine folder to register it."
                    .into(),
            ));
        }
    };

    Ok(EngineTarget {
        root,
        association,
        version: version.to_string(),
    })
}
