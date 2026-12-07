//! The project index in SQLite. Nothing here touches project files.

use std::path::Path;

use serde::Serialize;
use sqlx::sqlite::SqliteRow;
use sqlx::{Row, SqlitePool};

use super::detector::DetectedProject;
use crate::app::{AppError, AppResult};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: i64,
    pub path: String,
    pub name: String,
    pub engine_association: String,
    pub kind: String,
    pub description: String,
    pub category: String,
    pub target_platforms: Vec<String>,
    pub enabled_plugins: i64,
    pub parse_error: Option<String>,
    pub modified_at: Option<i64>,
    pub last_launched_at: Option<i64>,
    pub size_bytes: Option<i64>,
    pub size_measured_at: Option<i64>,
    pub status: Status,
}

#[derive(Debug, Serialize)]
pub struct ScanRoot {
    pub id: i64,
    pub path: String,
}

/// "Healthy" is deliberately absent until the engine and plugin checks exist.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    Unverified,
    NeedsAttention,
    Broken,
    Missing,
}

fn status_of(path: &str, engine_association: &str, parse_error: Option<&str>) -> Status {
    if !Path::new(path).is_file() {
        Status::Missing
    } else if parse_error.is_some() {
        Status::Broken
    } else if engine_association.is_empty() {
        Status::NeedsAttention
    } else {
        Status::Unverified
    }
}

fn project_from(row: SqliteRow) -> AppResult<Project> {
    let path: String = row.try_get("path")?;
    let engine_association: String = row.try_get("engine_association")?;
    let parse_error: Option<String> = row.try_get("parse_error")?;
    let platforms: String = row.try_get("target_platforms")?;

    Ok(Project {
        id: row.try_get("id")?,
        status: status_of(&path, &engine_association, parse_error.as_deref()),
        name: row.try_get("name")?,
        kind: row.try_get("kind")?,
        description: row.try_get("description")?,
        category: row.try_get("category")?,
        target_platforms: serde_json::from_str(&platforms).unwrap_or_default(),
        enabled_plugins: row.try_get("enabled_plugins")?,
        modified_at: row.try_get("modified_at")?,
        last_launched_at: row.try_get("last_launched_at")?,
        size_bytes: row.try_get("size_bytes")?,
        size_measured_at: row.try_get("size_measured_at")?,
        path,
        engine_association,
        parse_error,
    })
}

pub async fn list(db: &SqlitePool) -> AppResult<Vec<Project>> {
    sqlx::query(
        "SELECT * FROM projects
         ORDER BY last_launched_at DESC NULLS LAST, name COLLATE NOCASE",
    )
    .fetch_all(db)
    .await?
    .into_iter()
    .map(project_from)
    .collect()
}

/// Inserts new projects and refreshes known ones. Returns how many were new.
pub async fn upsert(db: &SqlitePool, projects: &[DetectedProject]) -> AppResult<usize> {
    let mut tx = db.begin().await?;
    let before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM projects")
        .fetch_one(&mut *tx)
        .await?;

    for p in projects {
        let platforms = serde_json::to_string(&p.target_platforms)
            .map_err(|e| AppError::Message(e.to_string()))?;
        sqlx::query(
            "INSERT INTO projects (path, name, engine_association, kind, description, category,
                 target_platforms, enabled_plugins, parse_error, modified_at, discovered_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, unixepoch())
             ON CONFLICT(path) DO UPDATE SET
                 name = excluded.name,
                 engine_association = excluded.engine_association,
                 kind = excluded.kind,
                 description = excluded.description,
                 category = excluded.category,
                 target_platforms = excluded.target_platforms,
                 enabled_plugins = excluded.enabled_plugins,
                 parse_error = excluded.parse_error,
                 modified_at = excluded.modified_at",
        )
        .bind(p.path.as_str())
        .bind(p.name.as_str())
        .bind(p.engine_association.as_str())
        .bind(p.kind)
        .bind(p.description.as_str())
        .bind(p.category.as_str())
        .bind(platforms)
        .bind(p.enabled_plugins)
        .bind(p.parse_error.as_deref())
        .bind(p.modified_at)
        .execute(&mut *tx)
        .await?;
    }

    let after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM projects")
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok((after - before) as usize)
}

