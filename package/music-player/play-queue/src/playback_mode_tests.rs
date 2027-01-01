//! Tests of the playback mode's stored names.

/// Import everything from the parent module.
/// What:
///     `use super::*;` brings `PlaybackMode` into the test scope.
/// Why:
///     the tests check the exact strings both apps persist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlaybackMode } from "./playback_mode";
/// ```
use super::*;

/// What:
///     `#[test]` marks the next function as a test case.
/// Why:
///     a saved session or preference value must keep meaning the same mode in both apps.
#[test]
fn stored_names_round_trip_and_unknown_names_give_in_order() {
    // What: list each mode beside its stored name.
    // Why:  both apps write these exact strings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = [["repeat", PlaybackMode.Repeat], ...];
    // ```
    let names: [(&str, PlaybackMode); 4] = [
        ("repeat", PlaybackMode::Repeat),
        ("in_order", PlaybackMode::InOrder),
        ("shuffle_page", PlaybackMode::ShufflePage),
        ("shuffle_all", PlaybackMode::ShuffleAll),
    ];
    for (stored, mode) in names {
        // What: assert each direction of the conversion.
        // Why:  a mode must survive a save and load unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(mode.storedName()).toBe(stored); expect(PlaybackMode.fromStoredName(stored)).toBe(mode);
        // ```
        assert_eq!(mode.stored_name(), stored);
        assert_eq!(PlaybackMode::from_stored_name(stored), mode);
    }
    // What: assert an unknown and an empty name fall back to In order.
    // Why:  an unreadable or newer stored value degrades safely.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(PlaybackMode.fromStoredName("future_mode")).toBe(PlaybackMode.InOrder);
    // ```
    assert_eq!(
        PlaybackMode::from_stored_name("future_mode"),
        PlaybackMode::InOrder
    );
    assert_eq!(PlaybackMode::from_stored_name(""), PlaybackMode::InOrder);
}
