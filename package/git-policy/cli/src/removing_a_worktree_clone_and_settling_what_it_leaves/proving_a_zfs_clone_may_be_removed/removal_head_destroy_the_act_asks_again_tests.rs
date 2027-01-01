//! What:
//!  Controls for what a held worktree records of what a search found.
//! Why:
//!  A hold recorded for an overlay must end with the overlay,
//!  since the process that owns its namespace can run as long as the machine.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(holdersAlive(record(overlayThatIsGone))).toBe(false);
//! ```

use super::the_holders_to_record;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finding_who_keeps_a_refused_destroy_busy::who_keeps_a_refused_destroy_busy::{
    AKeeper,
    AWayOfKeeping,
    WhoKeepsItBusy,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::held_worktree_record::{
    hold_of,
    holders_alive,
    record_held_worktree,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_path_holders_the_commands_namespace_has::AReadThatShowsAPathHolder;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use std::path::{
    Path,
    PathBuf,
};

#[test]
fn an_overlays_hold_ends_when_the_overlay_is_gone_and_not_only_when_its_process_ends() {
    let common: PathBuf = fixture("who-keeps-record");
    let keeper = |way: AWayOfKeeping| {
        return WhoKeepsItBusy {
            keepers: vec![AKeeper {
                pid: std::process::id(),
                words: String::from("this test"),
                ways: vec![way],
                namespace: Some(String::from("mnt:[1]")),
                in_our_mount_namespace: true,
                in_another_user_namespace: false,
                others_in_the_namespace: 0,
            }],
            ..WhoKeepsItBusy::default()
        };
    };
    let standing = keeper(AWayOfKeeping::Itself(
        AReadThatShowsAPathHolder::WorkingDirectory,
    ));
    let layered = keeper(AWayOfKeeping::ALayer {
        option: String::from("lowerdir"),
        folder: PathBuf::from("/w/one/b"),
        at: PathBuf::from("/nonexistent/merge"),
    });
    for (found, alive) in [(standing, true), (layered, false)] {
        record_held_worktree(
            &common,
            "one",
            Path::new("/w/one"),
            &the_holders_to_record(&found, Path::new("/w/one")),
        )
        .expect("the record");
        let held = hold_of(&common, "one").expect("the record reads");
        assert_eq!(holders_alive(&held), alive, "{found:?}");
    }
}
