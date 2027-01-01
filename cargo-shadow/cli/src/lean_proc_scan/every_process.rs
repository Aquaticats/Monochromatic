//! What:
//!     The walk over every process of the table by several threads at once,
//!     and the joining of what each thread saw into one report.
//! Why:
//!     A folder is claimed only after a reading of the process table made for it,
//!     so the time of one reading is the floor of one claim.
//!     Read by one thread,
//!     the table of this computer took about 180 ms on 2026-12-23,
//!     which held thousands of claims to hours.
//!     Each process is read on its own,
//!     so several threads read several processes at once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function readEveryProcess(processes: Process[], readOne: (report: ScanReport, p: Process) => void): ScanReport | undefined
//! ```

/// What:
///     The report one reading fills.
/// Why:
///     Every thread fills a small one of its own for each process,
///     and they are added up at the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScanReport } from '../lean-proc-scan';
/// ```
use super::ScanReport;
/// What:
///     `UnreadTable` says the process table was not read whole.
///     It is the error side of the reading's `Result`,
///     the sibling of `ScanReport`.
/// Why:
///     A reading thread that failed leaves processes unread,
///     which no report may stand for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { UnreadTable } from '../lean-proc-scan';
/// ```
use super::UnreadTable;
/// What:
///     The run's deadline.
/// Why:
///     Every thread asks it before each process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Deadline } from '../lean-identity';
/// ```
use crate::lean_identity::Deadline;
/// What:
///     An owned file path,
///     the sibling of the borrowed view `&Path`.
/// Why:
///     The list of processes outlives the listing that made it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;
/// What:
///     `Arc` is a shared owner of one value that several threads may hold.
/// Why:
///     Every reading thread holds the list,
///     the counter and the function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an object reference is shared already.
/// ```
use std::sync::Arc;
/// What:
///     A counter several threads may raise at once without a lock,
///     and `Ordering`,
///     which says how strictly the raise is ordered against other memory.
///     Its sibling would be a number behind a `Mutex`.
/// Why:
///     Each thread takes the next unread process from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `const index = next++` cannot be interrupted in one JavaScript thread.
/// ```
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
/// What:
///     `JoinHandle` is the handle of a started thread,
///     which is waited for through it.
/// Why:
///     The handles are kept until every thread ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JoinHandle<T> = Promise<T>;
/// ```
use std::thread::JoinHandle;

/// The controls of this walk.
#[cfg(test)]
#[path = "every_process_tests.rs"]
mod every_process_tests;

/// The most threads one reading uses.
/// Why:
///     The same as the workers that delete claimed folders.
const READER_LIMIT: usize = 8;

/// One process of the table:
/// its number and its folder in the table.
pub(super) type Listed = (i32, PathBuf);

/// What one thread saw:
/// each process it read,
/// by its place in the list.
type Seen = Vec<(usize, ScanReport)>;

/// What:
///     `fn add(total: &mut ScanReport, one: ScanReport)` adds one process's counts and uses to the whole reading.
///     `&mut` lends `total` to be changed;
///     `one` is handed over.
/// Why:
///     The report of a reading is the sum of its processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function add(total: ScanReport, one: ScanReport): void
/// ```
fn add(
    total: &mut ScanReport,
    mut one: ScanReport,
) {
    total.scanned += one.scanned;
    total.inert += one.inert;
    total.unreadable += one.unreadable;
    total.unreadable_reaching += one.unreadable_reaching;
    total.foreign_namespace += one.foreign_namespace;
    // What: `append` moves every element of `one.uses` to the end of `total.uses`.
    // Why: the uses stay in the order of the processes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // total.uses.push(...one.uses)
    // ```
    total.uses.append(&mut one.uses);
}

/// What:
///     `fn read_share(processes, next, deadline, read_one) -> Option<Seen>` is the work of one thread:
///     it takes the next unread process until the list ends,
///     and answers nothing when the deadline passed with a process still to read.
///     `&AtomicUsize` lends the shared counter;
///     `dyn Fn(..)` is any function of that shape,
///     whatever its concrete type.
/// Why:
///     Every thread does the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readShare(processes: Listed[], next: Counter, deadline: Deadline, readOne: ReadOne): Seen | undefined
/// ```
fn read_share(
    processes: &[Listed],
    next: &AtomicUsize,
    deadline: Deadline,
    read_one: &dyn Fn(&mut ScanReport, &Listed),
) -> Option<Seen> {
    let mut seen: Seen = Vec::new();
    loop {
        // What: `fetch_add(1, ..)` raises the counter and answers the number it had before.
        // Why: no two threads get the same process.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const index = next++
        // ```
        let index: usize = next.fetch_add(1, Ordering::Relaxed);
        // What: `get` answers `Some` of the element or `None` past the end; `let .. else` leaves on `None`.
        // Why: the list is done.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const listed = processes[index]; if (listed === undefined) return seen
        // ```
        let Some(listed) = processes.get(index) else {
            return Some(seen);
        };
        // What: `deadline.passed()` is asked before each process.
        // Why: an unfinished reading proves nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (deadline.passed()) return undefined
        // ```
        if deadline.passed() {
            return None;
        }
        let mut one: ScanReport = ScanReport::default();
        read_one(&mut one, listed);
        seen.push((index, one));
    }
}

