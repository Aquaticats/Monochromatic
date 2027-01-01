//! Platform file actions behind the track menu:
//! copy the file name,
//! move to the trash,
//! and restore from the trash for Undo.
//! Showing in the file manager lives in `monochromatic-show-in-file-manager`;
//! the menu keeps that call and its words.
//!
//! What:
//! each function performs one OS action and reports a `FileActionError` on failure.
//! Why:
//! the menu decides which action runs;
//! this module only knows how each OS does it.

/// Imports the formatting traits that render `FileActionError` as text.
use std::fmt;

/// Imports the package that moves a file to the system's trash and back:
/// its record of a trashed file and why a move or a way back failed.
use monochromatic_trash_and_put_back::{
    MoveFailure,
    PutBackFailure,
    Trashed,
};
/// Imports the cut in the middle of a long path or system detail that a message shows.
use music_player::shortened_in_the_middle::{
    SHOWN_DETAIL_MOST_CLUSTERS,
    SHOWN_NAME_MOST_CLUSTERS,
    shortened_in_the_middle,
};
/// Imports each system's word for the trash.
use music_player::system_trash_name::{
    System,
    THIS_SYSTEM,
    trash_name,
};
/// Imports the path types that name the files acted on.
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `FileActionError` is the failure of one file action,
/// with the path or text it concerned.
/// Why:
/// the caller reports the failure as feedback,
/// so each variant carries the detail to show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FileActionError = { kind: "unsupported" | "spawn" | "clipboard" | "trash" | "restore"; detail: string };
/// ```
#[derive(Debug)]
pub enum FileActionError {
    /// The path has no parent folder to open.
    NoParent(
        /// The path that has no parent.
        PathBuf,
    ),
    /// A file manager process could not be started.
    Spawn(
        /// What the system reported.
        String,
    ),
    /// The clipboard could not be written.
    Clipboard(
        /// What the system reported.
        String,
    ),
    /// The file manager did not answer within its bound,
    /// so nothing else was opened either.
    NoAnswer(
        /// How long it waited,
        /// worded as the rest of the sentence.
        String,
    ),
    /// The file could not be moved to the trash;
    /// the text is the whole plain sentence to show.
    Trash(
        /// The whole plain sentence to show.
        String,
    ),
    /// The file could not be restored from the trash;
    /// the text is the whole plain sentence to show.
    Restore(
        /// The whole plain sentence to show.
        String,
    ),
}

/// What:
/// `detail_shown` cuts a line the system wrote down to what a message shows.
/// Why:
/// the line can be any length.
fn detail_shown(detail: &str) -> String {
    return shortened_in_the_middle(detail, SHOWN_DETAIL_MOST_CLUSTERS);
}

/// Text of a `FileActionError`,
/// which is the plain sentence the window shows.
impl fmt::Display for FileActionError {
    /// What:
    /// `fmt` writes the failure in plain words for the feedback message.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // A path and a line the system wrote can be any length; the whole of each is logged where the error is shown.
        return match self {
            Self::NoParent(path) => write!(
                formatter,
                "{} has no folder to open",
                shortened_in_the_middle(&path.display().to_string(), SHOWN_NAME_MOST_CLUSTERS)
            ),
            Self::Spawn(detail) => {
                write!(
                    formatter,
                    "The file manager could not be started: {}",
                    detail_shown(detail)
                )
            }
            Self::Clipboard(detail) => {
                write!(
                    formatter,
                    "The clipboard could not be written: {}",
                    detail_shown(detail)
                )
            }
            Self::NoAnswer(detail) => {
                write!(
                    formatter,
                    "The file manager did not answer {}",
                    detail_shown(detail)
                )
            }
            Self::Trash(sentence) | Self::Restore(sentence) => formatter.write_str(sentence),
        };
    }
}

/// Lets `FileActionError` travel as a standard error value.
impl std::error::Error for FileActionError {}

/// What:
/// Clones a reference to this thread's Slint context so it can outlive the callback that reached it.
/// Why:
/// `with_existing_context` hands its callback a borrowed context only,
/// and returning the clone lets `copy_text` write the clipboard outside any closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const existingContextClone = (context: SlintContext): SlintContext => context.clone();
/// ```
fn existing_context_clone(
    context: &i_slint_core::context::SlintContext
) -> i_slint_core::context::SlintContext {
    return context.clone();
}

