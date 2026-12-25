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

/// Messages to the window.
use crate::command::Update;
/// The playback state machine the methods attach to.
use crate::controller::Controller;
/// Import what a press keeps while its list is made.
/// What:
///     `ListOfThePress` is the press that waits and `Held` is what waits with it.
/// Why:
///     The controller stores the one and hands the other on when it installs a whole list itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Held, type ListOfThePress } from "./controller_press_during_the_walk";
/// ```
use crate::controller_press_during_the_walk::{
    Held,
    ListOfThePress,
};
/// Import what the window's list holds of a running walk.
/// What:
///     `ListOfTheWalk` notes how many rows were listed and the list being named.
/// Why:
///     It is forgotten with the rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type ListOfTheWalk } from "./controller_rows_of_a_walk";
/// ```
use crate::controller_rows_of_a_walk::ListOfTheWalk;
/// What a walk could not read,
/// in the controller's terms.
use crate::drive_answer::Gaps;
/// The questions,
/// the answers and the asking.
use crate::folder_question::{
    Answer,
    Asked,
    Question,
    Reply,
    ask,
};
/// A walk's list,
/// made off the controller's thread.
use crate::prepared_track_list::PreparedList;
/// Import the rows a walk has shown.
/// What:
///     `WalkedRows` keeps them in the batches they came in.
/// Why:
///     A press copies them by the batch,
///     not by the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WalkedRows } from "./walked_rows";
/// ```
use crate::walked_rows::WalkedRows;
/// What:
/// `use monochromatic_debounced_folder_watch::Change;` imports from the folder watcher's crate (`package/debounced-folder-watch/core-rust`).
/// Why:
/// the question asked of the folder says what changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Change } from "monochromatic-debounced-folder-watch";
/// ```
use monochromatic_debounced_folder_watch::Change;
/// The window's keystore notice timing.
/// The opened folder.
use std::path::PathBuf;
/// Shared with the thread that asks.
use std::sync::Arc;
/// The flag that closes a question.
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// The queue of answers between the threads.
use std::sync::mpsc::{
    self,
    Receiver,
    TryRecvError,
};
/// The size and time of one file a walk saw.
use truepeak_core::facts_of_a_library::ObservedFile;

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
}

/// The controller's record of what it has asked the drive.
#[derive(Default)]
pub(crate) struct FolderQuestions {
    /// The one question that is out.
    in_flight: Option<InFlight>,
    /// What changed since it was asked.
    waiting: Option<Change>,
    /// The files of the rows a walk has sent the window,
    /// in the window's order,
    /// until the walk's list is installed.
    pub(crate) rows: WalkedRows,
    /// What the window's list holds of those rows.
    pub(crate) list_of_the_walk: ListOfTheWalk,
    /// The row pressed among them,
    /// which the list that arrives keeps.
    pub(crate) pressed: Option<PathBuf>,
    /// The list of the rows shown at a press,
    /// while it is being made.
    pub(crate) press_list: Option<ListOfThePress>,
    /// A saved track known only by its sealed name,
    /// asked for once the private cache has the listing:
    /// the place in it,
    /// and the files that gave no answer.
    pub(crate) sealed_ask: Option<(f64, std::collections::HashSet<PathBuf>)>,
    /// Set by a test that polls the answers itself,
    /// as the engine does,
    /// so that no command waits for them.
    #[cfg(test)]
    pub(crate) answers_are_polled_in_a_test: bool,
}

/// What the listing of a walk's rows asks about the questions.
impl FolderQuestions {
    /// Whether the question that is out is the walk of a folder being opened.
    pub(crate) fn is_opening(&self) -> bool {
        // What:     `match` takes the "value or nothing" apart.
        // Why:      Nothing out is no opening.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.inFlight?.open !== undefined;
        // ```
        return match self.in_flight.as_ref() {
            Some(question) => question.open.is_some(),
            None => false,
        };
    }
}

/// What a test asks about the questions.
#[cfg(test)]
impl FolderQuestions {
    /// Whether nothing is out.
    pub(crate) fn is_idle(&self) -> bool {
        return self.in_flight.is_none();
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
        self.folder_questions.pressed = None;
        self.folder_questions.sealed_ask = None;
        self.take_the_walked_rows_back();
        self.forget_walked_rows();
    }

