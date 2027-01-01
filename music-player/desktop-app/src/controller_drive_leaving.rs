//! What the controller does when the drive of the opened folder is being ejected:
//! it lets go of every file there,
//! answers the system from a thread of its own,
//! and goes on by itself when the eject is called off or the drive is back.
//! The person is told nothing.

/// The controller whose methods this file adds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Controller } from './controller.ts';
/// ```
use crate::controller::Controller;
/// The notices and the watch thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DriveNotice, DriveWatch, StartWatch } from './drive_watch.ts';
/// ```
use crate::drive_watch::{
    DriveNotice,
    DriveWatch,
    StartWatch,
};
/// The measuring's gate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SweepGate } from './sweep_gate.ts';
/// ```
use crate::sweep_gate::SweepGate;
/// What:
///     `Path` is a borrowed file path and `PathBuf` an owned one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///     `mpsc` is a queue between threads.
/// Why:
///     The music folder's worker says through one that its writes are done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new MessageChannel();
/// ```
use std::sync::mpsc;
/// What:
///     `Duration` is a length of time and `Instant` a moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now().
/// ```
use std::time::{
    Duration,
    Instant,
};

/// The longest the system waits for the player's answer.
/// Reading from a drive that does not answer cannot be ended,
/// so the answer then goes with that file still open.
/// Half of what `drive_watch.rs` asks the system to wait.
const ANSWER_WITHIN: Duration = Duration::from_secs(5);

/// The track that was taken out of the player because it was still read from the drive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LeftTrack = { path: string; seconds: number; wasPlaying: boolean };
/// ```
pub(crate) struct LeftTrack {
    /// Which file.
    path: PathBuf,
    /// The place of the last frame heard.
    seconds: f64,
    /// Whether it sounded.
    was_playing: bool,
}

/// What the controller keeps about the drive.
/// What:
///     `Option<T>` is a value that may be missing.
///     `#[derive(Default)]` writes the "everything empty" constructor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DriveState = { start?: StartWatch; watch?: DriveWatch; leaving?: string; left?: LeftTrack };
/// ```
#[derive(Default)]
pub(crate) struct DriveState {
    /// How to watch;
    /// unset in most tests,
    /// which then get no notices.
    pub(crate) start: Option<StartWatch>,
    /// The watch on the drive of the opened folder.
    watch: Option<DriveWatch>,
    /// The opened folder whose drive is being ejected or was pulled.
    leaving: Option<PathBuf>,
    /// Whether the system announced it,
    /// as it does when a person ejects.
    announced: bool,
    /// The track to load again.
    left: Option<LeftTrack>,
}

