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
        assert!(
            is_gone(&tree.root, Some(number.wrapping_add(1))),
            "what an unmounted drive leaves"
        );
        std::fs::write(tree.root.join("file"), b"x").expect("written");
        assert!(
            !is_gone(&tree.root, Some(number.wrapping_add(1))),
            "a folder with something in it"
        );
    }
}

/// The folder can go between the moment it was found and the first look.
#[test]
fn a_folder_that_is_gone_at_the_first_look_is_told_as_gone() {
    let tree = TempTree::new("presence-first-look");
    let mut presence =
        FolderPresence::start(tree.root.join("no-such-folder"), std::thread::current());
    let deadline = std::time::Instant::now() + crate::refresh_test_support::HANG_LIMIT;
    let gone: bool = loop {
        if let Some(gone) = presence.answer() {
            break gone;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "the look did not answer"
        );
        std::thread::park_timeout(std::time::Duration::from_millis(5));
    };
    assert!(gone);
    assert_eq!(presence.device(), None);
}
