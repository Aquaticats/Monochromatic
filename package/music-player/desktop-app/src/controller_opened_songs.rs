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

/// Import the sorted set that holds each unique parent folder in a drive's ask.
/// What:
///     `std::collections::BTreeSet` is a key set kept in order;
///     its sibling `HashSet` keeps no order.
/// Why:
///     one folder is asked once on its drive's thread even when many songs lie in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Set<string>()
/// ```
use std::collections::BTreeSet;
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
    Sender,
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

/// What one asking thread uses to ask what an opened song's path is.
/// Why:
///     production asks the file system;
///     a test lends `named_paths_how` so it can play a silent drive and count questions;
///     a named value stands in place of a closure the lint would report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class OpenedSongAsker { presence(path: string): OpenedSongPresence { /* lent ask or file system */ } }
/// ```
pub(crate) struct OpenedSongAsker {
    /// The test stand-in ask,
    /// when one was lent.
    #[cfg(test)]
    lent: Option<crate::named_paths::Ask>,
}

/// Asking through the test stand-in or the file system.
impl OpenedSongAsker {
    /// What:
    ///     `presence` says whether `path` is there,
    ///     is gone,
    ///     or gave no answer.
    /// Why:
    ///     the asking threads call this for each song without a closure over the stand-in.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// presence(path: string): OpenedSongPresence { return this.lent ? mapped(this.lent(path)) : openedSongPresence(path); }
    /// ```
    fn presence(
        &self,
        path: &Path,
    ) -> OpenedSongPresence {
        #[cfg(test)]
        if let Some(ask) = self.lent.as_ref() {
            return match ask(path) {
                crate::named_paths::Kind::Missing => OpenedSongPresence::Gone,
                crate::named_paths::Kind::Denied => OpenedSongPresence::NoAnswer,
                crate::named_paths::Kind::Folder
                | crate::named_paths::Kind::Song
                | crate::named_paths::Kind::OtherFile => OpenedSongPresence::There,
            };
        }
        return opened_song_presence(path);
    }
}

/// What one asking thread tells the controller.
/// Why:
/// song answers,
/// folder writability answers and the drive's end all travel on one list's channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpenedSongAnswer =
///   | { kind: 'song'; path: string; presence: OpenedSongPresence }
///   | { kind: 'folder'; folder: string; writable: boolean }
///   | { kind: 'driveDone'; drive: string | null };
/// ```
pub(crate) enum OpenedSongAnswer {
    /// Whether one remembered song is still there.
    Song {
        /// The remembered song's path.
        path: PathBuf,
        /// What the drive answered about it.
        presence: OpenedSongPresence,
    },
    /// Whether one folder holding opened songs may be written.
    Folder {
        /// The folder that was asked about.
        folder: PathBuf,
        /// Whether the system lets the player write into it.
        writable: bool,
    },
    /// The asking thread for one drive has finished.
    DriveDone {
        /// The drive that answered all its paths,
        /// or `None` when no mount point fitted.
        drive: Option<PathBuf>,
    },
}

