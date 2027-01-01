//! What:
//! Checks when the worker asks fish again to draw a result.
//! Why:
//! A pause too many times costs a drawing each,
//! and one too few leaves a finished value off the screen.

use monochromatic_empty_home as _;

/// Import the count under test and its first pause.
/// What:
/// `ResultsFishHasToDraw` counts written and drawn results;
/// `FIRST_PAUSE` is its first pause.
/// Why:
/// The tests compare with the program's own pause instead of repeating the number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FIRST_PAUSE, ResultsFishHasToDraw } from '../src/running_a_prompt_worker/asking_fish_to_draw_until_every_result_is_shown.ts';
/// ```
use async_prompt::running_a_prompt_worker::asking_fish_to_draw_until_every_result_is_shown::{
    FIRST_PAUSE,
    ResultsFishHasToDraw,
};

/// Nothing is asked for before a result changes what is shown,
/// and nothing after fish has drawn it.
#[test]
fn fish_is_asked_again_only_until_it_has_drawn() {
    let mut results: ResultsFishHasToDraw = ResultsFishHasToDraw::default();
    assert_eq!(results.pause_before_asking_again(), None, "no result yet");
    // An empty result with no kept value behind it changes nothing on the screen.
    results.a_result_was_written(false);
    assert_eq!(results.pause_before_asking_again(), None, "nothing to draw");
    results.a_result_was_written(true);
    assert_eq!(results.pause_before_asking_again(), Some(FIRST_PAUSE));
    // The drawing found both files, and the hook reports each of them.
    results.a_result_was_drawn();
    assert_eq!(
        results.pause_before_asking_again(),
        Some(FIRST_PAUSE),
        "one report covers the first file only"
    );
    results.a_result_was_drawn();
    assert_eq!(results.pause_before_asking_again(), None, "all drawn");
}

/// Each further question comes after a longer pause,
/// and a new result starts with the first pause again.
#[test]
fn the_pauses_grow_until_the_next_result() {
    let mut results: ResultsFishHasToDraw = ResultsFishHasToDraw::default();
    results.a_result_was_written(true);
    results.fish_was_asked_again();
    assert_eq!(results.pause_before_asking_again(), Some(FIRST_PAUSE * 2));
    results.fish_was_asked_again();
    assert_eq!(results.pause_before_asking_again(), Some(FIRST_PAUSE * 4));
    results.a_result_was_written(true);
    assert_eq!(results.pause_before_asking_again(), Some(FIRST_PAUSE));
}
