use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use sqlx::SqlitePool;

use super::{AppError, AppResult};

pub struct AppState {
    pub db: SqlitePool,
    /// UEManager's own data folder: the library database and saved templates.
    pub data_dir: PathBuf,
    scanning: AtomicBool,
    pub cancel_scan: Arc<AtomicBool>,
    measuring: AtomicBool,
    pub cancel_measure: Arc<AtomicBool>,
    creating: AtomicBool,
    pub cancel_create: Arc<AtomicBool>,
}

impl AppState {
    pub fn new(db: SqlitePool, data_dir: PathBuf) -> Self {
        Self {
            db,
            data_dir,
            scanning: AtomicBool::new(false),
            cancel_scan: Arc::new(AtomicBool::new(false)),
            measuring: AtomicBool::new(false),
            cancel_measure: Arc::new(AtomicBool::new(false)),
            creating: AtomicBool::new(false),
            cancel_create: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Claims the single scan slot. The slot is released when the guard drops.
    pub fn begin_scan(&self) -> AppResult<BusyGuard<'_>> {
        if self.scanning.swap(true, Ordering::SeqCst) {
            return Err(AppError::Message("a scan is already running".into()));
        }
        self.cancel_scan.store(false, Ordering::SeqCst);
        Ok(BusyGuard(&self.scanning))
    }

    /// Claims the single engine size measurement slot.
    pub fn begin_measure(&self) -> AppResult<BusyGuard<'_>> {
        if self.measuring.swap(true, Ordering::SeqCst) {
            return Err(AppError::Message(
                "an engine size is already being calculated".into(),
            ));
        }
        self.cancel_measure.store(false, Ordering::SeqCst);
        Ok(BusyGuard(&self.measuring))
    }

    /// Claims the single project creation slot.
    pub fn begin_create(&self) -> AppResult<BusyGuard<'_>> {
        if self.creating.swap(true, Ordering::SeqCst) {
            return Err(AppError::Message(
                "a project is already being created".into(),
            ));
        }
        self.cancel_create.store(false, Ordering::SeqCst);
        Ok(BusyGuard(&self.creating))
    }
}

/// Holds a claimed slot and releases it on drop.
pub struct BusyGuard<'a>(&'a AtomicBool);

impl Drop for BusyGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}
