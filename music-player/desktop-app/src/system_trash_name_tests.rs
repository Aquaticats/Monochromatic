//! Each system's words,
//! asked on whichever system the tests run.

use super::*;

#[test]
fn linux_says_trash() {
    assert_eq!(trash_name(System::Linux), "trash");
    assert_eq!(move_to_trash_label(System::Linux), "Move to trash");
}

#[test]
fn macos_says_trash_with_a_capital() {
    assert_eq!(trash_name(System::Mac), "Trash");
    assert_eq!(move_to_trash_label(System::Mac), "Move to Trash");
}

#[test]
fn windows_says_recycle_bin() {
    assert_eq!(trash_name(System::Windows), "Recycle Bin");
    assert_eq!(move_to_trash_label(System::Windows), "Move to Recycle Bin");
}
