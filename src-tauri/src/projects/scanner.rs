//! Walks the chosen folders looking for `.uproject` files. Read-only.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use serde::Serialize;

const MAX_DEPTH: usize = 16;
const PROGRESS_EVERY: u64 = 100;

/// Folders that are large, generated or owned by the OS or a launcher. None of them is a place
/// a person keeps a project, and a whole-drive scan spends most of its time in them.
const SKIPPED: [&str; 14] = [
    ".git",
    ".vs",
    ".idea",
    "node_modules",
    "intermediate",
    "deriveddatacache",
    "vaultcache",
    "$recycle.bin",
    "system volume information",
    "windows",
    "appdata",
    "programdata",
    "recovery",
    "msocache",
];

/// Children of an engine root that hold Epic's own `.uproject` files. `engine` is the whole
/// engine tree: source, plugins, thousands of third party folders.
const ENGINE_OWNED: [&str; 4] = ["engine", "templates", "samples", "featurepacks"];

/// True for the `Engine` folder of an installed or source engine. It is recognised by what is
/// inside it, so an unrelated folder that happens to be called Engine is still searched.
fn is_engine_folder(path: &Path) -> bool {
    folder_name(path) == "engine"
        && (path.join("Build/Build.version").is_file()
            || path.join("Source/Runtime").is_dir()
            || path.join("Binaries/Win64").is_dir())
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanProgress {
    pub folders_visited: u64,
    pub projects_found: usize,
    pub current_folder: String,
}

#[derive(Debug, Default)]
pub struct ScanOutcome {
    pub found: Vec<PathBuf>,
    pub unreadable_folders: u64,
    pub missing_roots: Vec<String>,
    pub cancelled: bool,
}

pub fn scan(
    roots: &[PathBuf],
    cancel: &AtomicBool,
    mut on_progress: impl FnMut(ScanProgress),
) -> ScanOutcome {
    let mut outcome = ScanOutcome::default();
    let mut seen = HashSet::new();
    let mut visited = 0u64;
    let mut stack: Vec<(PathBuf, usize)> = Vec::new();

    for root in roots {
        if root.is_dir() {
            stack.push((root.clone(), 0));
        } else {
            outcome
                .missing_roots
                .push(root.to_string_lossy().into_owned());
        }
    }

    while let Some((dir, depth)) = stack.pop() {
        if cancel.load(Ordering::SeqCst) {
            outcome.cancelled = true;
            break;
        }
        // Overlapping roots must not walk the same folder twice.
        if !seen.insert(dir.to_string_lossy().to_lowercase()) {
            continue;
        }

        let Ok(entries) = std::fs::read_dir(&dir) else {
            outcome.unreadable_folders += 1;
            continue;
        };

        visited += 1;
        let mut subfolders = Vec::new();
        let mut projects = Vec::new();

        for entry in entries.flatten() {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            // Symlinks and junctions can loop back on themselves.
            if file_type.is_symlink() {
                continue;
            }
            let path = entry.path();
            if file_type.is_dir() {
                subfolders.push(path);
            } else if is_descriptor(&path) {
                projects.push(path);
            }
        }

        let found_here = !projects.is_empty();
        outcome.found.append(&mut projects);

        if found_here || visited.is_multiple_of(PROGRESS_EVERY) {
            on_progress(ScanProgress {
                folders_visited: visited,
                projects_found: outcome.found.len(),
                current_folder: dir.to_string_lossy().into_owned(),
            });
        }

        // A project folder is a leaf: nothing below it is another project.
        if found_here || depth >= MAX_DEPTH {
            continue;
        }

        let engine_root = dir.join("Engine/Build/Build.version").is_file();
        for sub in subfolders {
            let name = folder_name(&sub);
            if SKIPPED.contains(&name.as_str())
                || (engine_root && ENGINE_OWNED.contains(&name.as_str()))
                || is_engine_folder(&sub)
            {
                continue;
            }
            stack.push((sub, depth + 1));
        }
    }

    outcome
}

pub fn is_descriptor(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("uproject"))
}

