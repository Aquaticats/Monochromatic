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
//!     How many are asked at once is found by trying,
//!     as for measuring,
//!     with the rules for rates that jump (`ReaderCount::for_rates_that_jump` in `measure/how_many_readers.rs`):
//!     a hard disk that gets slower when it jumps is left at one.
//!     A fixed count would not do:
//!     over an imitated hard disk that serves its queue nearest first (2026-12-25,
//!     ten walks each),
//!     a tree of 400 folders took 18 s with 1,
//!     8 or 32 folders at once,
//!     but its first songs came after 0.16,
//!     0.8 and 2.4 s,
//!     and the longest wait of a song read meanwhile was 115,
//!     620 and 990 ms.
//!     The search stayed at one there.
//!     Over an imitated SMB share 90 ms away,
//!     the kernel's SMB client without `tcpnodelay` holds a small request until the one before is answered (Nagle's algorithm),
//!     so two folders asked at once gain nothing while more gain
//!     (100 folders:
//!     47 s with one asker,
//!     12 s with the search).
//!     A trial of two that brings nothing therefore tries four once,
//!     and a search that gains at four keeps doubling,
//!     while a hard disk that gains nothing at four settles back on one.
//!     Without a guard that trial of four made a song read on the hard disk wait 316 ms
//!     against 114 ms with one folder at a time,
//!     so no trial of four is asked while a song file is open on the drive.
//!     Why the client holds the request and the mount option that turns it off:
//!     [the Linux SMB client record](../../../../doc/troubleshooting/linux-smb-client-holds-back-small-requests-until-the-one-before-is-answered.md).

/// Import the count of what is open on the drive,
/// from this crate's `files_on_the_drive.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OpenOnTheDrive } from './files_on_the_drive.ts';
/// ```
use crate::files_on_the_drive::OpenOnTheDrive;
/// Import the answer of one folder,
/// from this crate's `folder_listing.rs`.
use crate::folder_listing::FolderRead;
/// Import the search for the number of questions at once,
/// from this crate's `measure/how_many_readers.rs`.
use crate::measure::how_many_readers::ReaderCount;
/// Import the sorted set.
/// What:
///     `BTreeSet` is the standard library's set that keeps its values in order;
///     its sibling `HashSet` has no order.
/// Why:
///     the waiting folder that comes first in walk order is asked next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built in sorted set: an array kept sorted.
/// ```
use std::collections::BTreeSet;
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

/// The guard of a question that is out (`folders_read_ahead_left.rs`).
#[path = "folders_read_ahead_left.rs"]
mod left;
/// Import the guard from the file beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LeftUnanswered } from './folders_read_ahead_left';
/// ```
use left::LeftUnanswered;

/// Who is asked and how one walk asks (`folders_read_ahead_how.rs`).
#[path = "folders_read_ahead_how.rs"]
mod how;
/// Passed on to the walks and their tests.
/// A test's drive in memory answers as a drive.
#[cfg(test)]
pub(crate) use how::AsksFolders;
/// Passed on to the walks.
pub(crate) use how::HowFoldersAreAsked;

