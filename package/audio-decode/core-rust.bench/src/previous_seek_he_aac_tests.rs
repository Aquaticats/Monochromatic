//! Cold and replay HE-AAC seek speed and sample tests.
//! The fixtures alternate directions and include the two boundary frames where the old seek history had its largest errors.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test("he aac seek meets previous player speed", () => { ... });
//! ```

/// What:
///     `super` is the parent `previous_seek_he_aac` module.
///     From it this test imports `Previous` (the old HE-AAC track),
///     `HighEfficiency` (its decoder state),
///     `Jumps` (the timed workload),
///     `frames_from_ticks`,
///     `seek_to_before_the_place`,
///     `CANDIDATE`,
///     `compare_turns`,
///     and the standard imports used to build and run both arms.
/// Why:
///     The sidecar test needs the private control and workload types to compare samples and timings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as seek from "./previous_seek_he_aac.ts";
/// ```
use super::*;

/// What:
///     `he_aac_seek_meets_previous_player_speed` checks two HE-AAC fixtures:
///     for each,
///     it opens the old path and shared MP4 track once,
///     decodes the whole fixture with the previous player as the sample reference,
///     builds four targets including the fixture's boundary frame,
///     validates every jump's presented samples against the reference,
///     and times cold and replay seeks with `compare_turns`.
///     `failures` collects timing failures for the final assertion.
/// Why:
///     Each jump includes packet lookup,
///     decoder reset,
///     hidden packet synthesis and first samples,
///     and the shared player must match the old control's audible samples and speed on both cold and replay paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test("he aac seek meets previous player speed", () => {
///   for (const [name, bytes, boundary] of fixtures) { ... }
/// });
/// ```
#[test]
fn he_aac_seek_meets_previous_player_speed() {
    // What:
    //     `let mut failures = Vec::new()` creates the shared mutable list of timing failure lines.
    // Why:
    //     Both fixtures and both seek phases collect failures before one final assertion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failures: string[] = [];
    // ```
    let mut failures = Vec::new();
    // What:
    //     `tone` and `ticks` embed the two HE-AAC fixtures as static byte slices.
    // Why:
    //     Both arms open the same fixture bytes in memory without a checkout on a device.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tone = embed("tone.he-aac.m4a");
    // const ticks = embed("ticks.he-aac-v2.m4a");
    // ```
    let tone = include_bytes!("../../../music-player/desktop-app/fixture/tone.he-aac.m4a");
    let ticks = include_bytes!("../../../music-player/desktop-app/fixture/ticks.he-aac-v2.m4a");
    // What:
    //     `for (name, bytes, boundary) in [...]` iterates the two fixtures;
    //     each tuple binds the fixture name, its byte slice and its boundary frame minus one
    //     (`33_792 - 1` and `96_256 - 1`), the frames where the old 250 ms history sweep had its largest errors.
    // Why:
    //     The boundary cases exercise the old seek history at its hardest points, beside the ordinary three-quarters and one-third targets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [name, bytes, boundary] of [["tone.he-aac.m4a", tone, 33792 - 1], ...]) { ... }
    // ```
    for (name, bytes, boundary) in [
        ("tone.he-aac.m4a", tone.as_slice(), 33_792 - 1),
        ("ticks.he-aac-v2.m4a", ticks.as_slice(), 96_256 - 1),
    ] {
        // What:
        //     `let old = Previous::open_he(bytes)` opens the old HE-AAC track once,
        //     reusing the parent's `open_he` setup with its old decoder and profile clock.
        // Why:
        //     Opening belongs to setup and is outside the jump timer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const old = Previous.openHe(bytes);
        // ```
        let old = Previous::open_he(bytes);
        // What:
        //     `Opened::open(Cursor::new(bytes), Access::Complete).expect("MP4")` probes the shared player
        //     with complete access and unwraps the result;
        //     `let Opened::Ready(candidate) = ... else { panic!("declined {name}") }` takes the ready track
        //     or fails the test if the shared player declined the fixture.
        // Why:
        //     The candidate arm must use the shared production MP4 track and report its format.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const opened = Opened.open(new Cursor(bytes), Access.Complete);
        // if (opened.kind !== "Ready") panic(`declined ${name}`);
        // const candidate = opened.track;
        // ```
        let Opened::Ready(candidate) =
            Opened::open(Cursor::new(bytes), Access::Complete).expect("MP4")
        else {
            panic!("declined {name}");
        };
        // What:
        //     `let reference = crate::previous_player::decode(bytes, false)` decodes the whole fixture
        //     with the previous player as the sample reference; `false` asks for all samples rather than first sound.
        // Why:
        //     Every jump result is compared with the corresponding slice of the whole-file reference.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reference = previousPlayer.decode(bytes, false);
        // ```
        let reference = crate::previous_player::decode(bytes, false);
        // What:
        //     `width = old.width` copies the old control's channel count,
        //     and `frames = (reference.len() / width) as i64` computes the whole reference's frame count
        //     by dividing its sample length by channels and widening to signed targets.
        // Why:
        //     The four jump targets are fractions of the fixture length, and sample offsets use the channel width.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const width = old.width;
        // const frames = Math.trunc(reference.length / width);
        // ```
        let width = old.width;
        let frames = (reference.len() / width) as i64;
        // What:
        //     `assert_eq!(old.rate, candidate.rate())` checks both arms agree on output rate,
        //     and `assert_eq!(width, usize::from(candidate.channels()))` checks the old width matches the shared channel count.
        // Why:
        //     A different rate or channel count would make the sample comparison meaningless.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(candidate.rate()).toBe(old.rate);
        // expect(candidate.channels()).toBe(width);
        // ```
        assert_eq!(old.rate, candidate.rate());
        assert_eq!(width, usize::from(candidate.channels()));
        // What:
        //     `let mut batch = Jumps { candidate, old, targets: [...] }` builds the timed workload with
        //     targets at three quarters, one third, the final frame (`frames - 1`) and the fixture's boundary frame.
        // Why:
        //     Alternating directions and boundary cases covers ordinary and worst-case old seek history.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const batch = { candidate, old, targets: [frames * 3 / 4, frames / 3, frames - 1, boundary] };
        // ```
        let mut batch = Jumps {
            candidate,
            old,
            targets: [frames * 3 / 4, frames / 3, frames - 1, boundary],
        };
        // What:
        //     `for target in batch.targets` iterates the four targets by value to validate samples before timing.
        // Why:
        //     A speed comparison is trusted only after every presented sample matches the reference.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const target of batch.targets) { ... }
        // ```
        for target in batch.targets {
            // What:
            //     `let first = batch.jump(target)` seeks the shared track and returns the first chunk after the seek;
            //     `let baseline = batch.old.he_at(target)` runs the old HE-AAC control's jump.
            // Why:
            //     The first chunk lengths and samples must agree before the batch is timed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const first = batch.jump(target);
            // const baseline = batch.old.heAt(target);
            // ```
            let first = batch.jump(target);
            let baseline = batch.old.he_at(target);
            // What:
            //     `assert!(!first.is_empty())` requires the shared seek to present sound,
            //     and `assert_eq!(first.len(), baseline.len())` requires both arms to present the same number of samples.
            // Why:
            //     An empty or differently sized chunk would make the sample comparison pass or fail for the wrong reason.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(first.length).toBeGreaterThan(0);
            // expect(first.length).toBe(baseline.length);
            // ```
            assert!(!first.is_empty());
            assert_eq!(first.len(), baseline.len());
            // What:
            //     `offset = target as usize * width` is the sample index of the target frame in the whole-file reference;
            //     `expected = &reference[offset..offset + first.len()]` borrows the same number of samples from that offset.
            // Why:
            //     The jump's presented samples must equal the whole-track decoded samples at the same frame position.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const offset = target * width;
            // const expected = reference.slice(offset, offset + first.length);
            // ```
            let offset = target as usize * width;
            let expected = &reference[offset..offset + first.len()];
            // What:
            //     The assertion zips `first` with `expected`, checks every pair's absolute difference is at most
            //     `0.001 + 0.000035`, and prints any failure.
            //     The comment records the two bounds: the existing 0.001 cold seek limit plus the HE-AAC v2
            //     full-stream bound in `mp4_original_aac.rs` (0.000035).
            //     `.all(...)` returns true only when every pair is within tolerance, and `(a - b).abs()` uses `f32` absolute difference.
            // Why:
            //     HE-AAC lossy decoding may differ slightly from the reference, but never beyond the documented decoder bounds.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(first.every((a, i) => Math.abs(a - expected[i]) <= 0.001 + 0.000035)).toBe(true);
            // ```
            assert!(
                first
                    .iter()
                    .zip(expected)
                    .all(|(a, b)| return (a - b).abs() <= 0.001 + 0.000035)
            );
        }
        // What:
        //     `compare_turns(&format!("{name} seek"), &mut batch, &mut failures)` times both arms' cold jumps in turns
        //     and records any median slowdown under the fixture's seek label.
        // Why:
        //     Cold seek must match or beat the old control on each fixture independently.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // compareTurns(`${name} seek`, batch, failures);
        // ```
        compare_turns(&format!("{name} seek"), &mut batch, &mut failures);
        // What:
        //     `batch.candidate.seek_seconds(0.0).expect("rewind")` returns the shared track to the start,
        //     and `while !batch.candidate.next_chunk().expect("prime").is_empty() {}` drains chunks until end-of-stream
        //     to prime the MP4 header observations before replay timing.
        // Why:
        //     The old path always constructs a fresh decoder, and the replay phase needs the shared track's header state warmed
        //     so cold-open observations do not mix into the replay comparison.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // batch.candidate.seekSeconds(0);
        // while (!batch.candidate.nextChunk().isEmpty) {}
        // ```
        batch.candidate.seek_seconds(0.0).expect("rewind");
        while !batch.candidate.next_chunk().expect("prime").is_empty() {}
        // What:
        //     `compare_turns(&format!("{name} replay seek"), &mut batch, &mut failures)` times the replay seeks in turns.
        // Why:
        //     Replay seek has different decoder reuse from cold seek and is a separate requirement.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // compareTurns(`${name} replay seek`, batch, failures);
        // ```
        compare_turns(&format!("{name} replay seek"), &mut batch, &mut failures);
    }
    // What:
    //     `assert!(failures.is_empty(), "{}", failures.join("\n"))` fails the test with all collected failure lines joined by newlines.
    // Why:
    //     Any fixture or phase slower than its control must fail the whole test with a readable report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(failures).toEqual([]);
    // ```
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
