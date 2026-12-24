//! Where a walk gets what each folder holds:
//! read ahead of the walk,
//! several folders at once where the drive bears it
//!
//! What:
//!     a walk asks `FoldersReadAhead` for one folder after another,
//!     in walk order.
//!     Threads of this file ask the drive for folders the walk has not reached yet,
//!     those that come first in walk order first,
//!     and keep each answer until the walk takes it.
//! Why:
//!     on a distant share each folder costs several round trips of waiting,
//!     and a drive that only waits answers many questions in the time of one.
//!     The walk itself is unchanged,
//!     so the list keeps its order and no row that is shown moves.
//!     How many are asked at once is found as for measuring (`measure/how_many_readers.rs`):
//!     a hard disk that gets slower when it jumps is left at one.

/// Import the answer of one folder,
/// from this crate's `folder_listing.rs`.
use crate::folder_listing::FolderRead;
/// Import what a walk tells the folder watcher.
/// What:
///     `KnownFolders` comes from `package/debounced-folder-watch/core-rust`.
/// Why:
///     each folder is watched before it is listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KnownFolders } from 'monochromatic-debounced-folder-watch';
/// ```
use monochromatic_debounced_folder_watch::KnownFolders;
/// Import the search for the number of questions at once,
/// from this crate's `measure/how_many_readers.rs`.
use crate::measure::how_many_readers::ReaderCount;
/// Import the sign that what is heard goes first,
/// from this crate's `what_is_heard_goes_first.rs`.
use crate::what_is_heard_goes_first::HeardFirst;
/// Import the sorted map.
/// What:
///     `BTreeMap` is the standard library's map that keeps its keys in order;
///     its sibling `HashMap` has no order.
/// Why:
///     the waiting folder that comes first in walk order is asked next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built in sorted map: an array of [key, value] kept sorted.
/// ```
use std::collections::BTreeMap;
/// Import the hash map.
/// What:
///     `HashMap` finds a value by its key.
/// Why:
///     each folder's state is looked up by its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Map().
/// ```
use std::collections::HashMap;
/// Import the borrowed path.
/// What:
///     `Path` is a borrowed view of a file system path.
/// Why:
///     a folder is named by its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string.
/// ```
use std::path::Path;
/// Import the owned path.
/// What:
///     `PathBuf` is the owned sibling of `Path`.
/// Why:
///     the states outlive the call that named the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string.
/// ```
use std::path::PathBuf;
/// Import the shared,
/// counted pointer.
/// What:
///     `Arc` lets several threads own one value.
/// Why:
///     a thread waiting on a silent drive outlives the walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared.
/// ```
use std::sync::Arc;
/// Import the flag that threads can read and set.
/// What:
///     `AtomicBool` is a boolean that needs no lock.
/// Why:
///     the controller says that a folder was closed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: { closed: boolean } shared with a worker.
/// ```
use std::sync::atomic::AtomicBool;
/// Import how an atomic is read.
/// What:
///     `Ordering` says which other writes must be seen with this one.
/// Why:
///     every atomic read names one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent.
/// ```
use std::sync::atomic::Ordering;
/// Import the bell threads sleep on.
/// What:
///     `Condvar` puts a thread to sleep until another rings it.
/// Why:
///     the askers wait for work and the walk waits for an answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: a promise that another part resolves.
/// ```
use std::sync::Condvar;
/// Import the lock.
/// What:
///     `Mutex` holds a value that one thread at a time may touch.
/// Why:
///     the walk and the askers share the states of the folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: JavaScript runs one thing at a time.
/// ```
use std::sync::Mutex;
/// Import the held lock.
/// What:
///     `MutexGuard` is what locking a `Mutex` gives;
/// dropping it unlocks.
/// Why:
///     the lock is handed to the functions that need it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent.
/// ```
use std::sync::MutexGuard;
/// Import what a lock says when a thread died holding it.
/// What:
///     `PoisonError` carries the guard anyway.
/// Why:
///     the states stay usable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent.
/// ```
use std::sync::PoisonError;
/// Import the length of a time.
/// What:
///     `Duration` is a length of time.
/// Why:
///     waits are bounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;
/// Import a moment.
/// What:
///     `Instant` is a reading of a clock that only goes forward.
/// Why:
///     rates and silent folders are timed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now().
/// ```
use std::time::Instant;

