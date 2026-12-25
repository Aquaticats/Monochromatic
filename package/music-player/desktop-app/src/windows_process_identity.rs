//! The player tells Windows which program it is,
//! first thing in a run.
//!
//! Without this Windows lists the player's media controls under the program's file name,
//! has no display name for that,
//! and the panel says "Unknown app".
//! With it the entry is listed under the same id as the player's notifications,
//! whose registry key holds the player's name and icon.
//! The call itself stores nothing (D160).
//! Compiled on Windows only.

/// What:
///     `HSTRING` is the text type Windows calls take:
///     UTF-16,
///     owned.
/// Why:
///     The id is a Rust text and has to be handed over as a Windows one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a JS string already is UTF-16.
/// ```
use windows::core::HSTRING;

/// What:
///     The Windows function that gives this process its Application User Model ID.
/// Why:
///     It is what Windows groups and names a program by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetCurrentProcessExplicitAppUserModelID } from 'shell32';
/// ```
use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;

/// What:
///     `name_this_process` sets the process's id to `identity::WINDOWS_APP_USER_MODEL_ID`.
///     `pub fn` is called by the program's `main`;
///     `unsafe { ... }` is Rust's mark for a call into
///     Windows that the compiler cannot check.
///     A failure is logged and the player goes on,
///     only nameless in the panel.
/// Why:
///     It has to happen before the window exists,
///     so `main` calls it before it makes one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nameThisProcess(): void { try { setAppUserModelId(ID); } catch (error) { warn(error); } }
/// ```
pub fn name_this_process() {
    let id = HSTRING::from(crate::identity::WINDOWS_APP_USER_MODEL_ID);
    // SAFETY: the text is a live, terminated UTF-16 string for the whole call, which copies it.
    match unsafe { SetCurrentProcessExplicitAppUserModelID(&id) } {
        Ok(()) => tracing::debug!("the process is named for Windows"),
        Err(error) => tracing::warn!(error = %error, "Windows did not take the process's id"),
    }
}

/// The tests of this module.
#[cfg(test)]
#[path = "windows_process_identity_tests.rs"]
mod tests;
