//! The controller's side of the questions to the music folder's drive:
//! one at a time,
//! each on a thread of its own,
//! and applied to the queue as it stands when the answer comes.
//!
//! Why:
//! no rescan,
//! refresh or plain open may stop the music.
//! Changes reported while a question is out are merged into one waiting change,
//! so a drive that hangs holds one thread however long the watcher keeps reporting.

/// The paths or everything a change names.
use crate::change_set::Change;
/// Messages to the window,
/// and the command a held selection becomes.
use crate::command::{Command, Update};
/// The playback state machine the methods attach to.
use crate::controller::Controller;
/// The questions,
/// the answers and the asking.
use crate::folder_question::{Answer, Asked, Question, Reply, ask};
/// The window's keystore notice timing.
use truepeak_core::KeystoreNoticeEvent;
/// The opened folder.
use std::path::PathBuf;
/// Shared with the thread that asks.
use std::sync::Arc;
/// The flag that closes a question.
use std::sync::atomic::{AtomicBool, Ordering};
/// The queue of answers between the threads.
use std::sync::mpsc::{self, Receiver, TryRecvError};

/// The track to select and whether to play,
/// or `None` when only the list is wanted.
type Then = Option<(Option<PathBuf>, bool)>;

/// The path of a loaded file and version pair.
fn path_of_loaded(loaded: &(PathBuf, u64)) -> PathBuf {
    return loaded.0.clone();
}

/// The question that is out.
struct InFlight {
    /// Its answers.
    /// Dropping this end is what keeps a closed folder's answer from arriving at all.
    answers: Receiver<Answer>,
    /// Tells the thread to report nothing more to the cache.
    abandoned: Arc<AtomicBool>,
    /// For a plain open:
    /// what to do with the list.
    open: Option<Then>,
    /// Whether the window already shows rows of the folder being opened.
    batches_shown: bool,
}

/// The controller's record of what it has asked the drive.
#[derive(Default)]
pub(crate) struct FolderQuestions {
    /// The one question that is out.
    in_flight: Option<InFlight>,
    /// What changed since it was asked.
    waiting: Option<Change>,
    /// A row chosen among a plain open's batches,
    /// chosen again once the list is installed.
    held_selection: Option<usize>,
    /// Set by a test that polls the answers itself,
    /// as the engine does,
    /// so that no command waits for them.
    #[cfg(test)]
    pub(crate) answers_are_polled_in_a_test: bool,
}

/// What a test asks about the questions.
#[cfg(test)]
impl FolderQuestions {
    /// Whether nothing is out.
    pub(crate) fn is_idle(&self) -> bool {
        return self.in_flight.is_none()
    }
}

/// Asking the drive and applying its answers.
impl Controller {
    /// Close whatever was asked about the folder that was open.
    pub(crate) fn forget_folder_questions(&mut self) {
        if let Some(question) = self.folder_questions.in_flight.take() {
            question.abandoned.store(true, Ordering::Release);
            tracing::debug!("the question to the drive is dropped with its folder");
        }
        self.folder_questions.waiting = None;
        self.folder_questions.held_selection = None;
    }

    /// Find out what changed;
    /// asked now,
    /// or merged into what waits.
    pub(crate) fn ask_what_changed(&mut self, change: Change) {
        // A drive that is leaving is asked nothing: a listing would hold a folder of it open.
        if self.a_drive_is_leaving() {
            return;
        }
        // A folder that is away is compared when it is back, and asked nothing until then.
        if self.music_folder_start.folder_gone {
            return;
        }
        // `.take()` moves the value out and leaves `None` behind.
        self.folder_questions.waiting = Some(match self.folder_questions.waiting.take() {
            Some(before) => before.merge(change),
            None => change,
        });
        self.ask_next_folder_question();
    }

    /// Walk a folder that is opened without a music-folder cache.
    pub(crate) fn ask_plain_open(&mut self, root: PathBuf, then: Option<(Option<PathBuf>, bool)>) {
        // The outer `Some` marks a plain open; `then` inside it is what to do with the list.
        self.ask_folder(root, Question::PlainOpen, Some(then));
    }

    /// Ask the waiting change,
    /// when nothing is out.
    fn ask_next_folder_question(&mut self) {
        if self.folder_questions.in_flight.is_some() {
            return;
        }
        let Some(change) = self.folder_questions.waiting.take() else {
            return;
        };
        let Some(root) = self.source_root.clone() else {
            tracing::debug!("a change was reported with no folder open; ignored");
            return;
        };
        self.ask_folder(root, Question::Changed(change), None);
    }

    /// Start one question on a thread of its own.
    fn ask_folder(&mut self, root: PathBuf, question: Question, open: Option<Then>) {
        // The path out of the loaded pair, when there is one.
        let loaded: Option<PathBuf> = self.loaded_file.as_ref().map(path_of_loaded);
        let asked: Asked = Asked {
            root,
            question,
            tracks: self.queue.shared_tracks(),
            loaded,
            // `Arc::clone` makes a second owner of the same map; the thread copies out of it, not the controller.
            reported: Arc::clone(&self.reported_unplayable),
            device: self.folder_presence.as_ref().and_then(crate::folder_presence::FolderPresence::device),
        };
        let cache = self.peaks.clone();
        self.answer_from_a_thread(open, move |reply| ask(asked, &cache, &reply));
    }