/// The most folders asked at once,
/// and so the most threads of one walk.
/// Threads that only wait cost little;
/// a share of 90 ms a round trip gains up to about this many (measured with the bench's `smb-distant`).
pub(crate) const MOST_FOLDERS_AT_ONCE: usize = 32;

/// How long a rate is taken over at least.
const WINDOW: Duration = Duration::from_millis(200);

/// Answers for each question in flight before a rate is worth reading:
/// each asker's second answer has been asked while all of them were busy.
const ANSWERS_FOR_A_RATE: usize = 2;

/// How often the walk looks whether its folder was closed while it waits.
const LOOK_WHETHER_CLOSED: Duration = Duration::from_millis(20);

/// How often an asker with nothing to do looks whether a question fell silent.
const LOOK_FOR_SILENCE: Duration = Duration::from_millis(500);

/// Something that can be asked what a folder holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface AsksFolders { ask(folder: string, opened: string): FolderRead }
/// ```
pub(crate) trait AsksFolders: Send + Sync + 'static {
    /// What `folder` holds;
    /// `opened` is the folder the person opened.
    fn ask(&self, folder: &Path, opened: &Path) -> FolderRead;
}

/// The real drive:
/// every question is a listing of the file system.
pub(crate) struct TheDrive {
    /// Who is told of each folder listed.
    pub(crate) known: Option<KnownFolders>,
}

/// The real drive answers with `read_folder_listing`.
impl AsksFolders for TheDrive {
    /// List the folder.
    fn ask(&self, folder: &Path, opened: &Path) -> FolderRead {
        // `.as_ref()` lends what the `Option` holds.
        return crate::folder_listing::read_folder_listing_telling(folder, opened, self.known.as_ref());
    }
}

/// How one walk asks for its folders.
pub(crate) struct HowFoldersAreAsked {
    /// Who answers.
    /// `Arc<dyn AsksFolders>` is a shared pointer to any value that can be asked.
    pub(crate) drive: Arc<dyn AsksFolders>,
    /// Set when the folder was closed:
    /// nothing more is asked and the walk ends.
    pub(crate) abandoned: Arc<AtomicBool>,
    /// Raised while what is to be heard is being read:
    /// nothing new is asked meanwhile.
    pub(crate) heard: Arc<HeardFirst>,
    /// A question older than this no longer counts among those in flight.
    pub(crate) silent_after: Duration,
}

/// A walk that says nothing else asks the real drive and is never closed.
impl Default for HowFoldersAreAsked {
    /// The real drive.
    fn default() -> HowFoldersAreAsked {
        // `Arc::new` moves a value behind a shared pointer; `AtomicBool::new(false)` is a flag not set.
        return HowFoldersAreAsked {
            drive: Arc::new(TheDrive { known: None }),
            abandoned: Arc::new(AtomicBool::new(false)),
            heard: HeardFirst::shared(),
            silent_after: crate::measure::STALLED_AFTER,
        };
    }
}

/// How a walk of a watched folder asks.
impl HowFoldersAreAsked {
    /// The real drive,
    /// telling `known` of each folder.
    pub(crate) fn telling(known: Option<KnownFolders>) -> HowFoldersAreAsked {
        // `..Default::default()` fills the other fields as `default` does.
        return HowFoldersAreAsked {
            drive: Arc::new(TheDrive { known }),
            ..Default::default()
        };
    }
}

/// Where a folder stands.
/// `Vec<u32>` is its place in the tree:
/// the number of each subfolder taken on the way down,
/// so places sort in walk order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Folder = { waiting: number[] } | { asked: number[] } | { answered: FolderRead } | 'left' | 'taken';
/// ```
enum Folder {
    /// Not yet asked for.
    Waiting(Vec<u32>),
    /// Asked and not yet answered.
    Asked,
    /// Answered and not yet taken by the walk.
    Answered(FolderRead),
    /// The thread that asked died;
    /// the walk asks itself,
    /// and fails as that thread did.
    Left,
    /// The walk has it.
    Taken,
}

