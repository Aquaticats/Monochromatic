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

/// Tests of the reveal call on a Mac runner,
/// in `macos_tests.rs`.
#[cfg(test)]
#[path = "macos_tests.rs"]
mod tests;

/// What:
///     `show` asks macOS to open Finder on `path`'s folder with `path` selected,
///     waits for `open` to end,
///     and answers from its exit status.
/// Why:
///     `open -R` is the system's own reveal call and is shorter than reaching AppKit's
///     `activateFileViewerSelectingURLs` through the Objective-C runtime;
///     a zero exit means Finder was told to show the file,
///     and any other status is a failure.
pub(crate) fn show(
    path: &Path,
    _activation_token: Option<&str>,
) -> Answer {
    let output = match std::process::Command::new("open")
        .arg("-R")
        .arg(path)
        .output()
    {
        Ok(output) => output,
        Err(error) => return Err(ShowError::CouldNotStart(format!("open: {error}"))),
    };
    if output.status.success() {
        return Ok(Shown::Selected);
    }
    let complaint: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if complaint.is_empty() {
        return Err(ShowError::CouldNotStart(format!(
            "open exited with {}",
            output.status
        )));
    }
    return Err(ShowError::CouldNotStart(format!(
        "open exited with {}: {complaint}",
        output.status
    )));
}
