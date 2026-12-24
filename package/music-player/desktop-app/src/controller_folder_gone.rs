//! The controller while the open folder or its drive is away
//!
//! The list,
//! what is known of its tracks and the music in memory stay as they are.
//! Nothing is walked and nothing is written to the folder,
//! until the waiting that a start uses finds it again.

/// Import the watch over the open folder.
/// What:
///     `FolderPresence` looks at the folder's entry on a thread of its own.
/// Why:
///     The controller learns that the folder has gone without asking the drive itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderPresence } from './folder_presence';
/// ```
use crate::folder_presence::FolderPresence;
/// Import the controller.
/// What:
///     `Controller` is the player's state on the engine thread.
/// Why:
///     These are more of its methods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Controller } from './controller';
/// ```
use crate::controller::Controller;
/// Import what the controller tells the window.
/// What:
///     `Update` is the message the engine sends to the window.
/// Why:
///     The window says that the folder is away and that it is back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Update } from './command';
/// ```
use crate::command::Update;
/// Import the rest between two looks.
/// What:
///     `LOOK_AGAIN_AFTER` is how long the waiting at a start rests between looks.
/// Why:
///     A folder that is there is asked no more often than one that is away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LOOK_AGAIN_AFTER } from './waiting_for_a_folder';
/// ```
use crate::waiting_for_a_folder::LOOK_AGAIN_AFTER;
/// Import the path types.
/// What:
///     `Path` is a borrowed file path and `PathBuf` an owned one.
/// Why:
///     The unmarked files are handed to the window as owned paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The methods for a folder that goes away while the player runs.
impl Controller {
    /// Start watching the folder that was just opened,
    /// and leave the state of a folder that was away.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// watchPresence(root: string): void
    /// ```
    pub(crate) fn watch_presence(
        &mut self,
        root: &Path,
    ) {
        self.leave_the_folder_gone();
        // What:     `Some(...)` is the present value of an `Option`; the old watch is dropped by the assignment.
        // Why:      One folder is watched at a time.
        // In TS you'd write (pseudocode):
        // ```ts
        // this.folderPresence = FolderPresence.start(root, LOOK_AGAIN_AFTER);
        // ```
        self.folder_presence = Some(FolderPresence::start(
            root.to_path_buf(),
            LOOK_AGAIN_AFTER,
            std::thread::current(),
        ));
    }

    /// Tell the window the folder is no longer away,
    /// when it was.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// leaveTheFolderGone(): void
    /// ```
    fn leave_the_folder_gone(&mut self) {
        if !self.music_folder_start.folder_gone {
            return;
        }
        self.music_folder_start.folder_gone = false;
        self.emit(Update::FolderBack);
    }

    /// Whether the watch has found the folder gone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pollFolderPresence(): boolean
    /// ```
    pub(crate) fn poll_folder_presence(&mut self) -> bool {
        // What:     `is_some_and` runs the closure only when there is a watch.
        // Why:      Without a folder there is nothing to lose.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.folderPresence?.hasGone()) return false;
        // ```
        if !self.folder_presence.as_ref().is_some_and(FolderPresence::has_gone) {
            return false;
        }
        self.folder_went_away();
        return true
    }

    /// Keep everything and wait for the folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// folderWentAway(): void
    /// ```
    pub(crate) fn folder_went_away(&mut self) {
        // Another folder on its way in replaces this one, so nothing is said about it.
        if self.music_folder_start.folder_gone || self.folder_wait.is_some() {
            return;
        }
        // What:     `let Some(root) = ... else` leaves early without a folder; `.clone()` copies the path.
        // Why:      The wait below keeps its own copy.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.sourceRoot === undefined) return;
        // ```
        let Some(root) = self.source_root.clone() else {
            return;
        };
        tracing::info!(root = %root.display(), "the opened folder is gone; the list and the music in memory stay");
        self.music_folder_start.folder_gone = true;
        self.folder_presence = None;
        self.forget_folder_questions();
        self.refresh.reset();
        // A file that could not be read as it left was not broken: its mark is taken back.
        let unmarked: Vec<PathBuf> = self.forget_reports_of_missing_files();
        let name: String = crate::controller_measures::display_name_of(&root);
        if self.queue.is_empty() {
            // A window without rows shows the pane of a start whose folder is away.
            self.emit(Update::FolderAway {
                name: name.clone(),
                answering: true,
            });
        }
        self.emit(Update::FolderGone {
            name,
            unmarked,
        });
        self.wait_for_the_folder_again(root);
    }

