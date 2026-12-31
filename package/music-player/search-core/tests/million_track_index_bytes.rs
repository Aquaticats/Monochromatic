//! Counts the memory the search index holds for invented libraries of 10,000 and a million names,
//! the figure package/music-player/design/plan-a-million-tracks-on-android.md cites (122 bytes a track).
//!
//! What it answers:
//! how many bytes a track takes in `SearchIndexParts`.
//! When to run it:
//! before and after a change to the index's keys,
//! arenas or buckets,
//! in a release build and never on every push,
//! because it builds a million names.
//! How:
//! `cargo nextest run --release --all-features --run-ignored only --no-capture --test million_track_index_bytes`.

/// Import the search index the Android app and the desktop share.
/// What:
///     `SearchIndexParts` holds a library's paths and the tables that answer a search.
/// Why:
///     Its `heap_bytes` is what is counted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SearchIndexParts } from 'search-core';
/// ```
use search_core::search_index_parts::SearchIndexParts;

/// What:
///     `fn` declares a function;
///     `#[test]` makes the test runner call it
///     and `#[ignore]` makes it skip the call unless asked.
/// Why:
///     The count runs only when somebody asks for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skip('counts the index bytes', () => {});
/// ```
#[test]
#[ignore = "builds a million invented names to count memory per track; run in release before a change to the index's storage"]
fn search_index_bytes_of_a_track() {
    // `[10_000, 1_000_000]` is a fixed array; `usize` is the unsigned size type (not `u32`), as lengths are.
    for count in [10_000_usize, 1_000_000] {
        // `(0..count).map(|index| ...).collect()` is `Array.from({ length: count }, (_, index) => ...)`;
        // `format!` is a template string and `Vec<String>` a growable array of owned strings (not borrowed `&str`).
        let names: Vec<String> = (0..count)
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
        // `::new(0)` makes an empty index of generation zero.
        let index: SearchIndexParts = SearchIndexParts::new(0);
        // `&names` lends the array without giving it away; `assert!` fails the test when false.
        assert!(index.replace_library(1, &names));
        // `println!` is `console.log`.
        println!(
            "{count} tracks: search index {} bytes a track",
            index.heap_bytes() / count
        );
    }
}
