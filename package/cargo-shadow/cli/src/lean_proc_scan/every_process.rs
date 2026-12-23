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
///     `pub(super) fn read_every_process<F>(processes: &[Listed], deadline: &Deadline, read_one: F) -> Option<Result<ScanReport, UnreadTable>>`
///     calls `read_one` once for every listed process,
///     from several threads,
///     and adds the answers up in the order of the list.
///     `F` stands for the type of the function handed in;
///     `Fn` says it may be called many times and `Sync` that several threads may call it at once.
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
    processes: &[Listed],
    deadline: &Deadline,
    read_one: F,
) -> Option<Result<ScanReport, UnreadTable>>
where
    F: Fn(&mut ScanReport, &Listed) + Sync,
{
    // What: `available_parallelism` asks how many threads can run at once;
    // `map_or(1, ..)` answers 1 when that cannot be asked; `clamp` keeps the number inside the two bounds.
    // Why: more threads than cores read no faster.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const readers = Math.min(Math.max(os.availableParallelism(), 1), READER_LIMIT)
    // ```
    let readers: usize = std::thread::available_parallelism()
        .map_or(1, |count| {
            return count.get();
        })
        .clamp(1, READER_LIMIT);
    // What: `AtomicUsize::new(0)` starts the shared counter at zero.
    // Why: it is the place in the list of the next unread process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let next = 0
    // ```
    let next: AtomicUsize = AtomicUsize::new(0);
    // What: the closure `|| { .. }` is the work of one thread; it reads processes until the list ends
    // and answers `None` when the deadline passed with a process still to read.
    // Why: every thread does the same.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = (): Seen | undefined => { for (;;) { const i = next++; const p = processes[i]; if (!p) return seen; if (deadline.passed()) return undefined; const one = emptyReport(); readOne(one, p); seen.push([i, one]); } }
    // ```
    let reader = || -> Option<Seen> {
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
    };
    // What: `std::thread::scope` starts threads that may borrow from this function and waits for all of them.
    // `Builder::new().spawn_scoped(scope, &reader)` starts one that runs the closure and answers an error, not a panic,
    // when the system has no thread to give; `and_then` then waits with `join()`, which answers an error when the thread
    // panicked, and `map_err` words both errors.
    // Why: a thread that did not read leaves processes unread, so its failure has to reach the answer.
    // Gotcha: the first `collect` starts every thread before the second joins any.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answers = await Promise.allSettled(Array.from({ length: readers }, reader))
    // ```
    let answers: Vec<Result<Option<Seen>, String>> = std::thread::scope(|scope| {
        let started: Vec<_> = (0..readers)
            .map(|_| return std::thread::Builder::new().spawn_scoped(scope, &reader))
            .collect();
        return started
            .into_iter()
            .map(|spawned| {
                return spawned
                    .map_err(|error| return format!("it could not be started: {error}"))
                    .and_then(|thread| {
                        return thread
                            .join()
                            .map_err(|_| return String::from("it stopped with a panic"));
                    });
            })
            .collect();
    });
    let mut every: Seen = Vec::with_capacity(processes.len());
    for answer in answers {
        // What: `match` takes the two sides of one thread's answer; `Some(Err(..))` is "the reading answered,
        // and its answer is that the table was not read".
        // Why: a failed thread must never end in a shorter report.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (answer.status === 'rejected') return new UnreadTable(...)
        // ```
        let read: Option<Seen> = match answer {
            Ok(found) => found,
            Err(why) => {
                return Some(Err(UnreadTable {
                    why: format!("the process table could be read only in part (a reading thread failed: {why})"),
                }));
            }
        };
        // What: `?` on an `Option` returns `None` from this function at once when the thread answered nothing.
        // Why: one thread that stopped at the deadline makes the whole reading no proof.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (read === undefined) return undefined
        // ```
        every.append(&mut read?);
    }
    // What: `sort_by_key` orders the pairs by their first element, the place in the list.
    // Why: which use is named for a kept folder does not depend on which thread was faster.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // every.sort((a, b) => a[0] - b[0])
    // ```
    every.sort_by_key(|pair| return pair.0);
    let mut total: ScanReport = ScanReport::default();
    for (_, one) in every {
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
