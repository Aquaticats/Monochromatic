//! Sidecar test for the generated Matroska PCM recordings.
//! It checks that the shared and previous players decode every stored width identically
//! and that the shared player is no slower on the same synthetic input.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test("matroska pcm matches the original samples and cost", () => { ... });
//! ```

/// What:
///     `super` is the parent `matroska_pcm` module.
///     It supplies `recording` (the generated container bytes,
///     rate and frame count),
///     `CHANNELS` (stereo frame width),
///     `Case` (a benchmark case description) and `measure` (the turn-taking comparison).
/// Why:
///     The sidecar can reach the private fixture builder and the parent's existing speed harness
///     without making either public to the rest of the package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pcm from "./matroska_pcm.ts";
/// ```
use super::*;

/// What:
///     `matroska_pcm_matches_the_original_samples_and_cost`
///     builds one Matroska file for each supported raw PCM width,
///     decodes each with both players and times the shared player against the control.
/// Why:
///     A listener must hear exactly the same samples as before at the same speed;
///     the four widths cover signed 16-bit,
///     signed 24-bit,
///     float 32-bit and variable float 64-bit packets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test("matroska pcm matches the original samples and cost", () => {
///   for (const [name, codec, bits] of cases) measure(recording(codec, bits), failures);
/// });
/// ```
#[test]
fn matroska_pcm_matches_the_original_samples_and_cost() {
    // What:
    //     `Vec::new()` creates an empty growable list of failure report lines.
    // Why:
    //     Every width is checked before the assertion so one run reports all failing widths together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failures: string[] = [];
    // ```
    let mut failures = Vec::new();
    // What:
    //     Each tuple names one synthetic file, its Matroska codec identifier and its bit depth.
    //     The loop destructures the three values for one width at a time.
    // Why:
    //     The file name, decoder path and stored width must stay paired when the case is built.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [name, codec, bits] of [
    //   ["signed16.mka", "A_PCM/INT/LIT", 16],
    //   ["signed24.mka", "A_PCM/INT/LIT", 24],
    //   ["float32.mka", "A_PCM/FLOAT/IEEE", 32],
    //   ["float64-variable.mka", "A_PCM/FLOAT/IEEE", 64],
    // ])
    // ```
    for (name, codec, bits) in [
        ("signed16.mka", "A_PCM/INT/LIT", 16),
        ("signed24.mka", "A_PCM/INT/LIT", 24),
        ("float32.mka", "A_PCM/FLOAT/IEEE", 32),
        ("float64-variable.mka", "A_PCM/FLOAT/IEEE", 64),
    ] {
        // What:
        //     `recording(codec, bits)` returns the generated Matroska bytes,
        //     the sample rate and the frame count as one tuple.
        // Why:
        //     The benchmark case needs all three values to describe exactly what the players decode.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [bytes, rate, frames] = recording(codec, bits);
        // ```
        let (bytes, rate, frames) = recording(codec, bits);
        // What:
        //     `measure` receives one `Case` describing the in-memory file and the shared failure list.
        //     Lossless is true because both decoders must produce identical samples for every width.
        // Why:
        //     The same turn-taking harness records timing failures and checks exact PCM for the fixture.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // measure({ name, bytes, rate, channels: CHANNELS, frames, leading: 0, trailing: 0, lossless: true }, failures);
        // ```
        measure(
            Case {
                name,
                bytes: &bytes,
                rate,
                channels: CHANNELS,
                frames,
                leading: 0,
                trailing: 0,
                lossless: true,
            },
            &mut failures,
        );
    }
    // What:
    //     `assert!` stops the test when `failures` is non-empty,
    //     showing every failure line through the formatting placeholder `{failures:?}`.
    // Why:
    //     Passing requires every synthetic width to match the old samples and beat or meet its speed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (failures.length > 0) throw new Error(`Matroska PCM costs ${failures}`);
    // ```
    assert!(failures.is_empty(), "Matroska PCM costs {failures:?}");
}
