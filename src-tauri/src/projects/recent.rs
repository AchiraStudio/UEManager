//! Projects Unreal Editor itself remembers opening, from each installed editor's settings.
//! Reading them needs no launcher and no scan, and finds projects outside every scan folder.

use std::path::{Path, PathBuf};

/// Every `.uproject` named in a `RecentlyOpenedProjectFiles` line.
fn parse(text: &str) -> Vec<PathBuf> {
    text.lines()
        .filter_map(|line| line.trim().strip_prefix("RecentlyOpenedProjectFiles="))
        .filter_map(|value| {
            let start = value.find("ProjectName=\"")? + "ProjectName=\"".len();
            let rest = &value[start..];
            Some(PathBuf::from(&rest[..rest.find('"')?]))
        })
        .collect()
}

/// Projects that are still on disk, once each, newest editor settings first.
pub fn find() -> Vec<PathBuf> {
    let Some(base) = std::env::var_os("LOCALAPPDATA") else {
        return Vec::new();
    };
    from_base(&PathBuf::from(base).join("UnrealEngine"))
}

fn from_base(base: &Path) -> Vec<PathBuf> {
    let Ok(versions) = std::fs::read_dir(base) else {
        return Vec::new();
    };
    let mut seen = std::collections::HashSet::new();
    let mut found = Vec::new();
    for version in versions.flatten() {
        let settings = version
            .path()
            .join("Saved/Config/WindowsEditor/EditorSettings.ini");
        let Ok(text) = std::fs::read_to_string(settings) else {
            continue;
        };
        for path in parse(&text) {
            let is_project = path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("uproject"));
            if is_project && path.is_file() && seen.insert(path.to_string_lossy().to_lowercase()) {
                found.push(path);
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn reads_project_paths_from_the_settings_lines() {
        let text = "[/Script/UnrealEd.EditorSettings]\nRecentlyOpenedProjectFiles=(ProjectName=\"F:/Unreal/Projects/A/A.uproject\",LastOpenTime=2026.11.30-08.53.01)\nOther=1\nRecentlyOpenedProjectFiles=(ProjectName=\"C:/Users/x/My Projects/B/B.uproject\",LastOpenTime=2026.07.08-06.57.55)\n";
        let found = parse(text);
        assert_eq!(found.len(), 2);
        assert_eq!(
            found[1],
            PathBuf::from("C:/Users/x/My Projects/B/B.uproject")
        );
    }

    #[test]
    fn keeps_only_existing_projects_and_each_once() {
        let base = tempfile::tempdir().unwrap();
        let project = base.path().join("Proj/Proj.uproject");
        fs::create_dir_all(project.parent().unwrap()).unwrap();
        fs::write(&project, "{}").unwrap();
        let line = |p: &Path| {
            format!(
                "RecentlyOpenedProjectFiles=(ProjectName=\"{}\",LastOpenTime=1)\n",
                p.to_string_lossy().replace('\\', "/")
            )
        };
        for version in ["5.8", "5.9"] {
            let dir = base
                .path()
                .join(format!("UnrealEngine/{version}/Saved/Config/WindowsEditor"));
            fs::create_dir_all(&dir).unwrap();
            fs::write(
                dir.join("EditorSettings.ini"),
                format!(
                    "{}{}",
                    line(&project),
                    line(&base.path().join("Gone/Gone.uproject"))
                ),
            )
            .unwrap();
        }
        let found = from_base(&base.path().join("UnrealEngine"));
        assert_eq!(found.len(), 1);
    }
}
