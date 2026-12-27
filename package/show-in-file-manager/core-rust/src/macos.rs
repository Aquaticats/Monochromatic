//! macOS:
//! Finder opens the folder with the file selected through `open -R`.

/// Imports the outcome and failure types.
use crate::{
    Answer,
    ShowError,
    Shown,
};
/// Imports the borrowed path type.
use std::path::Path;

/// What:
///     `show` asks macOS to open Finder on `path`'s folder with `path` selected.
/// Why:
///     `open -R` is the system's own reveal call and is shorter than reaching AppKit's
///     `activateFileViewerSelectingURLs` through the Objective-C runtime.
pub(crate) fn show(
    path: &Path,
    _activation_token: Option<&str>,
) -> Answer {
    return match std::process::Command::new("open")
        .arg("-R")
        .arg(path)
        .spawn()
    {
        Ok(_child) => Ok(Shown::Selected),
        Err(error) => Err(ShowError::CouldNotStart(format!("open: {error}"))),
    };
}
