use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use sqlx::SqlitePool;

use super::{AppError, AppResult};

pub struct AppState {
    pub db: SqlitePool,
    scanning: AtomicBool,
    pub cancel_scan: Arc<AtomicBool>,
}

impl AppState {
    pub fn new(db: SqlitePool) -> Self {
        Self {
            db,
            scanning: AtomicBool::new(false),
            cancel_scan: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Claims the single scan slot. The slot is released when the guard drops.
    pub fn begin_scan(&self) -> AppResult<ScanGuard<'_>> {
        if self.scanning.swap(true, Ordering::SeqCst) {
            return Err(AppError::Message("a scan is already running".into()));
        }
        self.cancel_scan.store(false, Ordering::SeqCst);
        Ok(ScanGuard(&self.scanning))
    }
}

pub struct ScanGuard<'a>(&'a AtomicBool);

impl Drop for ScanGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}
