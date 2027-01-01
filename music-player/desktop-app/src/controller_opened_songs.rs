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
///     the remembered songs and the answers name owned paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;
/// Import the non-blocking receive error that tells an empty queue from a closed one.
/// What:
///     `TryRecvError` names the two ways `try_recv` finds nothing.
/// Why:
///     an empty queue waits for more answers,
/// a closed queue has no more threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TryRecvError = "empty" | "disconnected";
/// ```
use std::sync::mpsc::TryRecvError;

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

/// Import the asking types shared with the asking threads' file.
/// What:
///     `OpenedSongAnswer` and `OpenedSongPresence` carry what the drives answered.
/// Why:
///     the threads live in `controller_opened_songs_asking.rs` and the controller applies their answers here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OpenedSongAnswer, OpenedSongPresence } from './controller_opened_songs_asking';
/// ```
use crate::controller_opened_songs_asking::{
    OpenedSongAnswer,
    OpenedSongPresence,
};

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
        // The named songs stay remembered in their order, so a refresh can ask each of them and Undo can restore its place.
        self.opened_songs = songs.clone();
        self.opened_songs_removed.clear();
        self.opened_folder_writable.clear();
        self.opened_songs_pending_drives.clear();
        self.opened_songs_refresh_wanted.clear();
        self.opened_songs_refresh = None;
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
        // Ask each folder holding an opened song whether it may be written, on its drive's own thread.
        self.start_opened_songs_ask(false, None);
        // `start_playing || auto_play` is true when the first song is to sound at once.
        let play: bool = start_playing || auto_play;
        match self.queue.position_of_path(&first) {
            Some(index) => {
                // Selecting it as a row press does, then loading it at once.
                self.queue.play_index(index);
                let ok: bool = self.load_current();
                if !self.open_given_up {
                    self.set_playing(play && ok);
                }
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

    /// Say that the source is a folder now,
    /// letting go of any opened-songs list.
    /// Why:
    /// every path that opens a folder uses this one place,
    /// so the list's memory,
    /// folder answers and pending drives are never left behind.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// theSourceIsAFolderNow(): void { /* clear opened songs, flag false, emit openedSongs(false) */ }
    /// ```
    pub(crate) fn the_source_is_a_folder_now(&mut self) {
        if !self.source_is_opened_songs {
            return;
        }
        self.opened_songs.clear();
        self.opened_songs_removed.clear();
        self.opened_folder_writable.clear();
        self.opened_songs_pending_drives.clear();
        self.opened_songs_refresh_wanted.clear();
        self.opened_songs_refresh = None;
        self.source_is_opened_songs = false;
        self.emit(Update::OpenedSongs(false));
    }

    /// Say that the source is a list of opened songs now.
    /// Why:
    /// the flag and its window message change together in both directions.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// theSourceIsAListNow(): void { if (!this.sourceIsOpenedSongs) { this.sourceIsOpenedSongs = true; emit openedSongs(true); } }
    /// ```
    pub(crate) fn the_source_is_a_list_now(&mut self) {
        if self.source_is_opened_songs {
            return;
        }
        self.source_is_opened_songs = true;
        self.emit(Update::OpenedSongs(true));
    }

    /// Ask each remembered opened song whether it is there,
    /// and each folder holding one whether it may be written.
    /// Why:
    /// a rescan and a change told by the drive must ask each song once without one silent drive
    /// holding up another drive's songs,
    /// and no new thread may pile into a drive still silent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// refreshOpenedSongs(): void { this.startOpenedSongsAsk(true); }
    /// ```
    pub(crate) fn refresh_opened_songs(&mut self) {
        if !self.source_is_opened_songs || self.opened_songs.is_empty() {
            return;
        }
        // Drain what already arrived so a drive whose thread just ended is free to be asked again.
        let _already_arrived: bool = self.poll_opened_songs_refresh();
        self.start_opened_songs_ask(true, None);
    }

    /// Apply every answer that has arrived from the asking threads.
    /// Why:
    /// a song the drive says is gone leaves the list,
    /// while an unanswered one stays,
    /// and the playing song keeps playing when another leaves;
    /// a refresh wanted while a drive answered starts when that drive's thread ends.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pollOpenedSongsRefresh(): boolean { /* drain answers, update removed set, folder answers, apply list */ }
    /// ```
    pub(crate) fn poll_opened_songs_refresh(&mut self) -> bool {
        let mut answers: Vec<OpenedSongAnswer> = Vec::new();
        let mut disconnected: bool = false;
        {
            let Some(refresh) = self.opened_songs_refresh.as_ref() else {
                return false;
            };
            loop {
                match refresh.answers.try_recv() {
                    Ok(answer) => answers.push(answer),
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                }
            }
        }
        if disconnected {
            self.opened_songs_refresh = None;
            self.opened_songs_pending_drives.clear();
            self.opened_songs_refresh_wanted.clear();
        }
        let mut handled: bool = disconnected;
        let mut changed: bool = false;
        let mut wanted_done: Vec<Option<PathBuf>> = Vec::new();
        for answer in answers {
            handled = true;
            match answer {
                OpenedSongAnswer::Song {
                    path,
                    presence,
                } => {
                    let was_removed: bool = self.opened_songs_removed.contains(&path);
                    match presence {
                        OpenedSongPresence::Gone => {
                            if !was_removed {
                                self.opened_songs_removed.insert(path);
                                changed = true;
                            }
                        }
                        OpenedSongPresence::There => {
                            if was_removed {
                                self.opened_songs_removed.remove(&path);
                                changed = true;
                            }
                        }
                        // A drive without an answer proves nothing about the song.
                        OpenedSongPresence::NoAnswer => {}
                    }
                }
                OpenedSongAnswer::Folder {
                    folder,
                    writable,
                } => {
                    self.opened_folder_writable.insert(folder.clone(), writable);
                    self.emit(Update::OpenedFolderWritable {
                        folder,
                        writable,
                    });
                }
                OpenedSongAnswer::DriveDone {
                    drive,
                } => {
                    self.opened_songs_pending_drives.remove(&drive);
                    if self.opened_songs_refresh_wanted.remove(&drive) {
                        wanted_done.push(drive);
                    }
                }
            }
        }
        if changed {
            self.show_opened_songs_again();
        }
        if !wanted_done.is_empty() && self.source_is_opened_songs && !self.opened_songs.is_empty() {
            self.start_opened_songs_ask(true, Some(wanted_done.as_slice()));
        }
        return handled;
    }

    /// Put the remembered opened songs that are not gone into the queue,
    /// keeping the playing song.
    /// Why:
    /// a song that comes back returns at its place in the remembered order,
    /// and a playing song that stays is not loaded or stopped again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// showOpenedSongsAgain(): void { /* install filtered list, restore selection or report gone */ }
    /// ```
    fn show_opened_songs_again(&mut self) {
        let mut visible: Vec<PathBuf> = Vec::with_capacity(self.opened_songs.len());
        for remembered in &self.opened_songs {
            if !self.opened_songs_removed.contains(remembered) {
                visible.push(remembered.clone());
            }
        }
        if visible.as_slice() == self.queue.tracks() {
            return;
        }
        let selected_path: Option<PathBuf> = self.queue.current_path().cloned();
        let list: PreparedList = PreparedList::opened_songs(visible);
        self.queue.install(list);
        match selected_path {
            Some(selected_song) => match self.queue.position_of_path(&selected_song) {
                Some(index) => {
                    self.queue.restore_index_preserving_page(index);
                    self.emit_reconciled();
                }
                None => {
                    let was_playing: bool = self.audio.is_playing();
                    let stopped_at: f64 = self.place_to_save();
                    self.note_the_chosen_song_that_left(&selected_song, stopped_at);
                    self.queue.clear_selection();
                    self.unload_track();
                    self.emit_reconciled();
                    self.emit(Update::Position(0.0));
                    if self.audio.is_playing() {
                        self.set_playing(false);
                    }
                    tracing::info!(
                        path = %selected_song.display(),
                        was_playing,
                        "the selected opened song left the list"
                    );
                    self.emit(Update::FileGone {
                        path: selected_song,
                        was_playing,
                    });
                }
            },
            None => self.emit_reconciled(),
        }
        self.choose_the_songs_brought_back();
        return;
    }
}

/// Tests of the list of opened songs through the controller.
#[cfg(test)]
#[path = "controller_opened_songs_tests.rs"]
mod tests;
