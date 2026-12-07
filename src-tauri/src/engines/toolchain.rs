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
    /// Android and Linux toolchains. Apple platforms need a Mac, so they are not listed.
    pub platform_sdks: Vec<PlatformSdk>,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PlatformSdk {
    pub platform: &'static str,
    pub found: bool,
    /// What was found, or what is missing and where Unreal looks for it.
    pub detail: String,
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
        platform_sdks: platform_sdks(),
        installer_found: vswhere.is_some(),
        visual_studio,
        windows_sdks: program_files
            .map(|dir| windows_sdks(&dir.join(r"Windows Kits\10\Include")))
            .unwrap_or_default(),
    }
}

fn platform_sdks() -> Vec<PlatformSdk> {
    let env = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let local = env("LOCALAPPDATA");
    let program_files = env("ProgramFiles");
    vec![
        android(
            env("ANDROID_HOME").or_else(|| env("ANDROID_SDK_ROOT")),
            local.map(|dir| dir.join("Android").join("Sdk")),
            env("JAVA_HOME"),
            program_files.map(|dir| dir.join("Android").join("Android Studio").join("jbr")),
        ),
        linux(env("LINUX_MULTIARCH_ROOT")),
    ]
}

/// Android needs the SDK, an NDK inside it, and a JDK. Unreal's own setup picks the exact
/// versions, so this only says whether each piece is present.
fn android(
    sdk_env: Option<PathBuf>,
    sdk_default: Option<PathBuf>,
    java_env: Option<PathBuf>,
    java_default: Option<PathBuf>,
) -> PlatformSdk {
    let sdk = [sdk_env, sdk_default]
        .into_iter()
        .flatten()
        .find(|p| p.is_dir());
    let java = [java_env, java_default]
        .into_iter()
        .flatten()
        .find(|p| p.join("bin").join("java.exe").is_file());
    let ndks: Vec<String> = sdk
        .as_ref()
        .and_then(|sdk| std::fs::read_dir(sdk.join("ndk")).ok())
        .map(|entries| {
            let mut names: Vec<String> = entries
                .flatten()
                .filter(|e| e.path().is_dir())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            names
        })
        .unwrap_or_default();

    let mut missing = Vec::new();
    if sdk.is_none() {
        missing.push("the Android SDK (set ANDROID_HOME, or install Android Studio)");
    }
    if sdk.is_some() && ndks.is_empty() {
        missing.push("an NDK inside the SDK");
    }
    if java.is_none() {
        missing.push("a JDK (set JAVA_HOME)");
    }
    let found = missing.is_empty();
    PlatformSdk {
        platform: "Android",
        found,
        detail: if found {
            format!(
                "SDK at {}, NDK {}",
                sdk.map(|p| p.display().to_string()).unwrap_or_default(),
                ndks.join(", ")
            )
        } else {
            format!("Missing {}.", missing.join(", "))
        },
    }
}

/// Unreal cross-compiles for Linux from Windows with Epic's clang toolchain, found through
/// `LINUX_MULTIARCH_ROOT`.
fn linux(root: Option<PathBuf>) -> PlatformSdk {
    match root {
        Some(dir) if dir.is_dir() => PlatformSdk {
            platform: "Linux",
            found: true,
            detail: format!("Cross-compile toolchain at {}", dir.display()),
        },
        Some(dir) => PlatformSdk {
            platform: "Linux",
            found: false,
            detail: format!("LINUX_MULTIARCH_ROOT points at {}, which is not there.", dir.display()),
        },
        None => PlatformSdk {
            platform: "Linux",
            found: false,
            detail: "LINUX_MULTIARCH_ROOT is not set. Install Epic's cross-compile toolchain to build for Linux.".into(),
        },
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

    #[test]
    fn android_needs_the_sdk_an_ndk_and_java() {
        let root = tempfile::tempdir().unwrap();
        let sdk = root.path().join("Sdk");
        std::fs::create_dir_all(sdk.join("ndk/27.0.1")).unwrap();
        let jdk = root.path().join("jdk");
        std::fs::create_dir_all(jdk.join("bin")).unwrap();
        std::fs::write(jdk.join("bin/java.exe"), "").unwrap();

        let ok = android(Some(sdk.clone()), None, Some(jdk.clone()), None);
        assert!(ok.found, "{}", ok.detail);
        assert!(ok.detail.contains("27.0.1"));

        let no_java = android(Some(sdk), None, None, None);
        assert!(!no_java.found);
        assert!(no_java.detail.contains("JDK") && !no_java.detail.contains("NDK"));

        let nothing = android(None, None, None, None);
        assert!(nothing.detail.contains("Android SDK") && nothing.detail.contains("JDK"));
    }

    #[test]
    fn linux_reports_what_the_variable_points_at() {
        assert!(!linux(None).found);
        let dir = tempfile::tempdir().unwrap();
        assert!(linux(Some(dir.path().to_path_buf())).found);
        assert!(
            linux(Some(dir.path().join("gone")))
                .detail
                .contains("not there")
        );
    }
}
