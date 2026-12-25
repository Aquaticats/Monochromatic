//! A visit of songs from outside that share no folder because they lie on different drives (D171).
//!
//! What:
//! the list itself is the source in place of a folder:
//! no walk,
//! no watcher,
//! no library file,
//! nothing written under any song's folder.
//! The songs make one page,
//! each shown by its file name,
//! and the first named song is selected and played as a visit's song is.
//! Why:
//! songs on several drives have no folder that means them together,
//! and the private cache holds their levels by the file itself.

/// Import the owned path type.
/// What:
///     `PathBuf` is an owned file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     The first named song is kept as an owned path while the list is installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;

/// Import the update the window receives.
/// What:
///     `Update` is the message type the engine sends to the window.
/// Why:
///     The opened list,
/// its names and its source line are announced to the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Update } from './command';
/// ```
use crate::command::Update;

/// Import the controller this file adds methods to.
/// What:
///     `Controller` is the player's state on the engine thread.
/// Why:
///     The methods below are added to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Controller } from './controller';
/// ```
use crate::controller::Controller;

/// Import the prepared list.
/// What:
///     `PreparedList` is a track list with its names and pages.
/// Why:
///     The opened songs are prepared once,
/// all on one page,
///     and installed in the same shape a walk's list has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PreparedList } from './prepared_track_list';
/// ```
use crate::prepared_track_list::PreparedList;

/// Import the notice that a folder or library was opened.
/// What:
///     `KeystoreNoticeEvent` is the event telling the window about the keystore.
/// Why:
///     Opening this list ends the notices of the folder that was open before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KeystoreNoticeEvent } from 'truepeak-core';
/// ```
use truepeak_core::KeystoreNoticeEvent;

/// The controller's methods for a list of opened songs.
impl Controller {
    /// Open songs from different drives as one list instead of a folder,
    /// select the first named song,
    /// and play it when `Auto-play on select` is on or `--start-playing` was given.
    /// The session's chosen folder and its place stay as they are (D171).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// visitTheOpenedSongs(songs: string[], startPlaying: boolean, autoPlay: boolean): void
    /// ```
    pub(crate) fn visit_the_opened_songs(
        &mut self,
        songs: Vec<PathBuf>,
        select: Option<PathBuf>,
        start_playing: bool,
        auto_play: bool,
    ) {
        // The first song that answered is selected; the list's first song otherwise.
        let selected: Option<PathBuf> = match select {
            Some(path) => Some(path),
            None => songs.first().cloned(),
        };
        let Some(first) = selected else {
            return;
        };
        // The old folder gets its place and its facts before the source becomes this list.
        self.leave_the_folder();
        // As a visit (D171), the session keeps the folder the person chose and the place in it.
        self.music_folder_start.away_from_the_chosen_folder = true;
        // A newly opened library starts with no keystore notice of the library before it.
        self.emit(Update::KeystoreEvent(KeystoreNoticeEvent::FolderOpened));
        {
            // `lock_recovering_from_poison` takes the lock, even after a thread failed holding it.
            let mut reported = crate::mutex_poison_recovery::lock_recovering_from_poison(
                &self.reported_unplayable,
            );
            reported.clear();
        }
        // No folder's cache is open now, so the private cache holds the levels (D171).
        // This also marks the source as a list and tells the window another source opened.
        self.reset_music_folder_start(None);
        // The worker of the folder that was open ends on a thread of its own.
        if let Some(previous) = self.release_worker() {
            crate::prepared_track_list::free_elsewhere(previous);
        }
        // The watcher, folder presence and drive watch of the folder before are let go.
        self.rewatch_source_root();
        // The private cache must be awake for a source that has no folder file to hold levels.
        self.peaks.wake_up();
        self.tell_whether_levels_need_the_keyring();
        // The question about the selected song starts the keystore ask now, so a prompt answer is there before its start reads.
        let _ = self
            .peaks
            .request_page_lookup_with_fit(std::slice::from_ref(&first), std::thread::current());
        // Names and pages of a list of opened songs are relative to no folder.
        self.queue.set_display_root(None);
        // One page, each song shown by its file name, in the order named.
        let list: PreparedList = PreparedList::opened_songs(songs);
        self.queue.install(list);
        self.emit(Update::Library(self.queue.shared_tracks()));
        self.emit(Update::Queue(self.queue.names()));
        self.emit_source_root();
        // `start_playing || auto_play` is true when the first song is to sound at once.
        let play: bool = start_playing || auto_play;
        match self.queue.position_of_path(&first) {
            Some(index) => {
                // Selecting it as a row press does, then loading it at once.
                self.queue.play_index(index);
                let ok: bool = self.load_current();
                self.set_playing(play && ok);
            }
            None => {
                // The first song is in the list just installed; this arm keeps the state consistent otherwise.
                self.queue.clear_selection();
                self.emit_no_track();
                self.set_playing(false);
            }
        }
        // Measure every song into the private cache, for the next opening of the same file.
        self.start_queue_measurement();
    }
}

/// Tests of the list of opened songs through the controller.
#[cfg(test)]
#[path = "controller_opened_songs_tests.rs"]
mod tests;
