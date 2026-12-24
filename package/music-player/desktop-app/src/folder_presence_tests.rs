//! What counts as a folder that has gone

/// Import what is tested.
/// What:
///     `super::*` is everything the file under test can see.
/// Why:
///     The tests call `is_gone` itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './folder_presence';
/// ```
use super::*;
/// Import the scratch folder.
/// What:
///     `TempTree` makes a folder and removes it when dropped.
/// Why:
///     Each test needs a folder of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TempTree } from './refresh_test_support';
/// ```
use crate::refresh_test_support::TempTree;

#[test]
fn a_missing_folder_and_a_file_in_its_place_are_gone() {
    let tree = TempTree::new("presence-missing");
    assert!(is_gone(&tree.root.join("no-such-folder"), None));
    std::fs::write(tree.root.join("file"), b"x").expect("written");
    assert!(is_gone(&tree.root.join("file"), None));
}

#[test]
fn an_empty_folder_is_gone_only_when_it_moved_to_another_drive() {
    let tree = TempTree::new("presence-empty");
    let here: Option<u64> = device_of(&std::fs::metadata(&tree.root).expect("metadata"));
    assert!(!is_gone(&tree.root, here), "emptied on its own drive");
    assert!(!is_gone(&tree.root, None), "no drive known");
    // Only Linux and macOS number drives.
    if let Some(number) = here {
        assert!(is_gone(&tree.root, Some(number.wrapping_add(1))), "what an unmounted drive leaves");
        std::fs::write(tree.root.join("file"), b"x").expect("written");
        assert!(!is_gone(&tree.root, Some(number.wrapping_add(1))), "a folder with something in it");
    }
}
