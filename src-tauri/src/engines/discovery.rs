//! Finds engine folders from places Unreal itself records them. Epic Games Launcher does not
//! need to be installed or running: the registry and the install manifest are plain data.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use serde::Deserialize;

#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    pub path: PathBuf,
    /// The EngineAssociation value projects use for this engine.
    pub key: Option<String>,
}

pub fn discover() -> Vec<Candidate> {
    let mut found = Vec::new();
    if let Some(program_data) = std::env::var_os("ProgramData") {
        let manifest = PathBuf::from(program_data)
            .join("Epic")
            .join("UnrealEngineLauncher")
            .join("LauncherInstalled.dat");
        if let Ok(text) = std::fs::read_to_string(manifest) {
            found.extend(parse_install_manifest(&text));
        }
    }
    found.extend(registry::installed_engines());
    found.extend(registry::source_builds());
    merge(found)
        .into_iter()
        .filter(|candidate| !is_stale(&candidate.path))
        .collect()
}

/// A registry entry left behind by an uninstall: its drive is there but the folder is not.
/// A folder on a drive that is unplugged is kept, and listed as missing until it returns.
fn is_stale(path: &std::path::Path) -> bool {
    let drive_present = path.ancestors().last().is_some_and(|root| root.is_dir());
    drive_present && !path.is_dir()
}

/// One spelling per folder. The registry records some with forward slashes, which would
/// otherwise list the same engine twice.
pub(super) fn tidy(path: &Path) -> PathBuf {
    path.components().collect()
}

/// One entry per folder. A key found by any source is kept.
pub(super) fn merge(candidates: Vec<Candidate>) -> Vec<Candidate> {
    let mut seen = HashSet::new();
    let mut merged: Vec<Candidate> = Vec::new();
    for mut candidate in candidates {
        candidate.path = tidy(&candidate.path);
        let id = candidate.path.to_string_lossy().to_lowercase();
        if seen.insert(id.clone()) {
            merged.push(candidate);
        } else if let Some(existing) = merged
            .iter_mut()
            .find(|c| c.path.to_string_lossy().to_lowercase() == id)
            && existing.key.is_none()
        {
            existing.key = candidate.key;
        }
    }
    merged
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
struct Manifest {
    installation_list: Vec<Installation>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
struct Installation {
    install_location: String,
    app_name: String,
}

/// The manifest also lists plugins that ship with an engine, such as `FabPlugin_5.9`, under the
/// engine's own folder. Only `UE_<version>` entries are engines.
fn parse_install_manifest(text: &str) -> Vec<Candidate> {
    let Ok(manifest) = serde_json::from_str::<Manifest>(text.trim_start_matches('\u{feff}')) else {
        return Vec::new();
    };
    manifest
        .installation_list
        .into_iter()
        .filter_map(|entry| {
            let version = entry.app_name.strip_prefix("UE_")?;
            if entry.install_location.is_empty() {
                return None;
            }
            let mut parts = version.split('.');
            let key = match (parts.next(), parts.next()) {
                (Some(major), Some(minor)) => format!("{major}.{minor}"),
                _ => version.to_string(),
            };
            Some(Candidate {
                path: PathBuf::from(entry.install_location),
                key: Some(key),
            })
        })
        .collect()
}

#[cfg(windows)]
mod registry {
    use std::path::PathBuf;

    use winreg::RegKey;
    use winreg::enums::{
        HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY,
    };

    use super::Candidate;

    /// `HKLM\SOFTWARE\EpicGames\Unreal Engine\<version>\InstalledDirectory`.
    pub fn installed_engines() -> Vec<Candidate> {
        let mut found = Vec::new();
        for view in [KEY_WOW64_64KEY, KEY_WOW64_32KEY] {
            let Ok(root) = RegKey::predef(HKEY_LOCAL_MACHINE)
                .open_subkey_with_flags(r"SOFTWARE\EpicGames\Unreal Engine", KEY_READ | view)
            else {
                continue;
            };
            for version in root.enum_keys().flatten() {
                let Ok(key) = root.open_subkey(&version) else {
                    continue;
                };
                if let Ok(dir) = key.get_value::<String, _>("InstalledDirectory")
                    && !dir.is_empty()
                {
                    found.push(Candidate {
                        path: PathBuf::from(dir),
                        key: Some(version),
                    });
                }
            }
        }
        found
    }

    /// `HKCU\SOFTWARE\Epic Games\Unreal Engine\Builds`: a GUID per source build, set by
    /// Setup.bat or the version selector.
    pub fn source_builds() -> Vec<Candidate> {
        let Ok(builds) = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(r"SOFTWARE\Epic Games\Unreal Engine\Builds")
        else {
            return Vec::new();
        };
        builds
            .enum_values()
            .flatten()
            .filter_map(|(name, _)| {
                let dir = builds.get_value::<String, _>(&name).ok()?;
                (!dir.is_empty()).then(|| Candidate {
                    path: PathBuf::from(dir),
                    key: Some(name),
                })
            })
            .collect()
    }
}

#[cfg(not(windows))]
mod registry {
    use super::Candidate;

    pub fn installed_engines() -> Vec<Candidate> {
        Vec::new()
    }

    pub fn source_builds() -> Vec<Candidate> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_keeps_engines_and_drops_bundled_plugins() {
        let text = r#"{"InstallationList":[
            {"InstallLocation":"F:\\Unreal\\UE_5.9","AppName":"FabPlugin_5.9"},
            {"InstallLocation":"F:\\Unreal\\UE_5.9","AppName":"UE_5.9"},
            {"InstallLocation":"F:\\Unreal\\UE_5.8","AppName":"UE_5.8.4"}]}"#;
        let found = parse_install_manifest(text);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].key.as_deref(), Some("5.9"));
        assert_eq!(found[1].key.as_deref(), Some("5.8"));
        assert_eq!(found[1].path, PathBuf::from(r"F:\Unreal\UE_5.8"));
    }

    #[test]
    fn an_uninstalled_engine_on_a_present_drive_is_stale() {
        let dir = tempfile::tempdir().unwrap();
        assert!(is_stale(&dir.path().join("UE_4.0")));
        assert!(!is_stale(dir.path()));
    }

    #[cfg(windows)]
    #[test]
    fn an_engine_on_an_absent_drive_is_kept() {
        // Pick a drive letter that is not mounted.
        let free = ('D'..='Z').find(|c| !std::path::Path::new(&format!(r"{c}:\")).exists());
        if let Some(letter) = free {
            assert!(!is_stale(std::path::Path::new(&format!(
                r"{letter}:\UE_5.1"
            ))));
        }
    }

    #[test]
    fn a_broken_manifest_yields_nothing() {
        assert!(parse_install_manifest("{ nope").is_empty());
    }

    #[cfg(windows)]
    #[test]
    fn one_folder_spelled_two_ways_is_one_engine() {
        let merged = merge(vec![
            Candidate {
                path: PathBuf::from("F:/Unreal/UE_5.8"),
                key: Some("{ABC}".into()),
            },
            Candidate {
                path: PathBuf::from("F:\\Unreal\\UE_5.8\\"),
                key: None,
            },
        ]);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].path.as_os_str(), r"F:\Unreal\UE_5.8");
    }

    #[test]
    fn merging_dedupes_paths_and_keeps_a_known_key() {
        let merged = merge(vec![
            Candidate {
                path: PathBuf::from(r"C:\UE_5.6"),
                key: None,
            },
            Candidate {
                path: PathBuf::from(r"c:\ue_5.6"),
                key: Some("5.6".into()),
            },
        ]);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].key.as_deref(), Some("5.6"));
    }
}