    /// Drop the reports of files that had no size and time to remember,
    /// which are files that were not there.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// forgetReportsOfMissingFiles(): string[]
    /// ```
    fn forget_reports_of_missing_files(&self) -> Vec<PathBuf> {
        // What:     `lock` takes the map for this thread alone until `reported` goes out of scope.
        // Why:      The sweep threads share it.
        // In TS you'd write (pseudocode):
        // ```ts
        // const reported = this.reportedUnplayable;
        // ```
        let mut reported =
            crate::mutex_poison_recovery::lock_recovering_from_poison(&self.reported_unplayable);
        let mut missing: Vec<PathBuf> = Vec::new();
        // What:     `for (path, version) in reported.iter()` walks the map's pairs by reference.
        // Why:      `None` as the version means the file could not be looked at.
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [path, version] of reported) if (version === undefined) missing.push(path);
        // ```
        for (path, version) in reported.iter() {
            if version.is_none() {
                missing.push(path.clone());
            }
        }
        for path in &missing {
            reported.remove(path);
        }
        return missing
    }

    /// What the folder's return does:
    /// watch it again,
    /// write what could not be written,
    /// and compare the list with the drive.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// folderCameBack(): void
    /// ```
    pub(crate) fn folder_came_back(&mut self) {
        // A new watch on the new entry; this also tells the window.
        self.rewatch_source_root();
        self.write_owed_listening_state();
        self.request_facts_flush();
        self.ask_what_changed(crate::change_set::Change::Everything);
    }

    /// Whether `path` can be played now.
    /// With the folder away only a file held in memory can.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// canBeRead(path: string): boolean
    /// ```
    pub(crate) fn can_be_read(
        &self,
        path: &Path,
    ) -> bool {
        return !self.music_folder_start.folder_gone || self.read_ahead.holds(path)
    }

    /// Tell the person that what they asked for is in the folder that is away.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// answerFolderGone(): void
    /// ```
    pub(crate) fn answer_folder_gone(&self) {
        let Some(root) = self.source_root.as_ref() else {
            return;
        };
        self.emit(Update::TapFolderGone {
            name: crate::controller_measures::display_name_of(root),
        });
    }

    /// After the person moved the selection from `before`:
    /// when the new row cannot be read,
    /// go back and say why.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// refusedBecauseFolderGone(before: number | undefined): boolean
    /// ```
    pub(crate) fn refused_because_folder_gone(
        &mut self,
        before: Option<usize>,
    ) -> bool {
        // What:     `match` on the selected path; `Some(path)` binds it, `None` means nothing is selected.
        // Why:      Without a selection there is nothing to refuse.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (current === undefined || this.canBeRead(current)) return false;
        // ```
        match self.queue.current_path() {
            Some(path) if !self.can_be_read(path) => {}
            _ => return false,
        }
        self.select_again(before);
        self.answer_folder_gone();
        return true
    }

    /// Put the selection back where it was.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// selectAgain(before: number | undefined): void
    /// ```
    pub(crate) fn select_again(
        &mut self,
        before: Option<usize>,
    ) {
        if let Some(index) = before {
            // The answer is the index again, which is already known.
            let _index = self.queue.restore_index_preserving_page(index);
            return;
        }
        self.queue.clear_selection();
    }
}

/// Tests of a folder that goes away while the player runs.
#[cfg(test)]
#[path = "controller_folder_gone_tests.rs"]
mod tests;
