//! Linux:
//! the folder opens through the desktop's file manager.

/// Imports the borrowed path type.
use std::path::Path;
/// Imports the outcome and failure types.
use crate::{
    Answer,
    ShowError,
    Shown,
};

/// What:
///     `show` opens the folder holding `path` for now.
/// Why:
///     The skeleton keeps what the player did before;
///     the selected-file call is built on top of this.
pub(crate) fn show(
    path: &Path,
    _activation_token: Option<&str>,
) -> Answer {
    let Some(parent) = path.parent() else {
        return Err(ShowError::NoFolder(path.to_path_buf()));
    };
    return match std::process::Command::new("xdg-open").arg(parent).spawn() {
        Ok(_child) => Ok(Shown::FolderOpened),
        Err(error) => Err(ShowError::CouldNotStart(format!("xdg-open: {error}"))),
    };
}
