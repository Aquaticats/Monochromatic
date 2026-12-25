//! How long each thread of a process ran on a processor and how long it waited for one,
//! as the kernel counts them in `/proc/<process>/task/<thread>/schedstat`.
//!
//! The first number of that file is the time the thread ran,
//! the second the time it stood ready to run while other threads had every processor,
//! both in nanoseconds.
//! A test subtracts the second from a measured time,
//! so that a busy machine does not look like a slow program.

/// Read the folder of a process's threads.
/// What:
///     The module `std::fs` of the standard library,
///     brought in under its own name `fs`.
/// Why:
///     The kernel shows each thread as a folder of small text files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns,
///     the sibling of the owned `PathBuf`.
/// Why:
///     A thread's folder is only read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;
/// A length of time.
/// What:
///     `Duration` is a span of time with its unit in the type,
///     the sibling of a bare number of milliseconds.
/// Why:
///     The kernel counts nanoseconds and a test compares with milliseconds;
///     the type keeps the two apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number of nanoseconds.
/// ```
use std::time::Duration;

/// What:
///     One thread's counts since it started.
///     `#[derive(Clone, Debug)]` has the compiler write the code that copies the record and prints it.
/// Why:
///     Two readings are subtracted for the time between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ThreadTime = { thread: number; name: string; ran: number; waited: number };
/// ```
#[derive(Clone, Debug)]
pub struct ThreadTime {
    /// The thread's number;
    /// the main thread's is the process's own.
    /// `u32` is an unsigned 32 bit number,
    /// the sibling of `i32`,
    /// and no process number is negative.
    pub thread: u32,
    /// The thread's name as the kernel keeps it,
    /// cut after 15 bytes.
    /// `String` is owned text,
    /// the sibling of the borrowed `&str`.
    pub name: String,
    /// How long it ran on a processor.
    pub ran: Duration,
    /// How long it stood ready to run and had no processor.
    pub waited: Duration,
    /// How many times it was given a processor.
    /// `u64` is an unsigned 64 bit number,
    /// which a count that only grows is kept in.
    pub timeslices: u64,
}

/// What:
///     The counts of one thread,
///     from its folder.
///     `Option<ThreadTime>` is "a record or nothing":
///     `Some(record)` or `None`.
/// Why:
///     A thread can end between being listed and being read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function threadAt(folder: string, thread: number): ThreadTime | undefined;
/// ```
fn thread_at(
    folder: &Path,
    thread: u32,
) -> Option<ThreadTime> {
    // What:     `fs::read_to_string(...)` answers a `Result`, "success or error"; `.ok()` turns it into an
    //           `Option` and the `?` leaves this function with `None` when there is none. `folder.join("x")`
    //           appends a name to the path.
    // Why:      A gone thread has no files, and is not an error here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const counts = tryRead(join(folder, 'schedstat')); if (counts === undefined) return undefined;
    // ```
    let counts = fs::read_to_string(folder.join("schedstat")).ok()?;
    let name = fs::read_to_string(folder.join("comm")).ok()?;
    // What:     `.split_whitespace()` answers an iterator over the words; `.next()?` takes the next one.
    //           `.parse::<u64>()` reads a word as an unsigned 64 bit number, where `::<u64>` names the type
    //           to read. `let mut` declares a variable that may change: the iterator moves on.
    // Why:      The first word is the time run, the second the time waited, the third the timeslices.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [ran, waited, timeslices] = counts.split(/\s+/).map(Number);
    // ```
    let mut words = counts.split_whitespace();
    let ran = words.next()?.parse::<u64>().ok()?;
    let waited = words.next()?.parse::<u64>().ok()?;
    let timeslices = words.next()?.parse::<u64>().ok()?;
    // What:     `Some(...)` is the "there is a value" case of `Option`. `Duration::from_nanos` makes a span
    //           from a count of nanoseconds; `.trim_end().to_owned()` drops the line end and copies the text.
    //           `ThreadTime { thread, ... }` builds the record; a field named alone takes the variable of
    //           that name.
    // Why:      The caller gets one record for the thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { thread, name: name.trimEnd(), ran, waited };
    // ```
    return Some(ThreadTime {
        thread,
        name: name.trim_end().to_owned(),
        ran: Duration::from_nanos(ran),
        waited: Duration::from_nanos(waited),
        timeslices,
    });
}

