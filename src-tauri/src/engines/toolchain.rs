//! Looks for what Unreal needs to build C++ projects on Windows. Read-only.
//!
//! Blueprint-only projects do not need any of this.

use std::collections::HashSet;
use std::path::PathBuf;
use std::process::Command;

use serde::{Deserialize, Serialize};

const CPP_TOOLS: &str = "Microsoft.VisualStudio.Component.VC.Tools.x86.x64";

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct VisualStudio {
    pub name: String,
    pub version: String,
    pub path: String,
    /// The MSVC x64 toolset, which UnrealBuildTool compiles with.
    pub has_cpp_tools: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Toolchain {
    /// False when the Visual Studio installer is absent, so nothing could be checked.
    pub installer_found: bool,
    pub visual_studio: Vec<VisualStudio>,
    pub windows_sdks: Vec<String>,
}

pub fn detect() -> Toolchain {
    let program_files = std::env::var_os("ProgramFiles(x86)").map(PathBuf::from);
    let vswhere = program_files
        .as_ref()
        .map(|dir| dir.join(r"Microsoft Visual Studio\Installer\vswhere.exe"))
        .filter(|path| path.is_file());

    let visual_studio = vswhere
        .as_ref()
        .map(|exe| {
            let all = run_vswhere(exe, &[]);
            let with_cpp = run_vswhere(exe, &["-requires", CPP_TOOLS]);
            parse_vswhere(&all, &with_cpp)
        })
        .unwrap_or_default();

    Toolchain {
        installer_found: vswhere.is_some(),
        visual_studio,
        windows_sdks: program_files
            .map(|dir| windows_sdks(&dir.join(r"Windows Kits\10\Include")))
            .unwrap_or_default(),
    }
}

fn run_vswhere(exe: &std::path::Path, extra: &[&str]) -> String {
    let mut command = Command::new(exe);
    command
        .args(["-products", "*", "-prerelease", "-format", "json", "-utf8"])
        .args(extra);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
        .output()
        .map(|out| String::from_utf8_lossy(&out.stdout).into_owned())
        .unwrap_or_default()
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct Instance {
    instance_id: String,
    installation_path: String,
    installation_version: String,
    display_name: String,
}

fn parse_instances(json: &str) -> Vec<Instance> {
    serde_json::from_str(json).unwrap_or_default()
}

fn parse_vswhere(all: &str, with_cpp: &str) -> Vec<VisualStudio> {
    let cpp: HashSet<String> = parse_instances(with_cpp)
        .into_iter()
        .map(|i| i.instance_id)
        .collect();
    parse_instances(all)
        .into_iter()
        .map(|i| VisualStudio {
            has_cpp_tools: cpp.contains(&i.instance_id),
            name: i.display_name,
            version: i.installation_version,
            path: i.installation_path,
        })
        .collect()
}

fn windows_sdks(include: &std::path::Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(include) else {
        return Vec::new();
    };
    let mut versions: Vec<String> = entries
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("10."))
        .collect();
    versions.sort();
    versions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_which_installs_have_the_cpp_toolset() {
        let all = r#"[
            {"instanceId":"a1","installationPath":"C:\\VS22","installationVersion":"17.12.1","displayName":"Visual Studio Community 2022"},
            {"instanceId":"b2","installationPath":"C:\\VS19","installationVersion":"16.11.0","displayName":"Visual Studio Build Tools 2019"}]"#;
        let with_cpp = r#"[{"instanceId":"a1"}]"#;
        let found = parse_vswhere(all, with_cpp);
        assert_eq!(found.len(), 2);
        assert!(found[0].has_cpp_tools);
        assert!(!found[1].has_cpp_tools);
        assert_eq!(found[0].name, "Visual Studio Community 2022");
    }

    #[test]
    fn empty_or_broken_output_means_nothing_found() {
        assert!(parse_vswhere("", "").is_empty());
        assert!(parse_vswhere("not json", "[]").is_empty());
    }

    #[test]
    fn lists_windows_sdk_versions_in_order() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["10.0.26100.0", "10.0.19041.0", "wdf"] {
            std::fs::create_dir(dir.path().join(name)).unwrap();
        }
        assert_eq!(windows_sdks(dir.path()), ["10.0.19041.0", "10.0.26100.0"]);
    }
}
