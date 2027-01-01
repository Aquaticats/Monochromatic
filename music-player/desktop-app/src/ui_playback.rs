//! Playback-mode conversion between the engine enum and the Slint integer.

/// What:
///      `PlaybackMode` is the engine's four-state enum.
/// Why:
///       Slint carries an integer while commands carry the named Rust value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlaybackMode } from "./command";
/// ```
use music_player::command::PlaybackMode;

/// What:
///      `FALLBACK_PLAYBACK_MODE` is the mode an unknown Slint integer maps to.
/// Why:
///      a stale or corrupted saved number must still select a mode instead of inventing one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FALLBACK_PLAYBACK_MODE: PlaybackMode = "in_order";
/// ```
const FALLBACK_PLAYBACK_MODE: PlaybackMode = PlaybackMode::InOrder;

/// What:
///      `pub(crate) fn playback_mode_to_int(mode: PlaybackMode) -> i32` converts a mode to the integer Slint stores.
/// Why:
///      Slint's playback-mode property is an integer,
/// and one table keeps the number of every mode in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function playbackModeToInt(mode: PlaybackMode): number {
///   return { repeat: 0, in_order: 1, shuffle_page: 2, shuffle_all: 3 }[mode];
/// }
/// ```
pub(crate) fn playback_mode_to_int(mode: PlaybackMode) -> i32 {
    return match mode {
        PlaybackMode::Repeat => 0,
        PlaybackMode::InOrder => 1,
        PlaybackMode::ShufflePage => 2,
        PlaybackMode::ShuffleAll => 3,
    };
}

/// What:
///      `pub(crate) fn int_to_playback_mode(value: i32) -> PlaybackMode` converts an integer back to its mode.
/// Why:
///      A click on the mode control reports a number,
/// and an out-of-range number must fall back to In order rather than invent a mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function intToPlaybackMode(value: number): PlaybackMode {
///   return [0, 1, 2, 3][value] ?? "in_order";
/// }
/// ```
pub(crate) fn int_to_playback_mode(value: i32) -> PlaybackMode {
    // What:     `match value` compares the number against each known mode number and keeps the last arm as the fallback.
    // Why:      A fifth mode or a corrupted saved number must not leave the window on an unnoticed wrong mode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (value) { case 0: return "repeat"; case 1: return "in_order"; case 2: return "shuffle_page"; case 3: return "shuffle_all"; default: return "in_order"; }
    // ```
    return match value {
        0 => PlaybackMode::Repeat,
        1 => PlaybackMode::InOrder,
        2 => PlaybackMode::ShufflePage,
        3 => PlaybackMode::ShuffleAll,
        _ => FALLBACK_PLAYBACK_MODE,
    };
}

/// Unit tests in `ui_playback_tests.rs`,
/// pulled in at this point.
#[cfg(test)]
#[path = "ui_playback_tests.rs"]
mod tests;
