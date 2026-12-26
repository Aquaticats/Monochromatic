//! The bytes a track takes in the controller's facts and in the window's measures,
//! and the time of what is done with them,
//! beside a `HashMap` keyed by whole paths.

/// Import the parent module's names.
/// What:
///     `use super::*` brings the map and its helpers into this file.
/// Why:
///     The tests are about them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * from "./values_of_tracks";
/// ```
use super::*;
/// Import the fact of one track.
/// What:
///     `KnownFact` is a track's length and level.
/// Why:
///     It is the controller's value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KnownFact } from "./sweep_report";
/// ```
use crate::sweep_report::KnownFact;
/// Import the measure of one track.
/// What:
///     `TrackMeasure` is a track's length and peak.
/// Why:
///     It is the window's value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TrackMeasure } from "./track_measure";
/// ```
use crate::track_measure::TrackMeasure;
/// Import the allocator interface and the system's allocator.
/// What:
///     `GlobalAlloc` is what every request for memory goes through;
///     `System` is the default one and `Layout` a request's size.
/// Why:
///     The test counts the bytes held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: TS cannot intercept allocation.
/// ```
use std::alloc::{
    GlobalAlloc,
    Layout,
    System,
};
/// Import the single-thread mutable number.
/// What:
///     `Cell` holds a value that can be replaced through a shared reference.
/// Why:
///     Each thread counts its own bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: let.
/// ```
use std::cell::Cell;
/// Import the standard map,
/// which the times are compared with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Map.
/// ```
use std::collections::HashMap;
/// Import the owned path.
/// What:
///     `PathBuf` owns a path;
///     `Path` lends one.
/// Why:
///     The test makes the paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string.
/// ```
use std::path::PathBuf;
/// Import the clock.
/// What:
///     `Instant` is a moment;
///     `elapsed()` says how long ago it was.
/// Why:
///     The measurement times each step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now().
/// ```
use std::time::Instant;
/// Import the kind of a level.
/// What:
///     `DecisionKind` says whether a level came from the whole track.
/// Why:
///     A level needs one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DecisionKind } from "truepeak-core";
/// ```
use truepeak_core::DecisionKind;
/// Import the level of a fact.
/// What:
///     `Level` is a gain,
///     a peak and how they were reached.
/// Why:
///     The test fills facts with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Level } from "truepeak-core";
/// ```
use truepeak_core::facts_of_a_library::Level;

thread_local! {
    // The bytes this thread asked for and has not given back.
    static LIVE_BYTES: Cell<i64> = const { Cell::new(0) };
}

/// The system's allocator,
/// counting the bytes each thread holds.
struct CountingAllocator;

/// Adds to this thread's count;
/// a thread that is ending has no count left.
fn count(bytes: i64) {
    let _ending: Result<(), std::thread::AccessError> =
        LIVE_BYTES.try_with(|cell| return cell.set(cell.get() + bytes));
}

// SAFETY: every call is handed to the system's allocator unchanged, and counting allocates nothing.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(
        &self,
        layout: Layout,
    ) -> *mut u8 {
        count(layout.size() as i64);
        // SAFETY: the caller's promises are the system allocator's.
        return unsafe { System.alloc(layout) };
    }

    unsafe fn dealloc(
        &self,
        pointer: *mut u8,
        layout: Layout,
    ) {
        count(-(layout.size() as i64));
        // SAFETY: the pointer came from the system allocator through this type.
        unsafe { System.dealloc(pointer, layout) };
    }

    unsafe fn realloc(
        &self,
        pointer: *mut u8,
        layout: Layout,
        new_size: usize,
    ) -> *mut u8 {
        count(new_size as i64 - layout.size() as i64);
        // SAFETY: the pointer came from the system allocator through this type.
        return unsafe { System.realloc(pointer, layout, new_size) };
    }
}

/// Every request of the library's tests goes through the counter.
#[global_allocator]
static COUNTING: CountingAllocator = CountingAllocator;

/// The tracks of one album,
/// and the albums of one artist.
const TRACKS_PER_ALBUM: usize = 10;
/// Albums of one artist.
const ALBUMS_PER_ARTIST: usize = 5;

/// The path of the track at `index` of a made-up music folder.
fn track_path(index: usize) -> PathBuf {
    let album: usize = index / TRACKS_PER_ALBUM;
    return PathBuf::from(format!(
        "/home/listener/Music/Artist {:05}/Album {:06}/{:02} A title of a track.flac",
        album / ALBUMS_PER_ARTIST,
        album,
        index % TRACKS_PER_ALBUM + 1,
    ));
}

/// A fact with everything known.
fn fact(index: usize) -> KnownFact {
    return KnownFact {
        duration_secs: Some(index as f64 + 0.25),
        level: Some(Level {
            gain: 0.5,
            measured_peak: 0.75,
            kind: DecisionKind::FullScanExact,
        }),
    };
}

/// A measure with everything known.
fn measure(index: usize) -> TrackMeasure {
    return TrackMeasure {
        duration_secs: Some(index as f64 + 0.25),
        peak_dbtp: Some(-1.5),
        peak_exact: true,
    };
}

/// The bytes a map filled by `fill` holds for each of `tracks` tracks.
fn bytes_for_each_track<M: Default>(
    tracks: usize,
    fill: impl Fn(&mut M, &PathBuf, usize),
) -> f64 {
    let before: i64 = LIVE_BYTES.get();
    let mut map: M = M::default();
    for index in 0..tracks {
        // The path lives for this turn only, so what stays is what the map keeps.
        let path: PathBuf = track_path(index);
        fill(&mut map, &path, index);
    }
    let held: i64 = LIVE_BYTES.get() - before;
    return held as f64 / tracks as f64;
}

