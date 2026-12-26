//! Times one search in its steps over libraries of invented but lifelike paths:
//! artists,
//! albums and numbered titles with accents and other scripts.
//! Ignored by default,
//! because it builds a million names.
//! Run it in a release build:
//! `cargo nextest run --release --all-features --run-ignored only --no-capture -E 'test(broad_query)'`.

/// Import the clock.
/// What:
///     `Instant` is a point of a clock that never goes backwards,
/// from the standard library.
/// Why:
///     The time between two of them is what a step took.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now()
/// ```
use std::time::Instant;

/// Import the conversion to the form the Kotlin app receives,
/// from `ffi.rs` of this project.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerOf } from './ffi';
/// ```
#[cfg(feature = "uniffi")]
use crate::ffi::answer_of;

/// Import the preparation of one batch of paths,
/// from `search_index_batch.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { prepareBatch } from './search_index_batch';
/// ```
use crate::search_index_batch::prepare_batch;

/// Import the parts index and its finding step,
/// from `search_index_parts.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SearchIndexParts, matchingCandidates } from './search_index_parts';
/// ```
use crate::search_index_parts::{
    SearchIndexParts,
    matching_candidates,
};

/// Import the steps of a search that follow finding,
/// from `search_index_query.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PARALLEL_SCAN_FROM, finishTrackQuery } from './search_index_query';
/// ```
use crate::search_index_query::{
    PARALLEL_SCAN_FROM,
    finish_track_query,
};

/// Import the matching of folder names,
/// from `search_index_query_scan.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { folderMatches } from './search_index_query_scan';
/// ```
use crate::search_index_query_scan::folder_matches;

/// Import the ranking,
/// from `search_index_rank.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { selectBest } from './search_index_rank';
/// ```
use crate::search_index_rank::select_best;

/// Import the splitting of a query into its words,
/// from `search_matcher.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { searchTerms } from './search_matcher';
/// ```
use crate::search_matcher::search_terms;

/// Import the most rows one search returns,
/// from `search_results.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SEARCH_RESULT_LIMIT } from './search_results';
/// ```
use crate::search_results::SEARCH_RESULT_LIMIT;

/// What:
///     `const` array of `&str`,
///     text borrowed from the program itself (not an owned `String`).
/// Why:
///     The words that titles and artists are made of:
///     Latin with and without accents,
///     and other scripts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORDS = ['river', 'café', ...];
/// ```
const WORDS: [&str; 40] = [
    "river",
    "café",
    "night",
    "Señor",
    "light",
    "über",
    "garden",
    "noël",
    "silver",
    "måne",
    "echo",
    "straße",
    "morning",
    "crème",
    "winter",
    "солнце",
    "ocean",
    "ночь",
    "signal",
    "夜の海",
    "paper",
    "봄날",
    "velvet",
    "Ångström",
    "harbor",
    "ζωή",
    "lantern",
    "łódź",
    "meadow",
    "façade",
    "copper",
    "שלום",
    "distant",
    "élan",
    "summer",
    "piñata",
    "glass",
    "jalapeño",
    "mirror",
    "fjord",
];

/// What:
///     `fn path_of(index: usize) -> String` makes the path of invented song number `index`.
///     `usize` is the unsigned size type (not `u32`),
///     as positions are;
///     `String` is owned text (not `&str`).
/// Why:
///     Twelve songs an album and ten albums an artist,
///     with words picked by a fixed scramble of the number,
///     so title lengths vary as real ones do and every run builds the same library.
///     Every title holds "live",
///     one in ten "blue",
///     one in a hundred "étoile" and a few "zephyr".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathOf(index: number): string
/// ```
pub(crate) fn path_of(index: usize) -> String {
    // `wrapping_mul` multiplies and silently drops the overflow, which is what a scramble wants.
    let scramble: usize = index.wrapping_mul(2_654_435_761);
    // `%` keeps the pick inside the array.
    let first: &str = WORDS[scramble % WORDS.len()];
    let second: &str = WORDS[(scramble / 41) % WORDS.len()];
    let artist: usize = index / 120;
    let artist_word: &str = WORDS[artist % WORDS.len()];
    // `String::new()` is an empty owned string, filled with the optional words.
    let mut extra: String = String::new();
    if index % 10 == 3 {
        // `push_str` appends borrowed text.
        extra.push_str(" blue");
    }
    if index % 100 == 7 {
        extra.push_str(" étoile");
    }
    if index % 200_003 == 11 {
        extra.push_str(" zephyr");
    }
    // `format!` is a template string; it is the last expression, so it is returned.
    return format!(
        "{artist_word} Band {artist:05}/Album {:02} {first}/{:02} {first} {second}{extra} live.flac",
        index / 12 % 10,
        index % 12 + 1,
    );
}

/// What:
///     `fn numbered_path_of(index: usize) -> String` makes a path whose title is as long as every other title.
/// Why:
///     Tier and title length cannot separate such songs,
///     so the collation key and the path decide among all of them.
///     This is the shape of `tests/million_track_intake_time.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function numberedPathOf(index: number): string
/// ```
pub(crate) fn numbered_path_of(index: usize) -> String {
    return format!(
        "Artist {:04}/Album {:02}/{:02} - A Track Titlé {index:07}.flac",
        index / 120,
        index / 12 % 10,
        index % 12,
    );
}

/// What:
///     `fn ripped_path_of(index: usize) -> String` makes the path of an unnamed disc rip,
///     `Track 07`.
/// Why:
///     Thousands of songs share one title,
///     so the path alone decides among them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rippedPathOf(index: number): string
/// ```
pub(crate) fn ripped_path_of(index: usize) -> String {
    return format!(
        "Artist {:04}/Album {:02}/Track {:02}.mp3",
        index / 120,
        index / 12 % 10,
        index % 12 + 1,
    );
}

