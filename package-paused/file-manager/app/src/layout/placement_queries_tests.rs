// Unit tests for `crate::layout::placement_queries`. Exempt from require-rustdoc/max-lines
// because the file name ends in `_tests.rs`.

use super::clamped_focused_column;

#[test]
fn focused_column_clamps_to_remaining_columns() {
    assert_eq!(clamped_focused_column(2, 2), 1);
    assert_eq!(clamped_focused_column(2, 1), 0);
    assert_eq!(clamped_focused_column(1, 3), 1);
    assert_eq!(clamped_focused_column(0, 0), 0);
}
