//! What the player does while the folder it should open has not answered or is not there

/// Import the controller this file adds methods to.
/// What:
///     The type that owns playback and the open library.
/// Why:
///     The wait lives beside the library it will open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Controller } from './controller.ts';
/// ```
use crate::controller::Controller;

/// Import the playback mode.
/// What:
///     In order,
/// repeat or one of the shuffles.
/// Why:
///     The saved mode applies while the folder is still away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlaybackMode } from './command.ts';
/// ```
use crate::command::PlaybackMode;

/// Import the updates for the window.
/// What:
///     The messages the engine sends to the window.
/// Why:
///     The window is told that the folder is away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Update } from './command.ts';
/// ```
use crate::command::Update;

/// Import the session record.
/// What:
///     What the player saves between runs.
/// Why:
///     A save must not replace a place the player does not know yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Session } from './session.ts';
/// ```
use crate::session::Session;

/// Import the waiter.
/// What:
///     The thread that looks for a folder and what it reports.
/// Why:
///     The engine thread itself must not ask the drive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Waiting, Heard, Looked, lookAtSavedFolder } from './waiting_for_a_folder.ts';
/// ```
use crate::waiting_for_a_folder::{
    Heard,
    LOOK_AGAIN_AFTER,
    Looked,
    SILENCE_WORTH_TELLING,
    Waiting,
    look_at_saved_folder,
};

/// Import the drive's record.
/// What:
///     What is kept about the music folder's drive,
/// its reading and writing,
/// and the real computer.
/// Why:
///     A saved folder is looked for by its drive,
/// not by its path alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Remembered, rememberedFor, store, ThisComputer } from './drive_of_the_folder.ts';
/// ```
use crate::drive_of_the_folder::{
    Remembered,
    ThisComputer,
    remembered_for,
    store,
};

/// Import the search.
/// What:
///     The look that recognizes the saved drive.
/// Why:
///     The looking thread runs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Search } from './looking_for_the_saved_drive.ts';
/// ```
use crate::looking_for_the_saved_drive::Search;

/// Import the path type.
/// What:
///     An owned file path.
/// Why:
///     Commands carry the paths they name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::PathBuf;

/// What happens once the folder answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OnceThere = { restore: { selected?: string; position: number } } | { open: { play: boolean } };
/// ```
enum OnceThere {
    /// Go back to the saved track and position,
    /// paused.
    Restore {
        /// The saved folder,
        /// when a player had one:
        /// the drive may bring it back under another path.
        saved_root: Option<PathBuf>,
        /// Saved selected track.
        selected: Option<PathBuf>,
        /// Saved position in seconds.
        position: f64,
    },
    /// Open what the command line named.
    Open {
        /// Whether to start playing.
        play: bool,
    },
    /// Take up the open folder again,
    /// which went away while the player ran.
    Rejoin,
}

/// The one wait the controller can hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderWait = { waiting: Waiting; name: string; then: OnceThere };
/// ```
pub(crate) struct FolderWait {
    /// The looking thread.
    waiting: Waiting,
    /// Folder name the window shows.
    name: String,
    /// What to do with the answer.
    then: OnceThere,
}

/// Put the folder before a track saved below it;
/// a whole path stays as it is.
/// The restore without a music-folder cache matches whole paths.
fn track_in_folder(
    root: &std::path::Path,
    track: Option<PathBuf>,
) -> Option<PathBuf> {
    // What:     `?` leaves with `None` when no track is saved; `root.join(..)` puts the folder before it.
    // Why:      A session stores the track below its folder.
    // In TS you'd write (pseudocode):
    // ```ts
    // return track && path.resolve(root, track);
    // ```
    let below: PathBuf = track?;
    return Some(root.join(below));
}

