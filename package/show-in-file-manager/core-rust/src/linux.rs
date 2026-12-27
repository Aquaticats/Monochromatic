//! Linux:
//! the file manager's own selection call,
//! or the portal inside a Flatpak,
//! and the folder alone where neither answers.
//!
//! Outside a Flatpak the crate calls `org.freedesktop.FileManager1.ShowItems` on the session bus.
//! Inside one the sandbox may not call that name,
//! so it asks `org.freedesktop.portal.OpenURI.OpenDirectory` with the file's descriptor
//! and the activation token;
//! xdg-desktop-portal calls the host's `FileManager1.ShowItems` with the host path and falls
//! back to opening the folder when that service is absent.
//! Where the call fails
//! or is missing,
//! `xdg-open` opens the folder as it did before,
//! and the answer says only the folder was opened.
//! A call that times out opens nothing more and answers that the file manager did not answer.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `linux_bus_step.rs`:
//!   the bounded bus step both selection calls share.
//! - `linux_file_manager1.rs`:
//!   the FileManager1 selection call and the address writer.
//! - `linux_portal.rs`:
//!   the portal's OpenDirectory call.
//! - `linux_folder_opener.rs`:
//!   the folder-only `xdg-open` fallback.
//! - `linux.rs`:
//!   the surroundings and the choice between those calls.
//! - `linux_tests.rs`:
//!   the tests of the selection,
//!   portal,
//!   fallback and speed.

/// Imports the borrowed path type.
use std::path::Path;
/// Imports the shared owner of the folder opener.
/// What:
///     `Arc` counts owners of one value across threads.
/// Why:
///     the test's stand-in and the production call both keep a folder opener.
use std::sync::Arc;
/// Imports the length of time.
/// What:
///     `Duration` is a span of time.
/// Why:
///     every bus step is bounded.
use std::time::Duration;

/// Imports the answer types.
use crate::{
    Answer,
    ShowError,
    Shown,
};

/// Imports the bounded bus step both selection calls share.
#[path = "linux_bus_step.rs"]
mod bus_step;
/// Imports the freedesktop FileManager1 selection call.
#[path = "linux_file_manager1.rs"]
mod file_manager1;
/// Imports the folder-only `xdg-open` fallback.
#[path = "linux_folder_opener.rs"]
mod folder_opener;
/// Imports the portal's OpenDirectory call.
#[path = "linux_portal.rs"]
mod portal;

/// What:
///     `Bound` is handed out for the tests that end a step through a gate.
/// Why:
///     the tests choose what ends a bus step while the program uses `STEP_BOUND`.
pub(crate) use bus_step::Bound;
/// What:
///     `Gate` is handed out for the tests that end a bus step themselves.
/// Why:
///     no clock decides when a test's bound runs out.
#[cfg(test)]
pub(crate) use bus_step::Gate;
/// What:
///     `file_address_of` is handed out for the tests of the address writer.
/// Why:
///     the writer lives in `linux_file_manager1.rs` beside the call that sends its answer.
#[cfg(test)]
pub(crate) use file_manager1::file_address_of;
/// What:
///     `open_with_program` is handed out for the tests of the folder opener.
/// Why:
///     the opener lives in `linux_folder_opener.rs` beside the fallback that starts it.
#[cfg(test)]
pub(crate) use folder_opener::open_with_program;
/// What:
///     `opens_with_program_and_waits` is handed out for the test whose gate ends the wait.
/// Why:
///     no clock may decide that test's foreground bound.
#[cfg(test)]
pub(crate) use folder_opener::opens_with_program_and_waits;

/// The longest one bus step may take.
/// Why:
///     a bus that stops answering must not hold the worker thread longer,
///     and starting a file manager from a slow drive takes longer than the player's other bus steps' three seconds.
///     Twenty-five seconds is D-Bus's own default call timeout (the D-Bus specification's message timeout).
///     When it runs out nothing else opens and the answer says the file manager did not answer.
pub const STEP_BOUND: Duration = Duration::from_secs(25);

/// What:
///     `Surroundings` is where one call reaches the session:
///     the bus address,
///     whether this program runs inside a Flatpak,
///     how a folder is opened alone,
///     and the bound on each bus step.
/// Why:
///     the program uses the real ones;
///     the tests give a private bus and a recording stand-in.
pub(crate) struct Surroundings {
    /// The session bus address,
    /// or `None` for the program's own session bus.
    pub(crate) bus: Option<String>,
    /// Whether the Flatpak sandbox hides `org.freedesktop.FileManager1`.
    pub(crate) in_flatpak: bool,
    /// Opens a folder with no file selected,
    /// giving the activation token to the folder opener.
    pub(crate) open_folder: Arc<dyn Fn(&Path, Option<&str>) -> Result<(), String> + Send + Sync>,
    /// What ends one bus step.
    pub(crate) bound: Bound,
}

/// The real surroundings of this program.
impl Surroundings {
    /// What:
    ///     `of_this_session` builds the surroundings the program uses.
    /// Why:
    ///     only `/.flatpak-info` says whether a Flatpak sandbox is around this program.
    pub(crate) fn of_this_session() -> Self {
        return Self {
            bus: None,
            in_flatpak: Path::new("/.flatpak-info").exists(),
            open_folder: Arc::new(folder_opener::open_with_xdg_open),
            bound: Bound::After(STEP_BOUND),
        };
    }
}

/// Why one selection call did not open the file selected.
enum StepFailure {
    /// The time ran out before the file manager answered;
    /// nothing else may open.
    NoAnswer(
        /// How long it waited,
        /// worded as the rest of the sentence.
        String,
    ),
    /// The bus or the service answered with an error;
    /// the folder alone may still open.
    Refused(
        /// What the bus or the service reported.
        String,
    ),
}

/// What:
///     `show` opens `path`'s folder with `path` selected where the system lets it.
/// Why:
///     the public call runs this on its worker thread.
pub(crate) fn show(
    path: &Path,
    activation_token: Option<&str>,
) -> Answer {
    let surroundings = Surroundings::of_this_session();
    return show_in_surroundings(path, activation_token, &surroundings);
}

/// What:
///     `show_in_surroundings` is `show` with the session and folder opener named.
/// Why:
///     the tests play FileManager1 and the portal on a private bus and must not start a file manager.
pub(crate) fn show_in_surroundings(
    path: &Path,
    activation_token: Option<&str>,
    surroundings: &Surroundings,
) -> Answer {
    let Some(parent) = path.parent() else {
        return Err(ShowError::NoFolder(path.to_path_buf()));
    };
    let bus: Option<&str> = surroundings.bus.as_deref();
    let bound: &Bound = &surroundings.bound;
    let failure: Option<StepFailure> = if surroundings.in_flatpak {
        portal::open_directory_through_portal(path, activation_token, bus, bound).err()
    } else {
        file_manager1::announce_selected_item(path, activation_token, bus, bound).err()
    };
    match failure {
        None => return Ok(Shown::Selected),
        Some(StepFailure::NoAnswer(detail)) => return Err(ShowError::NoAnswer(detail)),
        Some(StepFailure::Refused(reason)) => {
            tracing::debug!(%reason, "the selection call failed; opening the folder instead");
        }
    }
    return match (surroundings.open_folder)(parent, activation_token) {
        Ok(()) => Ok(Shown::FolderOpened),
        Err(detail) => Err(ShowError::CouldNotStart(detail)),
    };
}

/// Tests of Linux selection,
/// portal,
/// fallback and speed,
/// with a private bus and stand-ins,
/// in the sidecar file `linux_tests.rs`.
#[cfg(test)]
#[path = "linux_tests.rs"]
mod tests;
