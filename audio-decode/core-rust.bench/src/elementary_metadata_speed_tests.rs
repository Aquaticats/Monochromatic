//! Speed and read-count test for complete AAC metadata reads.
//! It compares the candidate probe with the previous demuxer on short,
//! medium and long repetitions.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test("elementary metadata reads and cost", () => { ... });
//! ```

/// What:
///     `super` is the parent `elementary_metadata_speed` module.
///     From it this test imports `Batch` (the timed workload),
///     `Counts` (the read,
///     byte and seek counters),
///     `Counted` (the counting source wrapper),
///     `original` (the previous demuxer probe),
///     `current` (the shared metadata probe),
///     `compare_turns`,
///     and the standard cursor,
///     atomic and timing imports.
/// Why:
///     The sidecar test builds instrumented sources and compares both probes on the same bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as metadataSpeed from "./elementary_metadata_speed.ts";
/// ```
use super::*;

/// The three names and repeated copies of `seek.aac` the metadata checks compare.
fn cases() -> Vec<(&'static str, Vec<u8>)> {
    let first = include_bytes!("../../../music-player/desktop-app/fixture/seek.aac");
    let repeated = first.repeat(8);
    let long = first.repeat(100);
    return vec![
        ("short", first.to_vec()),
        ("medium", repeated),
        ("long", long),
    ];
}

/// Check the duration accuracy and source work for all three copies without a clock.
#[test]
fn elementary_metadata_reads_and_accuracy() {
    let first = include_bytes!("../../../music-player/desktop-app/fixture/seek.aac");
    for (name, bytes) in cases() {
        let mut baseline = [0; 3];
        let mut old_secs = 0.0;
        for old in [true, false] {
            let counts = Arc::new(Counts::default());
            let input = Counted {
                data: Cursor::new(bytes.as_slice()),
                counts: counts.clone(),
            };
            let duration = if old { original(input) } else { current(input) };
            let observed = [
                counts.reads.load(Ordering::Relaxed),
                counts.bytes.load(Ordering::Relaxed),
                counts.seeks.load(Ordering::Relaxed),
            ];
            if old {
                baseline = observed;
                old_secs = duration;
            } else {
                let frames = bytes.len() / first.len() * 27 * 1024;
                let actual = frames as f64 / 22050.0;
                assert!((duration - actual).abs() <= (old_secs - actual).abs());
                for (new_count, previous_count) in observed.into_iter().zip(baseline) {
                    assert!(
                        new_count <= previous_count,
                        "{name} source work {observed:?} against {baseline:?}"
                    );
                }
            }
            eprintln!(
                "READS {name} old={old} duration={duration} count={} bytes={} seeks={}",
                counts.reads.load(Ordering::Relaxed),
                counts.bytes.load(Ordering::Relaxed),
                counts.seeks.load(Ordering::Relaxed)
            );
        }
    }
}

/// Time the old and shared metadata probes on the same three input lengths.
#[test]
fn how_fast_elementary_metadata_is_read() {
    let mut failures = Vec::new();
    for (name, bytes) in cases() {
        let mut work = Batch(bytes.as_slice());
        compare_turns(name, &mut work, &mut failures);
    }
    assert!(failures.is_empty(), "{failures:?}");
}
