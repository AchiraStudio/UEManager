//! Engine identity and cached sizes in SQLite. What an engine contains is read from disk.

use std::collections::HashSet;
use std::path::Path;

use sqlx::sqlite::SqliteRow;
use sqlx::{Row, SqlitePool};

use super::discovery::{self, Candidate};
use crate::app::{AppError, AppResult};

#[derive(Debug, Clone)]
pub struct EngineRow {
    pub id: i64,
    pub path: String,
    pub association_key: Option<String>,
    pub custom: bool,
    pub size_bytes: Option<i64>,
    pub size_measured_at: Option<i64>,
}

fn row_from(row: SqliteRow) -> AppResult<EngineRow> {
    Ok(EngineRow {
        id: row.try_get("id")?,
        path: row.try_get("path")?,
        association_key: row.try_get("association_key")?,
        custom: row.try_get::<i64, _>("custom")? != 0,
        size_bytes: row.try_get("size_bytes")?,
        size_measured_at: row.try_get("size_measured_at")?,
    })
}

pub async fn list(db: &SqlitePool) -> AppResult<Vec<EngineRow>> {
    sqlx::query("SELECT * FROM engines ORDER BY path COLLATE NOCASE")
        .fetch_all(db)
        .await?
        .into_iter()
        .map(row_from)
        .collect()
}

pub async fn get(db: &SqlitePool, id: i64) -> AppResult<EngineRow> {
    sqlx::query("SELECT * FROM engines WHERE id = ?")
        .bind(id)
        .fetch_optional(db)
        .await?
        .map(row_from)
        .transpose()?
        .ok_or_else(|| AppError::Message("engine is no longer in the list".into()))
}

/// Records what discovery found. Engines that were found earlier but are gone from the
/// registry and manifest are dropped, unless the person added them by hand.
pub async fn sync(db: &SqlitePool, found: &[Candidate]) -> AppResult<()> {
    let mut tx = db.begin().await?;
    let mut keep = HashSet::new();

    for candidate in found {
        let path = candidate.path.to_string_lossy().into_owned();
        keep.insert(path.to_lowercase());
        sqlx::query(
            "INSERT INTO engines (path, association_key, discovered_at)
             VALUES (?, ?, unixepoch())
             ON CONFLICT(path) DO UPDATE SET
                 association_key = COALESCE(excluded.association_key, association_key)",
        )
        .bind(path)
        .bind(candidate.key.as_deref())
        .execute(&mut *tx)
        .await?;
    }

    let stale: Vec<(i64, String)> = sqlx::query("SELECT id, path FROM engines WHERE custom = 0")
        .fetch_all(&mut *tx)
        .await?
        .into_iter()
        .map(|row| Ok::<_, sqlx::Error>((row.try_get("id")?, row.try_get("path")?)))
        .collect::<Result<_, _>>()?;
    for (id, path) in stale {
        if !keep.contains(&path.to_lowercase()) {
            sqlx::query("DELETE FROM engines WHERE id = ?")
                .bind(id)
                .execute(&mut *tx)
                .await?;
        }
    }

    tx.commit().await?;
    Ok(())
}

pub async fn add_custom(db: &SqlitePool, path: &str) -> AppResult<()> {
    let path = discovery::tidy(Path::new(path))
        .to_string_lossy()
        .into_owned();
    sqlx::query(
        "INSERT INTO engines (path, custom, discovered_at) VALUES (?, 1, unixepoch())
         ON CONFLICT(path) DO UPDATE SET custom = 1",
    )
    .bind(path)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn remove(db: &SqlitePool, id: i64) -> AppResult<()> {
    sqlx::query("DELETE FROM engines WHERE id = ?")
        .bind(id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn set_size(db: &SqlitePool, id: i64, bytes: i64) -> AppResult<()> {
    sqlx::query("UPDATE engines SET size_bytes = ?, size_measured_at = unixepoch() WHERE id = ?")
        .bind(bytes)
        .bind(id)
        .execute(db)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn candidate(path: &str, key: Option<&str>) -> Candidate {
        Candidate {
            path: PathBuf::from(path),
            key: key.map(String::from),
        }
    }

    #[tokio::test]
    async fn sync_drops_vanished_engines_but_keeps_custom_ones() {
        let dir = tempfile::tempdir().unwrap();
        let db = crate::database::connect(&dir.path().join("t.db"))
            .await
            .unwrap();

        sync(
            &db,
            &[
                candidate(r"F:\UE_5.8", Some("5.8")),
                candidate(r"F:\UE_5.9", Some("5.9")),
            ],
        )
        .await
        .unwrap();
        add_custom(&db, r"D:\MyEngine").await.unwrap();
        assert_eq!(list(&db).await.unwrap().len(), 3);

        let id = list(&db).await.unwrap()[1].id;
        set_size(&db, id, 42).await.unwrap();

        sync(&db, &[candidate(r"F:\UE_5.9", None)]).await.unwrap();
        let rows = list(&db).await.unwrap();
        let paths: Vec<_> = rows.iter().map(|r| r.path.as_str()).collect();
        assert_eq!(paths, [r"D:\MyEngine", r"F:\UE_5.9"]);
        // A refresh without a key must not erase the key already known.
        assert_eq!(rows[1].association_key.as_deref(), Some("5.9"));
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn a_duplicate_made_by_forward_slashes_goes_away_on_refresh() {
        let dir = tempfile::tempdir().unwrap();
        let db = crate::database::connect(&dir.path().join("t.db"))
            .await
            .unwrap();
        // What 0.2.1 saved: one folder added by hand, then found again with forward slashes.
        add_custom(&db, r"F:\UE_5.8").await.unwrap();
        sync(&db, &[candidate("F:/UE_5.8", Some("{ABC}"))])
            .await
            .unwrap();

        let found = discovery::merge(vec![candidate("F:/UE_5.8", Some("{ABC}"))]);
        sync(&db, &found).await.unwrap();

        let rows = list(&db).await.unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].path, r"F:\UE_5.8");
        assert!(rows[0].custom);
        assert_eq!(rows[0].association_key.as_deref(), Some("{ABC}"));

        // Typed with forward slashes, it is still the same engine.
        add_custom(&db, "F:/UE_5.8/").await.unwrap();
        assert_eq!(list(&db).await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn adding_a_found_engine_by_hand_protects_it() {
        let dir = tempfile::tempdir().unwrap();
        let db = crate::database::connect(&dir.path().join("t.db"))
            .await
            .unwrap();
        sync(&db, &[candidate(r"F:\UE_5.9", Some("5.9"))])
            .await
            .unwrap();
        add_custom(&db, r"f:\ue_5.9").await.unwrap();
        sync(&db, &[]).await.unwrap();
        let rows = list(&db).await.unwrap();
        assert_eq!(rows.len(), 1);
        assert!(rows[0].custom);
    }
}