pub async fn set_size(db: &SqlitePool, id: i64, bytes: i64) -> AppResult<()> {
    sqlx::query("UPDATE projects SET size_bytes = ?, size_measured_at = unixepoch() WHERE id = ?")
        .bind(bytes)
        .bind(id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn path_of(db: &SqlitePool, id: i64) -> AppResult<String> {
    sqlx::query_scalar("SELECT path FROM projects WHERE id = ?")
        .bind(id)
        .fetch_optional(db)
        .await?
        .ok_or_else(|| AppError::Message("project is no longer in the library".into()))
}

/// Each project's id with its `EngineAssociation`, for matching projects to engines.
pub async fn associations(db: &SqlitePool) -> AppResult<Vec<(i64, String)>> {
    sqlx::query("SELECT id, engine_association FROM projects")
        .fetch_all(db)
        .await?
        .into_iter()
        .map(|row| Ok((row.try_get("id")?, row.try_get("engine_association")?)))
        .collect()
}

pub async fn id_of(db: &SqlitePool, path: &str) -> AppResult<i64> {
    sqlx::query_scalar("SELECT id FROM projects WHERE path = ?")
        .bind(path)
        .fetch_optional(db)
        .await?
        .ok_or_else(|| AppError::Message("the new project was not added to the library".into()))
}

pub async fn mark_launched(db: &SqlitePool, id: i64) -> AppResult<()> {
    sqlx::query("UPDATE projects SET last_launched_at = unixepoch() WHERE id = ?")
        .bind(id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn remove(db: &SqlitePool, id: i64) -> AppResult<()> {
    sqlx::query("DELETE FROM projects WHERE id = ?")
        .bind(id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn list_roots(db: &SqlitePool) -> AppResult<Vec<ScanRoot>> {
    sqlx::query("SELECT id, path FROM scan_roots ORDER BY path COLLATE NOCASE")
        .fetch_all(db)
        .await?
        .into_iter()
        .map(|row| {
            Ok(ScanRoot {
                id: row.try_get("id")?,
                path: row.try_get("path")?,
            })
        })
        .collect()
}

pub async fn add_root(db: &SqlitePool, path: &str) -> AppResult<()> {
    sqlx::query("INSERT INTO scan_roots (path) VALUES (?) ON CONFLICT(path) DO NOTHING")
        .bind(path)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn remove_root(db: &SqlitePool, id: i64) -> AppResult<()> {
    sqlx::query("DELETE FROM scan_roots WHERE id = ?")
        .bind(id)
        .execute(db)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::projects::detector;

    #[tokio::test]
    async fn rescanning_keeps_launch_history() {
        let dir = tempfile::tempdir().unwrap();
        let db = crate::database::connect(&dir.path().join("t.db"))
            .await
            .unwrap();
        let file = dir.path().join("Game.uproject");
        std::fs::write(&file, r#"{"FileVersion":3,"EngineAssociation":"5.6"}"#).unwrap();

        let detected = [detector::inspect(&file)];
        assert_eq!(upsert(&db, &detected).await.unwrap(), 1);
        let id = list(&db).await.unwrap()[0].id;
        mark_launched(&db, id).await.unwrap();

        assert_eq!(upsert(&db, &detected).await.unwrap(), 0);
        let projects = list(&db).await.unwrap();
        assert_eq!(projects.len(), 1);
        assert!(projects[0].last_launched_at.is_some());
        assert_eq!(projects[0].status, Status::Unverified);

        std::fs::remove_file(&file).unwrap();
        assert_eq!(list(&db).await.unwrap()[0].status, Status::Missing);
    }

    #[test]
    fn status_follows_what_can_be_checked() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("Game.uproject");
        std::fs::write(&file, "").unwrap();
        let path = file.to_string_lossy();

        assert_eq!(status_of(&path, "5.6", Some("bad")), Status::Broken);
        assert_eq!(status_of(&path, "", None), Status::NeedsAttention);
        assert_eq!(status_of(&path, "5.6", None), Status::Unverified);
    }
}