fn folder_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn touch(root: &Path, relative: &str) {
        let file = root.join(relative);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, "{}").unwrap();
    }

    fn names(outcome: &ScanOutcome) -> Vec<String> {
        let mut names: Vec<String> = outcome
            .found
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    fn run(roots: &[PathBuf]) -> ScanOutcome {
        scan(roots, &AtomicBool::new(false), |_| {})
    }

    #[test]
    fn finds_projects_and_skips_generated_folders() {
        let dir = tempfile::tempdir().unwrap();
        touch(dir.path(), "a/b/One.uproject");
        touch(dir.path(), "Two/Two.UPROJECT");
        touch(dir.path(), "node_modules/x/Skipped.uproject");
        touch(dir.path(), "Two/Nested/Ignored.uproject");

        let outcome = run(&[dir.path().to_path_buf()]);
        assert_eq!(names(&outcome), ["One.uproject", "Two.UPROJECT"]);
    }

    #[test]
    fn skips_engine_templates_but_keeps_projects_beside_the_engine() {
        let dir = tempfile::tempdir().unwrap();
        touch(dir.path(), "UE/Engine/Build/Build.version");
        touch(dir.path(), "UE/Templates/TP_Blank/TP_Blank.uproject");
        touch(dir.path(), "UE/MyGame/MyGame.uproject");

        let outcome = run(&[dir.path().to_path_buf()]);
        assert_eq!(names(&outcome), ["MyGame.uproject"]);
    }

    #[test]
    fn never_enters_an_engine_folder_even_when_the_root_is_not_recognised() {
        let dir = tempfile::tempdir().unwrap();
        // A moved or partial engine: no Engine/Build/Build.version at its parent, but the
        // folder itself still looks like an engine.
        touch(dir.path(), "Moved/Engine/Source/Runtime/Core/Core.Build.cs");
        touch(
            dir.path(),
            "Moved/Engine/Plugins/Deep/Sample/Sample.uproject",
        );
        touch(dir.path(), "Mine/MyGame.uproject");

        let outcome = run(&[dir.path().to_path_buf()]);
        assert_eq!(names(&outcome), ["MyGame.uproject"]);
    }

    #[test]
    fn searches_an_unrelated_folder_called_engine() {
        let dir = tempfile::tempdir().unwrap();
        touch(dir.path(), "Engine/Mine/Mine.uproject");

        let outcome = run(&[dir.path().to_path_buf()]);
        assert_eq!(names(&outcome), ["Mine.uproject"]);
    }

    #[test]
    fn skips_launcher_and_profile_caches() {
        let dir = tempfile::tempdir().unwrap();
        touch(dir.path(), "Users/me/AppData/Local/Cache/Skipped.uproject");
        touch(dir.path(), "Launcher/VaultCache/Pack/Skipped.uproject");
        touch(dir.path(), "Users/me/Documents/Kept/Kept.uproject");

        let outcome = run(&[dir.path().to_path_buf()]);
        assert_eq!(names(&outcome), ["Kept.uproject"]);
    }

    #[test]
    fn overlapping_roots_report_each_project_once() {
        let dir = tempfile::tempdir().unwrap();
        touch(dir.path(), "games/One.uproject");

        let outcome = run(&[dir.path().to_path_buf(), dir.path().join("games")]);
        assert_eq!(outcome.found.len(), 1);
    }

    #[test]
    fn reports_missing_roots() {
        let dir = tempfile::tempdir().unwrap();
        let outcome = run(&[dir.path().join("unplugged")]);
        assert_eq!(outcome.missing_roots.len(), 1);
    }

    #[test]
    fn stops_when_cancelled() {
        let dir = tempfile::tempdir().unwrap();
        touch(dir.path(), "One.uproject");

        let outcome = scan(&[dir.path().to_path_buf()], &AtomicBool::new(true), |_| {});
        assert!(outcome.cancelled);
        assert!(outcome.found.is_empty());
    }
}
