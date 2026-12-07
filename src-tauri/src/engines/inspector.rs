//! Reads an engine folder and reports what is wrong with it. Read-only.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Origin {
    /// A prebuilt engine, from the Epic Games Launcher or a standalone download.
    Installed,
    /// Built from the engine source.
    Source,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum EngineStatus {
    Ready,
    Incomplete,
    Missing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl Version {
    pub fn major_minor(self) -> (u32, u32) {
        (self.major, self.minor)
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

#[derive(Debug, Clone)]
pub struct Inspection {
    pub origin: Origin,
    pub version: Option<Version>,
    pub branch: Option<String>,
    pub editor: Option<PathBuf>,
    pub status: EngineStatus,
    pub problems: Vec<String>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
struct BuildVersion {
    major_version: u32,
    minor_version: u32,
    patch_version: u32,
    branch_name: String,
}

const EDITORS: [&str; 2] = ["UnrealEditor.exe", "UE4Editor.exe"];

pub fn inspect(root: &Path) -> Inspection {
    let mut result = Inspection {
        origin: Origin::Unknown,
        version: None,
        branch: None,
        editor: None,
        status: EngineStatus::Ready,
        problems: Vec::new(),
    };

    if !root.is_dir() {
        result.status = EngineStatus::Missing;
        result
            .problems
            .push("The folder is not there. Reconnect the drive or remove this entry.".into());
        return result;
    }

    let engine = root.join("Engine");
    if !engine.is_dir() {
        result.status = EngineStatus::Incomplete;
        result
            .problems
            .push("There is no Engine folder here. Choose the folder that contains Engine.".into());
        return result;
    }

    result.origin = if engine.join("Build").join("InstalledBuild.txt").is_file() {
        Origin::Installed
    } else if engine.join("Source").is_dir() {
        Origin::Source
    } else {
        Origin::Unknown
    };

    match read_build_version(&engine.join("Build").join("Build.version")) {
        Some((version, branch)) => {
            result.version = Some(version);
            result.branch = Some(branch).filter(|b| !b.is_empty());
        }
        None => result
            .problems
            .push("Engine/Build/Build.version is missing or unreadable.".into()),
    }

    let binaries = engine.join("Binaries").join("Win64");
    result.editor = EDITORS
        .iter()
        .map(|name| binaries.join(name))
        .find(|candidate| candidate.is_file());
    if result.editor.is_none() {
        result.problems.push(match result.origin {
            Origin::Source => "The editor is not built yet. Build it from the source tree.".into(),
            _ => "The editor executable is missing. The install may be damaged.".to_string(),
        });
    }

    if !result.problems.is_empty() {
        result.status = EngineStatus::Incomplete;
    }
    result
}

fn read_build_version(file: &Path) -> Option<(Version, String)> {
    let bytes = std::fs::read(file).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    let parsed: BuildVersion = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    if parsed.major_version == 0 {
        return None;
    }
    let version = Version {
        major: parsed.major_version,
        minor: parsed.minor_version,
        patch: parsed.patch_version,
    };
    Some((version, parsed.branch_name))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engine(version: Option<&str>, editor: bool, installed: bool) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let engine = dir.path().join("Engine");
        std::fs::create_dir_all(engine.join("Build")).unwrap();
        std::fs::create_dir_all(engine.join("Binaries/Win64")).unwrap();
        std::fs::create_dir_all(engine.join("Source")).unwrap();
        if let Some(text) = version {
            std::fs::write(engine.join("Build/Build.version"), text).unwrap();
        }
        if editor {
            std::fs::write(engine.join("Binaries/Win64/UnrealEditor.exe"), "").unwrap();
        }
        if installed {
            std::fs::write(engine.join("Build/InstalledBuild.txt"), "").unwrap();
        }
        dir
    }

    const V59: &str =
        r#"{"MajorVersion":5,"MinorVersion":9,"PatchVersion":1,"BranchName":"++UE5+Release-5.9"}"#;

    #[test]
    fn a_complete_install_is_ready() {
        let dir = engine(Some(V59), true, true);
        let found = inspect(dir.path());
        assert_eq!(found.status, EngineStatus::Ready);
        assert_eq!(found.origin, Origin::Installed);
        assert_eq!(found.version.unwrap().to_string(), "5.9.1");
        assert_eq!(found.branch.as_deref(), Some("++UE5+Release-5.9"));
        assert!(found.problems.is_empty());
    }

    #[test]
    fn an_unbuilt_source_tree_says_so() {
        let dir = engine(Some(V59), false, false);
        let found = inspect(dir.path());
        assert_eq!(found.origin, Origin::Source);
        assert_eq!(found.status, EngineStatus::Incomplete);
        assert!(found.problems[0].contains("not built"));
    }

    #[test]
    fn a_missing_version_file_is_a_problem() {
        let dir = engine(None, true, true);
        let found = inspect(dir.path());
        assert_eq!(found.status, EngineStatus::Incomplete);
        assert!(found.version.is_none());
    }

    #[test]
    fn a_byte_order_mark_is_tolerated() {
        let dir = engine(Some(&format!("\u{feff}{V59}")), true, true);
        assert!(inspect(dir.path()).version.is_some());
    }

    #[test]
    fn a_folder_without_engine_is_not_an_engine() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(inspect(dir.path()).status, EngineStatus::Incomplete);
    }

    #[test]
    fn a_vanished_folder_is_missing() {
        let dir = tempfile::tempdir().unwrap();
        let gone = dir.path().join("UE_5.1");
        assert_eq!(inspect(&gone).status, EngineStatus::Missing);
    }
}