    /// Run `work` on a thread of its own as the one question in flight;
    /// it sends its answers through the reply it is given.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// answerFromAThread(open: Then | undefined, work: (reply: Reply) => void): void
    /// ```
    pub(crate) fn answer_from_a_thread(
        &mut self,
        open: Option<Then>,
        // What: `impl FnOnce(Reply) + Send + 'static` is "any function that may be called once with a reply, may move
        //       to another thread and borrows nothing that could end first".
        // Why:  the thread outlives this call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // work: (reply: Reply) => void
        // ```
        work: impl FnOnce(Reply) + Send + 'static,
    ) {
        let (answers_in, answers) = mpsc::channel::<Answer>();
        let abandoned: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let reply: Reply = Reply {
            answers: answers_in,
            wake: std::thread::current(),
            abandoned: Arc::clone(&abandoned),
        };
        // `move ||` is a closure that takes ownership of what it names;
        // the dropped handle leaves the thread to end by itself.
        let _detached = std::thread::spawn(move || work(reply));
        self.folder_questions.in_flight = Some(InFlight { answers, abandoned, open, batches_shown: false });
    }

    /// Hold a row chosen among a plain open's batches,
    /// which names a place in a list not yet installed.
    pub(crate) fn hold_selection_for_the_opening_folder(&mut self, index: usize) -> bool {
        let shows_batches: bool = match self.folder_questions.in_flight.as_ref() {
            Some(question) => question.batches_shown,
            None => false,
        };
        if shows_batches {
            self.folder_questions.held_selection = Some(index);
        }
        return shows_batches;
    }

    /// Apply every answer that has arrived.
    /// Answers `true` when there was one.
    pub(crate) fn poll_folder_answers(&mut self) -> bool {
        let mut handled: bool = false;
        loop {
            let Some(question) = self.folder_questions.in_flight.as_ref() else {
                return handled;
            };
            // `try_recv` never waits.
            match question.answers.try_recv() {
                Ok(answer) => {
                    handled = true;
                    self.apply_folder_answer(answer);
                }
                Err(TryRecvError::Empty) => return handled,
                Err(TryRecvError::Disconnected) => {
                    tracing::error!("the question to the drive ended with no answer");
                    self.folder_questions.in_flight = None;
                    self.ask_next_folder_question();
                }
            }
        }
    }

    /// Apply one answer to the queue as it stands now.
    fn apply_folder_answer(&mut self, answer: Answer) {
        match answer {
            Answer::FirstAlbumListed => {
                // A cache that sleeps asks no keystore, so there is no notice to time.
                if !self.peaks.is_asleep() {
                    self.emit(Update::KeystoreEvent(KeystoreNoticeEvent::FirstAlbumListed));
                }
            }
            Answer::Batch { first_index, names } => {
                if let Some(question) = self.folder_questions.in_flight.as_mut() {
                    question.batches_shown = true;
                }
                self.emit(Update::ScanBatch { first_index, names });
            }
            Answer::Walked { relisted, observed, chunks, drive } => {
                self.folder_questions.in_flight = None;
                self.apply_walk(relisted, observed, chunks, drive);
                self.ask_next_folder_question();
            }
            Answer::Planned { tracks, dirty, plan, list, observed, drive } => {
                self.folder_questions.in_flight = None;
                // `Arc::ptr_eq` asks whether both point at the same list,
                // like `===`.
                let same_list: bool = Arc::ptr_eq(&tracks, &self.queue.shared_tracks());
                // Dropped before the edit,
                // so that the queue owns its list alone and edits it without a copy.
                drop(tracks);
                if same_list {
                    self.apply_planned_changes(plan, list, &observed, drive);
                    self.ask_next_folder_question();
                } else {
                    // The list made for the old one is freed on another thread.
                    crate::prepared_track_list::free_elsewhere(list);
                    tracing::debug!("the list changed while the paths were planned; they are asked again");
                    self.ask_what_changed(Change::Paths(dirty));
                }
            }
            Answer::Gone => self.folder_went_away(),
            Answer::Opened { list, observed, gaps, was_folder } => {
                let Some(question) = self.folder_questions.in_flight.take() else {
                    return;
                };
                let held: Option<usize> = self.folder_questions.held_selection.take();
                if let Some(then) = question.open {
                    // The opened folder itself denied: it is waited for, and opened again when it may be read.
                    let denied_root: Option<PathBuf> = match self.source_root.as_ref() {
                        Some(root) if gaps.opened_folder_denied => Some(root.clone()),
                        _ => None,
                    };
                    let play: bool = matches!(then, Some((_, true)));
                    let look = if was_folder { Some((observed, gaps)) } else { None };
                    self.install_plain_open(list, look, then);
                    if let Some(root) = denied_root {
                        self.wait_for_a_denied_folder(root, play);
                    }
                }
                if let Some(index) = held {
                    self.handle_command(Command::SelectIndex(index));
                }
                self.ask_next_folder_question();
            }
        }
    }

    /// In a test build,
    /// wait for the answers within the command that asked,
    /// so that a test reads the result in its next line;
    /// not for a folder whose drive the test made hang.
    #[cfg(test)]
    pub(crate) fn await_folder_answers_in_a_test(&mut self) {
        if self.folder_questions.answers_are_polled_in_a_test {
            return;
        }
        let hung: bool =
            self.source_root.as_deref().is_some_and(crate::folder_question::hung_drive::is_hung);
        if hung {
            return;
        }
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
        while self.folder_questions.in_flight.is_some() {
            assert!(std::time::Instant::now() < deadline, "the drive's answer did not come");
            if !self.poll_folder_answers() {
                std::thread::park_timeout(std::time::Duration::from_micros(200));
            }
        }
    }
}

/// What the player does while the drive does not answer.
#[cfg(test)]
#[path = "controller_folder_questions_tests.rs"]
mod tests;
