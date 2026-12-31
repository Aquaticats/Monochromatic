//! Header probe inputs and speed test for the held moving-picture room.

use super::*;

#[test]
fn held_picture_header_preserves_room_inputs_and_probe_cost() {
    let mut failures = Vec::new();
    // The same test executable runs on an Android device with no checkout.
    // Embed these short, generated inputs just like the playback controls.
    let fixtures: &[(&str, &[u8])] = &[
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
    for &(name, file) in fixtures {
        let control = previous(file);
        assert_eq!(
            control.is_some(),
            matches!(name, "test-pattern-with-sound.webm" | "first-sound.mkv")
        );
        assert_eq!(control, current(file), "{name} picture duration");
        compare_turns(
            &format!("{name} held picture probe"),
            &mut Probe(file),
            &mut failures,
        );
    }
    assert!(failures.is_empty(), "held probe costs {failures:?}");
}
