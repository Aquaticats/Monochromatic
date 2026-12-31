//! Speed and read-count test for complete AAC metadata reads.

use super::*;

#[test]
fn elementary_metadata_reads_and_cost() {
    let first = include_bytes!("../../../music-player/desktop-app/fixture/seek.aac");
    // These repetitions cross the read buffer and the previous reader’s sampling intervals.
    let repeated = first.repeat(8);
    let long = first.repeat(100);
    let mut failures = Vec::new();
    for (name, bytes) in [
        ("short", first.as_slice()),
        ("medium", repeated.as_slice()),
        ("long", long.as_slice()),
    ] {
        let mut work = Batch(bytes);
        let mut baseline = [0; 3];
        let mut old_secs = 0.0;
        for old in [true, false] {
            let counts = Arc::new(Counts::default());
            let input = Counted {
                data: Cursor::new(bytes),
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
                // Each repeated file contains the same number of complete AAC access units.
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
        compare_turns(name, &mut work, &mut failures);
    }
    assert!(failures.is_empty(), "{failures:?}");
}
