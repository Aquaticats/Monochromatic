//! Windows:
//! Explorer opens the folder with the file selected through one raw `/select,` argument,
//! and opens the folder alone when the file is gone.

/// Imports the owned system string,
/// which holds every name Windows allows,
/// also one that is no valid text.
use std::ffi::OsString;
/// Imports the raw argument method that passes text to Explorer unchanged.
use std::os::windows::process::CommandExt;
/// Imports the borrowed path type.
use std::path::Path;
/// Imports the command builder.
use std::process::Command;

/// Imports the outcome and failure types.
use crate::{
    Answer,
    ShowError,
    Shown,
};

/// Tests of the command line text and the real Explorer selection.
#[cfg(test)]
#[path = "windows_tests.rs"]
mod tests;

/// What:
///     `quoted_path` wraps a path in the double quotes Explorer wants around it.
/// Why:
///     Explorer splits its own command line,
///     and quoting the path alone keeps spaces and commas inside it;
///     a Windows path cannot contain a double quote.
fn quoted_path(path: &Path) -> OsString {
    let mut quoted = OsString::from("\"");
    quoted.push(path);
    quoted.push("\"");
    return quoted;
}

/// What:
///     `selection_argument` builds the raw text after `explorer.exe` for a file.
/// Why:
///     `Command::arg` would quote the whole `/select,...` token,
///     which Explorer splits wrong for names with spaces,
///     commas or equals signs;
///     `Command::raw_arg` passes this text unchanged.
pub(crate) fn selection_argument(path: &Path) -> OsString {
    let mut argument = OsString::from("/select,");
    argument.push(quoted_path(path));
    return argument;
}

/// What:
///     `run_explorer` starts Explorer with one raw argument and waits for it to end.
/// Why:
///     explorer.exe ends with status 1 even when everything worked,
///     so its exit status says nothing about the result,
///     and waiting still reaps the process so none is left behind.
fn run_explorer(argument: &OsString) -> Result<(), ShowError> {
    let mut child = match Command::new("explorer.exe").raw_arg(argument).spawn() {
        Ok(child) => child,
        Err(error) => {
            return Err(ShowError::CouldNotStart(format!("explorer.exe: {error}")));
        }
    };
    return match child.wait() {
        Ok(_status) => Ok(()),
        Err(error) => {
            tracing::debug!(%error, "waiting for explorer.exe failed");
            return Err(ShowError::CouldNotStart(format!(
                "explorer.exe wait: {error}"
            )));
        }
    };
}

/// What:
///     `show` opens Explorer with `path` selected,
///     or opens `path`'s folder alone when `path` is gone.
/// Why:
///     the player calls this when the user chooses Show in file manager,
///     and Explorer opens Documents instead of the folder when given a missing path.
pub(crate) fn show(
    path: &Path,
    _activation_token: Option<&str>,
) -> Answer {
    let Some(parent) = path.parent() else {
        return Err(ShowError::NoFolder(path.to_path_buf()));
    };
    if path.exists() {
        let argument: OsString = selection_argument(path);
        run_explorer(&argument)?;
        return Ok(Shown::Selected);
    }
    if !parent.is_dir() {
        return Err(ShowError::CouldNotStart(format!(
            "the folder {} is not there",
            parent.display()
        )));
    }
    let argument: OsString = quoted_path(parent);
    run_explorer(&argument)?;
    return Ok(Shown::FolderOpened);
}
