//! A visit:
//! what is opened from outside (D171).
//! The folder the person chose,
//! and their place in it,
//! stay in the session file as they were while another folder is shown.

/// What:
///     `Path` is a borrowed file path,
///     the sibling of the owned `PathBuf`.
/// Why:
///     Folders are compared here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;

/// What:
///     `PathBuf` is an owned file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     The folder and song to open are handed in to keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;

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

/// What:
///     `Command` is what the window asks of the engine.
/// Why:
///     Play is asked for as the Play button asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from './command';
/// ```
use crate::command::Command;

/// What:
///     `PendingOpenKind` says what an opening is to do once its list has come.
/// Why:
///     A song named meanwhile changes that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PendingOpenKind } from './controller_music_folder';
/// ```
use crate::controller_music_folder::PendingOpenKind;

/// What:
///     `Session` is the record saved for the next start.
/// Why:
///     It names the folder the person chose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Session } from './session';
/// ```
use crate::session::Session;

/// What:
///     `RowActivation` says what a press on a song does:
///     select it,
///     or select and play it.
/// Why:
///     A song named for the open folder is taken like a song pressed in the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RowActivation } from './row_activation';
/// ```
use crate::row_activation::RowActivation;

/// What:
///     `fn note_the_visit(session: &mut Session, root: &Path)` marks the session when a visit may write into the
///     music folder's record that the chosen folder reads:
///     one of the two lies inside the other.
///     `&mut` lends the record to be changed.
/// Why:
///     The next start would otherwise take the visit's newer place out of that record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteTheVisit(session: Session, root: string): void
/// ```
fn note_the_visit(
    session: &mut Session,
    root: &Path,
) {
    // `let ... else` takes the chosen folder out of the `Option`, or leaves when none was chosen.
    let Some(chosen) = session.source_root.as_deref() else {
        return;
    };
    if root != chosen && (root.starts_with(chosen) || chosen.starts_with(root)) {
        session.visited_since_the_place = true;
    }
}

/// The controller's methods for a visit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Controller { visitTheFolder() {} }
/// ```
impl Controller {
    /// Open the folder that what was named from outside came to,
    /// and select the song.
    /// `Auto-play on select` decides whether a selected song plays;
    /// `--start-playing` plays in any case.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// visitTheFolder(root: string, select: string | undefined, startPlaying: boolean, autoPlay: boolean): void
    /// ```
    pub(crate) fn visit_the_folder(
        &mut self,
        root: PathBuf,
        select: Option<PathBuf>,
        start_playing: bool,
        auto_play: bool,
    ) {
        // The folder open already is read again only when it has gone meanwhile.
        if self.source_root.as_deref() == Some(root.as_path())
            && !self.music_folder_start.folder_gone
        {
            self.emit_source_root();
            self.select_in_the_open_folder(select, start_playing, auto_play);
            return;
        }
        // The place in the chosen folder is written while it is still what is open.
        if self.source_root.is_some() {
            self.save_session();
        }
        // `!=` compares the two `Option`s: no chosen folder differs from every folder.
        self.music_folder_start.away_from_the_chosen_folder =
            Session::load().source_root.as_deref() != Some(root.as_path());
        if self.music_folder_start.away_from_the_chosen_folder
            && let Err(error) = Session::update(root.as_path(), note_the_visit)
        {
            tracing::warn!(
                ?error,
                "the visit was not noted; the next start may show its place"
            );
        }
        let play: bool = start_playing || (auto_play && select.is_some());
        if self.start_open_root_with_cache(&root, select.clone(), play) {
            if select.is_some()
                && let Some(pending) = self.music_folder_start.pending_open.as_mut()
                && let PendingOpenKind::OpenRoot {
                    load_at_once,
                    ..
                } = &mut pending.kind
            {
                *load_at_once = true;
            }
        } else if select.is_some() {
            self.open_root_plain_with_the_named_song_at_once(root, select, play);
        } else {
            self.open_root_plain(root, select, play);
        }
    }

    /// Give the song to the opening whose list has not come yet,
    /// and say whether there was one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// handToThePendingOpening(select: string | undefined, play: boolean): boolean
    /// ```
    fn hand_to_the_pending_opening(
        &mut self,
        select: Option<&PathBuf>,
        play: bool,
    ) -> bool {
        // `as_mut()` borrows the value inside the `Option` so it can be changed in place.
        let Some(pending) = self.music_folder_start.pending_open.as_mut() else {
            return false;
        };
        let Some(song) = select else {
            return true;
        };
        let place = match &pending.kind {
            PendingOpenKind::Restore {
                place,
                ..
            }
            | PendingOpenKind::OpenRoot {
                place,
                ..
            } => place.clone(),
        };
        pending.kind = PendingOpenKind::OpenRoot {
            select: Some(song.clone()),
            play,
            place,
            // The song was named from outside, so it sounds before the list is there.
            load_at_once: true,
        };
        return true;
    }

    /// Select a song of the folder that is open,
    /// reading nothing again.
    /// A song that is current goes on;
    /// it is neither paused nor started by `Auto-play on select`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// selectInTheOpenFolder(select: string | undefined, startPlaying: boolean, autoPlay: boolean): void
    /// ```
    fn select_in_the_open_folder(
        &mut self,
        select: Option<PathBuf>,
        start_playing: bool,
        auto_play: bool,
    ) {
        let play: bool = start_playing || (auto_play && select.is_some());
        // The list may still be on its way; the opening that brings it takes over the song.
        if self.hand_to_the_pending_opening(select.as_ref(), play) {
            return;
        }
        let Some(song) = select else {
            if start_playing {
                self.start_playing();
            }
            return;
        };
        if self.queue.current_path() == Some(&song) {
            if start_playing {
                self.start_playing();
            }
            return;
        }
        // A song of the list is selected as a press selects it, and started like Play when it is to play.
        if let Some(found) = self.queue.position_of_path(&song) {
            self.select_row(found);
            if play {
                self.handle_command(Command::Play);
            }
            return;
        }
        // A walk that still runs has shown the song as a row, and the list has not got it yet.
        let shown = &self.folder_questions.rows;
        let mut at: Option<usize> = None;
        for row in 0..shown.len() {
            if shown.get(row) == Some(&song) {
                at = Some(row);
                break;
            }
        }
        // `let ... else` takes the row out of the `Option`, or leaves.
        let Some(row) = at else {
            // While the list is on its way the song sounds at once, as a press during the walk does.
            let list_is_on_its_way: bool = self.folder_questions.is_opening()
                || self.music_folder_start.look.is_some();
            if list_is_on_its_way {
                self.press_the_song_while_the_list_comes(&song, play);
            } else {
                tracing::info!(path = %song.display(), "the named song is not in the open folder's list");
            }
            return;
        };
        let activation: RowActivation = if play {
            RowActivation::SelectAndPlay
        } else {
            RowActivation::SelectOnly
        };
        self.press_row(row, &song, activation);
    }
}

/// Tests of visits through the controller and the engine.
#[cfg(test)]
#[path = "controller_visit_tests.rs"]
mod tests;
