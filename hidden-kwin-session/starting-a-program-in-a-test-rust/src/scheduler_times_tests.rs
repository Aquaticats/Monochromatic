//! The counts of threads.

/// The record of one thread.
/// What:
///     `ThreadTime` of the same file.
/// Why:
///     The tests make records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ThreadTime } from './scheduler-times.ts';
/// ```
use super::ThreadTime;
/// The readings that are tested.
/// What:
///     `super::` is the file that holds these tests.
/// Why:
///     The tests call it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spentSince } from './scheduler-times.ts';
/// ```
use super::spent_since;
/// The reading of the caller's thread.
/// What:
///     `this_thread` of the same file.
/// Why:
///     It reads the kernel's own files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { thisThread } from './scheduler-times.ts';
/// ```
use super::this_thread;
/// The reading of a process.
/// What:
///     `threads_of` of the same file.
/// Why:
///     This test reads itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { threadsOf } from './scheduler-times.ts';
/// ```
use super::threads_of;
/// A length of time.
/// What:
///     `Duration` is a span of time with its unit in the type.
/// Why:
///     The made-up records hold them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number.
/// ```
use std::time::Duration;

/// What:
///     A record with made-up counts,
///     in milliseconds.
/// Why:
///     The subtraction is tested with numbers that are easy to check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = (thread: number, ran: number, waited: number): ThreadTime => ({ thread, ran, waited, name: 'made up' });
/// ```
fn record(
    thread: u32,
    ran: u64,
    waited: u64,
) -> ThreadTime {
    // `ThreadTime { ... }` builds the record; `.to_owned()` copies the literal into owned text.
    return ThreadTime {
        thread,
        name: "made up".to_owned(),
        ran: Duration::from_millis(ran),
        waited: Duration::from_millis(waited),
        timeslices: 1,
    };
}

/// What:
///     A thread of both readings counts the difference;
///     a new one counts whole.
///     `#[test]` marks a function the test runner calls.
/// Why:
///     A request's thread of the server starts during its link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the difference of two readings', () => { });
/// ```
#[test]
fn a_new_thread_counts_whole_and_an_old_one_from_the_first_reading() {
    let before = [record(1, 10, 3)];
    let after = [record(1, 14, 8), record(2, 5, 1)];
    let spent = spent_since(&before, &after);
    // `assert_eq!(a, b)` fails unless both are equal.
    assert_eq!(spent.len(), 2);
    assert_eq!(
        (spent[0].ran, spent[0].waited),
        (Duration::from_millis(4), Duration::from_millis(5))
    );
    assert_eq!(
        (spent[1].ran, spent[1].waited),
        (Duration::from_millis(5), Duration::from_millis(1))
    );
}

/// What:
///     This test's own thread is read,
///     by itself and among its process's threads.
/// Why:
///     A kernel without scheduler statistics must be noticed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the kernel counts this thread', () => { });
/// ```
#[test]
fn this_thread_is_counted_and_stands_among_its_process_s_threads() {
    // `this_thread` stops the test itself when the kernel counts nothing.
    let mine = this_thread();
    let all = threads_of(std::process::id());
    // `.iter().any(f)` is "some element".
    assert!(
        all.iter().any(|thread| return thread.timeslices > 0),
        "{all:?}, mine {mine:?}"
    );
}
