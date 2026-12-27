//! The controller while the open folder or its drive is away
//!
//! The list,
//! what is known of its tracks and the music in memory stay as they are.
//! Nothing is walked and nothing is written to the folder,
//! until the waiting that a start uses finds it again.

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
/// Import the path types.
/// What:
///     `Path` is a borrowed file path and `PathBuf` an owned one.
/// Why:
///     The failures that wait keep their files as owned paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the length of time.
/// What:
///     `Duration` is a length of time.
/// Why:
///     The longest rest between two looks while music plays is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const restMs: number = 60_000;
/// ```
use std::time::Duration;

/// The longest a playing player goes without looking at its folder when nothing hints at a loss.
/// It is needed because no system reports every loss:
/// Linux says nothing of an unmounted drive,
/// Windows nothing of a rename of the watched folder,
/// and no system something of a share whose far side stops answering.
/// The owner's limit is one look a minute while music plays,
/// and none while the player is paused.
const LOOK_WITHOUT_A_HINT_AFTER: Duration = Duration::from_secs(60);

/// Failures to open or read files that wait for a look at the folder:
/// until it answers,
/// nobody knows whether the file or the folder is at fault.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WaitingFailures = { chosen?: string; walked?: string; unreadable: [string, number | undefined][] };
/// ```
#[derive(Default)]
pub(crate) struct WaitingFailures {
    /// The file of a row the person chose.
    pub(crate) chosen: Option<PathBuf>,
    /// Whether [chosen] has no sound.
    pub(crate) chosen_no_sound: bool,
    /// The file Next,
    /// Previous or the end of a track came to.
    pub(crate) walked: Option<PathBuf>,
    /// Files walked past on the way to one that opened.
    pub(crate) skipped: Vec<PathBuf>,
    /// Files walked past that have no sound.
    pub(crate) skipped_no_sound: Vec<PathBuf>,
    /// Files a measuring sweep could not decode,
    /// with their versions.
    pub(crate) unreadable: Vec<(PathBuf, Option<u64>)>,
    /// The row that was selected before the last move.
    pub(crate) moved_from: Option<usize>,
    /// Whether a person made that move,
    /// and so is owed an answer.
    pub(crate) moved_by_person: bool,
    /// Set while a move of Next,
    /// Previous or the end of a track loads its file:
    /// a file that does not open then waits for a look at the folder before another is tried.
    pub(crate) walk_waits: bool,
    /// Set while the walk runs that a look has just allowed,
    /// so that it asks for no second one.
    pub(crate) walk_follows_a_look: bool,
    /// When the folder was last looked at,
    /// on the clock of the listening state.
    pub(crate) looked_at_nanos: u64,
}

