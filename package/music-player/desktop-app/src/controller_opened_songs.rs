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
use std::path::{
    Path,
    PathBuf,
};

/// Import the map that keeps each parent folder's songs together.
/// What:
///     `std::collections::BTreeMap` is a sorted key-to-value table;
///     its sibling `HashMap` is faster but keeps no order.
/// Why:
///     one thread asks about each folder's songs,
/// so a silent folder holds up no other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Map<string, string[]>()
/// ```
use std::collections::BTreeMap;
/// Import the shared pointer that may cross threads.
/// What:
///     `Arc` is a counted handle to one value shared between threads;
///     its sibling `Rc` may stay on one thread only.
/// Why:
///     the asking threads and the controller hold one asking function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared by reference.
/// ```
use std::sync::Arc;
/// Import the channel that carries one answer from an asking thread.
/// What:
///     `std::sync::mpsc::channel` makes a queue between threads,
/// with its receiver and its sender.
/// Why:
///     each asking thread sends one answer per song it asked about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { promise, resolve } = Promise.withResolvers<[string, Presence]>();
/// ```
use std::sync::mpsc::{
    self,
    Receiver,
};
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

/// What an asking thread found about one opened song.
/// Why:
/// only a song the drive says is not there leaves the list;
/// a silent drive gives no answer and keeps its song.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpenedSongPresence = "there" | "gone" | "noAnswer";
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OpenedSongPresence {
    /// The file answered present.
    There,
    /// The file is definitively not there.
    Gone,
    /// The drive refused or did not answer,
    /// which proves nothing about the song.
    NoAnswer,
}

/// What:
///     `type OpenedSongAsk` is a function that says what one path is.
/// Why:
///     production asks the file system;
///     a test plays a silent drive and counts the questions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpenedSongAsk = (path: string) => OpenedSongPresence;
/// ```
pub(crate) type OpenedSongAsk = Arc<dyn Fn(&Path) -> OpenedSongPresence + Send + Sync>;

/// What one refresh in flight holds.
/// Why:
/// its answers come from asking threads one by one and are applied on the controller thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpenedSongsRefresh = { answers: Receiver<[string, OpenedSongPresence]> };
/// ```
pub(crate) struct OpenedSongsRefresh {
    /// The receiving end of the answers from the asking threads.
    pub(crate) answers: Receiver<(PathBuf, OpenedSongPresence)>,
}