/// Methods for an ejected drive.
impl Controller {
    /// Watch drives from now on,
    /// waking `engine` for each notice.
    pub(crate) fn watch_drives_and_wake(
        &mut self,
        engine: std::thread::Thread,
    ) {
        #[cfg_attr(
            dylint_lib = "monochromatic_lint_closure",
            expect(
                avoidable_closure,
                reason = "the stored function outlives this call and needs the thread it wakes"
            )
        )]
        let start: StartWatch = Box::new(move |root| {
            return crate::drive_watch::watch_the_drive(root, engine.clone());
        });
        self.drive.start = Some(start);
    }

    /// Whether `path` lies in the folder whose drive is leaving.
    pub(crate) fn is_leaving(
        &self,
        path: &Path,
    ) -> bool {
        // What: `as_ref` borrows the value inside the `Option`; `let ... else` leaves when there is none.
        let Some(root) = self.drive.leaving.as_ref() else {
            return false;
        };
        return path.starts_with(root);
    }

    /// Whether the drive that is leaving was ejected,
    /// not pulled.
    pub(crate) fn an_eject_was_announced(&self) -> bool {
        return self.drive.announced;
    }

    /// Whether any eject is going on.
    pub(crate) fn a_drive_is_leaving(&self) -> bool {
        return self.drive.leaving.is_some();
    }

    /// Watch the drive of the folder that is open now and act on what was heard.
    /// `true` when something was.
    pub(crate) fn tend_drive_watch(&mut self) -> bool {
        self.forget_a_left_drive_if_elsewhere();
        // What: `&mut` lends the function so that it can be called, which may change it.
        if let Some(start) = &mut self.drive.start {
            // What: `as_deref` views the owned path as a borrowed one.
            let watched: Option<&Path> = match self.drive.watch.as_ref() {
                Some(watch) => Some(watch.path.as_path()),
                None => None,
            };
            if watched != self.source_root.as_deref() {
                self.drive.watch = self.source_root.as_deref().map(start);
            }
        }
        let mut heard: bool = false;
        loop {
            let Some(watch) = self.drive.watch.as_ref() else {
                break;
            };
            // What: `try_recv` takes a waiting message without sleeping.
            let Ok(notice) = watch.notices.try_recv() else {
                break;
            };
            heard = true;
            self.take_drive_notice(notice);
        }
        return heard;
    }

    /// Act on one notice.
    fn take_drive_notice(
        &mut self,
        notice: DriveNotice,
    ) {
        let gone: bool = self.music_folder_start.folder_gone;
        match notice {
            DriveNotice::UnmountRequested {
                asked,
                answer,
            } => {
                if self.source_root.is_none() || gone {
                    answer();
                    return;
                }
                if !self.a_drive_is_leaving() {
                    // Before letting go, which writes: a write that loses the race is not told.
                    self.drive.announced = true;
                    self.let_go_of_the_drive();
                }
                self.answer_once_nothing_is_open(asked, answer);
            }
            DriveNotice::RemovalCancelled | DriveNotice::Mounted => {
                // A drive that had gone comes back the way a gone folder does.
                if self.a_drive_is_leaving() && !gone {
                    self.go_on_with_the_drive();
                }
            }
            DriveNotice::Removed => {
                if !gone && !self.a_drive_is_leaving() {
                    self.let_go_of_the_drive();
                }
                // Nothing is left to hold: a walk reads on and finds the drive gone, as after a pull.
                crate::files_on_the_drive::hold_still_below(None);
                if !gone {
                    self.folder_went_away();
                }
            }
            DriveNotice::CannotTell => {
                tracing::debug!("this folder's drive gives no notice of an eject")
            }
        }
    }

    /// Close everything on the drive,
    /// without waiting for any of it.
    fn let_go_of_the_drive(&mut self) {
        let Some(root) = self.source_root.clone() else {
            return;
        };
        tracing::info!(root = %root.display(), "the drive is leaving; letting go of it");
        self.drive.leaving = Some(root);
        // The measuring stands still and every background reading ends.
        SweepGate::shared().set_drive_leaving(true);
        // A walk under way reads no further: an open folder keeps the drive busy too.
        crate::files_on_the_drive::hold_still_below(self.drive.leaving.as_deref());
        self.free_what_plays();
        self.read_ahead.let_go_of_unfinished();
        self.folder_presence = None;
        self.refresh.reset();
        if let Some(watcher) = self.watcher.as_mut() {
            watcher.unwatch();
            self.known_folders = None;
        }
        // The drive is leaving, so a refused watch of its folder is no lasting state now.
        self.forget_watch_refusal();
        self.flush_before_switch();
    }

    /// Keep what sounds when it is all in memory;
    /// else pause it and take it out.
    fn free_what_plays(&mut self) {
        let Some(path) = self.queue.current_path().cloned() else {
            return;
        };
        if self.source.is_none() {
            return;
        }
        let audible_is_whole: bool = self.read_ahead.holds_whole(&path);
        // The next track may already be decoding while the end of this one still sounds.
        // What: `match` asks the staged track, if there is one.
        let next_reads_the_drive: bool = match self.staged_path.as_ref() {
            Some((_, staged_path)) => !self.read_ahead.holds_whole(staged_path),
            None => false,
        };
        if audible_is_whole
            && self.audio.has_staged()
            && (next_reads_the_drive || self.source_reads_the_file())
        {
            self.seek(self.audible_secs());
        }
        if audible_is_whole && !self.source_reads_the_file() {
            return;
        }
        let was_playing: bool = self.audio.is_playing();
        let seconds: f64 = self.place_to_save();
        if was_playing {
            // Pausing also writes the place.
            self.set_playing(false);
        } else {
            self.flush_listening_state_now();
        }
        // What:
        //     `self.note_the_place_to_reach(seconds)` gives the place the song still has to reach to the
        //     controller's saved place, for the selected song.
        // Why:
        //     `unload_track` below drops the clock to its start, and a restore or a save after that must
        //     still know where the song stood.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.noteThePlaceToReach(seconds);
        // ```
        self.note_the_place_to_reach(seconds);
        self.unload_track();
        self.drive.left = Some(LeftTrack {
            path,
            seconds,
            was_playing,
        });
    }

    /// Whether the loaded decoder reads the drive itself instead of memory.
    fn source_reads_the_file(&self) -> bool {
        return match self.source.as_ref() {
            Some(source) => source.reads_the_file_itself(),
            None => false,
        };
    }

    /// Answer from a thread of its own,
    /// once the writes are done and no file is open.
    fn answer_once_nothing_is_open(
        &mut self,
        asked: Instant,
        answer: Box<dyn FnOnce() + Send>,
    ) {
        // What: `channel` makes the two ends of a queue.
        let (reached, written) = mpsc::channel::<()>();
        if let Some(library) = self.music_folder_start.library.as_ref()
            // What: `Err(error)` matches the failed send.
            && let Err(error) = library.say_when_written(reached)
        {
            tracing::warn!(?error, "the music folder's writes cannot be waited for");
        }
        let _detached = std::thread::spawn(move || {
            let until: Instant = asked + ANSWER_WITHIN;
            // A closed queue ends this wait at once, so no library means no wait.
            let waited = written.recv_timeout(until.saturating_duration_since(Instant::now()));
            tracing::debug!(?waited, "waited for what was still to be written");
            let clear: bool = crate::files_on_the_drive::wait_until_none_is_open(
                until.saturating_duration_since(Instant::now()),
            );
            tracing::info!(
                clear,
                still_open = crate::files_on_the_drive::open_now(),
                microseconds = asked.elapsed().as_micros(),
                "let go of the drive; answering the system"
            );
            answer();
        });
    }

    /// End the letting go and give back the track that was taken out.
    pub(crate) fn stop_letting_go(&mut self) -> Option<LeftTrack> {
        self.drive.announced = false;
        if self.drive.leaving.take().is_some() {
            SweepGate::shared().set_drive_leaving(false);
            crate::files_on_the_drive::hold_still_below(None);
        }
        // What: `take` moves the value out and leaves nothing behind.
        return self.drive.left.take();
    }

    /// Another folder was opened,
    /// so the drive that left is nothing to it.
    pub(crate) fn forget_a_left_drive_if_elsewhere(&mut self) {
        if self.a_drive_is_leaving() && self.drive.leaving != self.source_root {
            drop(self.stop_letting_go());
        }
    }

    /// The eject was called off:
    /// everything goes on as before.
    fn go_on_with_the_drive(&mut self) {
        tracing::info!("the drive stays; going on");
        let left: Option<LeftTrack> = self.stop_letting_go();
        self.rewatch_source_root();
        self.ask_what_changed(monochromatic_debounced_folder_watch::Change::Everything);
        self.load_the_left_track(left, true);
    }

    /// Load the track that was taken out,
    /// at its place,
    /// and play it when `may_play` and it played before.
    /// A track that does not open any more keeps its row and is reported like a chosen one:
    /// its place belongs to it,
    /// so no other track is loaded.
    pub(crate) fn load_the_left_track(
        &mut self,
        left: Option<LeftTrack>,
        may_play: bool,
    ) {
        let Some(track) = left else {
            return;
        };
        // What: `&track.path` lends the path for the comparison.
        if self.source.is_some() || self.queue.current_path() != Some(&track.path) {
            return;
        }
        if !self.load_selected() {
            return;
        }
        if track.seconds > 0.0 {
            self.seek(track.seconds);
        }
        if may_play && track.was_playing {
            self.set_playing(true);
        }
    }
}

/// Played notices of an eject.
#[cfg(test)]
#[path = "controller_drive_leaving_tests.rs"]
mod tests;
