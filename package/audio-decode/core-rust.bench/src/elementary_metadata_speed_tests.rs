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

/// What:
///     `elementary_metadata_reads_and_cost` checks three increasingly repeated copies of `seek.aac`:
///     for each copy it measures source reads,
///     bytes and seeks through `Counted` for both the old and shared probes,
///     checks the shared duration is at least as accurate against the expected AAC frame count,
///     requires the shared probe to perform no more reads,
///     bytes or seeks than the old probe,
///     prints the counts,
///     and times both arms in turns with `compare_turns`.
///     `failures` collects timing failures for the final assertion.
/// Why:
///     File details' duration read must not become slower or read more of the source than the previous demuxer,
///     and the assertion compares duration to a known access-unit count so a wrong answer cannot pass by being fast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test("elementary metadata reads and cost", () => {
///   for (const [name, bytes] of [["short", first], ["medium", first.repeat(8)], ["long", first.repeat(100)]]) { ... }
/// });
/// ```
#[test]
fn elementary_metadata_reads_and_cost() {
    // What:
    //     `first` embeds the `seek.aac` fixture as a static byte slice at compile time.
    // Why:
    //     The same executable can run on a device without a checkout, and all three cases derive from this one fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = embed("seek.aac");
    // ```
    let first = include_bytes!("../../../music-player/desktop-app/fixture/seek.aac");
    // What:
    //     `repeated = first.repeat(8)` and `long = first.repeat(100)` create owned `Vec<u8>` copies
    //     with eight and one hundred copies of the fixture.
    //     The comment records why these repetitions: they cross the read buffer and the previous reader's sampling intervals.
    // Why:
    //     A metadata reader may sample a fixed number of bytes or reads;
    //     longer inputs make sure the comparison covers work past those intervals.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repeated = repeat(first, 8);
    // const long = repeat(first, 100);
    // ```
    let repeated = first.repeat(8);
    let long = first.repeat(100);
    // What:
    //     `let mut failures = Vec::new()` creates an empty owned list of failure lines.
    //     `Vec` is the growable list whose sibling `&mut [String]` would borrow a caller's buffer;
    //     `Vec` is chosen because `compare_turns` needs a list it can grow.
    // Why:
    //     Every case and timing phase pushes its slowdown text into this one list,
    //     which the final assertion checks after all cases ran.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failures: string[] = [];
    // ```
    let mut failures = Vec::new();
    // What:
    //     `for (name, bytes) in [...]` iterates the three cases as borrowed slices:
    //     `first.as_slice()`, `repeated.as_slice()` and `long.as_slice()`,
    //     binding the case label `name` and the `&[u8]` fixture bytes `bytes`.
    // Why:
    //     The same correctness and timing checks run on every input length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [name, bytes] of [["short", first], ["medium", repeated], ["long", long]]) { ... }
    // ```
    for (name, bytes) in [
        ("short", first.as_slice()),
        ("medium", repeated.as_slice()),
        ("long", long.as_slice()),
    ] {
        // What:
        //     `let mut work = Batch(bytes)` builds the reusable timed workload over these fixture bytes.
        // Why:
        //     `compare_turns` needs the same batch after the source-work check to time both arms.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const work = new Batch(bytes);
        // ```
        let mut work = Batch(bytes);
        // What:
        //     `baseline` is a three-element array holding the old probe's observed read, byte and seek counts;
        //     `old_secs` stores the old probe's duration for the accuracy comparison.
        // Why:
        //     Each has a zero starting value until the old arm runs first in the loop below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let baseline = [0, 0, 0];
        // let oldSecs = 0;
        // ```
        let mut baseline = [0; 3];
        let mut old_secs = 0.0;
        // What:
        //     `for old in [true, false]` runs the old probe first (`true`), then the shared probe (`false`),
        //     so the old baseline is ready before the candidate is compared with it.
        // Why:
        //     The comparison order fixes which arm supplies the baseline and expected duration.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const old of [true, false]) { ... }
        // ```
        for old in [true, false] {
            // What:
            //     `let counts = Arc::new(Counts::default())` creates a shared, zero-initialised counter record,
            //     and `let input = Counted { data: Cursor::new(bytes), counts: counts.clone() }`
            //     builds the instrumented source sharing that counter record with this scope.
            // Why:
            //     The source wrapper counts every read and seek while the test keeps a clone to read the totals afterwards.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const counts = new Counts();
            // const input = new Counted(new Cursor(bytes), counts);
            // ```
            let counts = Arc::new(Counts::default());
            let input = Counted {
                data: Cursor::new(bytes),
                counts: counts.clone(),
            };
            // What:
            //     `let duration = if old { original(input) } else { current(input) };`
            //     gives the instrumented source to the old probe when `old` is true,
            //     or to the shared metadata probe otherwise, and stores the duration in seconds.
            // Why:
            //     Each arm must consume the instrumented source exactly as the other does.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const duration = old ? original(input) : current(input);
            // ```
            let duration = if old { original(input) } else { current(input) };
            // What:
            //     `observed` loads the three relaxed atomic counters into a `[usize; 3]` array
            //     in read, byte and seek order.
            // Why:
            //     The test compares the shared probe's work with the old baseline element by element.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const observed = [counts.reads, counts.bytes, counts.seeks];
            // ```
            let observed = [
                counts.reads.load(Ordering::Relaxed),
                counts.bytes.load(Ordering::Relaxed),
                counts.seeks.load(Ordering::Relaxed),
            ];
            // What:
            //     `if old` stores the old probe's counts and duration as the baseline;
            //     the `else` block checks the shared probe's duration and counts against that baseline.
            // Why:
            //     The first arm defines the source-work limit and accuracy reference for the second.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (old) { baseline = observed; oldSecs = duration; } else { ... }
            // ```
            if old {
                baseline = observed;
                old_secs = duration;
            } else {
                // What:
                //     `frames` estimates the repeated file's AAC frames as `bytes.len() / first.len() * 27 * 1024`:
                //     the repetition factor times 27 access units of 1024 frames each.
                //     `actual = frames as f64 / 22050.0` converts that frame count to expected seconds at 22050 Hz.
                //     `assert!((duration - actual).abs() <= (old_secs - actual).abs())` requires the shared duration
                //     to be at least as close to the expected value as the old probe's duration, and prints the source work on a count failure.
                // Why:
                //     The shared metadata read must not only stay within the old accuracy but also do no more
                //     source reads, bytes or seeks than the old demuxer; the frame count and rate define the expected duration.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const frames = Math.trunc(bytes.length / first.length) * 27 * 1024;
                // const actual = frames / 22050;
                // expect(Math.abs(duration - actual)).toBeLessThanOrEqual(Math.abs(oldSecs - actual));
                // for (let i = 0; i < 3; i++) expect(observed[i]).toBeLessThanOrEqual(baseline[i]);
                // ```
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
            // What:
            //     `eprintln!("READS ...")` writes one diagnostic line to standard error for the test log,
            //     including the case name, which arm ran, the measured duration and the three atomic counters.
            // Why:
            //     A failing or passing run can show how much source work each arm did.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.error(`READS ${name} old=${old} duration=${duration} count=${counts.reads} ...`);
            // ```
            eprintln!(
                "READS {name} old={old} duration={duration} count={} bytes={} seeks={}",
                counts.reads.load(Ordering::Relaxed),
                counts.bytes.load(Ordering::Relaxed),
                counts.seeks.load(Ordering::Relaxed)
            );
        }
        // What:
        //     `compare_turns(name, &mut work, &mut failures)` times the old and shared metadata probes
        //     in rotated arms and records any median slowdown under the case name.
        // Why:
        //     Each input length must meet the D203 speed bound as well as the source-work limits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // compareTurns(name, work, failures);
        // ```
        compare_turns(name, &mut work, &mut failures);
    }
    // What:
    //     `assert!(failures.is_empty(), "{failures:?}")` fails the test with the collected timing failure list if any arm was slower.
    // Why:
    //     Every case must pass before the speed check is green.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(failures).toEqual([]);
    // ```
    assert!(failures.is_empty(), "{failures:?}");
}
