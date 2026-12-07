//! Starts a project in a chosen engine by running that engine's editor directly. This does not
//! depend on the `.uproject` file association, so any engine on disk can open any project.

use std::path::Path;
use std::process::{Command, Stdio};

use crate::app::{AppError, AppResult};

/// Keeps the editor alive when UEManager closes, and keeps a console window from flashing.
#[cfg(windows)]
const DETACHED_PROCESS: u32 = 0x0000_0008;
#[cfg(windows)]
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

pub fn open_project(editor: &Path, project: &Path) -> AppResult<()> {
    if !editor.is_file() {
        return Err(AppError::Message(format!(
            "the editor is not at {}",
            editor.display()
        )));
    }
    let mut command = Command::new(editor);
    command
        .arg(project)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
    command
        .spawn()
        .map_err(|e| AppError::Message(format!("could not start the editor: {e}")))?;
    Ok(())
}
