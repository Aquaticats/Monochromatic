//! Controller restore answers:
//! the keystore and lock replies,
//! the first-album listing notice,
//! and the last-track notice they settle.

/// Import the owned path type used by the answer handlers.
/// What:
///     `PathBuf` is an owned file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     the selected song path arrives owned on the event channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;

/// Import the engine-to-window message enum these methods emit.
/// What:
///     `Update` is one message the controller sends to the window.
/// Why:
///     the settled notice is sent as `Update::KeystoreEvent`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Update } from "./command";
/// ```
use crate::command::Update;

/// Import the shared keystore notice event type these methods emit.
/// What:
///     `KeystoreNoticeEvent` is `truepeak_core`'s description of one notice fact.
/// Why:
///     the last-track notice and the first-album notice are values of that type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KeystoreNoticeEvent } from "truepeak-core";
/// ```
use truepeak_core::KeystoreNoticeEvent;

/// Import the controller state struct these methods extend.
/// What:
///     `Controller` owns the restore run and the queue.
/// Why:
///     the answer handlers read that state and change the restore run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Controller } from "./controller";
/// ```
use crate::controller::Controller;

/// Restore answer methods added to `Controller`.
impl Controller {
    /// Reports the first album folder the restore walk listed to the notice decision.
    /// What:
    ///     `on_restore_first_album_listed` settles the last-track notice when the event belongs to the active restore,
    ///     or leaves that to the keystore's answer.
    /// Why:
    ///     the last-track notice is timed against the first album listing of the launch's reopened folder.
    ///
    pub(super) fn on_restore_first_album_listed(
        &mut self,
        id: u64,
    ) {
        if !self.restore_matches(id) {
            return;
        }
        let ready: bool = match self.restore_run.as_ref() {
            Some(run) => run.keystore_answered,
            None => false,
        };
        if ready {
            self.tell_a_last_track_that_stayed_sealed();
            return;
        }
        if let Some(run) = self.restore_run.as_mut() {
            run.pending_first_album_listed = true;
        }
    }

    /// Says that the launch's last track did not come back.
    ///
    /// What:
    ///     `tell_a_last_track_that_stayed_sealed` sends `LastTrackStayedSealed` when the restore relied on a sealed
    ///     name,
    ///     the keystore's answer opened no name,
    ///     and nothing else has a track chosen.
    /// Why:
    ///     A track that came back by the folder's own record or by its hash,
    ///     one the person chose meanwhile,
    ///     and a folder the person opened are no lost track.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (run?.sealed && !run.early && !queue.current) emit({ kind: "lastTrackStayedSealed" });
    /// ```
    fn tell_a_last_track_that_stayed_sealed(&mut self) {
        // `as_ref` lends the run without taking it; `None` means no restore is going on.
        let stayed_sealed: bool = match self.restore_run.as_ref() {
            Some(run) => run.sealed && !run.early,
            None => false,
        };
        if stayed_sealed && self.queue.current_path().is_none() {
            self.emit(Update::KeystoreEvent(
                KeystoreNoticeEvent::LastTrackStayedSealed,
            ));
        }
    }

    /// Applies the keystore answer.
    /// It opens the saved track early or starts the old full-walk path.
    pub(super) fn on_restore_keystore(
        &mut self,
        id: u64,
        opened: bool,
        selected: Option<PathBuf>,
    ) {
        if !self.restore_matches(id) {
            // What:     Report the pending first-album notice for a restore whose walk already finished.
            // Why:      the late keystore answer can still settle the notice after the restore run was taken.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!this.restoreMatches(id)) { this.restoreNoticeAnswered(id); return; }
            // ```
            self.restore_notice_answered(id, selected.is_some());
            return;
        }
        self.apply_restore_secret(id, opened, selected);
        let pending: bool = match self.restore_run.as_mut() {
            Some(run) => {
                run.keystore_answered = true;
                let waiting: bool = run.pending_first_album_listed;
                run.pending_first_album_listed = false;
                waiting
            }
            None => false,
        };
        if pending {
            self.tell_a_last_track_that_stayed_sealed();
        }
        // A sealed song the keyring did not open leaves the walk's rows to be listed now.
        self.list_the_walked_rows();
        let cached_started: bool = match self.restore_run.as_ref() {
            Some(run) => run.cached_start,
            None => false,
        };
        if cached_started {
            self.restore_run = None;
        }
    }

    /// Applies a lock answer that opened the store during listing.
    pub(super) fn on_restore_lock(
        &mut self,
        id: u64,
        selected: Option<PathBuf>,
    ) {
        if !self.restore_matches(id) {
            return;
        }
        self.apply_restore_secret(id, true, selected);
    }
}