/// What a look at a folder to be opened finds:
/// the folder,
/// unless the system refuses to let the player list it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unlessDenied = (root: string, select?: string): Looked =>
///   systemDeniesListing(root) ? 'denied' : { found: { root, select } };
/// ```
fn unless_denied(
    root: PathBuf,
    select: Option<PathBuf>,
) -> Looked {
    if crate::drive_answer::system_denies_listing(&root) {
        return Looked::Denied;
    }
    return Looked::Found {
        root,
        select,
    };
}

/// What a look at the path named on the command line finds.
/// Only a folder that is there opens itself,
/// and only a file that is there opens the folder it is in.
/// A path that is denied,
/// not there or not answering is waited for under its own name,
/// and nothing above it is read:
/// a drive that is gone or denied must not open the folder that lists all drives.
/// A missing file cannot be told from a missing drive,
/// so it is waited for too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lookAtNamedPath(path: string): Looked
/// ```
fn look_at_named_path(path: &std::path::Path) -> Looked {
    // What:     `match std::fs::metadata(path)` asks what the path is, following links; `Ok` carries the answer and
    //           `Err` the failure.
    // Why:      `Path::is_dir` answers `false` to every failure, which would pass for "it is a file".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { stats = statSync(path); } catch (error) { return isDenial(error) ? 'denied' : 'away'; }
    // ```
    let found: std::fs::Metadata = match std::fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(error) => {
            tracing::debug!(?error, path = %path.display(), "the named path does not answer");
            if error.kind() == std::io::ErrorKind::PermissionDenied {
                return Looked::Denied;
            }
            return Looked::Away;
        }
    };
    // A pipe or a device is neither a folder of music nor a track.
    if !found.is_dir() && !found.is_file() {
        return Looked::Away;
    }
    let (root, select) = crate::cli::open_target(path, found.is_dir());
    return unless_denied(root, select);
}

/// The waiting methods of the controller.
impl Controller {
    /// Open the saved folder at its saved place when it is there,
    /// and wait for it while it is not.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// restoreWhenThere(root: string, selected: string | undefined, position: number): void
    /// ```
    pub(crate) fn restore_when_there(
        &mut self,
        root: PathBuf,
        selected: Option<PathBuf>,
        position: f64,
    ) {
        // What:     `is_some()` asks whether a track is saved.
        // Why:      Only a folder with a saved place is taken as away when it is empty.
        // In TS you'd write (pseudocode):
        // ```ts
        // const holdsAPlace = selected !== undefined || position > 0;
        // ```
        let holds_a_place: bool = selected.is_some() || position > 0.0;
        let name: String = crate::controller_measures::display_name_of(&root);
        let whole_path: Option<PathBuf> = track_in_folder(&root, selected);
        // What:     `if let Some(app) = ...` runs the block when the player's folder is known.
        // Why:      A record in the player's own folder says which drive the folder was on; reading it asks no drive.
        // In TS you'd write (pseudocode):
        // ```ts
        // const record = appFolder && rememberedFor(appFolder, root);
        // ```
        let mut record: Option<Remembered> = None;
        if let Some(app) = crate::identity::config_dir() {
            record = remembered_for(&app, &root);
        }
        let then = OnceThere::Restore {
            saved_root: Some(root.clone()),
            selected: whole_path,
            position,
        };
        match record {
            Some(known) => {
                let mut search = Search::new(known, ThisComputer);
                self.wait_for_a_folder(name, then, move || return search.look());
            }
            // A session without a record opens by its path, and the open writes the record.
            None => self.wait_for_a_folder(name, then, move || return look_at_saved_folder(&root, holds_a_place)),
        }
    }

    /// Open the system's music folder,
    /// for a player that never had a folder.
    /// `find` asks the drive,
    /// so the looking thread calls it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// restoreDefaultFolder(find: () => string | undefined): void
    /// ```
    pub(crate) fn restore_default_folder(
        &mut self,
        find: fn() -> Option<PathBuf>,
    ) {
        self.wait_for_a_folder(
            "Music".to_string(),
            OnceThere::Restore {
                saved_root: None,
                selected: None,
                position: 0.0,
            },
            move || match find() {
                // The music folder of a system that denies it (macOS privacy protection) is waited for too.
                Some(root) => return unless_denied(root, None),
                None => return Looked::NothingToOpen,
            },
        );
    }

