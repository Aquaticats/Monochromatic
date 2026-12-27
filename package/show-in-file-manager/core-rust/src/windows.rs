//! Windows:
//! Explorer opens the folder with the file selected.

/// Imports the outcome and failure types.
use crate::{
    Answer,
    ShowError,
    Shown,
};
/// Imports the borrowed path type.
use std::path::Path;

/// What:
///     `show` opens Explorer with the file selected.
/// Why:
///     This is what the player did before;
///     Explorer's command line is being replaced by the shell's own call.
pub(crate) fn show(
    path: &Path,
    _activation_token: Option<&str>,
) -> Answer {
    let selection: std::ffi::OsString =
        std::ffi::OsString::from(format!("/select,{}", path.display()));
    return match std::process::Command::new("explorer")
        .arg(selection)
        .spawn()
    {
        Ok(_child) => Ok(Shown::Selected),
        Err(error) => Err(ShowError::CouldNotStart(format!("explorer: {error}"))),
    };
}
