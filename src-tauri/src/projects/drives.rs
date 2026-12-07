//! Drive roots that exist, so a whole drive can be offered as a scan folder.

/// `C:\`, `D:\` and so on for each letter that is present, including external drives.
pub fn list() -> Vec<String> {
    if !cfg!(windows) {
        return Vec::new();
    }
    ('A'..='Z')
        .map(|letter| format!("{letter}:\\"))
        .filter(|root| std::path::Path::new(root).is_dir())
        .collect()
}
