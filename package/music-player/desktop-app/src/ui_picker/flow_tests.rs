//! Tests of the lines of the folder picker.

use super::{
    Flow,
    Place,
    Rows,
};
use crate::ui_screen_rows::PickerName;

/// A heading and then names of these text widths.
fn rows(widths: &[f32]) -> (Vec<f32>, Vec<PickerName>) {
    let mut all_widths: Vec<f32> = vec![0.0];
    let mut all_rows: Vec<PickerName> = vec![PickerName {
        name: String::new(),
        section_start: true,
        heading: "A".to_string(),
    }];
    for width in widths {
        all_widths.push(*width);
        all_rows.push(PickerName {
            name: format!("A{width}"),
            section_start: false,
            heading: "A".to_string(),
        });
    }
    return (all_widths, all_rows);
}

#[test]
fn names_fill_a_line_and_the_next_one_starts_under_it() {
    // Rows 100, 100 and 100 wide on lines 220 wide: two fit with the 8 px gap, the third does not.
    let (widths, names) = rows(&[92.0, 92.0, 92.0]);
    let of = Rows {
        widths: &widths,
        rows: &names,
    };
    let flow = Flow::new(of, 220.0, 38.0, 24.0);
    assert_eq!(
        flow.place(of, 0),
        Place {
            x: 0.0,
            y: 0.0,
            width: 220.0,
            height: 38.0
        }
    );
    assert_eq!(
        flow.place(of, 1),
        Place {
            x: 0.0,
            y: 38.0,
            width: 100.0,
            height: 48.0
        }
    );
    assert_eq!(
        flow.place(of, 2),
        Place {
            x: 108.0,
            y: 38.0,
            width: 100.0,
            height: 48.0
        }
    );
    assert_eq!(
        flow.place(of, 3),
        Place {
            x: 0.0,
            y: 86.0,
            width: 100.0,
            height: 48.0
        }
    );
    assert_eq!(flow.height(), 134.0);
}

#[test]
fn a_short_name_is_a_touch_target_wide_and_a_long_one_no_wider_than_the_line() {
    let (widths, names) = rows(&[5.0, 900.0]);
    let of = Rows {
        widths: &widths,
        rows: &names,
    };
    let flow = Flow::new(of, 220.0, 38.0, 24.0);
    assert_eq!(flow.place(of, 1).width, 48.0);
    assert_eq!(
        flow.place(of, 2),
        Place {
            x: 0.0,
            y: 86.0,
            width: 220.0,
            height: 48.0
        }
    );
}

#[test]
fn only_the_lines_that_cross_the_stretch_are_asked_for() {
    let (widths, names) = rows(&[200.0; 10]);
    let of = Rows {
        widths: &widths,
        rows: &names,
    };
    let flow = Flow::new(of, 220.0, 38.0, 24.0);
    // The heading is 38 px, then every name is a line of its own, 48 px each.
    assert_eq!(flow.rows_between(0.0, 38.0, 11), 0..1);
    assert_eq!(flow.rows_between(38.0, 134.0, 11), 1..3);
    assert_eq!(flow.rows_between(100.0, 101.0, 11), 2..3);
    assert_eq!(flow.rows_between(470.0, 9_000.0, 11), 10..11);
    assert_eq!(flow.rows_between(9_000.0, 9_100.0, 11), 0..0);
    assert_eq!(
        Flow::new(
            Rows {
                widths: &[],
                rows: &[]
            },
            220.0,
            38.0,
            24.0
        )
        .rows_between(0.0, 100.0, 0),
        0..0
    );
}
