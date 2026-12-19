//! The unit tests of the private Cargo view's verb list and mount selection.

/// Imports the private-verb question.
use crate::private_build_home::verb_is_private;
/// Imports the overlay option path check.
use crate::private_build_home_mount_entries::validate_overlay_option_path;
/// Imports the mount-info decoder,
/// the mount rows reader and the private-mount selector.
use crate::private_build_home_mount_rows::{
    decode_mountinfo_path,
    mount_rows,
    mounts_to_make_private,
};
/// Imports the borrowed path type for the mount targets.
use std::path::Path;
/// Imports the owned path type for expected selections.
use std::path::PathBuf;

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
fn mount_rows_read_the_shared_propagation_word_and_leave_slaves_alone() {
    let mountinfo = concat!(
        "1 0 0:1 / / rw shared:1 - ext4 /dev/root rw\n",
        "2 1 0:59 / /home rw shared:215 - zfs data rw\n",
        "3 2 0:59 / /home/user/Checkout rw - zfs checkout rw\n",
        "4 3 0:60 / /home/user/Checkout/.claude/worktrees/current rw master:12 - zfs clones rw\n",
    );
    let rows = mount_rows(mountinfo);
    assert_eq!(rows.len(), 4);
    assert!(rows[0].shared, "shared:1");
    assert!(rows[1].shared, "shared:215");
    assert!(!rows[2].shared, "a private checkout");
    assert!(!rows[3].shared, "master:12 is a slave, not shared");
    assert_eq!(
        rows[3].mount_point,
        "/home/user/Checkout/.claude/worktrees/current"
    );
    assert_eq!(rows[3].id, 4);
}

#[test]
fn the_deepest_shared_mount_holding_a_target_is_made_private_once() {
    let mountinfo = concat!(
        "1 0 0:1 / / rw shared:1 - ext4 /dev/root rw\n",
        "2 1 0:59 / /home rw shared:215 - zfs data rw\n",
        "3 2 0:59 / /home/user/Checkout rw - zfs checkout rw\n",
        "4 3 0:60 / /home/user/Checkout/.claude/worktrees/current rw shared:300 - zfs clones rw\n",
        "5 2 0:61 / /home/user/.cargo/registry rw shared:239 - zfs registry rw\n",
    );
    let targets: [&Path; 3] = [
        Path::new("/home/user/temp/agent/run/state"),
        Path::new("/home/user/.cargo/.package-cache"),
        Path::new("/home/user/.cargo/registry/src"),
    ];
    let selected = mounts_to_make_private(&targets, mountinfo);
    assert_eq!(
        selected,
        vec![
            PathBuf::from("/home"),
            PathBuf::from("/home/user/.cargo/registry"),
        ],
    );
}

#[test]
fn a_shared_worktree_mount_holding_a_target_is_not_confused_with_its_private_parent() {
    let mountinfo = concat!(
        "1 0 0:1 / / rw shared:1 - ext4 /dev/root rw\n",
        "2 1 0:59 / /home rw shared:215 - zfs data rw\n",
        "3 2 0:59 / /home/user/Checkout rw - zfs checkout rw\n",
        "4 3 0:60 / /home/user/Checkout/.claude/worktrees/current rw shared:300 - zfs clones rw\n",
    );
    let targets: [&Path; 1] = [Path::new(
        "/home/user/Checkout/.claude/worktrees/current/package/a",
    )];
    let selected = mounts_to_make_private(&targets, mountinfo);
    assert_eq!(
        selected,
        vec![PathBuf::from(
            "/home/user/Checkout/.claude/worktrees/current"
        )],
    );
}

#[test]
fn an_already_private_holder_is_left_out_of_the_private_mount_calls() {
    let mountinfo = concat!(
        "1 0 0:1 / / rw shared:1 - ext4 /dev/root rw\n",
        "2 1 0:59 / /home rw shared:215 - zfs data rw\n",
        "3 2 0:59 / /home/user/Checkout rw - zfs checkout rw\n",
    );
    let targets: [&Path; 1] = [Path::new("/home/user/Checkout/package")];
    let selected = mounts_to_make_private(&targets, mountinfo);
    assert!(selected.is_empty(), "{selected:?}");
}

#[test]
fn a_slave_holder_is_not_made_private() {
    let mountinfo = concat!(
        "1 0 0:1 / / rw shared:1 - ext4 /dev/root rw\n",
        "2 1 0:59 / /home rw shared:215 - zfs data rw\n",
        "3 2 0:60 / /home/user/Checkout rw master:215 - zfs checkout rw\n",
    );
    let targets: [&Path; 1] = [Path::new("/home/user/Checkout/package")];
    let selected = mounts_to_make_private(&targets, mountinfo);
    assert!(selected.is_empty(), "{selected:?}");
}

#[test]
fn overlay_mount_options_refuse_paths_holding_their_delimiters() {
    for state in ["/run/st:colon", "/run/st,comma", "/run/st\\backslash"] {
        let refused =
            validate_overlay_option_path(Path::new(state), "the private Cargo state folder")
                .expect_err("a state path holding an overlay delimiter is refused");
        assert!(
            refused.contains("private Cargo state folder")
                && refused.contains("overlay mount option"),
            "{state}: {refused}"
        );
    }
    let lower =
        validate_overlay_option_path(Path::new("/run/reg:istry"), "the overlay lower folder")
            .expect_err("an overlay lower path holding a delimiter is refused");
    assert!(
        lower.contains("overlay lower folder") && lower.contains("`:`"),
        "{lower}"
    );
    validate_overlay_option_path(
        Path::new("/run/ordinary-state"),
        "the private Cargo state folder",
    )
    .expect("an ordinary path is accepted");
}
