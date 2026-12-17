//! The unit tests of the private Cargo view's verb list and mount selection.

/// Imports the mount-info decoder, the mount selector and the verb question.
use crate::private_build_home::{
    decode_mountinfo_path,
    mounts_to_detach,
    verb_is_private,
};
/// Imports the borrowed path type for the workspace path.
use std::path::Path;

#[test]
fn build_test_lint_and_metadata_verbs_are_private() {
    for verb in [
        "build", "check", "test", "clippy", "doc", "metadata", "nextest",
    ] {
        assert!(verb_is_private(verb), "{verb}");
    }
}

#[test]
fn fetching_and_registry_writing_verbs_stay_on_the_shared_cargo_home() {
    for verb in [
        "fetch", "update", "add", "remove", "vendor", "package", "publish", "info",
    ] {
        assert!(!verb_is_private(verb), "{verb}");
    }
}

#[test]
fn mountinfo_escapes_spaces_and_backslashes_of_a_worktree_mount_point() {
    let decoded = decode_mountinfo_path("/home/user/My\\040Checkout/.claude/worktrees/a\\134b");
    assert_eq!(
        decoded,
        Path::new("/home/user/My Checkout/.claude/worktrees/a\\b")
    );
}

#[test]
fn other_worktree_mounts_are_detached_and_this_worktrees_and_the_checkout_are_kept() {
    let mountinfo = concat!(
        "1 0 0:1 / / rw - ext4 /dev/root rw\n",
        "2 1 0:59 / /home/user/Checkout rw - zfs data rw\n",
        "3 2 0:60 / /home/user/Checkout/.claude/worktrees/current rw - zfs clones rw\n",
        "4 2 0:61 / /home/user/Checkout/.claude/worktrees/other rw - zfs clones rw\n",
        "5 4 0:62 / /home/user/Checkout/.claude/worktrees/other/nested rw - zfs clones rw\n",
    );
    let selected = mounts_to_detach(
        mountinfo,
        Path::new("/home/user/Checkout/.claude/worktrees/current"),
    );
    assert_eq!(
        selected,
        vec![
            std::path::PathBuf::from("/home/user/Checkout/.claude/worktrees/other"),
            std::path::PathBuf::from("/home/user/Checkout/.claude/worktrees/other/nested"),
        ],
    );
}

#[test]
fn a_workspace_below_a_worktree_mount_keeps_it() {
    let mountinfo = "3 2 0:60 / /home/user/Checkout/.claude/worktrees/current rw - zfs clones rw\n";
    let selected = mounts_to_detach(
        mountinfo,
        Path::new("/home/user/Checkout/.claude/worktrees/current/package/a"),
    );
    assert!(selected.is_empty(), "{selected:?}");
}