/// What one refresh in flight holds.
/// Why:
/// its answers come from asking threads one by one and are applied on the controller thread;
/// keeping the sender lets later refreshes use the same channel without dropping pending threads' words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpenedSongsRefresh = { answers: Receiver<OpenedSongAnswer>; sender: Sender<OpenedSongAnswer> };
/// ```
pub(crate) struct OpenedSongsRefresh {
    /// The receiving end of the answers from the asking threads.
    pub(crate) answers: Receiver<OpenedSongAnswer>,
    /// The sending end shared with later asking threads.
    pub(crate) sender: mpsc::Sender<OpenedSongAnswer>,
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

/// The asker one opened-song ask thread uses.
/// Why:
/// a test lends `named_paths_how` so it can count questions or hold a drive silent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openedSongAskerFor(controller: Controller): Arc<OpenedSongAsker>
/// ```
#[cfg(test)]
fn opened_song_asker_for(controller: &Controller) -> Arc<OpenedSongAsker> {
    let lent: Option<crate::named_paths::Ask> = match controller.named_paths_how.as_ref() {
        Some(how) => Some(Arc::clone(&how.ask)),
        None => None,
    };
    return Arc::new(OpenedSongAsker { lent });
}

/// The asker one opened-song ask thread uses.
/// Why:
/// production has no test stand-in and asks the file system itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openedSongAskerFor(controller: Controller): Arc<OpenedSongAsker> { return new OpenedSongAsker(); }
/// ```
#[cfg(not(test))]
fn opened_song_asker_for(_controller: &Controller) -> Arc<OpenedSongAsker> {
    return Arc::new(OpenedSongAsker {});
}

/// The mount points one opened-song ask groups its paths by.
/// Why:
/// a test lends its stand-in mount points;
/// production asks this computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountPointsForOpenedAsk(controller: Controller): string[]
/// ```
#[cfg(test)]
fn mount_points_for_opened_ask(controller: &Controller) -> Vec<PathBuf> {
    return match controller.named_paths_how.as_ref() {
        Some(how) => how.mount_points.clone(),
        None => crate::named_paths::mount_points_here(),
    };
}

/// The mount points one opened-song ask groups its paths by.
/// Why:
/// production asks this computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountPointsForOpenedAsk(controller: Controller): string[] { return mountPointsHere(); }
/// ```
#[cfg(not(test))]
fn mount_points_for_opened_ask(_controller: &Controller) -> Vec<PathBuf> {
    return crate::named_paths::mount_points_here();
}

/// Whether the folder holding an opened song may be written.
/// What:
///     a missing or unnamed folder answers `true` because the offer is unchanged where nothing can be learned;
///     an existing folder is asked with the system's own write check.
/// Why:
///     D171 offers the trash only where the song's folder may be written;
///     this runs on the drive's ask thread,
/// never on the window's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderMayBeWritten(folder: string): boolean { /* access(folder, W_OK) */ }
/// ```
fn folder_may_be_written(folder: &Path) -> bool {
    let metadata = match std::fs::metadata(folder) {
        Ok(metadata) => metadata,
        Err(_) => return true,
    };
    if !metadata.is_dir() {
        return true;
    }
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        use std::ffi::CString;
        use std::os::unix::ffi::OsStrExt;
        let Ok(text) = CString::new(folder.as_os_str().as_bytes()) else {
            return !metadata.permissions().readonly();
        };
        return unsafe { libc::access(text.as_ptr(), libc::W_OK) } == 0;
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        return !metadata.permissions().readonly();
    }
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
        self.opened_folder_writable.clear();
        self.opened_songs_pending_drives.clear();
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
        // Ask each folder holding an opened song whether it may be written, on its drive's own thread.
        self.start_opened_songs_ask(false);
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
        self.start_opened_songs_ask(true);
    }

    /// Start one asking thread for each drive that has no ask in flight,
    /// asking songs when `ask_songs` is true and each unique parent folder's writability always.
    /// Why:
    /// the drive's own thread keeps the window free and one pending drive is never asked twice.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startOpenedSongsAsk(askSongs: boolean): void { /* channel, driveGroups, thread per free drive */ }
    /// ```
    fn start_opened_songs_ask(&mut self, ask_songs: bool) {
        if self.opened_songs_refresh.is_none() {
            let (sender, answers) = mpsc::channel::<OpenedSongAnswer>();
            self.opened_songs_refresh = Some(OpenedSongsRefresh { answers, sender });
        }
        let reply: Sender<OpenedSongAnswer> = {
            let Some(refresh) = self.opened_songs_refresh.as_ref() else {
                return;
            };
            refresh.sender.clone()
        };
        let mount_points: Vec<PathBuf> = mount_points_for_opened_ask(self);
        let ask: Arc<OpenedSongAsker> = opened_song_asker_for(self);
        let groups = crate::named_paths::drive_groups(&self.opened_songs, &mount_points);
        for (drive, places) in groups {
            if self.opened_songs_pending_drives.contains(&drive) {
                tracing::debug!(?drive, "an opened-song drive is still answering; not asked again yet");
                continue;
            }
            let mut songs: Vec<PathBuf> = Vec::with_capacity(places.len());
            let mut folder_set: BTreeSet<PathBuf> = BTreeSet::new();
            for place in places {
                let song: PathBuf = self.opened_songs[place].clone();
                if let Some(parent) = song.parent() {
                    folder_set.insert(parent.to_path_buf());
                }
                songs.push(song);
            }
            let folders: Vec<PathBuf> = folder_set.into_iter().collect();
            self.opened_songs_pending_drives.insert(drive.clone());
            let answers: Sender<OpenedSongAnswer> = reply.clone();
            let asker: Arc<OpenedSongAsker> = Arc::clone(&ask);
            let done_drive: Option<PathBuf> = drive.clone();
            let spawned = std::thread::Builder::new()
                .name("opened-song-ask".to_owned())
                .stack_size(128 * 1024)
                .spawn(move || {
                    if ask_songs {
                        for song in songs {
                            let presence: OpenedSongPresence = asker.presence(&song);
                            if answers.send(OpenedSongAnswer::Song { path: song, presence }).is_err() {
                                return;
                            }
                        }
                    }
                    for folder in folders {
                        let writable: bool = folder_may_be_written(&folder);
                        if answers.send(OpenedSongAnswer::Folder { folder, writable }).is_err() {
                            return;
                        }
                    }
                    let _ = answers.send(OpenedSongAnswer::DriveDone { drive: done_drive });
                });
            if let Err(error) = spawned {
                self.opened_songs_pending_drives.remove(&drive);
                tracing::warn!(?error, "no thread could ask about the opened songs");
            }
        }
    }

    /// Apply every answer that has arrived from the asking threads.
    /// Why:
    /// a song the drive says is gone leaves the list,
    /// while an unanswered one stays,
    /// and the playing song keeps playing when another leaves.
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
        }
        let mut handled: bool = disconnected;
        let mut changed: bool = false;
        for answer in answers {
            handled = true;
            match answer {
                OpenedSongAnswer::Song { path, presence } => {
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
                OpenedSongAnswer::Folder { folder, writable } => {
                    self.opened_folder_writable.insert(folder.clone(), writable);
                    self.emit(Update::OpenedFolderWritable { folder, writable });
                }
                OpenedSongAnswer::DriveDone { drive } => {
                    self.opened_songs_pending_drives.remove(&drive);
                }
            }
        }
        if changed {
            self.show_opened_songs_again();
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
