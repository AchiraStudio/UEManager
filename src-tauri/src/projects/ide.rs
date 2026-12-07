//! Code editors that can open a project. Visual Studio opens through the `.sln` association, so
//! it is handled separately. Each editor listed here was found on disk.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Ide {
    pub id: &'static str,
    pub label: &'static str,
    /// Rider opens a solution, so it is offered only when one exists.
    pub needs_solution: bool,
    #[serde(skip)]
    pub exe: PathBuf,
}

fn first_file(candidates: Vec<PathBuf>) -> Option<PathBuf> {
    candidates.into_iter().find(|p| p.is_file())
}

/// Rider installs per user, per machine, or through the JetBrains Toolbox, each in a folder named
/// for its version.
fn rider(local: Option<&Path>, program_files: Option<&Path>) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(local) = local {
        candidates.push(local.join("Programs/Rider/bin/rider64.exe"));
        if let Ok(channels) = std::fs::read_dir(local.join("JetBrains/Toolbox/apps/Rider")) {
            for channel in channels.flatten() {
                if let Ok(builds) = std::fs::read_dir(channel.path()) {
                    for build in builds.flatten() {
                        candidates.push(build.path().join("bin/rider64.exe"));
                    }
                }
            }
        }
    }
    if let Some(pf) = program_files
        && let Ok(entries) = std::fs::read_dir(pf.join("JetBrains"))
    {
        for entry in entries.flatten() {
            if entry
                .file_name()
                .to_string_lossy()
                .starts_with("JetBrains Rider")
            {
                candidates.push(entry.path().join("bin/rider64.exe"));
            }
        }
    }
    first_file(candidates)
}

fn vs_code(local: Option<&Path>, program_files: Option<&Path>) -> Option<PathBuf> {
    first_file(
        [
            local.map(|d| d.join("Programs/Microsoft VS Code/Code.exe")),
            program_files.map(|d| d.join("Microsoft VS Code/Code.exe")),
        ]
        .into_iter()
        .flatten()
        .collect(),
    )
}

pub fn detect_in(local: Option<&Path>, program_files: Option<&Path>) -> Vec<Ide> {
    let mut found = Vec::new();
    if let Some(exe) = rider(local, program_files) {
        found.push(Ide {
            id: "rider",
            label: "Rider",
            needs_solution: true,
            exe,
        });
    }
    if let Some(exe) = vs_code(local, program_files) {
        found.push(Ide {
            id: "vscode",
            label: "VS Code",
            needs_solution: false,
            exe,
        });
    }
    found
}

pub fn detect() -> Vec<Ide> {
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let program_files = std::env::var_os("ProgramFiles").map(PathBuf::from);
    detect_in(local.as_deref(), program_files.as_deref())
}

/// Opens the solution (Rider) or the project folder (VS Code), detached from UEManager.
pub fn open(ide: &Ide, project_dir: &Path, solution: &Path) -> Result<(), String> {
    let target = if ide.needs_solution {
        if !solution.is_file() {
            return Err(
                "this project has no solution yet. Generate Visual Studio project files first."
                    .into(),
            );
        }
        solution
    } else {
        project_dir
    };
    let mut command = Command::new(&ide.exe);
    command
        .arg(target)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        command.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
    command
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("could not start {}: {e}", ide.label))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    fn touch(path: &Path) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "").unwrap();
    }

    #[test]
    fn finds_only_what_is_installed() {
        let local = tempfile::tempdir().unwrap();
        assert!(detect_in(Some(local.path()), None).is_empty());

        touch(&local.path().join("Programs/Microsoft VS Code/Code.exe"));
        let found = detect_in(Some(local.path()), None);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, "vscode");
        assert!(!found[0].needs_solution);
    }

    #[test]
    fn rider_is_found_per_machine_and_through_the_toolbox() {
        let pf = tempfile::tempdir().unwrap();
        touch(
            &pf.path()
                .join("JetBrains/JetBrains Rider 2025.2/bin/rider64.exe"),
        );
        assert_eq!(detect_in(None, Some(pf.path()))[0].id, "rider");

        let local = tempfile::tempdir().unwrap();
        touch(
            &local
                .path()
                .join("JetBrains/Toolbox/apps/Rider/ch-0/252.1/bin/rider64.exe"),
        );
        let found = detect_in(Some(local.path()), None);
        assert_eq!(found[0].id, "rider");
        assert!(found[0].needs_solution);
    }

    #[test]
    fn rider_will_not_open_without_a_solution() {
        let ide = Ide {
            id: "rider",
            label: "Rider",
            needs_solution: true,
            exe: PathBuf::from("x"),
        };
        let dir = tempfile::tempdir().unwrap();
        assert!(open(&ide, dir.path(), &dir.path().join("G.sln")).is_err());
    }
}