    /// Open the folder or file the command line named.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// openPath(path: string, play: boolean): void
    /// ```
    pub(crate) fn open_path(
        &mut self,
        path: PathBuf,
        play: bool,
    ) {
        let name: String = crate::controller_measures::display_name_of(&path);
        self.wait_for_a_folder(name, OnceThere::Open { play }, move || return look_at_named_path(&path));
    }

    /// Waits for a folder that was opened and turned out to be denied:
    /// says so at once and opens it when it may be read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitForADeniedFolder(root: string, play: boolean): void
    /// ```
    pub(crate) fn wait_for_a_denied_folder(
        &mut self,
        root: PathBuf,
        play: bool,
    ) {
        let name: String = crate::controller_measures::display_name_of(&root);
        self.emit(Update::FolderDenied {
            // `.clone()` copies the name, which the wait keeps too.
            name: name.clone(),
        });
        self.wait_for_a_folder(name, OnceThere::Open { play }, move || return look_at_saved_folder(&root, false));
    }

    /// Wait for the folder that went away,
    /// to take it up again under the same path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitForTheFolderAgain(root: string): void
    /// ```
    pub(crate) fn wait_for_the_folder_again(
        &mut self,
        root: PathBuf,
    ) {
        // A folder with tracks that is empty now is what an unplugged drive leaves.
        let holds_a_place: bool = !self.queue.is_empty();
        let name: String = crate::controller_measures::display_name_of(&root);
        self.wait_for_a_folder(name, OnceThere::Rejoin, move || {
            return look_at_saved_folder(&root, holds_a_place)
        });
    }

    /// Hold a new wait,
    /// which ends any wait before it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitForAFolder(name: string, then: OnceThere, look: () => Looked): void
    /// ```
    fn wait_for_a_folder(
        &mut self,
        name: String,
        then: OnceThere,
        look: impl FnMut() -> Looked + Send + 'static,
    ) {
        self.folder_wait = Some(FolderWait {
            waiting: Waiting::start(
                look,
                LOOK_AGAIN_AFTER,
                SILENCE_WORTH_TELLING,
                std::thread::current(),
            ),
            name,
            then,
        });
    }

    /// Act on what the wait heard,
    /// and say whether it heard anything.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pollFolderWait(): boolean
    /// ```
    pub(crate) fn poll_folder_wait(&mut self) -> bool {
        // What:     `let Some(x) = ... else { return }` takes the value out of an `Option` or leaves.
        //           `as_mut()` borrows it so it can be changed in place.
        // Why:      Most of the time there is no wait.
        // In TS you'd write (pseudocode):
        // ```ts
        // const wait = this.folderWait; if (!wait) return false;
        // ```
        let Some(wait) = self.folder_wait.as_mut() else {
            return false;
        };
        let Some(heard) = wait.waiting.poll() else {
            return false;
        };
        let name: String = wait.name.clone();
        // `matches!` asks whether the value fits the pattern.
        // A folder that went away has been told already, and the list stays.
        if matches!(wait.then, OnceThere::Rejoin) && !matches!(heard, Heard::Answered(Looked::Found { .. })) {
            return true;
        }
        match heard {
            Heard::NotAnswering => self.emit(Update::FolderAway {
                name,
                answering: false,
            }),
            Heard::Answered(Looked::Away) => self.emit(Update::FolderAway {
                name,
                answering: true,
            }),
            Heard::Answered(Looked::Denied) => self.emit(Update::FolderDenied {
                name,
            }),
            Heard::Answered(Looked::NotRecognized) => self.emit(Update::FolderNotRecognized {
                name,
            }),
            Heard::Answered(Looked::TwoFit) => self.emit(Update::FolderTwoFit {
                name,
            }),
            Heard::Answered(Looked::NothingToOpen) => {
                self.folder_wait = None;
                self.emit_source_root();
            }
            Heard::Answered(Looked::Found { root, select }) => {
                // `take()` moves the wait out and leaves `None`.
                let Some(finished) = self.folder_wait.take() else {
                    return false;
                };
                match finished.then {
                    OnceThere::Restore {
                        saved_root,
                        mut selected,
                        position,
                    } => {
                        if let Some(before) = saved_root
                            && before != root
                        {
                            selected = self.follow_the_folder(&before, &root, selected);
                        }
                        let mode: PlaybackMode = self.queue.playback_mode();
                        self.start_restore(root, selected, position, self.volume, mode);
                    }
                    OnceThere::Rejoin => self.folder_came_back(),
                    OnceThere::Open { play } => {
                        if !self.start_open_root_with_cache(&root, select.clone(), play) {
                            self.open_root_plain(root, select, play);
                        }
                    }
                }
            }
        }
        return true
    }

