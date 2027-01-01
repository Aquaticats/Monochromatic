//! What:
//!     The controls of `path_text.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('lineText', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './path_text.ts';
/// ```
use super::*;

/// Places one dot apart,
/// each this far down.
fn places(downs: &[f32]) -> Vec<Place> {
    return downs
        .iter()
        .enumerate()
        .map(|(across, down)| {
            return Place {
                across: across as f32,
                down: *down,
            };
        })
        .collect();
}

/// `#[test]` marks a test.
/// `assert_eq!` fails when the two differ,
/// like `expect(a).toEqual(b)`.
#[test]
fn numbers_have_at_most_one_digit_after_the_point() {
    for (value, expected) in [
        (0.0, "0"),
        (0.04, "0"),
        (0.05, "0.1"),
        (12.0, "12"),
        (1_234.56, "1234.6"),
        (-0.5, "-0.5"),
        (-3.0, "-3"),
    ] {
        let mut text: String = String::new();
        write_number(&mut text, value);
        assert_eq!(text, expected);
    }
}

#[test]
fn a_line_puts_the_pen_down_again_after_a_gap() {
    assert_eq!(
        line_text(&places(&[1.0, 2.5, f32::NAN, 4.0, 5.0])),
        "M0 1L1 2.5M3 4L4 5"
    );
    assert_eq!(line_text(&[]), "");
}

#[test]
fn a_band_runs_along_the_upper_line_and_back_along_the_lower_one() {
    assert_eq!(
        band_text(&places(&[1.0, 2.0]), &places(&[8.0, 9.0])),
        "M0 1L1 2L1 9L0 8Z"
    );
}

#[test]
fn a_gap_splits_a_band_in_two() {
    assert_eq!(
        band_text(
            &places(&[1.0, f32::NAN, 2.0, 3.0]),
            &places(&[8.0, f32::NAN, 8.0, 8.0])
        ),
        "M0 1L0 8ZM2 2L3 3L3 8L2 8Z"
    );
}

#[test]
fn a_band_that_starts_without_height_does_not_return_to_its_start() {
    // Slint's renderer draws an outline wrongly that reaches its first point before `Z`.
    assert_eq!(
        band_text(&places(&[8.0, 2.0]), &places(&[8.04, 9.0])),
        "M0 8L1 2L1 9Z"
    );
}
