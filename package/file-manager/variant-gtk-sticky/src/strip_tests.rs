// Unit tests for `crate::strip` focus-target selection. Exempt from require-rustdoc/max-lines
// because the file name ends in `_tests.rs`.

use std::path::PathBuf;

use file_manager::model::PaneStripState;
use file_manager::types::PaneLocation;

use super::survivor_to_focus;

fn directory(path: &str) -> PaneLocation {
    return PaneLocation::Directory(PathBuf::from(path));
}

#[test]
fn closing_a_child_focuses_its_surviving_parent() {
    let mut state = PaneStripState::new();
    let root = state.open_root(directory("/home"));
    let child = state
        .spawn_child(root, directory("/home/docs"), false)
        .expect("live parent");
    let closed = state.pane(child).cloned().expect("child pane");
    state.close(child);

    assert_eq!(survivor_to_focus(&state, &closed), Some(root));
}

#[test]
fn closing_a_root_without_parent_focuses_the_nearest_remaining_pane() {
    let mut state = PaneStripState::new();
    let root = state.open_root(directory("/home"));
    let child = state
        .spawn_child(root, directory("/home/docs"), false)
        .expect("live parent");
    let closed = state.pane(root).cloned().expect("root pane");
    state.close(root);

    assert_eq!(survivor_to_focus(&state, &closed), Some(child));
}

#[test]
fn closing_the_last_pane_has_no_survivor() {
    let mut state = PaneStripState::new();
    let root = state.open_root(directory("/home"));
    let closed = state.pane(root).cloned().expect("root pane");
    state.close(root);

    assert_eq!(survivor_to_focus(&state, &closed), None);
}