/// What the walk and its askers share.
struct Questions {
    /// The folders not yet asked for,
    /// first in walk order first.
    waiting: BTreeMap<Vec<u32>, PathBuf>,
    /// The state of every folder heard of.
    folders: HashMap<PathBuf, Folder>,
    /// The folder the walk waits for.
    wanted: Option<PathBuf>,
    /// When each question in flight was asked.
    in_flight: HashMap<PathBuf, Instant>,
    /// The search for how many to ask at once.
    count: ReaderCount,
    /// When the present rate began.
    window_start: Instant,
    /// Answers in it.
    answers: usize,
    /// How often the sign of what is heard had been raised when it began.
    raised_before: u64,
    /// Threads started.
    askers: usize,
    /// Set when the walk is over.
    over: bool,
}

/// What an asker owns a share of.
struct Shared {
    /// How to ask.
    how: HowFoldersAreAsked,
    /// The folder the person opened.
    opened: PathBuf,
    /// The states,
    /// behind their lock.
    questions: Mutex<Questions>,
    /// Rung when there may be a folder to ask.
    work: Condvar,
    /// Rung when a folder was answered.
    news: Condvar,
}

/// Looking into and changing what is shared.
impl Shared {
    /// Lock the states;
    /// the guard unlocks when it goes out of scope.
    fn lock(&self) -> MutexGuard<'_, Questions> {
        // A poisoned lock still holds usable states.
        return self.questions.lock().unwrap_or_else(PoisonError::into_inner);
    }

    /// Whether the walk is over or its folder closed.
    fn is_over(&self, questions: &Questions) -> bool {
        // `.load(Ordering::Acquire)` reads the flag.
        return questions.over || self.how.abandoned.load(Ordering::Acquire);
    }

    /// Whether another question may be asked now.
    fn may_ask(&self, questions: &Questions) -> bool {
        if questions.waiting.is_empty() {
            return false;
        }
        // The folder the walk waits for is asked at once, whatever else is in flight.
        if wanted_is_waiting(questions) {
            return true;
        }
        // While a click waits for its sound, or what plays is being read, nothing is read ahead:
        // the walk goes on one folder at a time, as it would without this file.
        // It does not stop, because a file that never sounds would then leave the list unfinished.
        if self.how.heard.is_raised() {
            return false;
        }
        // A silent question holds up its own folder and no other.
        let mut counted: usize = 0;
        // `.values()` walks the map's values.
        for asked in questions.in_flight.values() {
            if asked.elapsed() <= self.how.silent_after {
                counted += 1;
            }
        }
        return counted < questions.count.allowed();
    }

    /// Start as many askers as there is work and room for.
    /// `self: &Arc<Shared>` says this is called on the shared pointer,
    /// so each thread can own a share.
    fn start_askers(self: &Arc<Shared>, questions: &mut Questions) {
        let mut silent: usize = 0;
        // `.values()` walks the map's values.
        for asked in questions.in_flight.values() {
            if asked.elapsed() > self.how.silent_after {
                silent += 1;
            }
        }
        // One for each silent question, which its thread cannot leave, and as many as are allowed beside them.
        let wanted: usize = (questions.count.allowed() + silent + usize::from(wanted_is_waiting(questions)))
            .min(questions.in_flight.len() + questions.waiting.len())
            .min(MOST_FOLDERS_AT_ONCE);
        while questions.askers < wanted {
            // `Arc::clone` hands the new thread its own share.
            let shared: Arc<Shared> = Arc::clone(self);
            // `Builder::spawn` starts a thread and says when the system refuses one;
            // `move ||` gives the closure its share.
            let started = std::thread::Builder::new()
                .name("folder-asker".to_string())
                .spawn(move || return shared.ask_folders());
            if let Err(error) = started {
                tracing::warn!(%error, "no thread to read a folder ahead");
                return;
            }
            questions.askers += 1;
        }
    }

    /// The loop of one asker:
    /// take a waiting folder,
    /// ask,
    /// keep the answer.
    fn ask_folders(&self) {
        loop {
            let mut questions = self.lock();
            if self.is_over(&questions) {
                return;
            }
            if !self.may_ask(&questions) {
                // `wait_timeout` unlocks, sleeps until rung or the time passed, and locks again.
                drop(self.work.wait_timeout(questions, LOOK_FOR_SILENCE).unwrap_or_else(PoisonError::into_inner));
                continue;
            }
            let Some((folder, place)) = take_next(&mut questions) else {
                continue;
            };
            questions.in_flight.insert(folder.clone(), Instant::now());
            // `drop` unlocks before the drive is asked.
            drop(questions);
            // Tells the walk if this thread dies in the question.
            let mut leaving = LeftUnanswered { shared: self, folder: Some(folder) };
            let Some(asked) = leaving.folder.as_deref() else {
                return;
            };
            let read: FolderRead = self.how.drive.ask(asked, &self.opened);
            if let Some(folder) = leaving.folder.take() {
                self.keep_answer(folder, place, read);
            }
        }
    }

    /// Keep one answer,
    /// note its subfolders as waiting and judge the rate.
    fn keep_answer(&self, folder: PathBuf, place: Vec<u32>, read: FolderRead) {
        let mut questions = self.lock();
        let allowed: usize = questions.count.allowed();
        let was_full: bool = questions.in_flight.len() >= allowed;
        questions.in_flight.remove(&folder);
        // `if let Some(..) = &read.folder` looks into an answer that could list the folder.
        if let Some(listing) = &read.folder {
            // `.iter().enumerate()` gives each subfolder with its number.
            for (number, subdir) in listing.subdirs.iter().enumerate() {
                if questions.folders.contains_key(subdir) {
                    continue;
                }
                let mut below: Vec<u32> = place.clone();
                // `u32::try_from` narrows the number; a folder cannot hold more.
                below.push(u32::try_from(number).unwrap_or(u32::MAX));
                questions.folders.insert(subdir.clone(), Folder::Waiting(below.clone()));
                questions.waiting.insert(below, subdir.clone());
            }
        }
        questions.folders.insert(folder, Folder::Answered(read));
        self.judge_rate(&mut questions, was_full);
        self.work.notify_all();
        self.news.notify_all();
    }

    /// Begin a new rate.
    fn new_window(&self, questions: &mut Questions) {
        questions.window_start = Instant::now();
        questions.answers = 0;
        questions.raised_before = self.how.heard.times_raised();
    }

    /// Count one answer and,
    /// when enough came with all askers busy,
    /// let the search take the rate.
    fn judge_rate(&self, questions: &mut Questions, was_full: bool) {
        // A rate with idle askers says nothing about the drive.
        if !was_full {
            self.new_window(questions);
            return;
        }
        questions.answers += 1;
        let elapsed: Duration = questions.window_start.elapsed();
        let needed: usize = questions.count.allowed() * ANSWERS_FOR_A_RATE;
        if elapsed < WINDOW || questions.answers < needed {
            return;
        }
        let undisturbed: bool = !self.how.heard.is_raised() && self.how.heard.times_raised() == questions.raised_before;
        if undisturbed {
            // `as f64` turns the whole number into a floating one.
            let rate: f64 = questions.answers as f64 / elapsed.as_secs_f64();
            let next: usize = questions.count.next(rate);
            tracing::debug!(at_once = next, rate, "folders asked at once");
        }
        self.new_window(questions);
    }
}

