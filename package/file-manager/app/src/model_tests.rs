// Unit tests for `crate::model` (the pane-strip spawn/dedup/close state machine). Exempt from
// require-rustdoc/max-lines because the file name ends in `_tests.rs`.

use std::path::PathBuf;

use crate::model::PaneStripState;
use crate::types::PaneLocation;

fn dir(path: &str) -> PaneLocation {
    return PaneLocation::Directory(PathBuf::from(path));
}

fn preview(path: &str) -> PaneLocation {
    return PaneLocation::Preview(PathBuf::from(path));
}

fn panes_in_column(
    strip: &PaneStripState,
    column: usize,
) -> usize {
    return strip
        .panes()
        .filter(|pane| return pane.column == column)
        .count();
}

#[test]
fn open_root_places_pane_in_column_zero_and_focuses() {
    let mut strip = PaneStripState::new();
    let root = strip.open_root(dir("/projects"));
    assert_eq!(strip.len(), 1);
    assert_eq!(strip.active(), Some(root));
    let pane = strip.pane(root).expect("root pane");
    assert_eq!((pane.column, pane.row), (0, 0));
    assert_eq!(strip.first_pane_in_column(0), Some(root));
}

#[test]
fn spawn_child_opens_next_column_aligned_to_parent_row() {
    let mut strip = PaneStripState::new();
    let root = strip.open_root(dir("/projects"));
    let child = strip
        .spawn_child(root, dir("/projects/docs"), false)
        .expect("live parent");
    assert_ne!(root, child);
    let pane = strip.pane(child).expect("child pane");
    // one column right, same row as the parent (aligned, reads straight across)
    assert_eq!((pane.column, pane.row), (1, 0));
    assert_eq!(strip.active(), Some(child));
    assert_eq!(strip.len(), 2);
}

#[test]
fn child_aligns_with_parent_row_and_siblings_stack_downward() {
    let mut strip = PaneStripState::new();
    let root = strip.open_root(dir("/projects"));
    let first = strip
        .spawn_child(root, dir("/projects/a"), false)
        .expect("live parent");
    let second = strip
        .spawn_child(root, dir("/projects/b"), false)
        .expect("live parent");
    // siblings of the root stack: first at row 0, second pushed to row 1
    assert_eq!(
        (
            strip.pane(first).unwrap().column,
            strip.pane(first).unwrap().row
        ),
        (1, 0)
    );
    assert_eq!(
        (
            strip.pane(second).unwrap().column,
            strip.pane(second).unwrap().row
        ),
        (1, 1)
    );
    // a child of `second` (row 1) aligns with it at row 1, not the top of the next column
    let grandchild = strip
        .spawn_child(second, dir("/projects/b/c"), false)
        .expect("live parent");
    assert_eq!(
        (
            strip.pane(grandchild).unwrap().column,
            strip.pane(grandchild).unwrap().row
        ),
        (2, 1)
    );
}

#[test]
fn a_later_sibling_is_pushed_below_a_grown_subtree() {
    let mut strip = PaneStripState::new();
    let root = strip.open_root(dir("/projects"));
    let a = strip
        .spawn_child(root, dir("/projects/a"), false)
        .expect("live parent");
    let b = strip
        .spawn_child(root, dir("/projects/b"), false)
        .expect("live parent");
    let c = strip
        .spawn_child(root, dir("/projects/c"), false)
        .expect("live parent");
    // grow b's subtree to two rows
    strip
        .spawn_child(b, dir("/projects/b/x"), false)
        .expect("live parent");
    strip
        .spawn_child(b, dir("/projects/b/y"), false)
        .expect("live parent");
    // a is a leaf at row 0; b's subtree occupies rows 1..2; c is pushed down to row 3
    assert_eq!(strip.pane(a).unwrap().row, 0);
    assert_eq!(strip.pane(b).unwrap().row, 1);
    assert_eq!(strip.pane(c).unwrap().row, 3);
}

