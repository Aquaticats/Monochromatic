//! Tests for `break_evenly_or_leave_unchanged`,
//! with every character one unit wide.

use super::*;

/// One unit per character.
fn units(text: &str) -> f32 {
    return text.chars().count() as f32;
}

/// Measures by counting characters.
struct Units;

impl LineMeasure for Units {
    fn width_with_trailing_spaces(
        &mut self,
        text: &str,
    ) -> f32 {
        return units(text);
    }
}

#[test]
fn a_headline_that_fits_one_line_is_left_alone() {
    assert_eq!(
        break_evenly_or_leave_unchanged("No folder is open", 17.0, &mut Units),
        "No folder is open"
    );
}

#[test]
fn two_lines_are_about_equally_long_instead_of_greedy() {
    // Greedy would leave "four" alone under "one two three".
    assert_eq!(
        break_evenly_or_leave_unchanged("one two three four", 14.0, &mut Units),
        "one two\nthree four"
    );
}

#[test]
fn no_line_ends_in_a_word_of_one_or_two_letters() {
    // Ending the first line with "is" would be the more even break.
    assert_eq!(
        break_evenly_or_leave_unchanged(
            "The folder “Music” is not there right now.",
            28.0,
            &mut Units
        ),
        "The folder “Music”\nis not there right now."
    );
}

#[test]
fn a_long_name_takes_as_few_lines_as_greedy_and_no_more() {
    let broken =
        break_evenly_or_leave_unchanged("aaaa bbbb cccc dddd eeee ffff g", 11.0, &mut Units);
    assert_eq!(broken.lines().count(), 3, "{broken}");
    for line in broken.lines() {
        assert!(units(line) <= 11.0, "{line}");
    }
}

#[test]
fn a_word_wider_than_the_room_leaves_the_text_to_slint() {
    assert_eq!(
        break_evenly_or_leave_unchanged("in unbreakableunbreakable", 10.0, &mut Units),
        "in unbreakableunbreakable"
    );
}
