//! Times feeding a whole library to the search index two ways,
//! as the Android app did and as it does:
//! one call with every path,
//! against batches appended to a second index that is then put in place.
//! A search follows each.
//!
//! What it answers:
//! how one whole-library `replace_library` call compares with appending the same names in the app's batches,
//! and what a search after each costs.
//! When to run it:
//! before and after a change to how the index receives a whole library or a batch,
//! in a release build and never on every push,
//! because it builds a million names.
//! How:
//! `cargo nextest run --release --all-features --run-ignored only --no-capture -E 'test(intake_time_of_one_call_against_batches)'`.
#![cfg(feature = "uniffi")]

/// Import the index object the Android app calls.
/// What:
///     `SharedSearchIndex` is what the app's Kotlin code holds,
///     here called from Rust without the crossing between the two languages.
/// Why:
///     Both ways of feeding are its methods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SharedSearchIndex } from 'search-core';
/// ```
use search_core::ffi::SharedSearchIndex;

/// Import the clock.
/// What:
///     `Instant` is a point of a clock that never goes backwards,
///     from the standard library.
/// Why:
///     The time between two of them is what a call took.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now()
/// ```
use std::time::Instant;

/// What:
///     `const` is a fixed value;
///     `usize` is the unsigned size type (not `u32`),
///     as lengths are.
/// Why:
///     The size of `SEARCH_INTAKE_BATCH` in the app's `SearchService.kt`,
///     which this has to be kept equal to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BATCH = 10_000;
/// ```
const BATCH: usize = 10_000;

/// What:
///     `const` array of `&str`,
///     text borrowed from the program itself (not an owned `String`).
/// Why:
///     One letter,
///     a word of every title,
///     an artist and one title's own number:
///     broad and narrow searches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QUERIES = ['a', 'track', 'artist 0042', '0000123'];
/// ```
const QUERIES: [&str; 4] = ["a", "track", "artist 0042", "0000123"];

/// What:
///     `fn names(count: usize) -> Vec<String>` makes `count` invented paths;
///     `Vec<String>` is a growable array of owned strings.
/// Why:
///     The same paths as `million_track_index_bytes.rs` counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = (count: number): string[] => Array.from({ length: count }, (_, index) => `...`);
/// ```
fn names(count: usize) -> Vec<String> {
    // `(0..count).map(|index| ...).collect()` is `Array.from`; `format!` is a template string.
    // The last expression, with no `;`, is what the function returns.
    return (0..count)
        .map(|index| {
            return format!(
                "Artist {:04}/Album {:02}/{:02} - A Track Titlé {:07}.flac",
                index / 120,
                index / 12 % 10,
                index % 12,
                index
            );
        })
        .collect();
}

/// What:
///     `fn searched(index: &SharedSearchIndex) -> String` runs every query;
///     `&` lends the index without giving it away.
/// Why:
///     Prints what a search costs on the index just fed,
///     and returns the answers as text to compare the ways by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function searched(index: SharedSearchIndex): string
/// ```
fn searched(index: &SharedSearchIndex) -> String {
    // `let mut` is TS's `let`: the text grows. `String::new()` is an empty owned string.
    let mut answers: String = String::new();
    for query in QUERIES {
        // `Instant::now()` reads the clock.
        let start: Instant = Instant::now();
        // `.to_string()` copies the borrowed text into an owned string, which the method takes.
        let answer = index.search(query.to_string());
        // `elapsed().as_secs_f64()` is the time since, in seconds; `{:.1}` prints one decimal.
        println!(
            "    search {query:?} {:.1} ms",
            start.elapsed().as_secs_f64() * 1000.0
        );
        // `format!("{answer:?}")` writes the whole answer out as text; `&` lends it to `push_str`.
        answers.push_str(&format!("{answer:?}"));
    }
    return answers;
}

/// What:
///     `#[test]` makes the test runner call the function and `#[ignore]` makes it skip the call unless asked.
/// Why:
///     The times are read by a person,
///     when somebody asks for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skip('times the intake', () => {});
/// ```
#[test]
#[ignore = "builds a million invented names to time one whole-library call against app batches; run in release before a change to intake"]
fn intake_time_of_one_call_against_batches() {
    // A fixed array of the sizes.
    for count in [10_000_usize, 100_000, 1_000_000] {
        // `&` below lends these paths; each way gets its own copy, made before its clock starts.
        let paths: Vec<String> = names(count);
        // `1..=3` counts 1, 2, 3.
        for round in 1..=3 {
            // `.clone()` copies the whole array, which `replace_library` takes and frees.
            let whole: Vec<String> = paths.clone();
            // `::new(0)` makes an empty index of generation zero.
            let old = SharedSearchIndex::new(0);
            let start: Instant = Instant::now();
            // `assert!` fails the test when false.
            assert!(old.replace_library(1, whole));
            println!(
                "{count} round {round} one call {:.1} ms",
                start.elapsed().as_secs_f64() * 1000.0
            );
            let old_answers: String = searched(&old);
            // `drop` frees the index now, so the other way does not run beside it.
            drop(old);
            // `.chunks(BATCH)` cuts into runs of `BATCH`; `.map(<[String]>::to_vec)` copies each into an array.
            let batches: Vec<Vec<String>> = paths.chunks(BATCH).map(<[String]>::to_vec).collect();
            let live = SharedSearchIndex::new(0);
            let start_batches: Instant = Instant::now();
            let side = SharedSearchIndex::new(0);
            for batch in batches {
                assert!(side.append(0, batch));
            }
            let appended: f64 = start_batches.elapsed().as_secs_f64() * 1000.0;
            // `side` is handed over whole: an `Arc`, a shared handle, which `new` returned.
            assert!(live.adopt_library(0, 1, side));
            println!(
                "{count} round {round} batches {:.1} ms, of which appends {appended:.1} ms",
                start_batches.elapsed().as_secs_f64() * 1000.0
            );
            // `assert_eq!` fails the test when the two differ.
            assert_eq!(searched(&live), old_answers);
        }
    }
}
