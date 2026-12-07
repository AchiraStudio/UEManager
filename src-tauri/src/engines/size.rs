//! Totals the size of an engine folder. An engine is tens of gigabytes and many thousands of
//! files, so this runs off the async runtime, reports progress and can be stopped.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

const REPORT_EVERY: u64 = 2_000;

#[derive(Debug, Clone, Copy)]
pub struct Progress {
    pub bytes: u64,
    pub files: u64,
}

/// `None` when cancelled. Links are not followed, so nothing is counted twice.
pub fn measure(
    root: &Path,
    cancel: &AtomicBool,
    mut on_progress: impl FnMut(Progress),
) -> Option<u64> {
    let mut total = Progress { bytes: 0, files: 0 };
    let mut stack = vec![root.to_path_buf()];

    while let Some(dir) = stack.pop() {
        if cancel.load(Ordering::SeqCst) {
            return None;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(meta) = entry.metadata() else { continue };
            if is_link(&meta) {
                continue;
            }
            if meta.is_dir() {
                stack.push(entry.path());
            } else {
                total.bytes += meta.len();
                total.files += 1;
                if total.files.is_multiple_of(REPORT_EVERY) {
                    on_progress(total);
                }
            }
        }
    }
    Some(total.bytes)
}

#[cfg(windows)]
fn is_link(meta: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const REPARSE_POINT: u32 = 0x400;
    meta.file_attributes() & REPARSE_POINT != 0
}

#[cfg(not(windows))]
fn is_link(meta: &std::fs::Metadata) -> bool {
    meta.is_symlink()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_up_nested_files() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("a/b")).unwrap();
        std::fs::write(dir.path().join("one"), [0u8; 10]).unwrap();
        std::fs::write(dir.path().join("a/two"), [0u8; 20]).unwrap();
        std::fs::write(dir.path().join("a/b/three"), [0u8; 30]).unwrap();
        let cancel = AtomicBool::new(false);
        assert_eq!(measure(dir.path(), &cancel, |_| {}), Some(60));
    }

    #[test]
    fn a_cancelled_run_reports_no_size() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("one"), [0u8; 10]).unwrap();
        let cancel = AtomicBool::new(true);
        assert_eq!(measure(dir.path(), &cancel, |_| {}), None);
    }
}