#[test]
fn revisiting_a_location_dedups_and_focuses_existing() {
    let mut strip = PaneStripState::new();
    let root = strip.open_root(dir("/projects"));
    let first = strip
        .spawn_child(root, dir("/projects/docs"), false)
        .expect("live parent");
    strip.focus(root);
    let again = strip
        .spawn_child(root, dir("/projects/docs"), false)
        .expect("live parent");
    assert_eq!(first, again);
    assert_eq!(strip.len(), 2);
    assert_eq!(strip.active(), Some(first));
}

#[test]
fn ctrl_click_forces_a_duplicate_pane() {
    let mut strip = PaneStripState::new();
    let root = strip.open_root(dir("/projects"));
    let first = strip
        .spawn_child(root, dir("/projects/docs"), false)
        .expect("live parent");
    let dup = strip
        .spawn_child(root, dir("/projects/docs"), true)
        .expect("live parent");
    assert_ne!(first, dup);
    assert_eq!(strip.len(), 3);
}

#[test]
fn spawning_from_a_closed_parent_is_refused() {
    let mut strip = PaneStripState::new();
    let root = strip.open_root(dir("/projects"));
    strip.close(root);
    let spawned = strip.spawn_child(root, dir("/projects/docs"), false);
    assert!(spawned.is_none());
    assert!(strip.is_empty());
}

#[test]
fn close_removes_pane_and_clears_dedup() {
    let mut strip = PaneStripState::new();
    let root = strip.open_root(dir("/projects"));
    let child = strip
        .spawn_child(root, dir("/projects/docs"), false)
        .expect("live parent");
    strip.close(child);
    assert_eq!(strip.len(), 1);
    assert!(strip.pane(child).is_none());
    let respawn = strip
        .spawn_child(root, dir("/projects/docs"), false)
        .expect("live parent");
    assert_ne!(child, respawn);
    assert_eq!(strip.len(), 2);
}

#[test]
fn closing_canonical_promotes_a_live_duplicate_to_dedup() {
    let mut strip = PaneStripState::new();
    let root = strip.open_root(dir("/projects"));
    let canonical = strip
        .spawn_child(root, dir("/projects/docs"), false)
        .expect("live parent");
    let duplicate = strip
        .spawn_child(root, dir("/projects/docs"), true)
        .expect("live parent");
    strip.close(canonical);
    strip.focus(root);
    let revisit = strip
        .spawn_child(root, dir("/projects/docs"), false)
        .expect("live parent");
    assert_eq!(revisit, duplicate);
    assert_eq!(strip.len(), 2);
    assert_eq!(strip.active(), Some(duplicate));
}

#[test]
fn close_column_removes_all_panes_in_it() {
    let mut strip = PaneStripState::new();
    let root = strip.open_root(dir("/projects"));
    strip
        .spawn_child(root, dir("/projects/a"), false)
        .expect("live parent");
    strip
        .spawn_child(root, dir("/projects/b"), false)
        .expect("live parent");
    assert_eq!(panes_in_column(&strip, 1), 2);
    strip.close_column(1);
    assert_eq!(strip.len(), 1);
    assert_eq!(panes_in_column(&strip, 1), 0);
}

#[test]
fn close_right_of_clears_the_tail() {
    let mut strip = PaneStripState::new();
    let root = strip.open_root(dir("/projects"));
    let a = strip
        .spawn_child(root, dir("/projects/a"), false)
        .expect("live parent");
    strip
        .spawn_child(a, dir("/projects/a/b"), false)
        .expect("live parent");
    strip.close_right_of(0);
    assert_eq!(strip.len(), 1);
    assert_eq!(strip.active(), None);
}

#[test]
fn preview_and_directory_locations_are_distinct_keys() {
    let mut strip = PaneStripState::new();
    let root = strip.open_root(dir("/projects"));
    let listing = strip
        .spawn_child(root, dir("/projects/x"), false)
        .expect("live parent");
    let prev = strip
        .spawn_child(root, preview("/projects/x"), false)
        .expect("live parent");
    assert_ne!(listing, prev);
    assert_eq!(strip.len(), 3);
}
