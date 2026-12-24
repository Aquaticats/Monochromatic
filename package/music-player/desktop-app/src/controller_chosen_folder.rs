//! The folder a person chose,
//! written into the session as soon as it is opened inside a Flatpak.
//!
//! The session otherwise learns of a folder when the player quits or when a place in it is kept.
//! A folder chosen in the system's dialog is reached inside a Flatpak only through the path the dialog gave,
//! so a player that is ended before either (the computer restarting,
//! say) would open the Music folder again.

/// What:
///     `Path` is a borrowed file path.
/// Why:
///     The chosen folder is only read here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;

/// What:
///     `Controller` is the player's state on the engine thread.
/// Why:
///     The method below is added to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Controller } from './controller';
/// ```
use crate::controller::Controller;

/// What:
///     `Session` is the record saved for the next start.
/// Why:
///     The chosen folder goes into it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Session } from './session';
/// ```
use crate::session::Session;

/// What:
///     `fn session_naming_the_folder(stored: Session, root: &Path) -> Option<Session>` gives the session to save,
///     or `None` when the saved one names this folder already.
///     `&Path` is a borrowed file path,
///     the sibling of the owned `PathBuf`.
/// Why:
///     A track and a position belong to the folder they were saved with,
///     so another folder starts without them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sessionNamingTheFolder = (stored: Session, root: string): Session | undefined =>
///   stored.sourceRoot === root ? undefined : { ...stored, sourceRoot: root, selected: undefined, position: 0 };
/// ```
fn session_naming_the_folder(stored: Session, root: &Path) -> Option<Session> {
    // What:     `as_deref` lends the stored `PathBuf` as `&Path`; `Some(root)` wraps ours to compare like with like.
    // Why:      Nothing has to be written for the folder already named.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (stored.sourceRoot === root) return undefined;
    // ```
    if stored.source_root.as_deref() == Some(root) {
        return None;
    }
    // What:     `mut` lets the copy be changed; `to_path_buf` makes an owned path from the borrowed one.
    // Why:      The rest of the session (volume, settings) stays as it was.
    // In TS you'd write (pseudocode):
    // ```ts
    // return { ...stored, sourceRoot: root, selected: undefined, selectedSealed: undefined, position: 0 };
    // ```
    let mut next: Session = stored;
    next.source_root = Some(root.to_path_buf());
    next.selected = None;
    next.selected_sealed = None;
    next.position_secs = 0.0;
    next.position_written_at_nanos = None;
    return Some(next);
}

/// What:
///     `impl Controller` adds one method to the controller,
///     from a file of its own.
/// Why:
///     The controller's own file is long already.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Controller { keepAChosenFolder(root: string, inFlatpak: boolean): void {} }
/// ```
impl Controller {
    /// What:
    ///     `pub(crate) fn keep_a_chosen_folder(&self, root: &Path, in_flatpak: bool)` saves the folder just opened.
    ///     `&self` borrows the controller without changing it.
    /// Why:
    ///     Outside a Flatpak nothing is written here:
    ///     `in_flatpak` is then false.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// keepAChosenFolder(root: string, inFlatpak: boolean): void
    /// ```
    pub(crate) fn keep_a_chosen_folder(&self, root: &Path, in_flatpak: bool) {
        if !in_flatpak {
            return;
        }
        // What:     `let ... else` takes the value out of the `Option` or leaves the function.
        // Why:      The folder may be saved already.
        // In TS you'd write (pseudocode):
        // ```ts
        // const next = sessionNamingTheFolder(Session.load(), root); if (!next) return;
        // ```
        let Some(next) = session_naming_the_folder(Session::load(), root) else {
            return;
        };
        // What:     `if let Err(error)` runs the block only when saving failed.
        // Why:      The folder is open either way; the failure is told in the log.
        // In TS you'd write (pseudocode):
        // ```ts
        // try { next.save(); } catch (error) { log.warn(error); }
        // ```
        if let Err(error) = next.save() {
            tracing::warn!(?error, "the chosen folder was not saved; a restart may open the previous one");
        }
    }
}

/// Tests of what is saved for a chosen folder.
#[cfg(test)]
#[path = "controller_chosen_folder_tests.rs"]
mod tests;