/// Whether the walk waits for a folder that is not yet asked.
fn wanted_is_waiting(questions: &Questions) -> bool {
    // `matches!` answers whether a value has the given shape; `Some(..)` is "a value".
    return questions
        .wanted
        .as_ref()
        .is_some_and(|wanted| return matches!(questions.folders.get(wanted), Some(Folder::Waiting(_))));
}

/// The next folder to ask:
/// the one the walk waits for,
/// or else the first in walk order.
/// `Option` is "a value or nothing".
fn take_next(questions: &mut Questions) -> Option<(PathBuf, Vec<u32>)> {
    // `.as_ref()` and `.and_then` look up the wanted folder if there is one.
    let wanted_place: Option<Vec<u32>> = questions.wanted.as_ref().and_then(|wanted| {
        return match questions.folders.get(wanted) {
            Some(Folder::Waiting(place)) => Some(place.clone()),
            _ => None,
        };
    });
    // `match` picks the wanted folder's entry or the map's first one.
    let (place, folder): (Vec<u32>, PathBuf) = match wanted_place {
        Some(place) => questions.waiting.remove_entry(&place)?,
        None => questions.waiting.pop_first()?,
    };
    questions.folders.insert(folder.clone(), Folder::Asked);
    return Some((folder, place));
}

/// Held by an asker while its question is out.
struct LeftUnanswered<'a> {
    /// The shared states.
    shared: &'a Shared,
    /// The folder,
    /// until the answer is kept.
    folder: Option<PathBuf>,
}

