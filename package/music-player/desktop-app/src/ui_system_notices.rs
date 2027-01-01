//! The window's side of the messages that came about by themselves (D148):
//! it words them,
//! keeps the lasting states in the window's model,
//! and reports them to the notifier,
//! which alone decides what is posted and taken back.
//!
//! Nothing here draws anything.
//! `main.rs` installs where the reports go;
//! a window test installs a recorder instead.

/// What:
///     `RefCell` is a box whose content can be changed through a shared reference,
///     checked while running.
/// Why:
///     The installed receiver is set after the thread's storage exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a `let` variable.
/// ```
use std::cell::RefCell;
/// What:
///     `Path` is a borrowed filesystem path.
/// Why:
///     The removed file is named in its message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings.
/// ```
use std::path::Path;

/// What:
///     The notifier's vocabulary:
///     the lasting states and the words of one notification.
/// Why:
///     The reports are made of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { LastingState, NotificationWords } from './state_and_event_notification';
/// ```
use music_player::state_and_event_notification::{
    LastingState,
    NotificationWords,
};
/// What:
///     `truepeak_core` is the player's own library shared with Android;
///     its keyring rules decide what holds.
/// Why:
///     The keyring states come from its decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KeystoreNotice, KeystoreNoticeDecision } from 'truepeak-core';
/// ```
use truepeak_core::{
    KeystoreNotice,
    KeystoreNoticeDecision,
};

/// What:
///     The generated window type.
/// Why:
///     The lasting states are kept in its model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AppWindow } from './ui';
/// ```
use crate::AppWindow;

/// What:
///     `Report` is one thing to tell the notifier;
///     an `enum` with data is TS's tagged union.
/// Why:
///     The window tests read what would have been posted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Report = { began: [LastingState, NotificationWords] } | { ended: LastingState } | { happened: NotificationWords };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Report {
    /// A lasting state holds.
    Began(
        /// The state.
        LastingState,
        /// What its notification says.
        NotificationWords,
    ),
    /// A lasting state is over.
    Ended(
        /// The state.
        LastingState,
    ),
    /// Something happened once.
    Happened(
        /// What its notification says.
        NotificationWords,
    ),
}

thread_local! {
    /// What:
    ///     The receiver of the reports,
    ///     one per UI thread;
    ///     `Box<dyn Fn(Report)>` is an owned function.
    ///     `Box::leak` keeps the cell for the rest of the program.
    /// Why:
    ///     The window's handlers have no notifier in their arguments.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// let receive: ((report: Report) => void) | undefined;
    /// ```
    static RECEIVER: &'static RefCell<Option<Box<dyn Fn(Report)>>> = Box::leak(Box::new(RefCell::new(None)));
}

/// Keep the reports of this thread in a list,
/// in place of a notifier.
#[cfg(test)]
pub(crate) fn record() -> std::rc::Rc<RefCell<Vec<Report>>> {
    let kept = std::rc::Rc::new(RefCell::new(Vec::new()));
    let written = std::rc::Rc::clone(&kept);
    install(move |report| written.borrow_mut().push(report));
    return kept;
}

/// Send the reports of this thread to `receive`.
pub(crate) fn install(receive: impl Fn(Report) + 'static) {
    // `.with(Clone::clone)` takes the reference out of the thread's storage.
    let cell = RECEIVER.with(Clone::clone);
    // `Some(Box::new(...))` stores the function.
    *cell.borrow_mut() = Some(Box::new(receive));
}

/// Hand `report` to the installed receiver,
/// if there is one.
fn send(report: Report) {
    let cell = RECEIVER.with(Clone::clone);
    // `if let Some(...)` runs only when a receiver is installed.
    if let Some(receive) = cell.borrow().as_ref() {
        receive(report);
    }
}

/// Words with no button.
fn words(
    // `impl Into<String>` accepts a `String` or a borrowed text.
    title: impl Into<String>,
    body: impl Into<String>,
) -> NotificationWords {
    return NotificationWords {
        // `.into()` makes the owned `String`.
        title: title.into(),
        body: body.into(),
        unlock: false,
    };
}

/// The open folder or its drive went away by itself:
/// the desktop is told once,
/// until it is back.
/// Nothing in the player was pressed for it,
/// and it cannot tell a pulled drive from a lost share,
/// so it counts as what came about by itself (D148).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderGone = (name: string): void => { send({ began: [...] }); };
/// ```
pub(crate) fn folder_gone(name: &str) {
    send(Report::Began(
        LastingState::FolderNotThere,
        // `format!` puts the name into the words of the pane at a start.
        // PROPOSED words for the title: "Folder not there".
        words(
            "Folder not there",
            format!(
                "{} It opens by itself when its drive is back.",
                crate::ui_notices::folder_away_message(name)
            ),
        ),
    ));
}

