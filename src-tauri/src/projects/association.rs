//! Repairing a project's `EngineAssociation`. This rewrites the user's `.uproject`, so it is
//! always previewed first, always backed up, and can be put back.
//!
//! Only the value of that one field changes. The rest of the file keeps its text, indentation
//! and line endings.

use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::config::diff::{self, DiffLine};

const FIELD: &str = "\"EngineAssociation\"";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    pub before: String,
    pub after: String,
    pub diff: Vec<DiffLine>,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Backup {
    pub id: String,
    /// Milliseconds since the Unix epoch.
    pub created_at: i64,
    /// What the project's association was in this copy.
    pub association: String,
}

/// A version such as `5.9`, a registered GUID in braces, or a custom name. Quotes, slashes and
/// control characters would break the JSON or hint at something else, so they are refused.
pub fn valid_value(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '{' | '}'))
}

/// The text with the association set. `None` for the value means it is already that.
fn rewrite(text: &str, value: &str) -> Result<String, String> {
    if !valid_value(value) {
        return Err("that is not a usable engine association".into());
    }
    serde_json::from_str::<serde_json::Value>(text.trim_start_matches('\u{feff}'))
        .ok()
        .filter(serde_json::Value::is_object)
        .ok_or_else(|| "the project file is not valid JSON, so it was left alone".to_string())?;

    if let Some(at) = find_field(text) {
        let after_key = at + FIELD.len();
        let rest = &text[after_key..];
        let colon = rest
            .find(':')
            .ok_or_else(|| "the project file has an unreadable EngineAssociation".to_string())?;
        let value_start = after_key + colon + 1;
        let open = text[value_start..]
            .find('"')
            .map(|i| value_start + i)
            .ok_or_else(|| "the project file has an unreadable EngineAssociation".to_string())?;
        let close = text[open + 1..]
            .find('"')
            .map(|i| open + 1 + i)
            .ok_or_else(|| "the project file has an unreadable EngineAssociation".to_string())?;
        // Only whitespace may sit between the colon and the quote.
        if !text[value_start..open].trim().is_empty() {
            return Err("the project file has an unreadable EngineAssociation".into());
        }
        let mut out = String::with_capacity(text.len() + value.len());
        out.push_str(&text[..open + 1]);
        out.push_str(value);
        out.push_str(&text[close..]);
        return Ok(out);
    }

    // No field yet: add one as the first entry, in the file's own indentation and line ending.
    let brace = text
        .find('{')
        .ok_or_else(|| "the project file is not valid JSON, so it was left alone".to_string())?;
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let indent = if text.contains("\n    ") && !text.contains("\n\t") {
        "    "
    } else {
        "\t"
    };
    let mut out = String::from(&text[..=brace]);
    out.push_str(&format!("{newline}{indent}{FIELD}: \"{value}\","));
    out.push_str(&text[brace + 1..]);
    Ok(out)
}

/// The key as a property name, not text inside a string value.
fn find_field(text: &str) -> Option<usize> {
    let mut from = 0;
    while let Some(i) = text[from..].find(FIELD) {
        let at = from + i;
        let before = text[..at].trim_end();
        if before.ends_with('{') || before.ends_with(',') {
            return Some(at);
        }
        from = at + FIELD.len();
    }
    None
}

fn read(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| format!("could not read the project file: {e}"))?;
    String::from_utf8(bytes)
        .map_err(|_| "the project file is not UTF-8, so it was left alone".into())
}

pub fn preview(path: &Path, value: &str) -> Result<Preview, String> {
    let before = read(path)?;
    let after = rewrite(&before, value)?;
    Ok(Preview {
        diff: diff::diff(&before, &after),
        before,
        after,
    })
}

fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

fn copy_to_backup(path: &Path, backups: &Path) -> Result<String, String> {
    fs::create_dir_all(backups).map_err(|e| format!("could not create the backup folder: {e}"))?;
    let stamp = now_millis();
    let mut id = stamp.to_string();
    let mut n = 1;
    while backups.join(format!("{id}.uproject")).exists() {
        id = format!("{stamp}-{n}");
        n += 1;
    }
    fs::copy(path, backups.join(format!("{id}.uproject")))
        .map_err(|e| format!("could not back up the project file: {e}"))?;
    Ok(id)
}

fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let temp = path.with_extension("uproject.uemanager-tmp");
    fs::write(&temp, text).map_err(|e| format!("could not write the project file: {e}"))?;
    fs::rename(&temp, path).map_err(|e| {
        let _ = fs::remove_file(&temp);
        format!("could not replace the project file: {e}")
    })
}

/// Backs the file up, then writes. Returns the backup id.
pub fn apply(path: &Path, backups: &Path, value: &str) -> Result<String, String> {
    let before = read(path)?;
    let after = rewrite(&before, value)?;
    if after == before {
        return Err("the project already points at that engine".into());
    }
    let id = copy_to_backup(path, backups)?;
    write_atomic(path, &after)?;
    Ok(id)
}

fn association_in(text: &str) -> String {
    serde_json::from_str::<serde_json::Value>(text.trim_start_matches('\u{feff}'))
        .ok()
        .and_then(|v| v.get("EngineAssociation")?.as_str().map(str::to_string))
        .unwrap_or_default()
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|c| c.is_ascii_digit() || c == '-')
}

