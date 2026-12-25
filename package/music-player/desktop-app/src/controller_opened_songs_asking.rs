//! Asking the drives about an opened-songs list,
//! away from the controller's thread.
//!
//! What:
//! `OpenedSongAsker` asks what a song's path is,
//! `OpenedSongsRefresh` and `OpenedSongAnswer` carry answers and drive ends back,
//! and `start_opened_songs_ask` runs one thread for each drive without an ask in flight.
//! Why:
//! a drive that is silent holds up no other drive's songs,
//! the window and the controller stay free,
//! and a refresh asked while a drive still answers is remembered until that drive is done.

/// Import the owned path type.
/// What:
///     `PathBuf` is an owned file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     each answer names the song or folder it answers about.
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
///     the asking threads and the controller hold one asker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared by reference.
/// ```
use std::sync::Arc;

/// Import the channel that carries answers from the asking threads.
/// What:
///     `std::sync::mpsc` makes a queue between threads,
/// with its sender and receiver.
/// Why:
///     each asking thread sends song answers,
/// folder answers and its drive's end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { promise, resolve } = Promise.withResolvers<OpenedSongAnswer>();
/// ```
use std::sync::mpsc::{
    self,
    Receiver,
    Sender,
};

/// Import the controller these methods extend.
/// What:
///     `Controller` is the player's state on the engine thread.
/// Why:
///     the ask start reads the list and the test stand-in from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Controller } from './controller';
/// ```
use crate::controller::Controller;

/// What an asking thread found about one opened song.
/// Why:
/// only a song whose folder still answers and no longer holds the file leaves the list;
/// a silent drive or a folder that is away gives no answer and keeps its song.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpenedSongPresence = "there" | "gone" | "noAnswer";
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OpenedSongPresence {
    /// The file answered present.
    There,
    /// The folder it lay in is still a folder and the file is not in it.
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
/// What:
///     a path that answers is there;
///     a not-found path is gone only when its parent folder still answers as a folder;
///     a pulled-out drive or an unreadable parent gives no answer.
/// Why:
/// an unplugged drive takes its mount folder with it,
/// so its songs must stay in the list and a song sounding from memory must go on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openedSongPresence(path: string): OpenedSongPresence {
///   if (exists(path)) return "there";
///   const parent = dirname(path);
///   return isDirectory(parent) ? "gone" : "noAnswer";
/// }
/// ```
fn opened_song_presence(path: &Path) -> OpenedSongPresence {
    // `match` reads the `Result` of one metadata call.
    let missing: std::io::Error = match std::fs::metadata(path) {
        Ok(_metadata) => return OpenedSongPresence::There,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => error,
        Err(error) => {
            tracing::debug!(?error, path = %path.display(), "an opened song gave no answer");
            return OpenedSongPresence::NoAnswer;
        }
    };
    // A song is gone only when the folder it lay in still answers as a folder.
    let Some(parent) = path.parent() else {
        tracing::debug!(path = %path.display(), "an opened song has no folder to tell whether it is gone");
        return OpenedSongPresence::NoAnswer;
    };
    return match std::fs::metadata(parent) {
        Ok(metadata) if metadata.is_dir() => OpenedSongPresence::Gone,
        Ok(_other) => OpenedSongPresence::NoAnswer,
        Err(error) => {
            tracing::debug!(?error, ?missing, folder = %parent.display(), "the song's folder gave no answer; the song stays");
            OpenedSongPresence::NoAnswer
        }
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
///     on Linux and macOS only `access(..., W_OK)` answers,
///     and only a refusal (EACCES,
/// EPERM,
/// EROFS) means no;
///     elsewhere the answer is yes,
/// since a failed move still says why.
/// Why:
///     D171 offers the trash only where the song's folder may be written;
///     this runs on the drive's ask thread,
/// never on the window's,
///     and a folder's read-only mark on Windows does not forbid writing there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderMayBeWritten(folder: string): boolean { /* access(folder, W_OK), only refusals mean no */ }
/// ```
fn folder_may_be_written(folder: &Path) -> bool {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        use std::ffi::CString;
        use std::os::unix::ffi::OsStrExt;
        let Ok(text) = CString::new(folder.as_os_str().as_bytes()) else {
            return true;
        };
        // `access` asks whether this account may write the folder, without looking at its mode.
        let refused: bool = unsafe { libc::access(text.as_ptr(), libc::W_OK) } != 0;
        if !refused {
            return true;
        }
        let errno: Option<i32> = std::io::Error::last_os_error().raw_os_error();
        let Some(code) = errno else {
            return true;
        };
        return !(code == libc::EACCES || code == libc::EPERM || code == libc::EROFS);
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = folder;
        return true;
    }
}

/// The controller's methods that start the asking threads.
impl Controller {
    /// Start one asking thread for each drive that has no ask in flight,
    /// asking songs when `ask_songs` is true and each unique parent folder's writability always.
    /// Why:
    /// the drive's own thread keeps the window free and one pending drive is never asked twice;
    /// a refresh wanted for a pending drive is remembered for its `DriveDone`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startOpenedSongsAsk(askSongs: boolean): void { /* channel, driveGroups, thread per free drive */ }
    /// ```
    pub(crate) fn start_opened_songs_ask(
        &mut self,
        ask_songs: bool,
    ) {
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
        let groups = crate::named_paths::drive_groups(&self.opened_songs, &mount_points);
        let ask: Arc<OpenedSongAsker> = opened_song_asker_for(self);
        self.start_drive_asks(groups, None, &reply, &ask, ask_songs);
    }

    /// Start asking threads only for the drives named in `drives`.
    /// Why:
    /// a wanted refresh after a drive's `DriveDone` asks that drive again and no other.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startOpenedSongsAskForDrives(drives: Array<Drive | null>): void { /* thread per free named drive */ }
    /// ```
    pub(crate) fn start_opened_songs_ask_for_drives(
        &mut self,
        drives: &[Option<PathBuf>],
    ) {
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
        let groups = crate::named_paths::drive_groups(&self.opened_songs, &mount_points);
        let ask: Arc<OpenedSongAsker> = opened_song_asker_for(self);
        self.start_drive_asks(groups, Some(drives), &reply, &ask, true);
    }

    /// Spawn one asking thread for each drive in `groups` that is free,
    /// or remember that a songs refresh is wanted when it still answers.
    /// Why:
    /// the spawning rule is one place for a list opening,
    /// a refresh and a wanted drive's second ask.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startDriveAsks(groups, only: DriveKey[] | null, reply, ask, askSongs): void { /* spawn or remember */ }
    /// ```
    fn start_drive_asks(
        &mut self,
        groups: std::collections::BTreeMap<Option<PathBuf>, Vec<usize>>,
        only: Option<&[Option<PathBuf>]>,
        reply: &Sender<OpenedSongAnswer>,
        ask: &Arc<OpenedSongAsker>,
        ask_songs: bool,
    ) {
        for (drive, places) in groups {
            if let Some(named) = only
                && !named.contains(&drive)
            {
                continue;
            }
            if self.opened_songs_pending_drives.contains(&drive) {
                tracing::debug!(?drive, "an opened-song drive is still answering; not asked again yet");
                if ask_songs {
                    self.opened_songs_refresh_wanted.insert(drive);
                }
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
            let asker: Arc<OpenedSongAsker> = Arc::clone(ask);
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
}
