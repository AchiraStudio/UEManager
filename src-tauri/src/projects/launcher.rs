//! Opening projects through the operating system.
//!
//! Launching uses the `.uproject` file association, which on Windows is Unreal's version
//! selector. It resolves launcher and source-built engines without Epic Games Launcher.

use std::path::Path;

use super::scanner::is_descriptor;
use crate::app::{AppError, AppResult};

pub fn launch(path: &str) -> AppResult<()> {
    ensure_present(path)?;
    // Without this check Windows shows its "Pick an app" dialog and reports success.
    if !has_association() {
        return Err(AppError::Message(
            "Windows has no program registered for .uproject files. Install Unreal Engine, \
             or run Setup.bat in a source build to register it."
                .into(),
        ));
    }
    tauri_plugin_opener::open_path(path, None::<&str>)?;
    Ok(())
}

pub fn reveal(path: &str) -> AppResult<()> {
    ensure_present(path)?;
    tauri_plugin_opener::reveal_item_in_dir(path)?;
    Ok(())
}

/// True when an installer registered `.uproject`, or the person picked a program for it.
#[cfg(windows)]
fn has_association() -> bool {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CLASSES_ROOT, HKEY_CURRENT_USER};

    let registered = RegKey::predef(HKEY_CLASSES_ROOT)
        .open_subkey(".uproject")
        .and_then(|key| key.get_value::<String, _>(""))
        .is_ok_and(|prog_id| !prog_id.is_empty());
    let chosen = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.uproject\UserChoice",
        )
        .is_ok();
    registered || chosen
}

#[cfg(not(windows))]
fn has_association() -> bool {
    true
}

fn ensure_present(path: &str) -> AppResult<()> {
    let file = Path::new(path);
    if !is_descriptor(file) || !file.is_file() {
        return Err(AppError::Message(format!("project file not found: {path}")));
    }
    Ok(())
}