/// The most folders asked at once,
/// and so the most threads of one walk.
/// It is a chosen bound,
/// not a measured best:
/// the bench's library of 41 folders is read before the search passes 16,
/// and threads that only wait cost little.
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
    Waiting(
        /// Its place.
        Vec<u32>,
    ),
    /// Asked and not yet answered.
    Asked,
    /// Answered and not yet taken by the walk.
    Answered(
        /// The answer.
        FolderRead,
    ),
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
    /// The path is part of each entry,
    /// because two folders can have one place:
    /// a folder no listing named counts its subfolders from the start again.
    waiting: BTreeSet<(Vec<u32>, PathBuf)>,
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

    /// Whether the walk is over,
    /// its folder closed,
    /// or the player is quitting.
    fn is_over(&self, questions: &Questions) -> bool {
        // `.load(Ordering::Acquire)` reads the flag.
        // What: including the quit sign makes every asker and waiting walk end without another folder.
        // Why: the next folder of a walk must not start a listing after the quit was asked for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return questions.over || how.abandoned || SweepGate.shared().isQuitting();
        // ```
        return questions.over
            || self.how.abandoned.load(Ordering::Acquire)
            || crate::sweep_gate::SweepGate::shared().is_quitting();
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
        // A song file stays open on the drive until the whole file is in memory:
        // more than two folders asked meanwhile would make its next read wait behind all of them.
        if questions.count.allowed() > 2 && crate::files_on_the_drive::a_file_is_open() {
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
        // What:     `lock()` gives the guard: the one turn at the questions, until it is dropped.
        // Why:      The turn is kept from one question to the next while a folder waits.
        let mut questions = self.lock();
        loop {
            if self.is_over(&questions) {
                return;
            }
            if !self.may_ask(&questions) {
                // `wait_timeout` unlocks, sleeps until rung or the time passed, and locks again.
                // `.0` is the guard again, the first of the pair the wait returns.
                questions = self.work.wait_timeout(questions, LOOK_FOR_SILENCE).unwrap_or_else(PoisonError::into_inner).0;
                continue;
            }
            // The drive of the walk is leaving: nothing of it is opened until it stays or is gone.
            let Some(open) = OpenOnTheDrive::unless_held_still(&self.opened) else {
                questions = self.work.wait_timeout(questions, LOOK_WHETHER_CLOSED).unwrap_or_else(PoisonError::into_inner).0;
                continue;
            };
            let Some((folder, place)) = take_next(&mut questions) else {
                // Give the others a turn before looking again.
                drop(questions);
                questions = self.lock();
                continue;
            };
            // What: check the quit again after taking the folder and before asking the drive.
            // Why: the quit may have been asked for while this asker waited for the lock.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (SweepGate.shared().isQuitting()) return;
            // ```
            if crate::sweep_gate::SweepGate::shared().is_quitting() {
                return;
            }
            questions.in_flight.insert(folder.clone(), Instant::now());
            // `drop` unlocks before the drive is asked.
            drop(questions);
            // Tells the walk if this thread dies in the question.
            let mut leaving = LeftUnanswered { shared: self, folder: Some(folder) };
            let Some(asked) = leaving.folder.as_deref() else {
                return;
            };
            let read: FolderRead = self.how.drive.ask(asked, &self.opened);
            // What: `drop` ends the count now: the listing is closed.
            drop(open);
            // What:     `match` used as a value: both arms give a guard.
            // Why:      The answer is kept and the next folder taken in one turn.
            //           Between two turns, others see this asker idle while folders wait,
            //           and `judge_rate` throws its window away: the count then stays small.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (answered !== undefined) this.keepAnswer(answered, place, read);
            // ```
            questions = match leaving.folder.take() {
                Some(answered) => self.keep_answer(answered, place, read),
                None => self.lock(),
            };
        }
    }

    /// Keep one answer,
    /// note its subfolders as waiting and judge the rate.
    /// The returned guard is the caller's turn,
    /// still held;
    /// `'_` says it lives no longer than `self`.
    fn keep_answer(&self, folder: PathBuf, place: Vec<u32>, read: FolderRead) -> MutexGuard<'_, Questions> {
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
                questions.waiting.insert((below, subdir.clone()));
            }
        }
        questions.folders.insert(folder, Folder::Answered(read));
        self.judge_rate(&mut questions, was_full);
        self.work.notify_all();
        self.news.notify_all();
        // The last expression is what the function returns.
        return questions;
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
    // `match` looks at the wanted folder, if there is one; `Some(..)` is "a value".
    let Some(wanted) = &questions.wanted else {
        return false;
    };
    return matches!(questions.folders.get(wanted), Some(Folder::Waiting(_)));
}

/// The next folder to ask:
/// the one the walk waits for,
/// or else the first in walk order.
/// `Option` is "a value or nothing".
fn take_next(questions: &mut Questions) -> Option<(PathBuf, Vec<u32>)> {
    // `let mut` makes the entry changeable; it is filled when the wanted folder is waiting.
    let mut wanted_entry: Option<(Vec<u32>, PathBuf)> = None;
    if let Some(wanted) = &questions.wanted
        && let Some(Folder::Waiting(place)) = questions.folders.get(wanted)
    {
        // `.clone()` copies the place and the path, so the states can be changed.
        wanted_entry = Some((place.clone(), wanted.clone()));
    }
    // `match` picks the wanted folder's entry or the set's first one.
    let (place, folder): (Vec<u32>, PathBuf) = match wanted_entry {
        Some(entry) => questions.waiting.take(&entry)?,
        None => questions.waiting.pop_first()?,
    };
    questions.folders.insert(folder.clone(), Folder::Asked);
    return Some((folder, place));
}

