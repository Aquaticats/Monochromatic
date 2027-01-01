//! Sidecar test for the generated Matroska PCM recordings.
//! It checks that the shared and previous players decode every stored width identically,
//! and in the speed task that the shared player is no slower on the same synthetic input.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test("matroska pcm matches the original samples", () => { ... });
//! test("matroska pcm meets the original cost", () => { ... });
//! ```

/// What:
///     `super` is the parent `matroska_pcm` module.
///     It supplies `recording` (the generated container bytes,
///     rate and frame count),
///     `CHANNELS` (stereo frame width) and the generated fixture builder.
///     From `matroska_tests` it imports the case record,
///     sample check and timing comparison.
/// Why:
///     The sidecar can reach the private fixture builder and the existing checks
///     without making either public to the rest of the package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pcm from "./matroska_pcm.ts";
/// ```
use super::*;
use crate::matroska_tests::{
    Case,
    time,
    verify,
};

/// What:
///     `cases` names each synthetic PCM width,
///     its Matroska codec identifier and its bit depth.
/// Why:
///     Both the sample check and the speed check iterate the same four widths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cases = [
///   ["signed16.mka", "A_PCM/INT/LIT", 16],
///   ["signed24.mka", "A_PCM/INT/LIT", 24],
///   ["float32.mka", "A_PCM/FLOAT/IEEE", 32],
///   ["float64-variable.mka", "A_PCM/FLOAT/IEEE", 64],
/// ];
/// ```
const CASES: [(&str, &str, u8); 4] = [
    ("signed16.mka", "A_PCM/INT/LIT", 16),
    ("signed24.mka", "A_PCM/INT/LIT", 24),
    ("float32.mka", "A_PCM/FLOAT/IEEE", 32),
    ("float64-variable.mka", "A_PCM/FLOAT/IEEE", 64),
];

/// What:
///     `matroska_pcm_matches_the_original_samples` builds one Matroska file for each supported raw PCM width,
///     decodes each with both players and checks every sample.
/// Why:
///     A listener must hear exactly the same samples as before;
///     the four widths cover signed 16-bit,
///     signed 24-bit,
///     float 32-bit and variable float 64-bit packets.
#[test]
fn matroska_pcm_matches_the_original_samples() {
    for (name, codec, bits) in CASES {
        let (bytes, rate, frames) = recording(codec, bits);
        verify(&Case {
            name,
            bytes: &bytes,
            rate,
            channels: CHANNELS,
            frames,
            leading: 0,
            trailing: 0,
            lossless: true,
        });
    }
}

/// What:
///     `matroska_pcm_meets_the_original_cost` times the shared player against the previous player
///     on the same four generated widths.
/// Why:
///     Each stored width has its own conversion cost and must stay no slower than the old decoder.
#[test]
fn matroska_pcm_meets_the_original_cost() {
    let mut failures = Vec::new();
    for (name, codec, bits) in CASES {
        let (bytes, rate, frames) = recording(codec, bits);
        time(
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
    assert!(failures.is_empty(), "Matroska PCM costs {failures:?}");
}