/// What:
///     `fn unread(why: String) -> UnreadTable` words the refusal of a reading whose thread failed.
/// Why:
///     A thread that did not start and one that panicked are said the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unread = (why: string): UnreadTable => ({ why: `... (a reading thread failed: ${why})` })
/// ```
fn unread(why: &str) -> UnreadTable {
    return UnreadTable {
        why: format!(
            "the process table could be read only in part (a reading thread failed: {why})"
        ),
    };
}

/// What:
///     `pub(super) fn read_every_process<F>(processes: Vec<Listed>, deadline: Deadline, read_one: F) -> Option<Result<ScanReport, UnreadTable>>`
///     calls `read_one` once for every listed process,
///     from several threads,
///     and adds the answers up in the order of the list.
///     `F` stands for the type of the function handed in;
///     `Fn` says it may be called many times,
///     `Send` and `Sync` that several threads may hold and call it,
///     and `'static` that it borrows nothing from the caller.
///     `Option` is "an answer or nothing",
///     and the answer,
///     a `Result`,
///     is either a report or the refusal `UnreadTable`.
/// Why:
///     Nothing is answered when the deadline passed before every process was read,
///     since a report of a part of the table would count an unread use as no use.
///     For the same reason a thread that could not be started,
///     or panicked,
///     makes the answer `UnreadTable`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readEveryProcess(processes: Listed[], deadline: Deadline, readOne: (report: ScanReport, p: Listed) => void): ScanReport | UnreadTable | undefined
/// ```
pub(super) fn read_every_process<F>(
    processes: Vec<Listed>,
    deadline: Deadline,
    read_one: F,
) -> Option<Result<ScanReport, UnreadTable>>
where
    F: Fn(&mut ScanReport, &Listed) + Send + Sync + 'static,
{
    // What: `available_parallelism` asks how many threads can run at once, or answers an error;
    // `match` takes 1 then, and `clamp` keeps the number inside the two bounds.
    // Why: more threads than cores read no faster.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const readers = Math.min(Math.max(os.availableParallelism(), 1), READER_LIMIT)
    // ```
    let readers: usize = match std::thread::available_parallelism() {
        Ok(count) => count.get().clamp(1, READER_LIMIT),
        Err(_) => 1,
    };
    let count: usize = processes.len();
    // What: `Arc::new(..)` puts a value where several owners can read it; it is freed when the last one is gone.
    // Its sibling `Rc` may not cross threads.
    // Why: every thread reads the same list, counter and function, and owns its share of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shared = { processes, next: 0, readOne }
    // ```
    let list: Arc<Vec<Listed>> = Arc::new(processes);
    let next: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let function: Arc<F> = Arc::new(read_one);
    let mut started: Vec<std::io::Result<JoinHandle<Option<Seen>>>> = Vec::with_capacity(readers);
    for _ in 0..readers {
        // What: `Arc::clone` makes one more owner of the same value, not a copy of it.
        // Why: the thread may outlive this turn of the loop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const mine = shared
        // ```
        let mine: Arc<Vec<Listed>> = Arc::clone(&list);
        let counter: Arc<AtomicUsize> = Arc::clone(&next);
        let reading: Arc<F> = Arc::clone(&function);
        // What: `Builder::new().spawn` starts a thread and answers an error, not a panic, when the system has none
        // to give; `move ||` hands the three owners to the thread.
        // Why: a thread that did not start leaves processes unread, so its failure has to reach the answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // started.push(new Worker(() => readShare(mine, counter, deadline, reading)))
        // ```
        started.push(std::thread::Builder::new().spawn(move || {
            return read_share(&mine, &counter, deadline, reading.as_ref());
        }));
    }
    // Every started thread is waited for before anything is answered.
    let mut failure: Option<UnreadTable> = None;
    let mut part_read: bool = false;
    let mut in_order: Vec<Option<ScanReport>> = Vec::with_capacity(count);
    in_order.resize_with(count, Option::default);
    for spawned in started {
        // What: `match` takes the two sides of starting a thread, and then of `join()`, which waits for it and answers
        // an error when it panicked.
        // Why: a failed thread must never end in a shorter report.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer = await started // rejected when it could not start or threw
        // ```
        let joined = match spawned {
            Ok(thread) => thread.join(),
            Err(error) => {
                failure = Some(unread(&format!("it could not be started: {error}")));
                continue;
            }
        };
        match joined {
            // What: `Some(seen)` is a thread that read its share; each pair goes to its place in the list.
            // Why: which use is named for a kept folder does not depend on which thread was faster.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const [index, one] of seen) inOrder[index] = one
            // ```
            Ok(Some(seen)) => {
                for (index, one) in seen {
                    in_order[index] = Some(one);
                }
            }
            Ok(None) => part_read = true,
            Err(_) => failure = Some(unread("it stopped with a panic")),
        }
    }
    if let Some(refusal) = failure {
        return Some(Err(refusal));
    }
    if part_read {
        return None;
    }
    let mut total: ScanReport = ScanReport::default();
    for one in in_order.into_iter().flatten() {
        add(&mut total, one);
    }
    // What: `Some(Ok(total))` is the "there is a report" variant, returned because it is the last line without `;`.
    // Why: every listed process was read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return total
    // ```
    return Some(Ok(total));
}
