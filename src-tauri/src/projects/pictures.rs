//! The pictures Unreal keeps beside a project or a template, so the UI can show the real thing.

use std::path::Path;

use base64::{Engine, engine::general_purpose::STANDARD};

/// Unreal's pictures are at most about a megabyte. Anything far larger is not one of them.
const MAX_BYTES: u64 = 4 * 1024 * 1024;

/// A project's own `<Name>.png`, else the screenshot the editor saves when it closes.
pub fn of_project(descriptor: &Path) -> Option<String> {
    let dir = descriptor.parent()?;
    data_url(&descriptor.with_extension("png"))
        .or_else(|| data_url(&dir.join("Saved").join("AutoScreenshot.png")))
}

/// A template's preview, as the engine ships it in the template's `Media` folder.
pub fn of_template(dir: &Path) -> Option<String> {
    let name = dir.file_name()?.to_str()?;
    let media = dir.join("Media");
    data_url(&media.join(format!("{name}_Preview.png")))
        .or_else(|| data_url(&media.join(format!("{name}.png"))))
}

fn data_url(path: &Path) -> Option<String> {
    if std::fs::metadata(path).ok()?.len() > MAX_BYTES {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    bytes
        .starts_with(b"\x89PNG")
        .then(|| format!("data:image/png;base64,{}", STANDARD.encode(&bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

    #[test]
    fn a_project_prefers_its_own_picture_to_the_editor_screenshot() {
        let dir = tempfile::tempdir().unwrap();
        let descriptor = dir.path().join("Game.uproject");
        assert_eq!(of_project(&descriptor), None);

        std::fs::create_dir(dir.path().join("Saved")).unwrap();
        std::fs::write(dir.path().join("Saved/AutoScreenshot.png"), PNG).unwrap();
        let screenshot = of_project(&descriptor).unwrap();
        assert!(screenshot.starts_with("data:image/png;base64,"));

        std::fs::write(dir.path().join("Game.png"), [PNG, b"own"].concat()).unwrap();
        assert_ne!(of_project(&descriptor).unwrap(), screenshot);
    }

    #[test]
    fn a_file_that_is_not_a_png_is_ignored() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("Game.png"), b"not a picture").unwrap();
        assert_eq!(of_project(&dir.path().join("Game.uproject")), None);
    }

    #[test]
    fn a_template_picture_comes_from_its_media_folder() {
        let dir = tempfile::tempdir().unwrap();
        let template = dir.path().join("TP_Blank");
        std::fs::create_dir_all(template.join("Media")).unwrap();
        std::fs::write(template.join("Media/TP_Blank_Preview.png"), PNG).unwrap();
        assert!(of_template(&template).is_some());
    }
}
