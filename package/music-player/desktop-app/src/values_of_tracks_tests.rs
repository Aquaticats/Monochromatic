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

/// What the measurement needs of a map,
/// so that both kinds are timed by one piece of code.
trait TimedMap<V>: Default {
    fn put(
        &mut self,
        path: &std::path::Path,
        value: V,
    );
    fn ask(
        &self,
        path: &std::path::Path,
    ) -> Option<V>;
}

impl<V: Copy> TimedMap<V> for HashMap<PathBuf, V> {
    fn put(
        &mut self,
        path: &std::path::Path,
        value: V,
    ) {
        self.insert(path.to_path_buf(), value);
    }
    fn ask(
        &self,
        path: &std::path::Path,
    ) -> Option<V> {
        return self.get(path).copied();
    }
}

impl<V: KeptInLittle> TimedMap<V> for ValuesOfTracks<V> {
    fn put(
        &mut self,
        path: &std::path::Path,
        value: V,
    ) {
        self.insert(path, value);
    }
    fn ask(
        &self,
        path: &std::path::Path,
    ) -> Option<V> {
        return self.get(path);
    }
}

/// The rows of one page.
const PAGE_ROWS: usize = 100;
/// The levels of one batch.
const BATCH_LEVELS: usize = 1000;
/// How often the short steps are repeated,
/// so that the clock can tell them apart.
const REPEATS: usize = 100;

/// Times each step on one kind of map and prints a line.
fn timed<V: Copy, M: TimedMap<V>>(
    label: &str,
    paths: &[PathBuf],
    value: fn(usize) -> V,
) {
    let count: usize = paths.len();
    // Tracks spread over the whole library, so that no step reads neighbours only.
    let spread = |step: usize| return step.wrapping_mul(2_654_435_761) % count;
    let before: i64 = LIVE_BYTES.get();
    let started: Instant = Instant::now();
    let mut map: M = M::default();
    for (index, path) in paths.iter().enumerate() {
        map.put(path, value(index));
    }
    let new_list: f64 = started.elapsed().as_secs_f64() * 1e3;
    let bytes: f64 = (LIVE_BYTES.get() - before) as f64 / count as f64;

    let started_levels: Instant = Instant::now();
    for step in 0..REPEATS {
        map.put(&paths[spread(step)], value(step));
    }
    let one_level: f64 = started_levels.elapsed().as_secs_f64() * 1e6 / REPEATS as f64;

    let started_batch: Instant = Instant::now();
    for step in 0..REPEATS * BATCH_LEVELS {
        map.put(&paths[spread(step)], value(step));
    }
    let batch: f64 = started_batch.elapsed().as_secs_f64() * 1e6 / REPEATS as f64;

    let mut answered: usize = 0;
    let started_page: Instant = Instant::now();
    for page in 0..REPEATS {
        let first: usize = spread(page).min(count - PAGE_ROWS);
        for path in &paths[first..first + PAGE_ROWS] {
            answered += usize::from(std::hint::black_box(map.ask(path)).is_some());
        }
    }
    let page: f64 = started_page.elapsed().as_secs_f64() * 1e6 / REPEATS as f64;

    let started_press: Instant = Instant::now();
    for step in 0..REPEATS * BATCH_LEVELS {
        answered += usize::from(std::hint::black_box(map.ask(&paths[spread(step)])).is_some());
    }
    let press: f64 = started_press.elapsed().as_secs_f64() * 1e9 / (REPEATS * BATCH_LEVELS) as f64;
    assert_eq!(answered, REPEATS * PAGE_ROWS + REPEATS * BATCH_LEVELS);

    eprintln!(
        "{label} tracks {count} bytes/track {bytes:.1} new-list-ms {new_list:.1} one-level-us {one_level:.3} batch-of-1000-us {batch:.1} page-of-100-rows-us {page:.2} one-lookup-ns {press:.0}",
    );
}

/// Times both kinds of map,
/// taking turns.
/// Run by hand in a release build:
/// `cargo nextest run --release --run-ignored only --no-capture -E 'test(times_beside_whole_path_maps)'`.
#[test]
#[ignore = "a measurement, run by hand in a release build"]
fn times_beside_whole_path_maps() {
    for (tracks, rounds) in [(100_000_usize, 5_usize), (1_000_000, 3)] {
        let paths: Vec<PathBuf> = (0..tracks).map(track_path).collect();
        for _round in 0..rounds {
            timed::<KnownFact, HashMap<PathBuf, KnownFact>>("facts old", &paths, fact);
            timed::<KnownFact, crate::sweep_report::KnownFacts>("facts new", &paths, fact);
            timed::<TrackMeasure, HashMap<PathBuf, TrackMeasure>>("measures old", &paths, measure);
            timed::<TrackMeasure, crate::track_measure::Measures>("measures new", &paths, measure);
        }
    }
}