/// What a drop of the waiting failures costs is counted on the thread that drops them,
/// so a test sees when the controller lets a whole library of them go.
impl Drop for WaitingFailures {
    /// Count the failures that are freed here.
    fn drop(&mut self) {
        crate::walked::note(
            self.unreadable.len() + self.skipped.len() + self.skipped_no_sound.len(),
        );
    }
}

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
        // Whatever waited on the folder before has nothing to say about this one, and a whole library of it is freed elsewhere.
        let left: WaitingFailures = std::mem::take(&mut self.waiting_failures);
        crate::prepared_track_list::free_elsewhere(left);
        self.waiting_failures.looked_at_nanos = self.listening_now_nanos();
        // What:     `Some(...)` is the present value of an `Option`; the old thread is ended by the assignment.
        // Why:      One folder is looked at.
        // In TS you'd write (pseudocode):
        // ```ts
        // this.folderPresence = FolderPresence.start(root);
        // ```
        self.folder_presence = Some(FolderPresence::start(
            root.to_path_buf(),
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

    /// Something hints that the folder may have gone:
    /// look,
    /// on the other thread.
    /// Answers whether a look was asked for,
    /// which is not so without a folder or with one known to be away.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lookAtTheFolder(): boolean
    /// ```
    pub(crate) fn look_at_the_folder(&mut self) -> bool {
        if self.music_folder_start.folder_gone {
            return false;
        }
        let now: u64 = self.listening_now_nanos();
        // What:     `let Some(presence) = self.folder_presence.as_mut() else` borrows the thread's owner or leaves.
        // Why:      With no folder open there is nothing to look at.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.folderPresence) return false;
        // ```
        let Some(presence) = self.folder_presence.as_mut() else {
            return false;
        };
        presence.look();
        self.waiting_failures.looked_at_nanos = now;
        return true;
    }

    /// Look once a minute while music plays,
    /// and act on a look that has answered.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pollFolderPresence(): boolean
    /// ```
    pub(crate) fn poll_folder_presence(&mut self) -> bool {
        let since: u64 = self
            .listening_now_nanos()
            .saturating_sub(self.waiting_failures.looked_at_nanos);
        // `as_nanos` counts in a wider number than the clock here holds; a minute fits.
        if self.audio.is_playing() && u128::from(since) >= LOOK_WITHOUT_A_HINT_AFTER.as_nanos() {
            self.look_at_the_folder();
        }
        // While the folder is still being opened the answer waits:
        // the opening may yet install a list, and a plain opening after it would call a gone folder back.
        if self.music_folder_start.pending_open.is_some() {
            return false;
        }
        return self.act_on_a_look();
    }

    /// Act on a look that has answered,
    /// if one has.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// actOnALook(): boolean
    /// ```
    fn act_on_a_look(&mut self) -> bool {
        // What:     `and_then` runs the method only when there is a thread's owner, and passes its `Option` on.
        // Why:      Most of the time nothing has answered.
        // In TS you'd write (pseudocode):
        // ```ts
        // const gone = this.folderPresence?.answer(); if (gone === undefined) return false;
        // ```
        let Some(gone) = self
            .folder_presence
            .as_mut()
            .and_then(FolderPresence::answer)
        else {
            return false;
        };
        if gone {
            self.folder_went_away();
        } else {
            self.say_what_failed();
        }
        return true;
    }

    /// Load the track a move has come to.
    /// A file that does not open waits for a look at the folder;
    /// what plays goes on meanwhile.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// loadAfterAMove(): void
    /// ```
    pub(crate) fn load_after_a_move(&mut self) {
        self.waiting_failures.walk_waits = true;
        let loaded: bool = self.load_current();
        self.waiting_failures.walk_waits = false;
        if self.open_given_up {
            return;
        }
        if !loaded && self.waiting_failures.walked.is_none() {
            self.set_playing(false);
        }
    }

    /// Report the files a walk skipped once a look has found the folder there.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reportAfterALook(files: string[]): void
    /// ```
    pub(crate) fn report_after_a_look(
        &mut self,
        files: Vec<PathBuf>,
        no_sound_files: Vec<PathBuf>,
    ) {
        if files.is_empty() && no_sound_files.is_empty() {
            return;
        }
        if !self.waiting_failures.walk_follows_a_look && self.look_at_the_folder() {
            self.waiting_failures.skipped.extend(files);
            self.waiting_failures
                .skipped_no_sound
                .extend(no_sound_files);
            return;
        }
        self.report_unplayable(files);
        self.report_no_sound(no_sound_files);
    }

    /// The folder is there,
    /// so what failed is the files' own fault:
    /// say it now.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sayWhatFailed(): void
    /// ```
    fn say_what_failed(&mut self) {
        // What:     `take` moves the value out and leaves the empty one.
        // Why:      Each failure is told once.
        // In TS you'd write (pseudocode):
        // ```ts
        // const unreadable = this.waiting.unreadable; this.waiting.unreadable = [];
        // ```
        let unreadable = std::mem::take(&mut self.waiting_failures.unreadable);
        if !unreadable.is_empty() {
            self.take_unreadable(unreadable);
        }
        let skipped: Vec<PathBuf> = std::mem::take(&mut self.waiting_failures.skipped);
        self.report_unplayable(skipped);
        let skipped_no_sound: Vec<PathBuf> =
            std::mem::take(&mut self.waiting_failures.skipped_no_sound);
        self.report_no_sound(skipped_no_sound);
        // A row that is no longer the selected one was left behind by a later press.
        if let Some(path) = self.waiting_failures.chosen.take()
            && self.queue.current_path() == Some(&path)
        {
            let no_sound = std::mem::take(&mut self.waiting_failures.chosen_no_sound);
            self.unload_track();
            if no_sound {
                self.answer_no_sound_choice(&path);
            } else {
                self.answer_unplayable_choice(&path);
            }
            self.emit_now_playing(&path, 0.0);
            self.set_playing(false);
        }
        if let Some(path) = self.waiting_failures.walked.take()
            && self.queue.current_path() == Some(&path)
        {
            // The same walk past unreadable files as before, this time knowing the folder is there.
            // What it skips is told at once: the look that allowed it has just answered.
            self.waiting_failures.walk_follows_a_look = true;
            let loaded: bool = self.load_current();
            self.waiting_failures.walk_follows_a_look = false;
            if self.open_given_up {
                return;
            }
            if !loaded {
                self.set_playing(false);
            }
        }
    }

    /// The folder has gone:
    /// the failures were its fault.
    /// The selection goes back where it was,
    /// and a person who asked for a track is told where it is.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// dropWhatFailed(): void
    /// ```
    fn drop_what_failed(&mut self) {
        let waiting: WaitingFailures = std::mem::take(&mut self.waiting_failures);
        // A failed walk or sweep waits with as many paths as the library: freed elsewhere, not on the controller.
        let chosen: bool = waiting.chosen.is_some() || waiting.walked.is_some();
        let moved_from: Option<usize> = waiting.moved_from;
        let moved_by_person: bool = waiting.moved_by_person;
        crate::prepared_track_list::free_elsewhere(waiting);
        if !chosen {
            return;
        }
        self.select_again(moved_from);
        if moved_by_person {
            self.answer_folder_gone();
            return;
        }
        // The end of a track: playback stops on the finished one, which is in memory.
        self.set_playing(false);
        if !self.load_current() && !self.open_given_up {
            self.emit_no_track();
        }
    }

    /// Wait in a test for the looks that are out,
    /// as the engine would at its next turns.
    #[cfg(test)]
    pub(crate) fn await_the_look_in_a_test(&mut self) {
        if self.folder_questions.answers_are_polled_in_a_test
            || self
                .source_root
                .as_deref()
                .is_some_and(crate::folder_question::hung_drive::is_hung)
        {
            return;
        }
        let deadline = std::time::Instant::now() + Duration::from_secs(120);
        while self
            .folder_presence
            .as_ref()
            .is_some_and(FolderPresence::is_looking)
        {
            assert!(
                std::time::Instant::now() < deadline,
                "the look did not answer"
            );
            if !self.act_on_a_look() {
                std::thread::park_timeout(Duration::from_micros(200));
            }
        }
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
            ejected: self.an_eject_was_announced(),
        });
        self.drop_what_failed();
        self.wait_for_the_folder_again(root);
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
        let left = self.stop_letting_go();
        // A new watch on the new entry; this also tells the window.
        self.rewatch_source_root();
        self.write_owed_listening_state();
        self.request_facts_flush();
        self.ask_what_changed(monochromatic_debounced_folder_watch::Change::Everything);
        // Loaded again at its place, paused.
        self.load_the_left_track(left, false);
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
        // Nothing is opened from a drive that is leaving: only what is all in memory is read.
        if self.is_leaving(path) {
            return self.read_ahead.holds_whole(path);
        }
        return !self.music_folder_start.folder_gone || self.read_ahead.holds(path);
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
            // `_` is every other case.
            _ => {
                // Should the file not open, this is where the selection goes back to if the folder is why.
                self.waiting_failures.moved_from = before;
                self.waiting_failures.moved_by_person = true;
                return false;
            }
        }
        self.select_again(before);
        self.answer_folder_gone();
        return true;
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