    /// Find out what changed;
    /// asked now,
    /// or merged into what waits.
    pub(crate) fn ask_what_changed(
        &mut self,
        change: Change,
    ) {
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
    pub(crate) fn ask_plain_open(
        &mut self,
        root: PathBuf,
        then: Option<(Option<PathBuf>, bool)>,
    ) {
        // The outer `Some` marks a plain open; `then` inside it is what to do with the list.
        // What:     `channel` gives a sender and a receiver; the walk sends once the private cache has the listing.
        // Why:      The list is answered before that, and a measuring sweep must not start before it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { promise: settled, resolve } = Promise.withResolvers<void>();
        // ```
        let (settled_in, settled) = mpsc::channel::<()>();
        self.music_folder_start.listing_settling = Some(settled);
        self.ask_folder(
            root,
            Question::PlainOpen {
                settled: settled_in,
            },
            Some(then),
        );
    }

    /// Ask the waiting change,
    /// when nothing is out.
    pub(crate) fn ask_next_folder_question(&mut self) {
        // A change is planned against the whole list, so it waits while one file stands in for a press's list.
        if self.folder_questions.in_flight.is_some() || self.a_press_waits_for_its_list() {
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
    fn ask_folder(
        &mut self,
        root: PathBuf,
        question: Question,
        open: Option<Then>,
    ) {
        // The path out of the loaded pair, when there is one.
        let loaded: Option<PathBuf> = self.loaded_file.as_ref().map(path_of_loaded);
        let asked: Asked = Asked {
            root,
            question,
            tracks: self.queue.shared_tracks(),
            loaded,
            // `Arc::clone` makes a second owner of the same map; the thread copies out of it, not the controller.
            reported: Arc::clone(&self.reported_unplayable),
            device: self
                .folder_presence
                .as_ref()
                .and_then(crate::folder_presence::FolderPresence::device),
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
            known: self.known_folders.clone(),
            answers: answers_in,
            wake: std::thread::current(),
            abandoned: Arc::clone(&abandoned),
        };
        // `move ||` is a closure that takes ownership of what it names;
        // the dropped handle leaves the thread to end by itself.
        let _detached = std::thread::spawn(move || work(reply));
        self.folder_questions.in_flight = Some(InFlight {
            answers,
            abandoned,
            open,
        });
    }

    /// Take one batch of a walk that goes on:
    /// its rows go to Search,
    /// and to the list when they have doubled or the walk says it waits.
    /// A batch sent for waiting can be empty,
    /// when the rows are all here and only not listed.
    pub(crate) fn take_walked_batch(
        &mut self,
        first_index: usize,
        names: Vec<String>,
        paths: Vec<PathBuf>,
        walk_waits: bool,
    ) {
        if !paths.is_empty() {
            self.note_walked_rows(first_index, paths);
            self.emit(Update::ScanBatch {
                first_index,
                names,
            });
        }
        if walk_waits {
            self.owe_the_list_the_walked_rows();
        }
        self.list_the_walked_rows();
    }

    /// Note the files of one batch of rows sent to the window.
    pub(crate) fn note_walked_rows(
        &mut self,
        first_index: usize,
        paths: Vec<PathBuf>,
    ) {
        self.folder_questions.rows.note(first_index, paths);
    }

    /// The walk's list takes the rows' place.
    pub(crate) fn forget_walked_rows(&mut self) {
        // `take` leaves an empty list; a long one is freed on another thread.
        crate::prepared_track_list::free_elsewhere(std::mem::take(&mut self.folder_questions.rows));
        // A list still being named for those rows is dropped with its receiving end.
        // A list that had already arrived is freed with that end, so both go to another thread.
        crate::prepared_track_list::free_elsewhere(std::mem::take(
            &mut self.folder_questions.list_of_the_walk,
        ));
    }

    /// Install a plain open's list around the track pressed while it was walked,
    /// without loading it again.
    fn keep_the_press_in_the_list(
        &mut self,
        list: PreparedList,
        look: Option<(Vec<ObservedFile>, Gaps)>,
    ) {
        let Some(root) = self.source_root.clone() else {
            return;
        };
        if let Some((observed, gaps)) = look {
            self.submit_plain_look(&root, observed, gaps);
        }
        // What was saved for this folder gives way to what the person pressed.
        self.music_folder_start.first_restore = None;
        self.music_folder_start.place_awaiting_the_walk = None;
        // The queue's current track, which Next may have moved on from the pressed one.
        let kept: Option<PathBuf> = self.queue.current_path().cloned();
        let held: Held = self.take_what_was_held();
        self.queue.set_display_root(Some(root));
        self.queue.install(list);
        let found: Option<usize> = match kept {
            Some(path) => self.queue.position_of_path(&path),
            None => None,
        };
        match found {
            Some(index) => {
                self.queue.restore_index_preserving_page(index);
            }
            None => {
                self.queue.clear_selection();
                self.unload_track();
            }
        }
        self.emit_source_root();
        self.emit_reconciled();
        self.start_queue_measurement();
        self.answer_what_was_held(held);
    }

    /// Apply every answer that has arrived.
    /// Answers `true` when there was one.
    pub(crate) fn poll_folder_answers(&mut self) -> bool {
        let mut handled: bool = self.poll_the_list_of_a_press();
        // `|=` keeps `true` once anything was done.
        handled |= self.poll_the_list_of_the_walk();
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
    fn apply_folder_answer(
        &mut self,
        answer: Answer,
    ) {
        match answer {
            Answer::Batch {
                first_index,
                names,
                paths,
                walk_waits,
            } => {
                self.take_walked_batch(first_index, names, paths, walk_waits);
            }
            Answer::Walked {
                relisted,
                observed,
                chunks,
                drive,
            } => {
                self.folder_questions.in_flight = None;
                self.apply_walk(relisted, observed, chunks, drive);
                self.ask_next_folder_question();
            }
            Answer::Planned {
                tracks,
                dirty,
                plan,
                list,
                observed,
                drive,
            } => {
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
                    tracing::debug!(
                        "the list changed while the paths were planned; they are asked again"
                    );
                    self.ask_what_changed(Change::Paths(dirty));
                }
            }
            Answer::Gone => self.folder_went_away(),
            Answer::Opened {
                list,
                observed,
                gaps,
                was_folder,
            } => {
                let Some(question) = self.folder_questions.in_flight.take() else {
                    return;
                };
                let pressed: Option<PathBuf> = self.folder_questions.pressed.take();
                self.forget_walked_rows();
                if let Some(then) = question.open {
                    // The opened folder itself denied: it is waited for, and opened again when it may be read.
                    let denied_root: Option<PathBuf> = match self.source_root.as_ref() {
                        Some(root) if gaps.opened_folder_denied => Some(root.clone()),
                        _ => None,
                    };
                    let play: bool = matches!(then, Some((_, true)));
                    let look = if was_folder {
                        Some((observed, gaps))
                    } else {
                        None
                    };
                    if pressed.is_some() {
                        self.keep_the_press_in_the_list(list, look);
                    } else {
                        self.install_plain_open(list, look, then);
                    }
                    if let Some(root) = denied_root {
                        self.wait_for_a_denied_folder(root, play);
                    }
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
        // A plain open also tells when the private cache has the listing; only that one is waited for here.
        let opening: bool = self
            .folder_questions
            .in_flight
            .as_ref()
            .is_some_and(|question| return question.open.is_some());
        if self.folder_questions.answers_are_polled_in_a_test {
            return;
        }
        let hung: bool = self
            .source_root
            .as_deref()
            .is_some_and(crate::folder_question::hung_drive::is_hung);
        if hung {
            return;
        }
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
        while self.folder_questions.in_flight.is_some() {
            assert!(
                std::time::Instant::now() < deadline,
                "the drive's answer did not come"
            );
            if !self.poll_folder_answers() {
                std::thread::park_timeout(std::time::Duration::from_micros(200));
            }
        }
        while opening
            && self.music_folder_start.listing_settling.is_some()
            && !self.poll_private_listing()
        {
            assert!(
                std::time::Instant::now() < deadline,
                "the private cache did not take the listing"
            );
            std::thread::park_timeout(std::time::Duration::from_micros(200));
        }
    }
}

/// What the player does while the drive does not answer.
#[cfg(test)]
#[path = "controller_folder_questions_tests.rs"]
mod tests;

/// What a press does while the walk waits for the private cache.
#[cfg(test)]
#[path = "controller_press_during_the_walk_tests.rs"]
mod press_tests;
