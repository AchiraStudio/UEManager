//! Reads the project templates that ship in an engine's `Templates` folder.
//!
//! Each template describes itself in `Config/TemplateDefs.ini`: what to skip when copying, how
//! to rename folders, and which text to replace. Following those rules is what makes a copy of
//! `TP_FirstPerson` become a project with its own name and class names.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Serialize;

#[derive(Debug, Clone, PartialEq)]
pub struct Replacement {
    pub extensions: Vec<String>,
    pub from: String,
    pub to: String,
    pub case_sensitive: bool,
}

/// Content shared between templates, kept in `Templates/TemplateResources/<level>/<mount>`.
#[derive(Debug, Clone, PartialEq)]
pub struct SharedPack {
    pub mount: String,
    pub levels: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct TemplateDefs {
    pub display_name: String,
    pub description: String,
    pub category: String,
    pub sort_key: String,
    pub folders_to_ignore: Vec<String>,
    pub files_to_ignore: Vec<String>,
    pub folder_renames: Vec<(String, String)>,
    pub filename_replacements: Vec<Replacement>,
    pub replacements_in_files: Vec<Replacement>,
    pub shared_packs: Vec<SharedPack>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TemplateInfo {
    /// Shared by the Blueprint and C++ versions of one template.
    pub key: String,
    pub display_name: String,
    pub description: String,
    pub category: String,
    pub sort_key: String,
    /// Folder name of the Blueprint version, which holds no source code.
    pub blueprint: Option<String>,
    /// Folder name of the C++ version.
    pub cpp: Option<String>,
    /// Saved by the person from one of their own projects, not shipped with the engine.
    pub custom: bool,
}

pub fn parse_defs(text: &str) -> TemplateDefs {
    let mut defs = TemplateDefs::default();
    let (mut names, mut descriptions) = (Vec::new(), Vec::new());

    for raw in text.trim_start_matches('\u{feff}').lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with([';', '[']) {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "Categories" => defs.category = value.to_string(),
            "SortKey" => defs.sort_key = unquote(value),
            "LocalizedDisplayNames" => names.push(value.to_string()),
            "LocalizedDescriptions" => descriptions.push(value.to_string()),
            "FoldersToIgnore" => defs.folders_to_ignore.push(unquote(value)),
            "FilesToIgnore" => defs.files_to_ignore.push(unquote(value)),
            "FolderRenames" => {
                let f = fields(value);
                if let (Some(from), Some(to)) = (field(&f, "From"), field(&f, "To")) {
                    defs.folder_renames.push((unquote(from), unquote(to)));
                }
            }
            "FilenameReplacements" => defs.filename_replacements.extend(replacement(value)),
            "ReplacementsInFiles" => defs.replacements_in_files.extend(replacement(value)),
            "SharedContentPacks" => {
                let f = fields(value);
                if let Some(mount) = field(&f, "MountName") {
                    defs.shared_packs.push(SharedPack {
                        mount: unquote(mount),
                        levels: field(&f, "DetailLevels")
                            .map(string_list)
                            .unwrap_or_default(),
                    });
                }
            }
            _ => {}
        }
    }

    defs.display_name = localized(&names);
    defs.description = localized(&descriptions);
    defs
}

fn replacement(value: &str) -> Option<Replacement> {
    let f = fields(value);
    Some(Replacement {
        extensions: field(&f, "Extensions").map(string_list).unwrap_or_default(),
        from: unquote(field(&f, "From")?),
        to: unquote(field(&f, "To")?),
        case_sensitive: field(&f, "bCaseSensitive").is_some_and(|v| v.eq_ignore_ascii_case("true")),
    })
}

/// Picks the English text from entries like `(Language="en",Text="Blank")`.
fn localized(entries: &[String]) -> String {
    let pairs: Vec<(String, String)> = entries
        .iter()
        .filter_map(|entry| {
            let f = fields(entry);
            Some((unquote(field(&f, "Language")?), unquote(field(&f, "Text")?)))
        })
        .collect();
    pairs
        .iter()
        .find(|(language, _)| language.eq_ignore_ascii_case("en"))
        .or_else(|| pairs.first())
        .map(|(_, text)| text.clone())
        .unwrap_or_default()
}

/// Splits on commas that are outside quotes and nested parentheses.
fn split_top_level(text: &str) -> Vec<&str> {
    let (mut parts, mut depth, mut quoted, mut escaped, mut start) =
        (Vec::new(), 0, false, false, 0);
    for (i, c) in text.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match c {
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            '(' if !quoted => depth += 1,
            ')' if !quoted => depth -= 1,
            ',' if !quoted && depth == 0 => {
                parts.push(&text[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&text[start..]);
    parts
}

fn inner(value: &str) -> &str {
    let value = value.trim();
    value
        .strip_prefix('(')
        .and_then(|v| v.strip_suffix(')'))
        .unwrap_or(value)
}

fn fields(value: &str) -> Vec<(String, String)> {
    split_top_level(inner(value))
        .into_iter()
        .filter_map(|part| {
            let (key, value) = part.split_once('=')?;
            Some((key.trim().to_string(), value.trim().to_string()))
        })
        .collect()
}

fn field<'a>(fields: &'a [(String, String)], name: &str) -> Option<&'a str> {
    fields
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.as_str())
}

fn string_list(value: &str) -> Vec<String> {
    split_top_level(inner(value))
        .into_iter()
        .map(unquote)
        .filter(|item| !item.is_empty())
        .collect()
}

fn unquote(text: &str) -> String {
    text.trim()
        .trim_matches('"')
        .replace("\\\"", "\"")
        .replace("\\n", "\n")
}

/// A template folder holds `<Name>/<Name>.uproject` and `Config/TemplateDefs.ini`.
pub fn read_template(dir: &Path) -> Option<TemplateDefs> {
    let name = dir.file_name()?.to_str()?;
    if !dir.join(format!("{name}.uproject")).is_file() {
        return None;
    }
    let bytes = std::fs::read(dir.join("Config").join("TemplateDefs.ini")).ok()?;
    Some(parse_defs(&String::from_utf8_lossy(&bytes)))
}

/// Finds a template by folder name. Only a plain name is accepted, never a path.
pub fn resolve(templates: &Path, name: &str) -> Option<PathBuf> {
    if name.is_empty() || name.contains(['/', '\\', ':']) || name.starts_with('.') {
        return None;
    }
    let dir = templates.join(name);
    read_template(&dir).map(|_| dir)
}

pub fn is_cpp(dir: &Path) -> bool {
    dir.join("Source").is_dir()
}

/// Lists the templates, with the Blueprint and C++ versions of each one paired.
pub fn list(templates: &Path) -> Vec<TemplateInfo> {
    let Ok(entries) = std::fs::read_dir(templates) else {
        return Vec::new();
    };
    let mut grouped: BTreeMap<String, TemplateInfo> = BTreeMap::new();

    for entry in entries.flatten() {
        let dir = entry.path();
        let Some(defs) = dir.is_dir().then(|| read_template(&dir)).flatten() else {
            continue;
        };
        let folder = entry.file_name().to_string_lossy().into_owned();
        let key = folder.strip_suffix("BP").unwrap_or(&folder).to_string();
        let cpp = is_cpp(&dir);

        let info = grouped.entry(key.clone()).or_insert_with(|| TemplateInfo {
            key,
            display_name: if defs.display_name.is_empty() {
                folder.clone()
            } else {
                defs.display_name.clone()
            },
            description: defs.description.clone(),
            category: defs.category.clone(),
            sort_key: defs.sort_key.clone(),
            blueprint: None,
            cpp: None,
            custom: false,
        });
        if cpp {
            info.cpp = Some(folder);
        } else {
            info.blueprint = Some(folder);
        }
    }

    let mut found: Vec<TemplateInfo> = grouped.into_values().collect();
    found.sort_by_key(|t| {
        let key = if t.sort_key.is_empty() {
            "~"
        } else {
            &t.sort_key
        };
        (key.to_string(), t.display_name.to_lowercase())
    });
    found
}

/// The person's own templates. Each stands alone, so nothing is paired.
pub fn list_custom(dir: &Path) -> Vec<TemplateInfo> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut found: Vec<TemplateInfo> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let defs = path.is_dir().then(|| read_template(&path)).flatten()?;
            let folder = entry.file_name().to_string_lossy().into_owned();
            let cpp = is_cpp(&path);
            Some(TemplateInfo {
                key: format!("custom:{folder}"),
                display_name: if defs.display_name.is_empty() {
                    folder.clone()
                } else {
                    defs.display_name
                },
                description: defs.description,
                category: "Custom".into(),
                sort_key: String::new(),
                blueprint: (!cpp).then(|| folder.clone()),
                cpp: cpp.then_some(folder),
                custom: true,
            })
        })
        .collect();
    found.sort_by_key(|t| t.display_name.to_lowercase());
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEFS: &str = "\u{feff}[/Script/GameProjectGeneration.TemplateProjectDefs]\n\
        SortKey=\"_1\"\nCategories=Games\n\
        LocalizedDisplayNames=(Language=\"ja\",Text=\"ブランク\")\n\
        LocalizedDisplayNames=(Language=\"en\", Text=\"Blank\")\n\
        LocalizedDescriptions=(Language=\"en\", Text=\"Empty, with no code.\")\n\
        ; a comment\n\
        FoldersToIgnore=Media\n\
        FilesToIgnore=\"%TEMPLATENAME%.uproject\"\n\
        FolderRenames=(From=\"Source/%TEMPLATENAME%\", To=\"Source/%PROJECTNAME%\")\n\
        FilenameReplacements=(Extensions=(\"cpp\",\"h\"), From=\"%TEMPLATENAME%\", To=\"%PROJECTNAME%\", bCaseSensitive=false)\n\
        ReplacementsInFiles=(Extensions=(\"ini\"), From=\"%TEMPLATENAME_UPPERCASE%\", To=\"%PROJECTNAME_UPPERCASE%\", bCaseSensitive=true)\n\
        SharedContentPacks=(MountName=\"Characters\",DetailLevels=(\"High\"))\n\
        ;SharedContentPacks=(MountName=\"Variant_Shooter\",DetailLevels=(\"Standard\"))\n";

    #[test]
    fn reads_the_rules_a_template_declares() {
        let defs = parse_defs(DEFS);
        assert_eq!(defs.display_name, "Blank");
        assert_eq!(defs.description, "Empty, with no code.");
        assert_eq!(defs.category, "Games");
        assert_eq!(defs.sort_key, "_1");
        assert_eq!(defs.folders_to_ignore, ["Media"]);
        assert_eq!(defs.files_to_ignore, ["%TEMPLATENAME%.uproject"]);
        assert_eq!(
            defs.folder_renames,
            [(
                "Source/%TEMPLATENAME%".to_string(),
                "Source/%PROJECTNAME%".to_string()
            )]
        );
        assert_eq!(defs.filename_replacements[0].extensions, ["cpp", "h"]);
        assert!(!defs.filename_replacements[0].case_sensitive);
        assert!(defs.replacements_in_files[0].case_sensitive);
        assert_eq!(
            defs.shared_packs,
            [SharedPack {
                mount: "Characters".into(),
                levels: vec!["High".into()]
            }]
        );
    }

    #[test]
    fn a_comma_inside_a_description_does_not_split_it() {
        let defs = parse_defs("LocalizedDescriptions=(Language=\"en\",Text=\"One, two (three).\")");
        assert_eq!(defs.description, "One, two (three).");
    }

    #[test]
    fn falls_back_to_the_first_language() {
        let defs = parse_defs("LocalizedDisplayNames=(Language=\"ja\",Text=\"X\")");
        assert_eq!(defs.display_name, "X");
    }

    fn make_template(root: &Path, folder: &str, source: bool) {
        let dir = root.join(folder);
        std::fs::create_dir_all(dir.join("Config")).unwrap();
        std::fs::write(dir.join(format!("{folder}.uproject")), "{}").unwrap();
        std::fs::write(
            dir.join("Config/TemplateDefs.ini"),
            "LocalizedDisplayNames=(Language=\"en\",Text=\"Third Person\")\nCategories=Games\n",
        )
        .unwrap();
        if source {
            std::fs::create_dir(dir.join("Source")).unwrap();
        }
    }

    #[test]
    fn pairs_blueprint_and_cpp_versions_and_skips_non_templates() {
        let dir = tempfile::tempdir().unwrap();
        make_template(dir.path(), "TP_ThirdPerson", true);
        make_template(dir.path(), "TP_ThirdPersonBP", false);
        make_template(dir.path(), "TP_VirtualRealityBP", false);
        std::fs::create_dir(dir.path().join("Media")).unwrap();

        let found = list(dir.path());
        assert_eq!(found.len(), 2);
        let third = found.iter().find(|t| t.key == "TP_ThirdPerson").unwrap();
        assert_eq!(third.cpp.as_deref(), Some("TP_ThirdPerson"));
        assert_eq!(third.blueprint.as_deref(), Some("TP_ThirdPersonBP"));
        let vr = found.iter().find(|t| t.key == "TP_VirtualReality").unwrap();
        assert_eq!(vr.cpp, None);
    }

    #[test]
    fn resolve_refuses_anything_but_a_plain_folder_name() {
        let dir = tempfile::tempdir().unwrap();
        make_template(dir.path(), "TP_BlankBP", false);
        assert!(resolve(dir.path(), "TP_BlankBP").is_some());
        assert!(resolve(dir.path(), "..").is_none());
        assert!(resolve(dir.path(), "../TP_BlankBP").is_none());
        assert!(resolve(dir.path(), r"C:\Windows").is_none());
        assert!(resolve(dir.path(), "Missing").is_none());
    }
}
