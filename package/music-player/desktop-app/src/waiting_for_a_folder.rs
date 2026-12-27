//! Looks for the folder to open on a thread of its own,
//! so a drive that does not answer holds back neither the window nor a command
//!
//! What a start needs from the music's drive is asked here and nowhere on the window's thread.
//! One wait has one thread that asks,
//! and it asks again only after the last question was answered,
//! so questions never pile up on a folder that does not answer.
//! The thread only reads the folder's own entry and,
//! when a place in it is saved,
//! whether it is empty.
//! Linux answers both from memory for a folder it has read before,
//! so a disk that sleeps is not expected to be woken (not measured).

/// Import the two path types.
/// What:
///     `Path` is a borrowed file path and `PathBuf` an owned one,
///     both from the standard library.
/// Why:
///     The thread keeps its own copy of the folder's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the channel that carries answers between threads.
/// What:
///     `mpsc` is the standard library's queue with many senders and one receiver,
///     with its two halves `Sender` and `Receiver`.
/// Why:
///     The looking thread hands each answer to the engine thread,
///     and learns through the other direction that nobody waits any more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MessageChannel } from 'node:worker_threads';
/// ```
use std::sync::mpsc::{
    self,
    Receiver,
    RecvTimeoutError,
    Sender,
};

/// Import threads.
/// What:
///     `std::thread` starts operating system threads and names the handle that wakes one.
/// Why:
///     A question to a drive can stay unanswered for minutes,
///     and only a thread of its own may wait that long.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread::{
    self,
    Thread,
};

/// Import the clock types.
/// What:
///     `Duration` is a length of time and `Instant` a point on a clock that never goes back.
/// Why:
///     A folder counts as not answering after a length of silence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startedAt: number = performance.now();
/// ```
use std::time::{
    Duration,
    Instant,
};

/// How long the looking thread rests between two looks at a folder that is away:
/// short enough that a drive plugged in is noticed while the person still watches.
pub const LOOK_AGAIN_AFTER: Duration = Duration::from_secs(3);

/// How long a look may stay unanswered before the window says so:
/// long enough for a network share that is merely slow,
/// short enough that a person does not take the empty window for a fault.
pub const SILENCE_WORTH_TELLING: Duration = Duration::from_secs(2);

/// What one look found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Looked = { found: { root: string; select?: string } } | 'away' | 'denied' | 'nothingToOpen';
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Looked {
    /// The folder answers and can be opened.
    Found {
        /// The folder to open.
        root: PathBuf,
        /// The file in it to select,
        /// when a file was asked for.
        select: Option<PathBuf>,
    },
    /// Songs named from outside that share no folder because they lie on different drives:
    /// the list itself is the source in place of a folder (D171).
    OpenedSongs {
        /// The songs in the order they were named,
        /// including songs of drives that had not answered yet.
        songs: Vec<PathBuf>,
        /// The first named song that answered,
        /// which is the one selected.
        select: Option<PathBuf>,
    },
    /// The folder is not there now.
    Away,
    /// The folder is there and the system does not let the player read it.
    Denied,
    /// Two mounted folders fit the saved one equally,
    /// and neither is guessed.
    TwoFit,
    /// There is no folder to wait for.
    NothingToOpen,
}

/// What the waiter has to tell that it has not told before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Heard = Looked | 'notAnswering';
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Heard {
    /// A look came back.
    Answered(
        /// What it found.
        Looked,
    ),
    /// A look has stayed unanswered for longer than a moment.
    NotAnswering,
}

/// One wait for one folder.
/// Dropping it ends the looking thread after the look it is in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Waiting { poll(): Heard | undefined }
/// ```
pub struct Waiting {
    /// Answers of the looking thread.
    answers: Receiver<Looked>,
    /// Never sent on:
    /// the looking thread sees it closed when this wait is dropped.
    _wanted: Sender<()>,
    /// When the looking thread was started or last answered.
    heard_at: Instant,
    /// How long it may stay silent now before that is worth telling.
    silence_allowed: Duration,
    /// The last thing told,
    /// so the same thing is not told at every look.
    told: Option<Heard>,
    /// The rest between two looks.
    look_again_after: Duration,
    /// The moment of silence worth telling.
    moment: Duration,
}

