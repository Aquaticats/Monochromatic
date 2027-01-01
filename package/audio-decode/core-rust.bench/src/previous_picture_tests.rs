//! Header probe inputs and speed test for the held moving-picture room.
//! The tests embed short fixtures so the same executable runs on an Android device without a checkout.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test("held picture header preserves room inputs", () => { ... });
//! test("held picture header probe meets previous cost", () => { ... });
//! ```

/// What:
///     `super` is the parent `previous_picture` module.
///     From it this test imports `previous` (the old-player control),
///     `current` (the shared header probe),
///     `Probe` (the timed batch) and `compare_turns` (the shared timing judge).
/// Why:
///     These are the private control,
///     candidate and timing pieces this sidecar test needs,
///     and `#[cfg(test)]` keeps them out of non-test builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { previous, current, Probe, compareTurns } from "./previous_picture.ts";
/// ```
use super::*;

/// Every fixture name and its embedded bytes,
/// covering moving video,
/// still cover art and audio-only files.
fn fixtures() -> &'static [(&'static str, &'static [u8])] {
    return &[
        (
            "test-pattern-with-sound.webm",
            include_bytes!(
                "../../../music-player/desktop-app/fixture/test-pattern-with-sound.webm"
            ),
        ),
        (
            "first-sound.mkv",
            include_bytes!("../../../music-player/desktop-app/fixture/first-sound.mkv"),
        ),
        (
            "picture-only.webm",
            include_bytes!("../../../music-player/desktop-app/fixture/picture-only.webm"),
        ),
        (
            "tone.mka",
            include_bytes!("../../../music-player/desktop-app/fixture/tone.mka"),
        ),
        (
            "tone-cover.m4a",
            include_bytes!("../../../music-player/desktop-app/fixture/tone-cover.m4a"),
        ),
        (
            "tone.aac.m4a",
            include_bytes!("../../../music-player/desktop-app/fixture/tone.aac.m4a"),
        ),
    ];
}

/// Check that only the two moving-video fixtures report a duration and that both probes agree.
#[test]
fn held_picture_header_preserves_room_inputs() {
    for &(name, file) in fixtures() {
        let control = previous(file);
        assert_eq!(
            control.is_some(),
            matches!(name, "test-pattern-with-sound.webm" | "first-sound.mkv")
        );
        assert_eq!(control, current(file), "{name} picture duration");
    }
}

/// Time the old and shared header probes on the same fixture bytes.
#[test]
fn held_picture_header_probe_meets_previous_cost() {
    let mut failures = Vec::new();
    for &(name, file) in fixtures() {
        compare_turns(
            &format!("{name} held picture probe"),
            &mut Probe(file),
            &mut failures,
        );
    }
    assert!(failures.is_empty(), "held probe costs {failures:?}");
}
