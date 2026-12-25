//! What the player does when its drive brings the music folder back under another path

/// Import the controller this file adds methods to.
/// What:
///     The type that owns playback and the open library.
/// Why:
///     The folder it holds is what moves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Controller } from './controller.ts';
/// ```
use crate::controller::Controller;

/// Import the playback mode.
/// What:
///     In order,
///     repeat or one of the shuffles.
/// Why:
///     The restore at the new path keeps it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlaybackMode } from './command.ts';
/// ```
use crate::command::PlaybackMode;

/// Import the drive's record.
/// What:
///     The reading and writing of what is kept about the music folder's drive.
/// Why:
///     The record takes the new path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rememberedFor, store } from './drive_of_the_folder.ts';
/// ```
use crate::drive_of_the_folder::{
    number_this_opening,
    remembered_for,
    store,
};

/// Import the session record.
/// What:
///     What the player saves between runs.
/// Why:
///     The session takes the new path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Session } from './session.ts';
/// ```
use crate::session::Session;

/// Import the owned path.
/// What:
///     `PathBuf` is a path that owns its bytes.
/// Why:
///     The new paths are handed on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;

/// Give a stored session that names the folder's old path the new one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renameTheFolder(session: Session, [before, now]: [string, string]): void
/// ```
fn rename_the_folder(session: &mut Session, (before, now): (&std::path::Path, &std::path::Path)) {
    if session.source_root.as_deref() == Some(before) {
        session.source_root = Some(now.to_path_buf());
    }
}

/// The methods for a folder found under another path.
impl Controller {
    /// Take the folder that went away back into use when it is at its path again,
    /// and open it at its saved place when its drive brought it back under another path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rejoinOrFollow(now: string): void
    /// ```
    pub(crate) fn rejoin_or_follow(
        &mut self,
        now: PathBuf,
    ) {
        // `.clone()` copies the open folder's path, so that `self` can be changed below.
        let Some(before) = self.source_root.clone() else {
            return self.folder_came_back();
        };
        if before == now {
            return self.folder_came_back();
        }
        // The drive is back under another path: the restore below loads the track from there.
        drop(self.stop_letting_go());
        // During a visit the session holds the chosen folder's place, so the visit's own is taken from the player.
        let playing_here: Option<PathBuf> = self.queue.current_path().cloned();
        let position_here: f64 = self.audible_secs();
        // The place is stored under the old path before the session is read, so the newest one is followed.
        self.leave_the_folder();
        let session: Session = Session::load();
        let mut saved: Option<PathBuf> = None;
        let mut position: f64 = session.position_secs;
        if self.music_folder_start.away_from_the_chosen_folder {
            saved = playing_here;
            position = position_here;
        } else if let Some(below) = session.selected {
            saved = Some(before.join(below));
        }
        let selected: Option<PathBuf> = self.follow_the_folder(&before, &now, saved);
        let mode: PlaybackMode = self.queue.playback_mode();
        self.start_restore(now, selected, position, self.volume, mode);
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
    pub(crate) fn follow_the_folder(
        &mut self,
        before: &std::path::Path,
        now: &std::path::Path,
        selected: Option<PathBuf>,
    ) -> Option<PathBuf> {
        tracing::info!(before = %before.display(), now = %now.display(), "the music folder is back under another path");
        // A place stored after this would name the old path again.
        self.leave_the_folder();
        // What:     `update` changes the session file with no other writer in between.
        // Why:      Only a session that still names the old path is given the new one.
        // In TS you'd write (pseudocode):
        // ```ts
        // Session.update([before, now], renameTheFolder);
        // ```
        let saved = Session::update((before, now), rename_the_folder);
        if let Err(error) = saved {
            tracing::warn!(?error, "the new path of the music folder was not saved");
        }
        // An opening still asking about the old path must not write it back over the new one.
        let _overtaken: u64 = number_this_opening();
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
}