/// Ask the file system whether one opened song is there.
/// Why:
/// an ordinary absent path is gone,
/// while a permission error or another failure gives no answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openedSongPresence(path: string): OpenedSongPresence { /* stat, NotFound is gone */ }
/// ```
fn opened_song_presence(path: &Path) -> OpenedSongPresence {
    // `match` reads the `Result` of one metadata call.
    return match std::fs::metadata(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => OpenedSongPresence::Gone,
        Err(error) => {
            tracing::debug!(?error, path = %path.display(), "an opened song gave no answer");
            OpenedSongPresence::NoAnswer
        }
        Ok(_metadata) => OpenedSongPresence::There,
    };
}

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

    /// Forget the remembered opened songs when a folder becomes the source.
    /// Why:
    /// only a list of opened songs refreshes by asking its own paths;
    /// a folder has its own walk and watcher.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// forgetOpenedSongs(): void { this.openedSongs = []; this.openedSongsRemoved.clear(); this.openedSongsRefresh = null; }
    /// ```
    pub(crate) fn forget_opened_songs(&mut self) {
        self.opened_songs.clear();
        self.opened_songs_removed.clear();
        self.opened_songs_refresh = None;
    }

    /// Ask each remembered opened song whether it is there,
    /// on one thread for each folder.
    /// Why:
    /// a rescan and a change told by the drive must ask each song once without one silent drive
    /// holding up another drive's songs,
    /// and the answers come back as they arrive.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// refreshOpenedSongs(): void { /* group by parent folder, spawn a thread per folder, send answers */ }
    /// ```
    pub(crate) fn refresh_opened_songs(&mut self) {
        if !self.source_is_opened_songs || self.opened_songs.is_empty() {
            return;
        }
        // A test lends the look of named paths as the drive's stand-in, so it can count questions or hold one song silent.
        #[cfg(test)]
        let ask: OpenedSongAsk = match self.named_paths_how.clone() {
            Some(how) => {
                let asked = how.ask;
                Arc::new(move |path: &Path| return match asked(path) {
                    crate::named_paths::Kind::Missing => OpenedSongPresence::Gone,
                    crate::named_paths::Kind::Denied => OpenedSongPresence::NoAnswer,
                    crate::named_paths::Kind::Folder
                    | crate::named_paths::Kind::Song
                    | crate::named_paths::Kind::OtherFile => OpenedSongPresence::There,
                }) as OpenedSongAsk
            }
            None => Arc::new(opened_song_presence) as OpenedSongAsk,
        };
        #[cfg(not(test))]
        let ask: OpenedSongAsk = Arc::new(opened_song_presence);
        let (answers_in, answers) = mpsc::channel::<(PathBuf, OpenedSongPresence)>();
        let mut by_folder: BTreeMap<PathBuf, Vec<PathBuf>> = BTreeMap::new();
        for remembered in &self.opened_songs {
            let folder: PathBuf = match remembered.parent() {
                Some(parent) => parent.to_path_buf(),
                None => PathBuf::new(),
            };
            by_folder.entry(folder).or_default().push(remembered.clone());
        }
        for (_folder, paths) in by_folder {
            let sender = answers_in.clone();
            let asker: OpenedSongAsk = Arc::clone(&ask);
            let spawned = std::thread::Builder::new()
                .name("opened-song-ask".to_owned())
                .stack_size(128 * 1024)
                .spawn(move || {
                    for song in paths {
                        let presence: OpenedSongPresence = asker(&song);
                        if sender.send((song, presence)).is_err() {
                            return;
                        }
                    }
                });
            if let Err(error) = spawned {
                tracing::warn!(?error, "no thread could ask about the opened songs");
            }
        }
        drop(answers_in);
        self.opened_songs_refresh = Some(OpenedSongsRefresh { answers });
    }

    /// Apply every answer that has arrived from the asking threads.
    /// Why:
    /// a song the drive says is gone leaves the list,
    /// while an unanswered one stays,
    /// and the playing song keeps playing when another leaves.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pollOpenedSongsRefresh(): boolean { /* drain answers, update removed set, apply list */ }
    /// ```
    pub(crate) fn poll_opened_songs_refresh(&mut self) -> bool {
        let mut answers: Vec<(PathBuf, OpenedSongPresence)> = Vec::new();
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
        }
        let mut changed: bool = false;
        for (path, presence) in answers {
            let was_removed: bool = self.opened_songs_removed.contains(&path);
            match presence {
                OpenedSongPresence::Gone => {
                    if !was_removed {
                        self.opened_songs_removed.insert(path);
                        changed = true;
                    }
                }
                OpenedSongPresence::There | OpenedSongPresence::NoAnswer => {
                    if was_removed {
                        self.opened_songs_removed.remove(&path);
                        changed = true;
                    }
                }
            }
        }
        if changed {
            self.show_opened_songs_again();
        }
        return changed || disconnected;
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
        let visible: Vec<PathBuf> = self
            .opened_songs
            .iter()
            .filter(|remembered| return !self.opened_songs_removed.contains(*remembered))
            .cloned()
            .collect();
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
                    let was_playing: bool = self.playing;
                    self.queue.clear_selection();
                    self.unload_track();
                    self.emit_reconciled();
                    self.emit(Update::Position(0.0));
                    if self.playing {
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
        return;
    }
}

/// Tests of the list of opened songs through the controller.
#[cfg(test)]
#[path = "controller_opened_songs_tests.rs"]
mod tests;
