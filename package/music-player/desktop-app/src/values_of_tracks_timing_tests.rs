//! The ignored timing measurement of the two track-value maps beside a HashMap keyed by whole paths.

/// Import the parent test module's helpers,
/// types and imports.
use super::*;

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