/// Newest first.
pub fn list(backups: &Path) -> Vec<Backup> {
    let Ok(entries) = fs::read_dir(backups) else {
        return Vec::new();
    };
    let mut found: Vec<Backup> = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let id = name.strip_suffix(".uproject")?.to_string();
            valid_id(&id).then_some(())?;
            let created_at = id.split('-').next()?.parse().ok()?;
            let text = fs::read_to_string(entry.path()).ok()?;
            Some(Backup {
                association: association_in(&text),
                id,
                created_at,
            })
        })
        .collect();
    found.sort_by(|a, b| b.created_at.cmp(&a.created_at).then(b.id.cmp(&a.id)));
    found
}

/// What putting a backup back would do.
pub fn preview_restore(path: &Path, backups: &Path, id: &str) -> Result<Preview, String> {
    if !valid_id(id) {
        return Err("that is not a backup".into());
    }
    let after = fs::read_to_string(backups.join(format!("{id}.uproject")))
        .map_err(|_| "that backup is no longer there".to_string())?;
    let before = read(path)?;
    Ok(Preview {
        diff: diff::diff(&before, &after),
        before,
        after,
    })
}

/// Puts a backup back. The file as it is now is backed up first, so this can be undone.
pub fn restore(path: &Path, backups: &Path, id: &str) -> Result<String, String> {
    let preview = preview_restore(path, backups, id)?;
    if preview.before == preview.after {
        return Err("the project file already matches that backup".into());
    }
    let safety = copy_to_backup(path, backups)?;
    write_atomic(path, &preview.after)?;
    Ok(safety)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABS: &str = "{\r\n\t\"FileVersion\": 3,\r\n\t\"EngineAssociation\": \"5.8\",\r\n\t\"Category\": \"\",\r\n\t\"Description\": \"EngineAssociation\"\r\n}\r\n";

    #[test]
    fn only_the_value_changes() {
        let after = rewrite(TABS, "5.9").unwrap();
        assert_eq!(after, TABS.replace("\"5.8\"", "\"5.9\""));
    }

    #[test]
    fn text_inside_another_value_is_not_mistaken_for_the_field() {
        let text =
            "{\"Description\": \"set \\\"EngineAssociation\\\": x\", \"EngineAssociation\": \"\"}";
        let after = rewrite(text, "{ABC-1}").unwrap();
        assert!(after.ends_with("\"EngineAssociation\": \"{ABC-1}\"}"));
        assert!(after.contains("set \\\"EngineAssociation"));
    }

    #[test]
    fn a_missing_field_is_added_in_the_files_own_style() {
        let text = "{\n\t\"FileVersion\": 3\n}\n";
        let after = rewrite(text, "5.9").unwrap();
        assert_eq!(
            after,
            "{\n\t\"EngineAssociation\": \"5.9\",\n\t\"FileVersion\": 3\n}\n"
        );
        serde_json::from_str::<serde_json::Value>(&after).unwrap();
    }

    #[test]
    fn unsafe_values_and_broken_files_are_refused() {
        for bad in ["", "5.9\"", "a b", "../x", "5.9\n"] {
            assert!(rewrite(TABS, bad).is_err(), "{bad:?}");
        }
        assert!(rewrite("{ nope", "5.9").is_err());
        assert!(rewrite("[1,2]", "5.9").is_err());
    }

    #[test]
    fn apply_backs_up_then_writes_and_restore_undoes_it_exactly() {
        let dir = tempfile::tempdir().unwrap();
        let backups = tempfile::tempdir().unwrap();
        let file = dir.path().join("G.uproject");
        fs::write(&file, TABS).unwrap();

        let id = apply(&file, backups.path(), "5.9").unwrap();
        assert!(fs::read_to_string(&file).unwrap().contains("\"5.9\""));
        assert_eq!(
            fs::read_to_string(backups.path().join(format!("{id}.uproject"))).unwrap(),
            TABS
        );

        let listed = list(backups.path());
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].association, "5.8");

        let safety = restore(&file, backups.path(), &id).unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), TABS);
        // The restore itself can be undone.
        restore(&file, backups.path(), &safety).unwrap();
        assert!(fs::read_to_string(&file).unwrap().contains("\"5.9\""));
    }

    #[test]
    fn nothing_is_written_when_nothing_would_change() {
        let dir = tempfile::tempdir().unwrap();
        let backups = tempfile::tempdir().unwrap();
        let file = dir.path().join("G.uproject");
        fs::write(&file, TABS).unwrap();
        assert!(apply(&file, backups.path(), "5.8").is_err());
        assert!(list(backups.path()).is_empty());
    }

    #[test]
    fn backup_ids_cannot_escape_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("G.uproject");
        fs::write(&file, TABS).unwrap();
        for id in ["..", "../x", "a/b", "", "x"] {
            assert!(restore(&file, dir.path(), id).is_err());
        }
    }

    #[test]
    fn the_preview_shows_the_one_changed_line() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("G.uproject");
        fs::write(&file, TABS).unwrap();
        let preview = preview(&file, "5.9").unwrap();
        let changed: Vec<_> = preview
            .diff
            .iter()
            .filter(|l| l.kind != diff::LineKind::Context && l.kind != diff::LineKind::Gap)
            .map(|l| l.text.trim())
            .collect();
        assert_eq!(
            changed,
            [
                "\"EngineAssociation\": \"5.8\",",
                "\"EngineAssociation\": \"5.9\","
            ]
        );
    }
}
