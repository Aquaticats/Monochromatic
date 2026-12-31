//! Opens the folder holding a file in the system file manager,
//! with the file selected where the file manager can be told which file it is.
//!
//! The call returns at once:
//! the file manager that has to start,
//! and the bus that may not answer,
//! wait on a thread of this crate's,
//! and the answer comes back to the caller's callback when it is known.
//! A file manager that is already open is reused where it wants to be;
//! that is its own decision.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! showInFileManager(path, token, (answer) => { ... });
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Imports the formatting tools.
/// What:
///     `fmt` turns a value into text.
/// Why:
///     A failure prints in a log and travels as a standard error.
use std::fmt;
/// Imports the borrowed path type.
/// What:
///     `Path` is a read-only path;
///     its sibling `PathBuf` owns one.
/// Why:
///     The caller lends the path and this crate copies it for its thread.
use std::path::Path;
/// Imports the owned path type.
/// What:
///     `PathBuf` owns its bytes.
/// Why:
///     The path outlives the call that named it.
use std::path::PathBuf;

/// The Linux implementation.
#[cfg(target_os = "linux")]
pub(crate) mod linux;
/// The macOS implementation.
#[cfg(target_os = "macos")]
mod macos;
/// The stand-in for every other system.
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
mod other_systems;
/// The Windows implementation.
#[cfg(windows)]
mod windows;

/// Picks the implementation of this target under one name.
#[cfg(target_os = "linux")]
use linux as system;
/// Picks the implementation of this target under one name.
#[cfg(target_os = "macos")]
use macos as system;
/// Picks the implementation of this target under one name.
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
use other_systems as system;
/// Picks the implementation of this target under one name.
#[cfg(windows)]
use windows as system;

/// What:
///     `Shown` says what the file manager did with the file.
/// Why:
///     The caller words a message:
///     a file selected reads differently from only its folder opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Shown = 'selected' | 'folder-opened';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    /// The folder opened with the file selected.
    Selected,
    /// Only the folder opened;
    /// no file manager could be told which file.
    FolderOpened,
}

/// What:
///     `ShowError` is why nothing opened.
/// Why:
///     The caller reports the failure in its own words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShowError = { kind: 'no-folder'; path: string } | { kind: 'could-not-start'; detail: string } | { kind: 'no-answer'; detail: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShowError {
    /// The path has no folder to open.
    NoFolder(
        /// The path that has no parent folder.
        PathBuf,
    ),
    /// No file manager could be started.
    CouldNotStart(
        /// What the system said.
        String,
    ),
    /// The file manager did not answer within its bound,
    /// so nothing else was opened either.
    NoAnswer(
        /// How long it waited,
        /// worded as the rest of the sentence.
        String,
    ),
}

/// Prints a failure in plain words for a log or a message.
impl fmt::Display for ShowError {
    /// Writes the failure.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return match self {
            Self::NoFolder(path) => write!(formatter, "{} has no folder to open", path.display()),
            Self::CouldNotStart(detail) => {
                write!(formatter, "The file manager could not be started: {detail}")
            }
            Self::NoAnswer(detail) => {
                write!(formatter, "The file manager did not answer {detail}")
            }
        };
    }
}

/// Lets a failure travel as a standard error value.
impl std::error::Error for ShowError {}

/// The answer one call gives once the system has answered.
pub type Answer = Result<Shown, ShowError>;

/// What:
///     `show_on_this_system` runs this target's selection call on the worker thread.
/// Why:
///     `in_background` takes a named function instead of a closure with no captures.
fn show_on_this_system(
    path: PathBuf,
    token: Option<String>,
) -> Answer {
    return system::show(&path, token.as_deref());
}

/// What:
///     `show_in_file_manager` asks the system to open the folder holding `path` with `path` selected,
///     and returns at once.
///     `activation_token` is the Wayland token that lets the file manager's window come to the front.
///     `answer` runs once on the worker thread when the answer is known.
/// Why:
///     The window must not wait for a file manager that has to start or a bus that stops answering.
///
/// # Errors
/// Only a worker thread that cannot be started comes back here;
/// every other answer goes to `answer`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function showInFileManager(path: string, token: string | null, answer: (result: Answer) => void): void
/// ```
pub fn show_in_file_manager(
    path: &Path,
    activation_token: Option<&str>,
    answer: impl FnOnce(Answer) + Send + 'static,
) -> Result<(), ShowError> {
    return in_background(path, activation_token, answer, show_on_this_system);
}

/// What:
///     `in_background` copies `path` and the token,
///     starts the worker thread that runs `work`,
///     and hands `work`'s answer to `answer` on that thread.
/// Why:
///     the tests run the same worker with a private bus and a recording folder opener in place of the system's.
pub(crate) fn in_background(
    path: &Path,
    activation_token: Option<&str>,
    answer: impl FnOnce(Answer) + Send + 'static,
    work: impl FnOnce(PathBuf, Option<String>) -> Answer + Send + 'static,
) -> Result<(), ShowError> {
    let owned_path: PathBuf = path.to_path_buf();
    let token: Option<String> = activation_token.map(str::to_owned);
    let started = std::thread::Builder::new()
        .name("show-in-file-manager".to_owned())
        .spawn(move || {
            answer(work(owned_path, token));
        });
    return match started {
        Ok(_thread) => Ok(()),
        Err(error) => Err(ShowError::CouldNotStart(format!(
            "no thread could be started: {error}"
        ))),
    };
}