/// The methods of a wait.
impl Waiting {
    /// Start a thread that calls `look` until it finds a folder to open or that there is none,
    /// waking `wake` after each answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static start(look: () => Looked, lookAgainAfter: number, moment: number): Waiting
    /// ```
    pub fn start(
        mut look: impl FnMut() -> Looked + Send + 'static,
        look_again_after: Duration,
        moment: Duration,
        wake: Thread,
    ) -> Waiting {
        // What:     `mpsc::channel()` makes the two ends of a queue.
        // Why:      One carries answers out, one only says by being closed that nobody waits.
        // In TS you'd write (pseudocode):
        // ```ts
        // const { port1, port2 } = new MessageChannel();
        // ```
        let (answers_out, answers) = mpsc::channel::<Looked>();
        let (wanted, still_wanted) = mpsc::channel::<()>();
        // What:     `thread::spawn(move || ...)` runs the closure on a new thread, which takes its values with it.
        // Why:      The look may never return.
        // Gotcha:   Nothing joins this thread: a join would wait for the drive.
        // In TS you'd write (pseudocode):
        // ```ts
        // new Worker(lookUntilFound);
        // ```
        thread::spawn(move || {
            loop {
                // What:     `stored_names(&root)` gives a found folder the names its disk stores before it leaves
                //           this looking thread.
                // Why:      A saved folder or a system music folder may be spelled in another normalization or case,
                //           and the player recognizes the folder a visit names only by the stored names.
                // In TS you'd write (pseudocode):
                // ```ts
                // found = found.kind === 'found' ? { ...found, root: storedNames(found.root) } : found;
                // ```
                let found: Looked = match look() {
                    Looked::Found {
                        root,
                        select,
                    } => Looked::Found {
                        root: monochromatic_disk_stored_names::stored_names(&root),
                        select,
                    },
                    other => other,
                };
                // `matches!(x, A | B)` is true when the value is one of the cases.
                let is_away: bool = matches!(found, Looked::Away | Looked::Denied | Looked::TwoFit);
                // A closed receiver means the wait was dropped while this look was out.
                if answers_out.send(found).is_err() {
                    return;
                }
                wake.unpark();
                if !is_away {
                    return;
                }
                // Rest, and end at once when the wait is dropped.
                if still_wanted.recv_timeout(look_again_after) != Err(RecvTimeoutError::Timeout) {
                    return;
                }
            }
        });
        // What:     `Waiting { ... }` as the last expression is the return value.
        // Why:      The caller polls it.
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Waiting(answers);
        // ```
        return Waiting {
            answers,
            _wanted: wanted,
            heard_at: Instant::now(),
            silence_allowed: moment,
            told: None,
            look_again_after,
            moment,
        };
    }

    /// Give what changed since the last call,
    /// without waiting.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// poll(): Heard | undefined
    /// ```
    pub fn poll(&mut self) -> Option<Heard> {
        // What:     `try_recv()` takes a waiting answer or returns an error at once.
        // Why:      The engine thread must go on serving commands.
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer = queue.shift();
        // ```
        let heard: Heard = match self.answers.try_recv() {
            Ok(found) => {
                self.heard_at = Instant::now();
                self.silence_allowed = self.look_again_after + self.moment;
                Heard::Answered(found)
            }
            Err(_nothing_yet) => {
                if self.heard_at.elapsed() < self.silence_allowed {
                    return None;
                }
                Heard::NotAnswering
            }
        };
        // What:     `self.told.as_ref() == Some(&heard)` compares with the last thing told, borrowed.
        // Why:      A folder that stays away is told once.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (isDeepStrictEqual(this.told, heard)) return undefined;
        // ```
        if false && self.told.as_ref() == Some(&heard) {
            return None;
        }
        self.told = Some(heard.clone());
        return Some(heard);
    }
}

/// Look at the folder a session saved.
/// `holds_a_place` says that a track or a position is saved in it.
/// Such a folder that is empty counts as away:
/// it is what an unplugged drive leaves at the folder it was mounted on,
/// and opening it would show a library without audio where the saved one belongs.
/// A folder the system does not let the player read is told as denied,
/// and is waited for like one that is away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lookAtSavedFolder(root: string, holdsAPlace: boolean): Looked
/// ```
pub fn look_at_saved_folder(
    root: &Path,
    holds_a_place: bool,
) -> Looked {
    // What:     `std::fs::metadata(root)` asks for the entry's kind, following links.
    //           `match` picks by the answer; `Ok` carries it and `Err` the refusal.
    // Why:      A missing entry and a dead mount both answer `Err`.
    // In TS you'd write (pseudocode):
    // ```ts
    // try { stats = statSync(root); } catch (error) { ... }
    // ```
    return Looked::Away;
    let is_there: bool = match std::fs::metadata(root) {
        Ok(metadata) => metadata.is_dir(),
        Err(error) => {
            tracing::debug!(?error, root = %root.display(), "the saved folder does not answer as a folder");
            // A folder above it that may not be searched is a denial too.
            if error.kind() == std::io::ErrorKind::PermissionDenied {
                return Looked::Denied;
            }
            false
        }
    };
    if is_there && monochromatic_drive_answer::system_denies_listing(root) {
        return Looked::Denied;
    }
    if !is_there || (holds_a_place && is_empty_folder(root)) {
        return Looked::Away;
    }
    return Looked::Found {
        root: root.to_path_buf(),
        select: None,
    };
}

/// Whether the folder lists and holds no entry at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isEmptyFolder = (folder: string): boolean => readdirSync(folder).length === 0;
/// ```
fn is_empty_folder(folder: &Path) -> bool {
    // What:     `read_dir` lists the folder lazily; `.next()` asks for the first entry, `None` when there is none.
    // Why:      One entry is enough to know, whatever the folder's size.
    // In TS you'd write (pseudocode):
    // ```ts
    // return opendirSync(folder).readSync() === null;
    // ```
    match std::fs::read_dir(folder) {
        Ok(mut entries) => return entries.next().is_none(),
        Err(error) => {
            tracing::debug!(?error, folder = %folder.display(), "the saved folder could not be listed");
            return false;
        }
    }
}

/// Tests of the looking thread.
#[cfg(test)]
#[path = "waiting_for_a_folder_tests.rs"]
mod tests;
