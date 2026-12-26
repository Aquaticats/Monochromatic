//! Whether a folder chooser can open at all,
//! and what to tell the user when none can.
//!
//! What:
//! `no_chooser_can_open` is true on Linux when neither the desktop portal nor `zenity` is available,
//! the two ways the file dialog library opens a chooser there;
//! `NO_DIALOG_MESSAGE` says how to proceed,
//! and `resolve_on_path` finds the program to run.
//! Why:
//! with neither,
//! `Open folder` did nothing and said nothing (the polish review finding PB5),
//! because the library returns the same empty answer for "cancelled" and "no chooser exists".
//! `src/folder_chooser.rs` runs the chooser with these facts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const missing = !(portalAvailable() || executableOnPath("zenity", process.env.PATH));
//! ```

/// Imports the operating-system string type that the program name search compares.
use std::ffi::OsStr;
/// Imports the permission-bit accessor that the Unix executable search reads.
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
/// Imports the path type that joins a program name onto each search directory.
use std::path::PathBuf;

/// What:
///      `pub const ZENITY: &str`.
///  The folder chooser program on Linux.
/// Why:
///       The program search,
/// the message and the chooser runner all name the same program,
/// so they cannot drift apart.
pub const ZENITY: &str = "zenity";

/// What:
///      `pub const NO_DIALOG_REMEDY: &str`.
///  The closing sentence of every message about a chooser that will not open.
/// Why:
///       Both the missing-chooser message and the failed-chooser message end with the two ways forward,
/// and a test holds the longer message's ending to this text.
pub const NO_DIALOG_REMEDY: &str =
    "Install zenity, or start the player with a folder: music-player /path/to/music";

/// What:
///      `pub const NO_DIALOG_MESSAGE: &str`.
///  The message shown when no folder chooser is available.
/// Why:
///       Plain words,
/// the cause,
/// and both ways forward:
/// install a chooser,
/// or start the player with the folder (the command line accepts a folder,
/// D95's launch path).
pub const NO_DIALOG_MESSAGE: &str = "This computer has no folder chooser for the player to open. Install zenity, or start the player with a folder: music-player /path/to/music";

/// What:
/// `is_executable_file` tells whether `path` is a regular file the shell could start.
/// Why:
/// the shell ignores a file without the executable bit,
/// so a non-executable `zenity` is skipped,
/// and a later working one or no chooser is still reported.
#[cfg(unix)]
fn is_executable_file(path: &std::path::Path) -> bool {
    return match std::fs::metadata(path) {
        Ok(metadata) => {
            let mode: u32 = metadata.permissions().mode();
            metadata.is_file() && mode & 0o111 != 0
        }
        Err(_error) => false,
    };
}

/// What:
/// `is_executable_file` is `Path::is_file` where there is no executable bit.
/// Why:
/// Windows program lookup has no mode bits to test.
#[cfg(not(unix))]
fn is_executable_file(path: &std::path::Path) -> bool {
    return path.is_file();
}

/// What:
///      `pub fn executable_on_path(program: &str, path_variable: &OsStr) -> bool`.
///  Whether an executable file called `program` exists in any folder listed in `path_variable`.
/// Why:
///       The same search the shell does,
/// written out so it can be tested with a disposable folder list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const executableOnPath = (program: string, pathVariable: string) => pathVariable.split(delimiter).some((dir) => isExecutable(join(dir, program)));
/// ```
pub fn executable_on_path(
    program: &str,
    path_variable: &OsStr,
) -> bool {
    return resolve_on_path(program, path_variable).is_some();
}

/// What:
///      `pub fn resolve_on_path(program: &str, path_variable: &OsStr) -> Option<PathBuf>`.
///  The first executable file called `program` in the folders listed in `path_variable`,
///  as an absolute path;
///  nothing when no folder holds one.
/// Why:
///       Running the found path instead of the bare name starts exactly the program the search found,
///  even when the process's own `PATH` names another one;
///  a test can then give a disposable folder list and be sure only its stub runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const resolveOnPath = (program: string, pathVariable: string) => pathVariable.split(delimiter).map((dir) => join(dir, program)).find((file) => isExecutable(file));
/// ```
pub fn resolve_on_path(
    program: &str,
    path_variable: &OsStr,
) -> Option<PathBuf> {
    for directory in std::env::split_paths(path_variable) {
        let candidate: PathBuf = directory.join(program);
        if is_executable_file(&candidate) {
            return Some(candidate);
        }
    }
    return None;
}

