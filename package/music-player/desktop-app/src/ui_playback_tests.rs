// What:     Tests of the playback-mode conversion in `ui_playback.rs`, pulled in by `#[cfg(test)] #[path = "ui_playback_tests.rs"] mod tests;`.
// Why:      The window and the engine share these two conversions, so a wrong constant in one table must fail before it reaches the window.

use super::*;

// What:     `all_modes` lists the four modes the engine defines.
// Why:      One list serves the round-trip and the distinct-value checks.
fn all_modes() -> [PlaybackMode; 4] {
    return [
        PlaybackMode::Repeat,
        PlaybackMode::InOrder,
        PlaybackMode::ShufflePage,
        PlaybackMode::ShuffleAll,
    ];
}

// What:     Each mode comes back as itself through the integer the window stores.
// Why:      A wrong constant in either table would change the mode shown after a restart.
#[test]
fn every_mode_survives_the_integer_round_trip() {
    for mode in all_modes() {
        let value: i32 = playback_mode_to_int(mode);
        assert_eq!(
            int_to_playback_mode(value),
            mode,
            "mode {mode:?} did not survive the round trip through {value}"
        );
    }
}

// What:     No two modes share an integer.
// Why:      Two modes on one number would make the window draw one mode while the engine plays another.
#[test]
fn the_four_modes_use_four_distinct_integers() {
    let mut values: Vec<i32> = all_modes().into_iter().map(playback_mode_to_int).collect();
    values.sort_unstable();
    values.dedup();
    assert_eq!(
        values.len(),
        all_modes().len(),
        "mode numbers must be distinct"
    );
}

// What:     A number outside the four maps to the named fallback.
// Why:      A corrupted saved number must still select a mode the window and engine agree on.
#[test]
fn an_unknown_integer_falls_back_to_the_named_default() {
    assert_eq!(int_to_playback_mode(-1), FALLBACK_PLAYBACK_MODE);
    assert_eq!(int_to_playback_mode(4), FALLBACK_PLAYBACK_MODE);
    assert_eq!(FALLBACK_PLAYBACK_MODE, PlaybackMode::InOrder);
}