/// What:
///     `enum Waited` is a value that is exactly one of the named cases,
///     TS's union of objects told apart by a `kind`.
///     `Answered(FolderRead)` carries the reading with it;
///     the other two carry nothing.
/// Why:
///     A walk that waits must hear of more than the answer:
///     that the folder was closed,
///     and that the songs it holds back have waited long enough.
///     An `Option`,
///     which has only "there is one" and "there is none",
///     cannot say which.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Waited = { kind: 'answered'; read: FolderRead } | { kind: 'closed' } | { kind: 'songsDue' };
/// ```
pub(crate) enum Waited {
    /// What the folder holds.
    Answered(
        /// The reading.
        FolderRead,
    ),
    /// The folder was closed;
    /// nothing more is read for it.
    Closed,
    /// The songs the walk holds are to be reported now.
    SongsDue,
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
            waiting: BTreeSet::new(),
            folders: HashMap::new(),
            wanted: None,
            in_flight: HashMap::new(),
            count: ReaderCount::for_rates_that_jump(MOST_FOLDERS_AT_ONCE),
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
    /// once the drive has said,
    /// or `Waited::Closed` when the folder was closed meanwhile.
    ///
    /// `held_due_at` is when the songs the walk holds back are to be reported,
    /// `None` when it holds none.
    /// `Option<Instant>` is TS's `number | undefined` for a point in time.
    /// A walk that is still waiting then gets `Waited::SongsDue`,
    /// reports them and asks for the same folder again.
    /// No clock of its own is needed for that:
    /// the wait already ends every `LOOK_WHETHER_CLOSED`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get(folder: string, heldDueAt: number | undefined): Waited;
    /// ```
    pub(crate) fn get(&mut self, folder: &Path, held_due_at: Option<Instant>) -> Waited {
        let shared: &Arc<Shared> = &self.shared;
        let mut questions = shared.lock();
        let heard_of: bool = questions.folders.contains_key(folder);
        // A folder asked for out of turn, or a second time, is put in front.
        if !heard_of || matches!(questions.folders.get(folder), Some(Folder::Taken)) {
            questions.folders.insert(folder.to_path_buf(), Folder::Waiting(Vec::new()));
            questions.waiting.insert((Vec::new(), folder.to_path_buf()));
        }
        questions.wanted = Some(folder.to_path_buf());
        loop {
            if shared.is_over(&questions) {
                return Waited::Closed;
            }
            match questions.folders.insert(folder.to_path_buf(), Folder::Taken) {
                Some(Folder::Answered(read)) => {
                    // The walk taking an answer is where the askers may have been told of more folders.
                    shared.start_askers(&mut questions);
                    shared.work.notify_all();
                    return Waited::Answered(read);
                }
                Some(Folder::Left) => {
                    drop(questions);
                    return how::ask_once_it_may(shared, folder, held_due_at);
                }
                // Not answered yet: put the state back.
                Some(state) => {
                    questions.folders.insert(folder.to_path_buf(), state);
                }
                None => {}
            }
            shared.start_askers(&mut questions);
            // What:     `if let Some(at) = held_due_at && ...` runs the block when there is a time,
            //           named `at` here, and the test after `&&` holds for it.
            //           `drop(questions)` gives up the lock here and now, not at the end of the block.
            // Why:      The walk holds songs that have waited long enough,
            //           and reporting them must not keep the threads that ask from their answers.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (heldDueAt !== undefined && Date.now() >= heldDueAt) return { kind: 'songsDue' };
            // ```
            if let Some(at) = held_due_at
                && Instant::now() >= at
            {
                shared.work.notify_one();
                drop(questions);
                return Waited::SongsDue;
            }
            // No thread at all to ask with: the walk asks itself, as before.
            if questions.askers == 0 {
                drop(questions);
                return how::ask_once_it_may(shared, folder, held_due_at);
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

/// The tests,
/// over a drive in memory.
#[cfg(test)]
#[path = "folders_read_ahead_tests.rs"]
mod tests;