/// The system refused to watch the open folder:
/// the desktop is told once,
/// until a later walk finds the watch standing or another folder is opened.
/// Nothing in the player was pressed for it,
/// so it counts as what came about by itself (D148).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderNotWatched = (name: string): void => { send({ began: [...] }); };
/// ```
pub(crate) fn folder_not_watched(name: &str) {
    send(Report::Began(
        LastingState::FolderWatchRefused,
        words(
            // PROPOSED words, written by Claude.
            "New songs may not appear right away",
            crate::ui_notices::folder_not_watched_message(name),
        ),
    ));
}

/// A walk found the folder's watch standing:
/// the lasting notification goes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderWatchedAgain = (): void => { send({ ended: 'folderWatchRefused' }); };
/// ```
pub(crate) fn folder_watched_again() {
    send(Report::Ended(LastingState::FolderWatchRefused));
}

/// The folder is back,
/// or another one is being opened:
/// the line and the notification go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderBack = (app: AppWindow): void => { app.folderMissing = false; send({ ended: 'folderNotThere' }); };
/// ```
pub(crate) fn folder_back(app: &AppWindow) {
    app.set_folder_missing(false);
    send(Report::Ended(LastingState::FolderNotThere));
}

/// What:
///     `no_sound_output` records the state in the window's model and reports it.
/// Why:
///     It lasts until an output is open again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noSoundOutput = (app: AppWindow): void => { app.soundOutputMissing = true; send({ began: [...] }); };
/// ```
pub(crate) fn no_sound_output(app: &AppWindow) {
    app.set_sound_output_missing(true);
    send(Report::Began(
        LastingState::NoSoundOutput,
        words(
            "No sound output",
            crate::ui_notices::audio_unavailable_message(),
        ),
    ));
}

/// The output was taken away:
/// the line under the title says so at once,
/// and nothing is posted yet.
pub(crate) fn sound_output_lost(app: &AppWindow) {
    app.set_sound_output_missing(true);
}

/// An output is open:
/// the line goes and the notification is withdrawn.
pub(crate) fn sound_output_back(app: &AppWindow) {
    app.set_sound_output_missing(false);
    send(Report::Ended(LastingState::NoSoundOutput));
}

/// Report that the selected track's file left the folder.
pub(crate) fn file_removed(
    path: &Path,
    was_playing: bool,
) {
    send(Report::Happened(words(
        "Track removed",
        crate::ui_notices::file_gone_message(path, was_playing),
    )));
}

/// What:
///     `keystore_decision` turns the keyring rules' decision into states and events.
///     `store_open` says whether a secret opened the cache.
/// Why:
///     The rules take their waiting notice down when another folder opens and put it up two seconds later;
///     the keyring is still closed then,
///     so the state holds on and a dismissed notification stays away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keystoreDecision = (app, old, next, storeOpen): void => ...;
/// ```
pub(crate) fn keystore_decision(
    app: &AppWindow,
    old: KeystoreNoticeDecision,
    next: KeystoreNoticeDecision,
    store_open: bool,
) {
    let held = app.get_keyring_waiting();
    let waiting = next.waiting_for_keyring || (held && !store_open);
    if waiting != held {
        app.set_keyring_waiting(waiting);
        // The sentence also stands in Settings, with Unlock, for as long as the state holds.
        let line = crate::keystore_notices_model::notice_text(KeystoreNotice::WaitingForKeyring);
        // `if ... { a } else { b }` picks the value; `.as_str().into()` makes Slint's text type.
        app.set_keyring_waiting_line(if waiting {
            line.as_str().into()
        } else {
            "".into()
        });
        if waiting {
            // `let mut` because the button is switched on below.
            let mut said = words(
                format!(
                    "True peaks are waiting for your {}",
                    crate::keystore_notices_model::keystore_word()
                ),
                "",
            );
            said.unlock = true;
            send(Report::Began(LastingState::KeyringWaiting, said));
        } else {
            send(Report::Ended(LastingState::KeyringWaiting));
        }
    }
    if next.measuring_again != old.measuring_again {
        if next.measuring_again {
            send(Report::Began(
                LastingState::MeasuringAgain,
                words(
                    "Measuring again",
                    format!(
                        "Your {} isn't answering, so earlier results can't be read yet",
                        crate::keystore_notices_model::keystore_word()
                    ),
                ),
            ));
        } else {
            send(Report::Ended(LastingState::MeasuringAgain));
        }
    }
    if next.last_track_not_reopened && !old.last_track_not_reopened {
        send(Report::Happened(words(
            crate::keystore_notices_model::notice_text(KeystoreNotice::LastTrackNotReopened),
            "",
        )));
    }
}

/// Tests of how each message is sorted,
/// in `ui_system_notices_tests.rs`.
#[cfg(test)]
#[path = "ui_system_notices_tests.rs"]
mod tests;