/// What:
/// Well-known bus name of the desktop portal,
/// which a folder chooser needs on Linux.
/// Why:
/// the owner query,
/// the activation query and their tests name the same service.
#[cfg(target_os = "linux")]
const PORTAL: &str = "org.freedesktop.portal.Desktop";

/// What:
/// `portal_available_from` decides whether the portal may be available from two probe answers.
/// Why:
/// an unanswered query must count as "may exist",
/// so the missing-chooser message appears only
/// when the probes positively say there is nothing.
#[cfg(target_os = "linux")]
fn portal_available_from(
    owned: Result<bool, ()>,
    activatable: Option<Result<Vec<String>, ()>>,
) -> bool {
    return match owned {
        Ok(true) => true,
        Err(()) => true,
        Ok(false) => match activatable {
            Some(Ok(names)) => {
                let mut found = false;
                for name in names {
                    if name == PORTAL {
                        found = true;
                        break;
                    }
                }
                found
            }
            _ => true,
        },
    };
}

/// What:
/// `query_portal_activatable_names` asks the session bus which services it can start.
/// Why:
/// a portal absent as an owner may still be activatable,
/// and a failed query is logged and kept apart from a positive absence.
#[cfg(target_os = "linux")]
fn query_portal_activatable_names(connection: &zbus::Connection) -> Result<Vec<String>, ()> {
    let bus = match crate::dbus_step_bound::step(zbus::fdo::DBusProxy::new(connection)) {
        Ok(bus) => bus,
        Err(error) => {
            tracing::debug!(%error, "the session bus proxy could not be made; the portal may exist");
            return Err(());
        }
    };
    return match crate::dbus_step_bound::step(async {
        return Ok(bus.list_activatable_names().await?);
    }) {
        Ok(names) => {
            let mut names_text: Vec<String> = Vec::new();
            for name in names {
                names_text.push(name.as_str().to_string());
            }
            Ok(names_text)
        }
        Err(error) => {
            tracing::debug!(%error, "the portal activation query failed; the portal may exist");
            Err(())
        }
    };
}

/// What:
///      `fn portal_is_available() -> bool` (Linux).
///  Whether the desktop portal service is running or can be started by the session bus.
/// Why:
///       The portal is the first way the dialog library tries.
/// The bus is only read;
/// no portal call is made.
/// An unanswered query counts as may exist,
/// so the person is not told to install zenity for nothing.
#[cfg(target_os = "linux")]
pub(crate) fn portal_is_available() -> bool {
    let connection = match crate::dbus_step_bound::connect(
        zbus::connection::Builder::session(),
        crate::dbus_step_bound::DBUS_STEP_BOUND,
    ) {
        Ok(connection) => connection,
        Err(error) => {
            tracing::debug!(%error, "no session bus, so no desktop portal");
            return false;
        }
    };
    let owned: Result<bool, ()> =
        match monochromatic_desktop_notification::linux::freedesktop::has_owner(&connection, PORTAL)
        {
            Ok(owned) => Ok(owned),
            Err(error) => {
                tracing::debug!(%error, "the portal owner query failed; the portal may exist");
                Err(())
            }
        };
    let activatable: Option<Result<Vec<String>, ()>> = if matches!(owned, Ok(false)) {
        Some(query_portal_activatable_names(&connection))
    } else {
        None
    };
    return portal_available_from(owned, activatable);
}

/// What:
///      `pub fn no_chooser_can_open(zenity: bool, portal: bool) -> bool`.
///  True when neither `zenity` nor the desktop portal can open a folder chooser.
/// Why:
///       The decision is separate from the probing of the computer so a test can give it every combination.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noChooserCanOpen = (zenity: boolean, portal: boolean) => !zenity && !portal;
/// ```
pub fn no_chooser_can_open(
    zenity: bool,
    portal: bool,
) -> bool {
    return !zenity && !portal;
}

/// Unit tests of `dialog_backend`,
/// in the sidecar file `dialog_backend_tests.rs`.
/// Role of the module:
/// whether a folder chooser can open at all,
/// and what to tell the user when none can.
#[cfg(test)]
#[path = "dialog_backend_tests.rs"]
mod tests;