/// What:
///     `fn library(count, path) -> SearchIndexParts` builds the index of `count` songs named by `path`;
///     `fn(usize) -> String` is the type of a plain function passed as a value.
/// Why:
///     The songs arrive in batches of ten thousand,
///     as the apps feed them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function library(count: number, path: (index: number) => string): SearchIndexParts
/// ```
fn library(
    count: usize,
    path: fn(usize) -> String,
) -> SearchIndexParts {
    // `::new(1)` makes an empty index of library number one.
    let index: SearchIndexParts = SearchIndexParts::new(1);
    let mut start: usize = 0;
    while start < count {
        let end: usize = count.min(start + 10_000);
        // `(start..end).map(path).collect()` is `Array.from` over a range.
        let paths: Vec<String> = (start..end).map(path).collect();
        // `&paths` lends the array; `assert!` fails the test when false.
        assert!(index.append(1, start, prepare_batch(&paths)));
        start = end;
    }
    return index;
}

/// What:
///     `fn milliseconds(from: Instant) -> f64` is the time since `from`;
///     `f64` is TS's `number`.
/// Why:
///     Every step reports in one unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const milliseconds = (from: number) => performance.now() - from;
/// ```
fn milliseconds(from: Instant) -> f64 {
    return from.elapsed().as_secs_f64() * 1000.0;
}

/// What:
///     `#[test]` makes the test runner call the function and `#[ignore]` makes it skip the call unless asked.
/// Why:
///     A person reads the times when somebody asks for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skip('times a search in its steps', () => {});
/// ```
#[test]
#[ignore = "builds a million invented names to time a search step by step; run alone in release"]
fn broad_query_steps_measurement() {
    // The queries match every song, a tenth, a hundredth, a few and none; one letter, two, a word, two words.
    let lifelike: &[&str] = &[
        "l", "b", "li", "bl", "live", "live riv", "blue", "étoile", "zephyr", "qzxv",
    ];
    let alike: &[&str] = &["t", "tr", "track", "track 07"];
    // Each shape is a name, its path maker and its queries; `as fn(usize) -> String` gives all three makers one type.
    let shapes: [(&str, fn(usize) -> String, &[&str]); 3] = [
        ("lifelike", path_of as fn(usize) -> String, lifelike),
        ("numbered", numbered_path_of, alike),
        ("ripped", ripped_path_of, alike),
    ];
    for (shape, path, queries) in shapes {
        for count in [10_000_usize, 100_000, 1_000_000] {
            let index: SearchIndexParts = library(count, path);
            for &query in queries {
                // One snapshot for all the steps; `load` reads the current one.
                let snapshot = index.snapshot.load();
                // `search_terms` returns owned words; `.join(" ")` is TS's `join`.
                let terms: Vec<String> = search_terms(query);
                let joined: String = terms.join(" ");
                // The middle of five rounds is printed.
                let mut finding: Vec<f64> = Vec::new();
                let mut ranking: Vec<f64> = Vec::new();
                let mut finishing: Vec<f64> = Vec::new();
                let mut whole: Vec<f64> = Vec::new();
                let mut crossing: Vec<f64> = Vec::new();
                let mut matched: usize = 0;
                for _round in 0..5 {
                    let start: Instant = Instant::now();
                    let (mut candidates, total) =
                        matching_candidates(&snapshot, &terms, &joined, PARALLEL_SCAN_FROM);
                    finding.push(milliseconds(start));
                    matched = total;
                    // `.clone()` copies the candidates, because ranking and finishing each consume a list.
                    let for_finishing = candidates.clone();
                    let start_ranking: Instant = Instant::now();
                    // `&**snapshot` reaches the snapshot inside the loaded handle and lends it.
                    candidates.extend(folder_matches(&**snapshot, &terms, &joined));
                    let best = select_best(&**snapshot, candidates, SEARCH_RESULT_LIMIT);
                    ranking.push(milliseconds(start_ranking));
                    // `drop` frees the list now.
                    drop(best);
                    let start_finishing: Instant = Instant::now();
                    let state = finish_track_query(
                        &**snapshot,
                        query,
                        &terms,
                        &joined,
                        for_finishing,
                        total,
                    );
                    finishing.push(milliseconds(start_finishing));
                    drop(state);
                    let start_whole: Instant = Instant::now();
                    let answer = index.search(query);
                    whole.push(milliseconds(start_whole));
                    #[cfg(feature = "uniffi")]
                    {
                        let start_crossing: Instant = Instant::now();
                        let shown = answer_of(answer);
                        crossing.push(milliseconds(start_crossing));
                        drop(shown);
                    }
                    #[cfg(not(feature = "uniffi"))]
                    drop(answer);
                }
                // `&mut` lends each list to be sorted in place.
                for list in [
                    &mut finding,
                    &mut ranking,
                    &mut finishing,
                    &mut whole,
                    &mut crossing,
                ] {
                    // `total_cmp` orders floating-point numbers.
                    list.sort_by(f64::total_cmp);
                }
                // Making the answer is what finishing does beyond ranking.
                println!(
                    "{shape} {count} {query:?} matched {matched}: find {:.2} rank {:.2} make {:.2} rows-for-kotlin {:.3} whole {:.2} ms",
                    finding[2],
                    ranking[2],
                    (finishing[2] - ranking[2]).max(0.0),
                    crossing.get(2).copied().unwrap_or(0.0),
                    whole[2],
                );
            }
        }
    }
}
