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
    /// Open a folder that was chosen and may not be read yet.
    Open {
        /// Whether to start playing.
        play: bool,
    },
    /// Open what was named from outside,
    /// which is a visit (D171).
    Visit {
        /// Whether `--start-playing` was given.
        start_playing: bool,
        /// The `Auto-play on select` setting.
        auto_play: bool,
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
    if monochromatic_drive_answer::system_denies_listing(&root) {
        return Looked::Denied;
    }
    return Looked::Found {
        root,
        select,
    };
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

    /// Open the folders and songs named from outside (the command line),
    /// under the first one's name while they are asked about.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// openNamed(paths: string[], startPlaying: boolean, autoPlay: boolean): void
    /// ```
    pub(crate) fn open_named(
        &mut self,
        paths: Vec<PathBuf>,
        start_playing: bool,
        auto_play: bool,
    ) {
        // `first()` is the first path or nothing; a command that names nothing opens nothing.
        let Some(first) = paths.first() else {
            return;
        };
        let name: String = crate::controller_measures::display_name_of(first);
        let then = OnceThere::Visit { start_playing, auto_play };
        // Tests may lend the mount points, asking and wait; otherwise this computer's are used.
        #[cfg(test)]
        let how: Option<crate::named_paths::HowToLook> = self.named_paths_how.clone();
        self.wait_for_a_folder(name, then, move || {
            #[cfg(test)]
            {
                if let Some(lent) = how.as_ref() {
                    return crate::named_paths::look_with(&paths, &lent.mount_points, &lent.ask, lent.wait);
                }
            }
            return crate::named_paths::look_at_named_paths(&paths);
        });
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
        // Another drive may take the open folder's path while its own is away, so the drive is looked for here too.
        let mut record: Option<Remembered> = None;
        if let Some(app) = crate::identity::config_dir() {
            record = remembered_for(&app, &root);
        }
        match record {
            Some(known) => {
                let mut search = Search::new(known, ThisComputer);
                self.wait_for_a_folder(name, OnceThere::Rejoin, move || return search.look());
            }
            None => self.wait_for_a_folder(name, OnceThere::Rejoin, move || {
                return look_at_saved_folder(&root, holds_a_place)
            }),
        }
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
            Heard::Answered(Looked::TwoFit) => self.emit(Update::FolderTwoFit {
                name,
            }),
            Heard::Answered(Looked::NothingToOpen) => {
                self.folder_wait = None;
                self.emit_source_root();
            }
            Heard::Answered(Looked::OpenedSongs { songs, select }) => {
                // `take()` moves the wait out and leaves `None`.
                let Some(finished) = self.folder_wait.take() else {
                    return false;
                };
                match finished.then {
                    OnceThere::Visit { start_playing, auto_play } => {
                        self.visit_the_opened_songs(songs, select, start_playing, auto_play);
                    }
                    _ => tracing::warn!("songs named from outside came for an opening that was not a visit"),
                }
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
                        self.start_restore(root, selected, position, mode);
                    }
                    OnceThere::Rejoin => self.rejoin_or_follow(root),
                    OnceThere::Visit { start_playing, auto_play } => {
                        self.visit_the_folder(root, select, start_playing, auto_play);
                    }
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

    /// Take the saved mode at once,
    /// so it is shown and saved as it is while the folder is away.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takeSavedMode(mode: PlaybackMode): void
    /// ```
    pub(crate) fn take_saved_mode(
        &mut self,
        mode: PlaybackMode,
    ) {
        self.queue.set_playback_mode(mode);
        self.emit(Update::PlaybackMode(mode));
    }

    /// Put back into a session about to be saved what the player does not know better.
    /// With no folder open,
    /// and during a visit,
    /// the saved folder,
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
        // During a visit the folder shown is not the chosen one, so for the session no folder is open.
        let no_folder: bool = self.source_root.is_none() || self.music_folder_start.away_from_the_chosen_folder;
        if self.music_folder_start.away_from_the_chosen_folder {
            next.selected_sealed.clone_from(&stored.selected_sealed);
        }
        let no_track_in_the_saved_folder: bool =
            self.queue.current_path().is_none() && stored.source_root == self.source_root;
        if no_folder {
            // A readable name the file still holds leaves it here too, with its hash kept in its place.
            next.last_place = crate::session::place_by_hash_of(&stored);
            next.source_root = stored.source_root;
        }
        if no_folder || no_track_in_the_saved_folder {
            next.position_secs = stored.position_secs;
            next.position_written_at_nanos = stored.position_written_at_nanos;
            next.visited_since_the_place = stored.visited_since_the_place;
        } else if self.queue.current_path().is_none() {
            // Another folder than the stored one, and no track of it: the stored name, position and time belong to
            // the folder that was left. Kept, they would pass for a newer place than the one this folder records.
            next.selected_sealed = None;
            next.position_secs = 0.0;
            next.position_written_at_nanos = None;
        }
        return next
    }
}

/// Tests of the wait through the engine.
#[cfg(test)]
#[path = "controller_waiting_for_the_folder_tests.rs"]
mod tests;
