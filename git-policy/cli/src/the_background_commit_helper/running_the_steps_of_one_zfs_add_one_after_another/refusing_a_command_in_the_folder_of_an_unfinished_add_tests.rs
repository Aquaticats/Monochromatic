//! What:
//!  Controls for the line a command in the folder of an ended add reads.
//! Why:
//!  The removal the line names must be one that runs there:
//!  a settling add names only the add again,
//!  which finishes its settle,
//!  and only a registered slot names both the add and the removal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const line = standingOfASlot(common, 'topic', record, slot, false);
//! ```

use super::standing_of_a_slot;
use super::super::unfinished_add_recovery_slots::Standing;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::record_naming;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::PathBuf;

/// What:
///  The line one ended add's folder reads for its record phase.
/// Why:
///  Both phases hold no usable worktree,
///  so the line is the one a person reads before choosing a command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lineOf = (phase: Phase): string => { ... }
/// ```
fn the_line_of_a_phase(
    root: &std::path::Path,
    phase: Phase,
) -> String {
    let common: PathBuf = root.join(".git");
    std::fs::create_dir_all(common.as_path()).expect("the common directory");
    let slot: PathBuf = root.join(".claude").join("worktrees").join("topic");
    std::fs::create_dir_all(slot.as_path()).expect("the slot folder");
    let registration: PathBuf = common.join("worktrees").join("topic");
    std::fs::create_dir_all(registration.as_path()).expect("the registration folder");
    let record = record_naming(
        phase,
        slot.as_path(),
        registration.as_path(),
        Some(b"gitdir: /fixture/.git/worktrees/topic\n".to_vec()),
    );
    return match standing_of_a_slot(
        common.as_path(),
        "topic",
        &record,
        slot.as_path(),
        false,
        None,
    ) {
        Standing::Refused(line) => line,
        other => panic!("an unfilled folder is refused, not {other:?}"),
    };
}

/// What:
///  A settling add's folder names only the add again,
///  and a registered one names the removal too.
/// Why:
///  A settling clone's unforced removal refuses while the clone stands,
///  so the line must not send a person to a command that is refused in turn.
#[test]
fn a_settling_adds_folder_names_only_the_rerun_and_a_registered_one_names_the_removal() {
    let root: PathBuf = fixture("unfinished-add-refusal-names-commands");
    let settling: String = the_line_of_a_phase(root.as_path(), Phase::Settling);
    assert!(
        settling.contains("same `git worktree add`"),
        "a settling add names the rerun: {settling}"
    );
    assert!(
        !settling.contains("git worktree remove"),
        "a settling add names no removal that would be refused: {settling}"
    );
    let registered: String = the_line_of_a_phase(root.as_path(), Phase::Registered);
    assert!(
        registered.contains("same `git worktree add`"),
        "a registered add names the rerun: {registered}"
    );
    assert!(
        registered.contains("git worktree remove"),
        "a registered add names the removal too: {registered}"
    );
    remove(root.as_path());
}
