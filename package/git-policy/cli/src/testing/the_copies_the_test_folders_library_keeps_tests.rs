//! What:
//!  Holds the three facts the test-folders library keeps as copies of this program's own
//!  to the values they copy.
//! Why:
//!  The library may name no crate of ours,
//!  so its `run_progress_one_look`, `run_progress_readers` and `run_progress_watchdog`
//!  carry their own reading of a `/proc` `<pid>/stat` line,
//!  their own thread number and their own look interval
//!  rather than calling `push::push_progress_meter` and `process::thread_quiet`.
//!  A copy that drifted would make the library's watchdog judge a run
//!  by a different table than the one this program's own watchdog reads,
//!  and nothing else compares them:
//!  the library's tests cannot reach this crate and this crate's tests never call those readers.
//!  So one control reads both and fails on a difference,
//!  which is the only thing that holds the copies together
//!  (`doc/where-the-test-helpers-of-the-wrapper-went-2026-12-08.md`).
//!
//!  The values are compared, not the text:
//!  a second way of reading the same kernel line is allowed
//!  as long as it answers what this program answers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(library.parseActivity(line)).toEqual(here.parseActivity(line));
//! ```

use crate::process::thread_quiet::current_thread_id as this_programs_thread_number;
use crate::push::push_progress_meter::{
    SAMPLE_INTERVAL as THIS_PROGRAMS_INTERVAL,
    is_working as this_program_calls_it_work,
    parse_activity as this_program_reads_a_line,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::run_progress::{
    one_look::{
        is_working as the_library_calls_it_work,
        parse_activity as the_library_reads_a_line,
    },
    readers::current_thread_id as the_librarys_thread_number,
    watchdog::SAMPLE_INTERVAL as THE_LIBRARYS_INTERVAL,
};
use std::collections::BTreeSet;

/// The lines a `/proc` `<pid>/stat` looks like,
/// one for each shape the reader has a branch for:
/// a name with no bracket in it,
/// a name holding both a space and a parenthesis,
/// a state letter for each kind of task,
/// and every count the kernel prints after the name.
const LINES_A_KERNEL_PRINTS: &[&str] = &[
    "1234 (monochromatic) R 1 1234 1234 0 -1 4194560 100 0 0 0 7 3 0 0 20 0 1 0 900 1000000 100 18446744073709551615",
    "9 (a name (with) brackets) D 1 9 9 0 -1 4194560 0 0 0 0 18446744073709551615 1 0 0 20 0 1 0 1 2 0 0",
    "7 (kworker/0:1) S 2 7 7 0 -1 69238880 0 0 0 0 0 0 0 0 20 0 1 0 5 0 0 18446744073709551615",
    "1 (a.truncated) I 0 1 1 0 -1 4194304 1 0 0 0 2 0 0 0 20 0 1 0 1 1 0 18446744073709551615",
    "11 (no.ticks) Z 0 11 11 0 -1 0 0 0 0 0 0 0",
];

/// The state letters a kernel prints in that line,
/// which is every ASCII letter and the two punctuation marks a kernel is known to use,
/// so a letter either side calls work and the other does not is caught.
fn state_letters() -> BTreeSet<char> {
    return ('A'..='Z').chain('a'..='z').chain(['?', 'X']).collect();
}

/// What:
///  The three copies answer what this program's own answers.
/// Why:
///  A drift in any one of them is a run the library judges by another table,
///  and no other control compares the two crates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(library.SAMPLE_INTERVAL).toBe(here.SAMPLE_INTERVAL);
/// ```
#[test]
fn the_copies_answer_what_this_program_answers() {
    assert_eq!(
        THE_LIBRARYS_INTERVAL, THIS_PROGRAMS_INTERVAL,
        "the library's look interval is not this program's"
    );
    for line in LINES_A_KERNEL_PRINTS {
        assert_eq!(
            the_library_reads_a_line(line),
            this_program_reads_a_line(line),
            "the library reads a /proc stat line its own way: {line}"
        );
    }
    for letter in state_letters() {
        assert_eq!(
            the_library_calls_it_work(letter),
            this_program_calls_it_work(letter),
            "the library calls {letter:?} a different kind of task than this program does"
        );
    }
    // Both read this thread's number from the same kernel, in the same thread, so the two answers must be one.
    assert_eq!(
        the_librarys_thread_number(),
        this_programs_thread_number(),
        "the library numbers this thread its own way"
    );
}

/// What:
///  A fixture made through `fixture()` as a control's first call stands under the root the run states.
/// Why:
///  The library names no part of this program,
///  so the statements this run makes are handed in at the one place every control passes:
///  a control that called the library's own `fixture` before this round made its folder beside the build
///  instead of under `CLI_GIT_TEST_ROOT`,
///  and 208 controls of the whole library target failed on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = fixture('the-root-is-stated'); expect(folder.startsWith(process.env.CLI_GIT_TEST_ROOT)).toBe(true);
/// ```
#[test]
fn a_fixture_made_first_stands_under_the_root_the_run_states() {
    /**
    The root this run states, which the test binary was started with.
    */
    let stated: Option<std::ffi::OsString> =
        std::env::var_os(crate::testing::the_statements_of_the_run::FIXTURE_ROOT_VARIABLE);
    if stated.is_none() {
        // A run that states no root keeps its fixtures beside the build, and this control has nothing to hold.
        return;
    }
    let root: std::path::PathBuf = std::path::PathBuf::from(stated.expect("the root is stated"));
    /**
    The first fixture of this control, made before anything else of this test runs.
    */
    let folder: std::path::PathBuf = crate::testing::test_support::fixture("the-root-is-stated");
    assert!(
        folder.starts_with(root.as_path()),
        "a fixture made first stands under the stated root: {folder:?} is not under {root:?}"
    );
    crate::testing::test_support::remove(folder.as_path());
}