    /// Take the saved folder along to the path its drive is mounted at now:
    /// the session and the drive's record are told,
    /// and the saved track is given below the new path.
    /// Both files lie in the player's own folder,
    /// so no drive is asked.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// followTheFolder(before: string, now: string, selected?: string): string | undefined
    /// ```
    fn follow_the_folder(
        &mut self,
        before: &std::path::Path,
        now: &std::path::Path,
        selected: Option<PathBuf>,
    ) -> Option<PathBuf> {
        tracing::info!(before = %before.display(), now = %now.display(), "the music folder is back under another path");
        let mut session: Session = Session::load();
        if session.source_root.as_deref() == Some(before) {
            session.source_root = Some(now.to_path_buf());
            if let Err(error) = session.save() {
                tracing::warn!(?error, "the new path of the music folder was not saved");
            }
        }
        if let Some(app) = crate::identity::config_dir()
            && let Some(mut record) = remembered_for(&app, before)
        {
            record.folder = now.to_path_buf();
            store(&app, &record);
        }
        // What:     `?` leaves with `None` when no track is saved; `strip_prefix` gives its place below the old folder.
        // Why:      The restore matches whole paths.
        // In TS you'd write (pseudocode):
        // ```ts
        // return selected && join(now, relative(before, selected));
        // ```
        let track: PathBuf = selected?;
        match track.strip_prefix(before) {
            Ok(below) => return Some(now.join(below)),
            Err(_elsewhere) => return Some(track),
        }
    }

    /// Take the saved volume and mode at once,
    /// so they are shown and saved as they are while the folder is away.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takeSavedSettings(volume: number, mode: PlaybackMode): void
    /// ```
    pub(crate) fn take_saved_settings(
        &mut self,
        volume: f32,
        mode: PlaybackMode,
    ) {
        self.volume = volume;
        self.queue.set_playback_mode(mode);
        self.emit(Update::Volume(volume));
        self.emit(Update::PlaybackMode(mode));
    }

    /// Put back into a session about to be saved what the player does not know better.
    /// With no folder open the saved folder,
    /// track and position all stay.
    /// With the saved folder open and no track yet,
    /// the position stays,
    /// so a quit while the track is still being looked for does not lose it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// keepingWhatIsNotKnown(stored: Session, next: Session): Session
    /// ```
    pub(crate) fn keeping_what_is_not_known(
        &self,
        stored: Session,
        mut next: Session,
    ) -> Session {
        let no_folder: bool = self.source_root.is_none();
        let no_track_in_the_saved_folder: bool =
            self.queue.current_path().is_none() && stored.source_root == self.source_root;
        if no_folder {
            next.source_root = stored.source_root;
        }
        if no_folder || no_track_in_the_saved_folder {
            next.position_secs = stored.position_secs;
            next.position_written_at_nanos = stored.position_written_at_nanos;
        }
        return next
    }
}

/// Tests of the wait through the engine.
#[cfg(test)]
#[path = "controller_waiting_for_the_folder_tests.rs"]
mod tests;