/// What:
/// `copy_text` writes `text` to the system clipboard.
/// Why:
/// Copy filename puts the file name on the clipboard,
/// and a failed write must be reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function copyText(text: string): Promise<void> { await navigator.clipboard.writeText(text); }
/// ```
pub fn copy_text(text: &str) -> Result<(), FileActionError> {
    #[cfg(target_os = "linux")]
    {
        // What:     `with_existing_context` lends the running Slint context without creating a platform, and
        //           `platform().set_clipboard_text` writes through the winit backend's own clipboard.
        // Why:      On Wayland the window's event loop already owns the `wl_data_device` clipboard, which works inside
        //           a sandbox too, unlike a separate clipboard-manager connection (doc/decision/no-x11.md).
        // Gotcha:   `set_clipboard_text` answers nothing; the backend drops a write error itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // withExistingContext((context) => {
        //   context.platform.setClipboardText(text, Clipboard.DefaultClipboard);
        // });
        // ```
        // What:     `context` is a clone of the running Slint context, or the error saying no platform exists.
        // Why:      cloning it here lets the clipboard write happen outside the callback, with `text` in hand.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const context = withExistingContext(existingContextClone);
        // ```
        let context = match i_slint_core::context::with_existing_context(existing_context_clone) {
            Ok(context) => context,
            // `Err` means no Slint platform was installed, so there was no window clipboard to write to.
            Err(error) => return Err(FileActionError::Clipboard(error.to_string())),
        };
        // What:     `Clipboard::DefaultClipboard` names the ordinary clipboard that Ctrl+C and Ctrl+V use.
        // Why:      Copy filename copies plain text there, not to a selection clipboard.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // context.platform.setClipboardText(text, Clipboard.DefaultClipboard);
        // ```
        context
            .platform()
            .set_clipboard_text(text, i_slint_core::platform::Clipboard::DefaultClipboard);
        // What:     `Ok(())` reports that the write request was handed over;
        //           the backend drops a write error itself.
        // Why:      Copy filename still shows its confirmation on this path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }
    #[cfg(not(target_os = "linux"))]
    {
        let mut clipboard = match arboard::Clipboard::new() {
            Ok(clipboard) => clipboard,
            Err(error) => return Err(FileActionError::Clipboard(error.to_string())),
        };
        return match clipboard.set_text(text) {
            Ok(()) => Ok(()),
            Err(error) => Err(FileActionError::Clipboard(error.to_string())),
        };
    }
}

/// What:
/// `name_shown` is the file name of `path`,
/// cut in the middle when long.
/// Why:
/// the message keeps the end of its sentence;
/// the log lines carry the whole path.
fn name_shown(path: &Path) -> String {
    let full_name: String = match path.file_name() {
        Some(file) => file.to_string_lossy().into_owned(),
        None => path.display().to_string(),
    };
    return shortened_in_the_middle(&full_name, SHOWN_NAME_MOST_CLUSTERS);
}

/// What:
/// `move_sentence` words why a file was not moved to the trash.
/// Why:
/// a person reads it,
/// so the system's own words stay in the log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moveSentence(name: string, failure: MoveFailure): string;
/// ```
pub(crate) fn move_sentence(
    system: System,
    name: &str,
    failure: &MoveFailure,
) -> String {
    let trash = trash_name(system);
    return match failure {
        MoveFailure::Gone => format!("{name} is not there any more, so nothing was moved."),
        MoveFailure::NotAllowed => format!(
            "{name} could not be moved to the {trash}: its folder or drive may not be changed."
        ),
        MoveFailure::NoTrash => {
            format!("{name} was not deleted: its drive has no {trash} the player can use.")
        }
        MoveFailure::TrashFull => {
            format!("{name} could not be moved to the {trash}: there is no room left for it.")
        }
        MoveFailure::ChosenFolder => format!(
            "{name} could not be moved to the {trash}: this system does not tell the player where the folder you chose is. Move the song in the file manager, or keep your songs in the Music folder and open that."
        ),
        MoveFailure::Other(_) => format!("{name} could not be moved to the {trash}."),
    };
}

/// What:
/// `put_back_sentence` words why Undo left the file in the trash.
/// Why:
/// a person reads it,
/// and a taken name is something they can act on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function putBackSentence(name: string, failure: PutBackFailure): string;
/// ```
fn put_back_sentence(
    system: System,
    name: &str,
    failure: &PutBackFailure,
) -> String {
    let trash = trash_name(system);
    return match failure {
        PutBackFailure::NameTaken => {
            format!("{name} stays in the {trash}: another file now has its name.")
        }
        PutBackFailure::NotInTrash => {
            format!("{name} is not in the {trash} any more, so it could not be put back.")
        }
        PutBackFailure::TrashUnreadable => {
            format!("{name} could not be put back: the {trash} could not be read.")
        }
        PutBackFailure::NotAllowed => {
            format!("{name} stays in the {trash}: its folder or drive may not be changed.")
        }
        PutBackFailure::PlaceUnknown | PutBackFailure::Other(_) => {
            format!("{name} could not be put back from the {trash}.")
        }
    };
}

/// What:
/// `move_to_trash` moves `path` to the OS trash and remembers how to put it back.
/// Why:
/// D8 deletes immediately and offers Undo,
/// so the trash is the recoverable place for the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moveToTrash(path: string): boolean { ... };
/// ```
pub fn move_to_trash(path: &Path) -> Result<bool, FileActionError> {
    let trashed = match monochromatic_trash_and_put_back::move_to_trash(path) {
        Ok(trashed) => trashed,
        Err(failure) => {
            tracing::warn!(path = %path.display(), %failure, "the file was not moved to the trash");
            return Err(FileActionError::Trash(move_sentence(
                THIS_SYSTEM,
                &name_shown(path),
                &failure,
            )));
        }
    };
    return Ok(record_moved(path, trashed));
}

/// What:
/// `move_broke_off` is the failure for a move to the trash that ended without an answer.
/// Why:
/// the trash thread words it like any other move that did not work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const moveBrokeOff = (path: string): FileActionError => ...;
/// ```
pub(crate) fn move_broke_off(path: &Path) -> FileActionError {
    // `MoveFailure::Other` is "a failure with no case of its own"; `String::new()` is the empty text it carries.
    let failure = MoveFailure::Other(String::new());
    return FileActionError::Trash(move_sentence(THIS_SYSTEM, &name_shown(path), &failure));
}

/// What:
/// `put_back_broke_off` is the same for an Undo.
/// Why:
/// see `move_broke_off`.
pub(crate) fn put_back_broke_off(path: &Path) -> FileActionError {
    // The same two steps with the way back's words.
    let failure = PutBackFailure::Other(String::new());
    return FileActionError::Restore(put_back_sentence(THIS_SYSTEM, &name_shown(path), &failure));
}

/// What:
/// `record_moved` remembers a move that worked and says whether Undo can be offered for it.
/// Why:
/// macOS can move a file without saying where to,
/// and a message must not offer an Undo that cannot work.
pub(crate) fn record_moved(
    path: &Path,
    trashed: Trashed,
) -> bool {
    let way_back = trashed.can_put_back();
    remember_trashed(path, Some(trashed));
    return way_back;
}

/// What:
/// `remember_trashed` records that this player just moved `path` to the trash,
/// with what Undo needs.
/// Why:
/// see `was_just_trashed` and `restore_from_trash`;
/// kept apart from the trash call so a test can record a path without touching the real trash.
fn remember_trashed(
    path: &Path,
    trashed_file: Option<Trashed>,
) {
    let mut trashed = music_player::mutex_poison_recovery::lock_recovering_from_poison(&TRASHED);
    trashed.push((path.to_path_buf(), std::time::Instant::now(), trashed_file));
}

/// How long a trashed path counts as "just trashed".
const JUST_TRASHED: std::time::Duration = std::time::Duration::from_secs(15);

/// Paths moved to the trash by this player,
/// when,
/// and what puts each back.
static TRASHED: std::sync::Mutex<Vec<(PathBuf, std::time::Instant, Option<Trashed>)>> =
    std::sync::Mutex::new(Vec::new());

/// What:
/// `was_just_trashed` tells whether this player moved `path` to the trash in the last few seconds.
/// Why:
/// the rescan then reports the file as gone,
/// and the trash message already explains it;
/// a second message about the same file would be noise.
pub fn was_just_trashed(path: &Path) -> bool {
    let trashed = music_player::mutex_poison_recovery::lock_recovering_from_poison(&TRASHED);
    for (trashed_path, when, _trashed_file) in trashed.iter() {
        if trashed_path == path && when.elapsed() < JUST_TRASHED {
            return true;
        }
    }
    return false;
}

/// What:
/// `last_trashed` copies out what puts back the latest file trashed from `path`.
/// Why:
/// the list is not held while the system moves the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lastTrashed = (path: string) => list.findLast(([from]) => from === path)?.[2];
/// ```
fn last_trashed(path: &Path) -> Option<Trashed> {
    let trashed = music_player::mutex_poison_recovery::lock_recovering_from_poison(&TRASHED);
    for (trashed_path, _when, trashed_file) in trashed.iter().rev() {
        if trashed_path == path {
            return trashed_file.clone();
        }
    }
    return None;
}

/// What:
/// `restore_from_trash` puts the file this player last trashed from `path` back where it was
/// and answers the path where the file lies now.
/// Why:
/// Undo of Move to trash restores the file from the OS trash,
/// so nothing is copied or re-created,
/// and a file that has taken the name is left alone;
/// the answer lets the player choose the row the restored file has now.
pub fn restore_from_trash(path: &Path) -> Result<PathBuf, FileActionError> {
    let Some(trashed_file) = last_trashed(path) else {
        return Err(FileActionError::Restore(put_back_sentence(
            THIS_SYSTEM,
            &name_shown(path),
            &PutBackFailure::NotInTrash,
        )));
    };
    return match monochromatic_trash_and_put_back::put_back(&trashed_file) {
        Ok(()) => Ok(trashed_file.original().to_path_buf()),
        Err(failure) => {
            tracing::warn!(path = %path.display(), %failure, "the file was not put back from the trash");
            Err(FileActionError::Restore(put_back_sentence(
                THIS_SYSTEM,
                &name_shown(path),
                &failure,
            )))
        }
    };
}

/// Unit tests of `ui_files`,
/// in the sidecar file `ui_files_tests.rs`.
/// Role of the module:
/// platform file actions behind the track menu:
/// show in the file manager,
/// copy the file name,
/// move to the trash,
/// and restore from the trash for Undo.
#[cfg(test)]
#[path = "ui_files_tests.rs"]
mod tests;