/// `Drop` runs when the value goes out of scope,
/// also while a thread dies.
impl Drop for LeftUnanswered<'_> {
    /// Leave the folder to the walk when its asker dies.
    fn drop(&mut self) {
        if let Some(folder) = self.folder.take() {
            let mut questions = self.shared.lock();
            questions.in_flight.remove(&folder);
            questions.folders.insert(folder, Folder::Left);
            self.shared.news.notify_all();
        }
    }
}

/// The source of one walk's listings.
pub(crate) struct FoldersReadAhead {
    /// What the askers share with the walk.
    shared: Arc<Shared>,
}

/// The walk's side.
impl FoldersReadAhead {
    /// Begin the questions of one walk below `opened`.
    pub(crate) fn new(how: HowFoldersAreAsked, opened: &Path) -> FoldersReadAhead {
        let questions = Questions {
            waiting: BTreeMap::new(),
            folders: HashMap::new(),
            wanted: None,
            in_flight: HashMap::new(),
            count: ReaderCount::new(MOST_FOLDERS_AT_ONCE),
            window_start: Instant::now(),
            answers: 0,
            raised_before: 0,
            askers: 0,
            over: false,
        };
        // `.to_path_buf()` copies the lent path, `Arc::new` shares the whole.
        return FoldersReadAhead {
            shared: Arc::new(Shared {
                how,
                opened: opened.to_path_buf(),
                questions: Mutex::new(questions),
                work: Condvar::new(),
                news: Condvar::new(),
            }),
        };
    }

    /// What `folder` holds,
    /// once the drive has said;
    /// `None` when the folder was closed meanwhile.
    pub(crate) fn get(&mut self, folder: &Path) -> Option<FolderRead> {
        let shared: &Arc<Shared> = &self.shared;
        let mut questions = shared.lock();
        let heard_of: bool = questions.folders.contains_key(folder);
        // A folder asked for out of turn, or a second time, is put in front.
        if !heard_of || matches!(questions.folders.get(folder), Some(Folder::Taken)) {
            questions.folders.insert(folder.to_path_buf(), Folder::Waiting(Vec::new()));
            questions.waiting.insert(Vec::new(), folder.to_path_buf());
        }
        questions.wanted = Some(folder.to_path_buf());
        loop {
            if shared.is_over(&questions) {
                return None;
            }
            match questions.folders.insert(folder.to_path_buf(), Folder::Taken) {
                Some(Folder::Answered(read)) => {
                    // The walk taking an answer is where the askers may have been told of more folders.
                    shared.start_askers(&mut questions);
                    shared.work.notify_all();
                    return Some(read);
                }
                Some(Folder::Left) => {
                    drop(questions);
                    return Some(shared.how.drive.ask(folder, &shared.opened));
                }
                // Not answered yet: put the state back.
                Some(state) => {
                    questions.folders.insert(folder.to_path_buf(), state);
                }
                None => {}
            }
            shared.start_askers(&mut questions);
            // No thread at all to ask with: the walk asks itself, as before.
            if questions.askers == 0 {
                drop(questions);
                return Some(shared.how.drive.ask(folder, &shared.opened));
            }
            shared.work.notify_one();
            // `.0` takes the guard out of what `wait_timeout` answers.
            questions = shared.news.wait_timeout(questions, LOOK_WHETHER_CLOSED).unwrap_or_else(PoisonError::into_inner).0;
        }
    }
}

/// The walk is over when its source is dropped:
/// idle askers end at once,
/// and one waiting for a silent drive ends when the drive answers.
impl Drop for FoldersReadAhead {
    /// Say the walk is over.
    fn drop(&mut self) {
        self.shared.lock().over = true;
        self.shared.work.notify_all();
    }
}

#[cfg(test)]
#[path = "folders_read_ahead_tests.rs"]
mod tests;
