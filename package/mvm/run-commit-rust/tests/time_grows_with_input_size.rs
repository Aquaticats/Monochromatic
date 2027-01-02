//! What:
//!     Times the need calculation over the words of a very long command
//!     and over a command naming many package folders.
//! Why:
//!     A command line can be very long and can name very many packages,
//!     and a reader that starts over for each word or package would grow with the square of its length;
//!     four times the input must take about four times as long.
//!     The answers stand in handed-in maps,
//!     so the timing reads no disk.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // time-grows-with-input-size.unit.test.ts
//! ```

// The measured clock exists on Unix only.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the need calculation under test and the answers it reads.
use monochromatic_mvm_run_commit::what_a_command_needs::{
    WhatStandsAtAPath,
    WhatTheDiskAnswered,
    run_commit_needs_of,
};
/// Import the measurement helper that fails a test when time grows too fast.
use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;
/// Import the ordered map the answers stand in.
use std::collections::BTreeMap;
/// Import the hiding of a value from the optimiser.
use std::hint::black_box;

/// The first word count of the very long command.
const FIRST_WORDS: usize = 2_000;

/// The first package count of the many-package command.
const FIRST_PACKAGES: usize = 500;

/// The fictional lock root the handed-in answers stand under.
/// It is only a key in the answers map and is never read from disk.
const LOCK_ROOT: &str = "/work";

/// The answers with the lock file at the root and nothing else anywhere.
fn answers_with_a_lock() -> WhatTheDiskAnswered {
    // The answers keyed by path text,
    // holding only the lock file the calculation looks for first.
    let mut at_each_path: BTreeMap<String, WhatStandsAtAPath> = BTreeMap::new();
    at_each_path.insert(
        String::from("/work/chromapm.lock.json"),
        WhatStandsAtAPath::File(String::from("{}")),
    );
    return WhatTheDiskAnswered {
        at_each_path,
    };
}

/// Build the words of a very long command out of one repeated tool word.
fn long_command(word_count: usize) -> Vec<String> {
    return vec![String::from("cargo"); word_count];
}

/// Build a command naming one distinct package folder per count.
fn many_packages(package_count: usize) -> Vec<String> {
    // The package paths built so far, one per package.
    let mut words: Vec<String> = Vec::new();
    for index in 0..package_count {
        words.push(format!("//package/pkg{index}:build"));
    }
    return words;
}

/// Time one need calculation over the words handed in.
fn needs_of_words(words: &mut Vec<String>) {
    // The answers with a lock at the root,
    // so the calculation reads the words instead of stopping at no lock.
    let answers = answers_with_a_lock();
    // What one very long command needs.
    let needs =
        run_commit_needs_of(LOCK_ROOT, words, &[], &answers).expect("the words are answered");
    assert!(needs.needs_c_compiler);
    assert!(needs.lock_root.is_some());
    black_box(needs);
}

/// What:
///     Test that times the words of a very long command.
/// Why:
///     The calculation reads each word once,
///     so four times the words take about four times as long.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('grows with the words of a very long command', () => { ... });
/// ```
#[test]
fn time_over_words_of_a_very_long_command_grows_with_its_length() {
    assert_time_grows_linearly(
        "the words of a very long command",
        FIRST_WORDS,
        long_command,
        needs_of_words,
    );
}

/// What:
///     Test that times a command naming many package folders.
/// Why:
///     Each named package is read once,
///     so four times the packages take about four times as long.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('grows with the packages a command names', () => { ... });
/// ```
#[test]
fn time_over_many_packages_grows_with_their_count() {
    assert_time_grows_linearly(
        "the packages a command names",
        FIRST_PACKAGES,
        many_packages,
        needs_of_words,
    );
}
