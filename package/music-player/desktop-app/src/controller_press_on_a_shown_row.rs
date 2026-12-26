//! What a press on a shown row does.
//! The window's list can be older than the engine's (it is applied later,
//! about half a second at a million songs),
//! so the press names the song and the row is only where to look first.

/// Imports the paths that name the pressed song.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the command a press becomes once it has found its row.
use crate::command::Command;
/// Imports the controller the methods belong to.
use crate::controller::Controller;
/// Imports what a press asks of its row.
use crate::row_activation::RowActivation;

/// Methods of `Controller` for a press on a shown row.
impl Controller {
    /// Answers a press on the song shown at `row`:
    /// toggles it,
    /// or selects it and starts it when asked.
    /// A song that the engine no longer holds is answered with nothing.
    pub(crate) fn press_row(
        &mut self,
        row: usize,
        path: &Path,
        activation: RowActivation,
    ) {
        if activation == RowActivation::TogglePlay
            && self.queue.current_path().map(PathBuf::as_path) == Some(path)
        {
            self.handle_command(Command::TogglePlay);
            return;
        }
        if !self.select_shown_song(row, path) {
            tracing::info!(path = %path.display(), row, "the pressed song is no longer in the list; the press does nothing");
            return;
        }
        if self.open_given_up {
            return;
        }
        if activation != RowActivation::SelectOnly {
            self.handle_command(Command::Play);
        }
    }

    /// Selects the song with this path,
    /// and says whether it was found.
    /// The rows of a running walk and an unchanged list answer by the row;
    /// a changed list is asked for the path,
    /// which halves a list in walk order.
    fn select_shown_song(
        &mut self,
        row: usize,
        path: &Path,
    ) -> bool {
        if self.folder_questions.rows.get(row).map(PathBuf::as_path) == Some(path) {
            return self.press_walked_row(row);
        }
        let at: Option<usize> =
            if self.queue.shared_tracks().get(row).map(PathBuf::as_path) == Some(path) {
                Some(row)
            } else {
                self.queue.position_of_path(path)
            };
        let Some(found) = at else {
            return false;
        };
        self.select_row(found);
        return true;
    }

    /// Makes row `index` of the engine's list current and loads it paused.
    pub(crate) fn select_row(
        &mut self,
        index: usize,
    ) {
        let before = self.queue.current_index();
        // `Queue::play_index` only moves the cursor and rebuilds the page scope; a number past the list is ignored.
        // As for Next: what plays from memory goes on while the folder is gone.
        if self.queue.play_index(index).is_none() || self.refused_because_folder_gone(before) {
            return;
        }
        // Only the chosen track is loaded, so its name and duration show. D128: an unreadable file keeps its row
        // selected; `load_current` would move the selection to the next playable file.
        self.load_selected();
        if self.open_given_up {
            return;
        }
        // Selecting never plays (D124). While the folder is looked at, what plays goes on; the answer pauses it
        // or leaves it.
        if self.waiting_failures.chosen.is_none() {
            self.set_playing(false);
        }
    }
}
