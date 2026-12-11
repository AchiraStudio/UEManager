//! Reads a `.uproject` descriptor into the metadata shown in the library.

use std::path::Path;
use std::time::UNIX_EPOCH;

use serde::Deserialize;

#[derive(Debug, Clone, PartialEq)]
pub struct DetectedProject {
    pub path: String,
    pub name: String,
    pub engine_association: String,
    /// "cpp", "blueprint" or "unknown".
    pub kind: &'static str,
    pub description: String,
    pub category: String,
    pub target_platforms: Vec<String>,
    pub enabled_plugins: i64,
    pub parse_error: Option<String>,
    /// Unix seconds of the descriptor's last write.
    pub modified_at: Option<i64>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
struct Descriptor {
    file_version: Option<i64>,
    engine_association: String,
    category: String,
    description: String,
    modules: Vec<serde_json::Value>,
    plugins: Vec<PluginRef>,
    target_platforms: Vec<String>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
struct PluginRef {
    enabled: bool,
}

/// Never fails: an unreadable or invalid descriptor is still listed, with `parse_error` set.
pub fn inspect(file: &Path) -> DetectedProject {
    let mut project = DetectedProject {
        path: file.to_string_lossy().into_owned(),
        name: file
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default(),
        engine_association: String::new(),
        kind: "unknown",
        description: String::new(),
        category: String::new(),
        target_platforms: Vec::new(),
        enabled_plugins: 0,
        parse_error: None,
        modified_at: modified_at(file),
    };

    match read_descriptor(file) {
        Ok(d) => {
            let cpp = !d.modules.is_empty() || has_target_file(file);
            project.kind = if cpp { "cpp" } else { "blueprint" };
            project.engine_association = d.engine_association;
            project.category = d.category;
            project.description = d.description;
            project.target_platforms = d.target_platforms;
            project.enabled_plugins = d.plugins.iter().filter(|p| p.enabled).count() as i64;
        }
        Err(error) => project.parse_error = Some(error),
    }

    project
}

fn read_descriptor(file: &Path) -> Result<Descriptor, String> {
    let bytes = std::fs::read(file).map_err(|e| e.to_string())?;
    let text = decode(&bytes)?;
    let descriptor: Descriptor = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    if descriptor.file_version.is_none() {
        return Err("descriptor has no FileVersion field".into());
    }
    Ok(descriptor)
}

/// Unreal writes descriptors as UTF-8, or UTF-16 when they hold non-ANSI characters.
fn decode(bytes: &[u8]) -> Result<String, String> {
    let utf16 = |rest: &[u8], to_u16: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = rest.as_chunks::<2>().0.iter().map(|c| to_u16(*c)).collect();
        String::from_utf16(&units).map_err(|e| e.to_string())
    };
    let utf8 = |rest: &[u8]| String::from_utf8(rest.to_vec()).map_err(|e| e.to_string());

    match bytes {
        [0xFF, 0xFE, rest @ ..] => utf16(rest, u16::from_le_bytes),
        [0xFE, 0xFF, rest @ ..] => utf16(rest, u16::from_be_bytes),
        [0xEF, 0xBB, 0xBF, rest @ ..] => utf8(rest),
        _ => utf8(bytes),
    }
}

fn has_target_file(file: &Path) -> bool {
    let Some(source) = file.parent().map(|dir| dir.join("Source")) else {
        return false;
    };
    let Ok(entries) = std::fs::read_dir(source) else {
        return false;
    };
    entries
        .flatten()
        .any(|e| e.file_name().to_string_lossy().ends_with(".Target.cs"))
}

fn modified_at(file: &Path) -> Option<i64> {
    let time = std::fs::metadata(file).ok()?.modified().ok()?;
    let since_epoch = time.duration_since(UNIX_EPOCH).ok()?;
    Some(since_epoch.as_secs() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(content: &[u8]) -> (tempfile::TempDir, std::path::PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("Game.uproject");
        std::fs::write(&file, content).unwrap();
        (dir, file)
    }

    #[test]
    fn reads_a_blueprint_project() {
        let (_dir, file) = write(
            br#"{"FileVersion":3,"EngineAssociation":"5.6",
                 "Plugins":[{"Name":"A","Enabled":true},{"Name":"B","Enabled":false}],
                 "TargetPlatforms":["Windows"]}"#,
        );
        let p = inspect(&file);
        assert_eq!(p.name, "Game");
        assert_eq!(p.engine_association, "5.6");
        assert_eq!(p.kind, "blueprint");
        assert_eq!(p.enabled_plugins, 1);
        assert_eq!(p.target_platforms, ["Windows"]);
        assert_eq!(p.parse_error, None);
    }

    #[test]
    fn modules_mean_cpp() {
        let (_dir, file) = write(br#"{"FileVersion":3,"Modules":[{"Name":"Game"}]}"#);
        assert_eq!(inspect(&file).kind, "cpp");
    }

    #[test]
    fn a_target_file_means_cpp() {
        let (dir, file) = write(br#"{"FileVersion":3}"#);
        std::fs::create_dir(dir.path().join("Source")).unwrap();
        std::fs::write(dir.path().join("Source/Game.Target.cs"), "").unwrap();
        assert_eq!(inspect(&file).kind, "cpp");
    }

    #[test]
    fn reads_utf16_with_bom() {
        let mut bytes = vec![0xFF, 0xFE];
        for unit in r#"{"FileVersion":3,"Description":"Zone Ω"}"#.encode_utf16() {
            bytes.extend(unit.to_le_bytes());
        }
        let (_dir, file) = write(&bytes);
        assert_eq!(inspect(&file).description, "Zone Ω");
    }

    #[test]
    fn invalid_json_is_listed_with_an_error() {
        let (_dir, file) = write(b"{ not json");
        let p = inspect(&file);
        assert_eq!(p.kind, "unknown");
        assert!(p.parse_error.is_some());
    }

    #[test]
    fn json_without_file_version_is_invalid() {
        let (_dir, file) = write(b"{}");
        assert!(inspect(&file).parse_error.is_some());
    }
}
