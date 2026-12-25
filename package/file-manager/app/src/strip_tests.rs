// Unit tests for the directory-read generation rules. Exempt from require-rustdoc/max-lines
// because the file name ends in `_tests.rs`.

use std::path::Path;

use crate::model::PaneStripState;
use crate::types::PaneLocation;

use super::directory_read_applies;

fn directory(path: &str) -> PaneLocation {
    return PaneLocation::Directory(std::path::PathBuf::from(path));
}

#[test]
fn a_directory_read_applies_only_to_the_latest_request_for_the_same_live_pane() {
    let mut state = PaneStripState::new();
    let root = state.open_root(directory("/root"));
    let path = Path::new("/root");

    assert!(directory_read_applies(&state, Some(7), root, path, 7));
    assert!(directory_read_applies(&state, Some(8), root, path, 8));
    assert!(!directory_read_applies(&state, Some(8), root, path, 7));
    assert!(!directory_read_applies(
        &state,
        Some(7),
        root,
        Path::new("/other"),
        7
    ));

    state.close(root);
    assert!(!directory_read_applies(&state, Some(7), root, path, 7));
}