/// Tracks of the library the bytes are bounded in.
const BOUNDED_TRACKS: usize = 100_000;

/// The most bytes one track may take.
/// Taken on 2026-12-24 with these paths:
/// 79 where a map keyed by whole paths took 148 to 158.
const MOST_BYTES_FOR_A_TRACK: f64 = 90.0;

#[test]
fn a_track_takes_few_bytes_in_the_facts_and_in_the_measures() {
    let facts: f64 = bytes_for_each_track(
        BOUNDED_TRACKS,
        |map: &mut crate::sweep_report::KnownFacts, path, index| {
            map.insert(path, fact(index));
        },
    );
    let measures: f64 = bytes_for_each_track(
        BOUNDED_TRACKS,
        |map: &mut crate::track_measure::Measures, path, index| {
            map.insert(path, measure(index));
        },
    );
    eprintln!("facts {facts:.1} and measures {measures:.1} bytes a track");
    assert!(
        facts <= MOST_BYTES_FOR_A_TRACK,
        "the facts take {facts:.1} bytes a track, more than {MOST_BYTES_FOR_A_TRACK}"
    );
    assert!(
        measures <= MOST_BYTES_FOR_A_TRACK,
        "the measures take {measures:.1} bytes a track, more than {MOST_BYTES_FOR_A_TRACK}"
    );
}

#[test]
fn what_is_put_in_comes_back_and_is_forgotten_when_removed() {
    let mut facts: crate::sweep_report::KnownFacts = Default::default();
    let mut measures: crate::track_measure::Measures = Default::default();
    let path: PathBuf = track_path(3);
    facts.insert(&path, fact(3));
    measures.insert(&path, measure(3));
    assert_eq!(facts.get(&path), Some(fact(3)));
    assert_eq!(measures.get(&path), Some(measure(3)));
    // Nothing known comes back as nothing known.
    let unknown: PathBuf = track_path(4);
    facts.insert(
        &unknown,
        KnownFact {
            duration_secs: None,
            level: None,
        },
    );
    measures.insert(&unknown, TrackMeasure::default());
    assert_eq!(
        facts.get(&unknown),
        Some(KnownFact {
            duration_secs: None,
            level: None
        })
    );
    assert_eq!(measures.get(&unknown), Some(TrackMeasure::default()));
    facts.remove(&path);
    assert_eq!(facts.get(&path), None);
    assert_eq!(facts.len(), 1);
}

#[test]
fn a_path_used_as_it_is_gives_the_bytes_spelling_it_anew_would_give() {
    for spelled in [
        "",
        "/",
        ".",
        "./a",
        "a/.",
        "a/./b",
        "a//b",
        "//a",
        "a/",
        "/a/b.flac",
        "a/b",
        "../a",
        "/a/.b/c.",
        "a\\b",
    ] {
        let path: &Path = Path::new(spelled);
        assert_eq!(*key_of(path), *spelled_anew(path), "{spelled:?}");
    }
}

#[test]
fn paths_that_are_equal_find_one_value() {
    let mut measures: crate::track_measure::Measures = Default::default();
    measures.insert(Path::new("/music/a/b.flac"), measure(1));
    for spelled in ["/music//a/b.flac", "/music/./a/b.flac", "/music/a/b.flac/"] {
        assert_eq!(Path::new(spelled), Path::new("/music/a/b.flac"));
        assert_eq!(
            measures.get(Path::new(spelled)),
            Some(measure(1)),
            "{spelled}"
        );
    }
    // A path without its root is another path.
    assert_eq!(measures.get(Path::new("music/a/b.flac")), None);
}

/// Spellings of one path that only Windows reads as one:
/// the drive letter in either case,
/// either slash,
/// and a long-path prefix with its drive letter in either case.
#[cfg(windows)]
#[test]
fn spellings_that_windows_reads_as_one_path_find_one_value() {
    let pairs: [(&str, &str); 5] = [
        ("C:\\music\\a\\b.flac", "c:\\music\\a\\b.flac"),
        ("C:\\music\\a\\b.flac", "C:/music/a/b.flac"),
        ("\\\\server\\share\\a\\b.flac", "//server/share/a/b.flac"),
        ("\\\\?\\C:\\music\\b.flac", "\\\\?\\c:\\music\\b.flac"),
        (
            "\\\\?\\UNC\\server\\share\\b.flac",
            "\\\\?\\UNC\\server\\share\\.\\b.flac",
        ),
    ];
    for (kept, asked) in pairs {
        let mut measures: crate::track_measure::Measures = Default::default();
        measures.insert(Path::new(kept), measure(1));
        // `PathBuf`, which the map stands in for, says whether the two are one path.
        let one: bool = Path::new(kept) == Path::new(asked);
        assert_eq!(
            measures.get(Path::new(asked)).is_some(),
            one,
            "{kept:?} and {asked:?}"
        );
    }
    // Paths that differ stay apart: another drive, the long-path form, and a path from the drive's current folder.
    let mut measures: crate::track_measure::Measures = Default::default();
    measures.insert(Path::new("C:\\music\\b.flac"), measure(1));
    for other in [
        "D:\\music\\b.flac",
        "\\\\?\\C:\\music\\b.flac",
        "C:music\\b.flac",
        "\\music\\b.flac",
    ] {
        assert_eq!(measures.get(Path::new(other)), None, "{other:?}");
    }
}

/// The ignored timing measurement of the values maps.
#[cfg(test)]
#[path = "values_of_tracks_timing_tests.rs"]
mod timing_tests;
