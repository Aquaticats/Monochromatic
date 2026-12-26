//! Where a walk gets what each folder holds:
//! read ahead of the walk,
//! several folders at once where the drive bears it
//!
//! What:
//!     a walk asks `FoldersReadAhead` for one folder after another,
//!     in walk order.
//!     The askers in `folders_read_ahead_askers.rs` ask the drive for folders the walk has not reached yet,
//!     those that come first in walk order first,
//!     and keep each answer until the walk takes it;
//!     `folders_read_ahead_walk.rs` holds the walk's own asking side;
//!     this file holds the shared state,
//!     the folder states and the answer type.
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
/// The walk's side of asking for one folder's listing and waiting for its answer.
#[path = "folders_read_ahead_walk.rs"]
mod walk;
/// Pass the walk's source on under this module's path.
pub(crate) use walk::FoldersReadAhead;
/// The askers that read folders ahead of the walk.
#[path = "folders_read_ahead_askers.rs"]
mod askers;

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

/// The tests,
/// over a drive in memory.
#[cfg(test)]
#[path = "folders_read_ahead_tests.rs"]
mod tests;
