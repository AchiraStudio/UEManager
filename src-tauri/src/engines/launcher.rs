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
    start(editor, Some(project))
}

/// Runs one of an engine's own programs, such as the editor with no project or Unreal Frontend.
pub fn start(editor: &Path, project: Option<&Path>) -> AppResult<()> {
    if !editor.is_file() {
        return Err(AppError::Message(format!(
            "the program is not at {}",
            editor.display()
        )));
    }
    let mut command = Command::new(editor);
    if let Some(project) = project {
        command.arg(project);
    }
    command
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
        .map_err(|e| AppError::Message(format!("could not start {}: {e}", editor.display())))?;
    Ok(())
}