/// What:
///     The counts of every thread a process has now;
///     an empty list when there is no such process.
///     `Vec<ThreadTime>` is an owned list that grows,
///     the sibling of a fixed array.
/// Why:
///     A test reads them before and after what it times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function threadsOf(processNumber: number): ThreadTime[];
/// ```
pub fn threads_of(process: u32) -> Vec<ThreadTime> {
    // What:     `let ... else` takes the value out of the `Result` or runs the block, which has to leave.
    //           `Vec::new()` is an empty list. `format!` builds text from a template; the `!` marks a macro,
    //           code that writes code.
    // Why:      A process that ended has no folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = tryReadDir(`/proc/${processNumber}/task`); if (!entries) return [];
    // ```
    let Ok(entries) = fs::read_dir(format!("/proc/{process}/task")) else {
        return Vec::new();
    };
    // What:     `for listed in entries` walks the folder. `let Ok(entry) = listed else { continue };` takes the
    //           entry or goes on to the next one; `.file_name().to_str()` is its name as text. `.extend(...)`
    //           appends the record when there is one and nothing otherwise.
    // Why:      Every folder under `task` is one thread, named by its number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of entries) threads.push(...[threadAt(entry.path, Number(entry.name))].filter(Boolean));
    // ```
    let mut threads = Vec::new();
    for listed in entries {
        let Ok(entry) = listed else {
            continue;
        };
        let Some(thread) = entry.file_name().to_str().and_then(number_of) else {
            continue;
        };
        // `&entry.path()` lends the folder's path.
        threads.extend(thread_at(&entry.path(), thread));
    }
    return threads;
}

/// The number a text writes,
/// or nothing when it writes none.
/// `.parse::<u32>()` reads an unsigned 32 bit number and `.ok()` keeps it or "nothing".
fn number_of(text: &str) -> Option<u32> {
    return text.parse::<u32>().ok();
}

/// What:
///     The counts of the thread that calls this.
/// Why:
///     The thread that starts a program waits for a processor too,
///     and that wait is part of the measured time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thisThread(): ThreadTime;
/// ```
pub fn this_thread() -> ThreadTime {
    // What:     `/proc/thread-self` is the caller's own folder. `.expect(text)` takes the value or stops the
    //           test with the text. `0` stands where the number would be: nothing reads it for this record.
    // Why:      A kernel without these files cannot be measured on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mine = threadAt('/proc/thread-self', 0)!;
    // ```
    let mine = thread_at(Path::new("/proc/thread-self"), std::process::id())
        .expect("this kernel shows no /proc/thread-self/schedstat, so nothing can be timed");
    // What:     `assert!(condition, message)` stops the test when the condition is false.
    // Why:      A kernel that keeps no scheduler statistics writes zeros, and subtracting zeros would pass
    //           every program off as never having waited.  A thread that runs has been given a processor at
    //           least once, while its time run is only brought up to date now and then and is zero for a
    //           thread that has just started.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(mine.timeslices > 0, 'no scheduler statistics');
    // ```
    assert!(
        mine.timeslices > 0,
        "this kernel keeps no scheduler statistics: /proc/thread-self/schedstat counts no timeslice for a running thread"
    );
    return mine;
}

/// What:
///     What each thread of the second reading ran and waited since the first.
///     A thread the first reading did not have started in between,
///     so all it counts is from in between.
///     `&[ThreadTime]` lends a list to read,
///     the sibling of the owned `Vec`.
/// Why:
///     A test is interested in one stretch of time only.
///     A thread that ended before the second reading is not in it,
///     which the caller has to know.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spentSince(before: readonly ThreadTime[], after: readonly ThreadTime[]): ThreadTime[];
/// ```
pub fn spent_since(
    before: &[ThreadTime],
    after: &[ThreadTime],
) -> Vec<ThreadTime> {
    // What:     `for later in after` walks the second reading; `.clone()` copies a record, which the new list
    //           owns, and `let mut` lets it change. The inner loop finds the same thread's earlier record;
    //           `.saturating_sub` subtracts and stops at zero.
    // Why:      The counts only grow, so a difference is never negative; saturating keeps a surprise from
    //           ending the test with a message about arithmetic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return after.map((later) => subtract(later, before.find((earlier) => earlier.thread === later.thread)));
    // ```
    let mut spent = Vec::new();
    for later in after {
        let mut difference = later.clone();
        for earlier in before {
            if earlier.thread == later.thread {
                difference.ran = later.ran.saturating_sub(earlier.ran);
                difference.waited = later.waited.saturating_sub(earlier.waited);
            }
        }
        spent.push(difference);
    }
    return spent;
}

/// The tests of the two readings,
/// in the file beside this one.
#[cfg(test)]
#[path = "scheduler_times_tests.rs"]
mod scheduler_times_tests;
