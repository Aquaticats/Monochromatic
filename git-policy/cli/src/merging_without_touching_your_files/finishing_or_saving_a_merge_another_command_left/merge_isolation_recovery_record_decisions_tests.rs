//! What:
//!  The decision recovery makes for each state a record can be in:
//!  a merge that never began,
//!  one whose owner still runs,
//!  one that landed,
//!  one whose branch moved before or after the checkout changed,
//!  one killed after the checkout update or before the index,
//!  a foreign or unrelated edit,
//!  a detached `HEAD`,
//!  the merge's own failure,
//!  and the starts a completion makes.
//! Why:
//!  The action is what the command does next,
//!  so every state a killed merge leaves is named here with the action it earns.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(outcomes[0].action).toBe('discarded'); expect(exists(record)).toBe(false);
//! ```

use super::super::*;
use super::fixtures::{
    World,
    dead_owner,
    deferred_record_of,
    place,
    record_of,
    world,
};
use super::readings::{
    snapshot,
    the_action_for,
};
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::{
    intent_path,
    parse_merge_intent,
};
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_place::RecoveryPlace;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::MergeRecoveryAction;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::MergeRecoveryOutcome;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::{
    TransactionOwner,
    current_transaction_owner,
};
use std::path::PathBuf;

use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_records::{
    merge_intents_to_recover,
    recover_interrupted_merges,
};
/// A merge killed before it touched anything is discarded,
/// and the checkout is as it was.
#[test]
fn a_merge_that_never_began_is_discarded() {
    let world: World = world("merge-recovery-never-began");
    std::fs::write(
        world.repo.join("u.txt"),
        b"u.txt staged by another session\n",
    )
    .expect("file");
    git(world.repo.as_path(), &["add", "--", "u.txt"]);
    let before = snapshot(&world);
    let record: PathBuf = record_of(
        &world,
        dead_owner("11111111-0000-4000-8000-000000000001"),
        Some("refs/heads/main"),
    );
    let outcomes =
        recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut Vec::new())
            .expect("recovery");
    assert_eq!(
        outcomes,
        vec![MergeRecoveryOutcome {
            record: record.clone(),
            action: MergeRecoveryAction::Discarded,
            target_ref: Some(String::from("refs/heads/main")),
            old_oid: world.old_oid.clone(),
            new_oid: world.new_oid.clone(),
            side_ref: None,
            carried: false,
        }]
    );
    assert!(!record.exists());
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        world.old_oid
    );
    assert_eq!(snapshot(&world), before);
    remove(world.parent.as_path());
}

/// A record whose owner still runs is left alone and is not a reason to take the landing lock.
#[test]
fn a_live_owners_record_is_left_alone() {
    let world: World = world("merge-recovery-live");
    let live: TransactionOwner = current_transaction_owner(
        "22222222-0000-4000-8000-000000000002",
        "2026-10-29T00:00:00.000Z",
    )
    .expect("owner");
    let record: PathBuf = record_of(&world, live, Some("refs/heads/main"));
    assert!(!merge_intents_to_recover(world.git_dir.as_path()).expect("scan"));
    let outcomes =
        recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut Vec::new())
            .expect("recovery");
    assert_eq!(outcomes[0].action, MergeRecoveryAction::OwnerActive);
    assert!(record.exists());
    remove(world.parent.as_path());
}

/// A dead owner's record,
/// a malformed record and no record are told apart without a lock or a process.
#[test]
fn only_dead_or_unreadable_records_need_recovery() {
    let world: World = world("merge-recovery-scan");
    assert!(!merge_intents_to_recover(world.git_dir.as_path()).expect("no directory"));
    let record: PathBuf = record_of(
        &world,
        dead_owner("33333333-0000-4000-8000-000000000003"),
        None,
    );
    assert!(merge_intents_to_recover(world.git_dir.as_path()).expect("dead owner"));
    std::fs::write(record.as_path(), b"{").expect("damage");
    assert!(merge_intents_to_recover(world.git_dir.as_path()).expect("malformed"));
    let error =
        recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut Vec::new())
            .expect_err("fails closed");
    assert!(
        error.0.contains("malformed") && error.0.contains(record.to_string_lossy().as_ref()),
        "{error}"
    );
    assert!(record.exists(), "a record that cannot be read is kept");
    remove(world.parent.as_path());
}

/// A branch that already names the merge needs only the record removed.
/// The same record that names a side ref needs only that too:
/// a record a power loss brought back after the removal was not flushed is this state,
/// and the next command must settle it as quietly as the command that ended the merge.
#[test]
fn a_landed_merge_only_loses_its_record() {
    let landed: World = world("merge-recovery-landed");
    git(
        landed.repo.as_path(),
        &["merge", "--ff-only", "--quiet", landed.new_oid.as_str()],
    );
    let record: PathBuf = record_of(
        &landed,
        dead_owner("44444444-0000-4000-8000-000000000004"),
        Some("refs/heads/main"),
    );
    let outcomes =
        recover_interrupted_merges(&place(&landed), landed.git_dir.as_path(), &mut Vec::new())
            .expect("recovery");
    assert_eq!(outcomes[0].action, MergeRecoveryAction::AlreadyLanded);
    assert!(!record.exists());
    assert_eq!(
        git_text(landed.repo.as_path(), &["status", "--porcelain=v1"]),
        ""
    );
    remove(landed.parent.as_path());

    let saved: World = world("merge-recovery-landed-sided");
    git(
        saved.repo.as_path(),
        &["merge", "--ff-only", "--quiet", saved.new_oid.as_str()],
    );
    let side_ref: &str = "refs/cli-git/kept/2";
    let side_record: PathBuf =
        deferred_record_of(&saved, "44444444-0000-4000-8000-000000000044", side_ref);
    let saved_outcomes =
        recover_interrupted_merges(&place(&saved), saved.git_dir.as_path(), &mut Vec::new())
            .expect("recovery");
    assert_eq!(
        the_action_for(&saved_outcomes, side_record.as_path()),
        Some(MergeRecoveryAction::AlreadyLanded)
    );
    assert!(!side_record.exists(), "the record is gone");
    assert_eq!(
        git_text(
            saved.repo.as_path(),
            &["for-each-ref", "--format=%(refname)", side_ref]
        ),
        "",
        "the side ref of a landed merge is removed with its record"
    );
    assert_eq!(
        git_text(saved.repo.as_path(), &["rev-parse", "main"]),
        saved.new_oid,
        "the branch still names the merge"
    );
    assert_eq!(
        git_text(saved.repo.as_path(), &["status", "--porcelain=v1"]),
        ""
    );
    remove(saved.parent.as_path());
}

/// A branch that moved to something else before the merge touched the checkout:
/// nothing to put back,
/// the record goes,
/// and the merge can be computed again on the moved head.
#[test]
fn a_branch_that_moved_before_the_checkout_changed_only_loses_its_record() {
    let world: World = world("merge-recovery-moved");
    std::fs::write(world.repo.join("h.txt"), b"h.txt again\n").expect("file");
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--all", "--message=elsewhere"],
    );
    let moved: String = git_text(world.repo.as_path(), &["rev-parse", "main"]);
    let record: PathBuf = record_of(
        &world,
        dead_owner("55555555-0000-4000-8000-000000000005"),
        Some("refs/heads/main"),
    );
    let outcomes =
        recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut Vec::new())
            .expect("recovery");
    assert_eq!(outcomes[0].action, MergeRecoveryAction::BranchMoved);
    assert!(!record.exists());
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        moved
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["status", "--porcelain=v1"]),
        ""
    );
    remove(world.parent.as_path());
}

/// The branch moved after Git installed the merge's paths (the fast-forward lost the race for the branch between its
/// checkout and its ref update):
/// the paths go back to what the moved head holds,
/// so the checkout matches the head,
/// another session's staged entry is untouched,
/// and nothing of the merge is left half applied.
#[test]
fn a_branch_that_moved_after_the_install_puts_the_merged_paths_back() {
    let world: World = world("merge-recovery-moved-after-install");
    std::fs::write(
        world.repo.join("u.txt"),
        b"u.txt staged by another session\n",
    )
    .expect("file");
    git(world.repo.as_path(), &["add", "--", "u.txt"]);
    let staged_entry: String = git_text(
        world.repo.as_path(),
        &["ls-files", "--stage", "--", "u.txt"],
    );
    // The winner: a commit on top of the old head that adds a file the merge does not touch, checked out.
    std::fs::write(world.repo.join("z.txt"), b"committed meanwhile\n").expect("file");
    git(world.repo.as_path(), &["add", "--", "z.txt"]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=meanwhile", "--", "z.txt"],
    );
    let moved: String = git_text(world.repo.as_path(), &["rev-parse", "main"]);
    // The loser: Git's two-way update from the old head to the merge, whose ref update then failed.
    git(
        world.repo.as_path(),
        &[
            "read-tree",
            "-m",
            "-u",
            world.old_oid.as_str(),
            world.new_oid.as_str(),
        ],
    );
    assert!(
        world.repo.join("dir/new.txt").exists(),
        "the merge was installed"
    );
    let record: PathBuf = record_of(
        &world,
        dead_owner("77777777-0000-4000-8000-000000000007"),
        Some("refs/heads/main"),
    );
    crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_install_marker::mark_install_started(record.as_path()).expect("the install marker stands");
    let outcomes =
        recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut Vec::new())
            .expect("recovery");
    assert_eq!(outcomes[0].action, MergeRecoveryAction::BranchMoved);
    assert!(!record.exists());
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        moved,
        "the branch is the winner's"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["status", "--porcelain=v1"]),
        "M  u.txt",
        "only the other session's work differs from the head"
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["ls-files", "--stage", "--", "u.txt"]
        ),
        staged_entry
    );
    assert!(
        !world.repo.join("dir").exists() && world.repo.join("gone.txt").exists(),
        "the merge's changes are put back"
    );
    assert_eq!(
        std::fs::read(world.repo.join("f.txt")).expect("file"),
        b"f.txt base\n"
    );
    assert!(world.repo.join("z.txt").exists(), "the winner's file stays");
    remove(world.parent.as_path());
}

/// Git updated the worktree and the index and died before it moved the branch:
/// recovery moves the branch,
/// and another session's staged entry is exactly as it was.
#[test]
fn a_merge_killed_after_the_checkout_update_is_completed() {
    let world: World = world("merge-recovery-after-checkout");
    std::fs::write(
        world.repo.join("u.txt"),
        b"u.txt staged by another session\n",
    )
    .expect("file");
    git(world.repo.as_path(), &["add", "--", "u.txt"]);
    let staged_entry: String = git_text(
        world.repo.as_path(),
        &["ls-files", "--stage", "--", "u.txt"],
    );
    git(
        world.repo.as_path(),
        &[
            "read-tree",
            "-m",
            "-u",
            world.old_oid.as_str(),
            world.new_oid.as_str(),
        ],
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        world.old_oid
    );
    let record: PathBuf = record_of(
        &world,
        dead_owner("66666666-0000-4000-8000-000000000006"),
        Some("refs/heads/main"),
    );
    let outcomes =
        recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut Vec::new())
            .expect("recovery");
    assert_eq!(outcomes[0].action, MergeRecoveryAction::Completed);
    assert!(!record.exists());
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        world.new_oid
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["status", "--porcelain=v1"]),
        "M  u.txt"
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["ls-files", "--stage", "--", "u.txt"]
        ),
        staged_entry
    );
    assert!(!world.repo.join("gone.txt").exists());
    assert_eq!(
        std::fs::read(world.repo.join("dir/new.txt")).expect("added file"),
        b"new\n"
    );
    remove(world.parent.as_path());
}

/// Git wrote some files and died before it wrote the index:
/// recovery finishes the files and the index.
#[test]
fn a_merge_killed_between_the_worktree_and_the_index_is_completed() {
    let world: World = world("merge-recovery-before-index");
    std::fs::write(world.repo.join("f.txt"), b"f.txt feature\n").expect("the file Git wrote");
    std::fs::remove_file(world.repo.join("gone.txt")).expect("the file Git removed");
    let record: PathBuf = record_of(
        &world,
        dead_owner("77777777-0000-4000-8000-000000000007"),
        Some("refs/heads/main"),
    );
    let outcomes =
        recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut Vec::new())
            .expect("recovery");
    assert_eq!(outcomes[0].action, MergeRecoveryAction::Completed);
    assert!(!record.exists());
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        world.new_oid
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["status", "--porcelain=v1", "--untracked-files=all"]
        ),
        ""
    );
    assert_eq!(
        std::fs::read(world.repo.join("dir/new.txt")).expect("added file"),
        b"new\n"
    );
    remove(world.parent.as_path());
}

/// A path that holds neither its old nor its merged content belongs to someone else:
/// nothing is changed.
#[test]
fn a_foreign_edit_stops_the_completion() {
    let world: World = world("merge-recovery-foreign");
    git(
        world.repo.as_path(),
        &[
            "read-tree",
            "-m",
            "-u",
            world.old_oid.as_str(),
            world.new_oid.as_str(),
        ],
    );
    std::fs::write(world.repo.join("f.txt"), b"someone else's edit\n").expect("foreign edit");
    let record: PathBuf = record_of(
        &world,
        dead_owner("88888888-0000-4000-8000-000000000008"),
        Some("refs/heads/main"),
    );
    let error =
        recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut Vec::new())
            .expect_err("fails closed");
    assert!(
        error.0.contains("f.txt") && error.0.contains("Nothing was changed"),
        "{error}"
    );
    assert!(record.exists());
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        world.old_oid
    );
    assert_eq!(
        std::fs::read(world.repo.join("f.txt")).expect("file"),
        b"someone else's edit\n"
    );
    remove(world.parent.as_path());
}

/// A change made by someone else before the merge began is not evidence that it began.
#[test]
fn an_unrelated_edit_does_not_make_a_merge_that_never_began_complete() {
    let world: World = world("merge-recovery-edit-only");
    std::fs::write(
        world.repo.join("f.txt"),
        b"an edit made while the merge was dead\n",
    )
    .expect("edit");
    let record: PathBuf = record_of(
        &world,
        dead_owner("99999999-0000-4000-8000-000000000009"),
        Some("refs/heads/main"),
    );
    let outcomes =
        recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut Vec::new())
            .expect("recovery");
    assert_eq!(outcomes[0].action, MergeRecoveryAction::Discarded);
    assert!(!record.exists());
    assert_eq!(
        std::fs::read(world.repo.join("f.txt")).expect("file"),
        b"an edit made while the merge was dead\n"
    );
    remove(world.parent.as_path());
}

/// Another session's staged change to a path the merge changes is not evidence that the merge began.
#[test]
fn a_staged_change_of_a_merged_path_is_not_a_started_merge() {
    let world: World = world("merge-recovery-staged-same-path");
    std::fs::write(
        world.repo.join("f.txt"),
        b"f.txt staged by another session\n",
    )
    .expect("file");
    git(world.repo.as_path(), &["add", "--", "f.txt"]);
    let before = snapshot(&world);
    let record: PathBuf = record_of(
        &world,
        dead_owner("cccccccc-0000-4000-8000-00000000000c"),
        Some("refs/heads/main"),
    );
    let outcomes =
        recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut Vec::new())
            .expect("recovery");
    assert_eq!(outcomes[0].action, MergeRecoveryAction::Discarded);
    assert!(!record.exists());
    assert_eq!(snapshot(&world), before);
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        world.old_oid
    );
    remove(world.parent.as_path());
}

/// A detached `HEAD` moves by `--no-deref`.
#[test]
fn a_detached_head_is_completed_too() {
    let world: World = world("merge-recovery-detached");
    git(
        world.repo.as_path(),
        &["switch", "--quiet", "--detach", "HEAD"],
    );
    git(
        world.repo.as_path(),
        &[
            "read-tree",
            "-m",
            "-u",
            world.old_oid.as_str(),
            world.new_oid.as_str(),
        ],
    );
    let record: PathBuf = record_of(
        &world,
        dead_owner("aaaaaaaa-0000-4000-8000-00000000000a"),
        None,
    );
    let outcomes =
        recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut Vec::new())
            .expect("recovery");
    assert_eq!(outcomes[0].action, MergeRecoveryAction::Completed);
    assert!(!record.exists());
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "HEAD"]),
        world.new_oid
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        world.old_oid
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["status", "--porcelain=v1"]),
        ""
    );
    remove(world.parent.as_path());
}

/// The merge's own process settles a failure the same way,
/// whatever its owner.
#[test]
fn a_failed_merge_settles_without_a_liveness_check() {
    let world: World = world("merge-recovery-settle");
    let live: TransactionOwner = current_transaction_owner(
        "bbbbbbbb-0000-4000-8000-00000000000b",
        "2026-10-29T00:00:00.000Z",
    )
    .expect("owner");
    let record: PathBuf = record_of(&world, live.clone(), Some("refs/heads/main"));
    let intent: MergeIntent =
        parse_merge_intent(std::fs::read(record.as_path()).expect("read").as_slice())
            .expect("intent");
    assert_eq!(
        intent_path(world.git_dir.as_path(), live.transaction_id.as_str()),
        record
    );
    let action = settle_failed_merge(&place(&world), record.as_path(), &intent, &mut Vec::new())
        .expect("settled");
    assert_eq!(action, MergeRecoveryAction::Discarded);
    assert!(!record.exists());
    remove(world.parent.as_path());
}

/// What:
///  The starts a recovery makes while it completes a merge that wrote only some of its files.
/// Why:
///   The owner's rule is that no Git start of the wrapper gets `--quiet` or `-q`.
/// The recovery's `checkout-index` is the one
///  that carried it (Git 2.56.0 `builtin/checkout-index.c` gates only the message on it,
/// and the exit status is 1 for a path that is not in the index with or without it);
/// the control looks at the start that checks out the files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recoverInterruptedMerges(place(recordingGit)); expect(startsOf('checkout-index')).toHaveLength(1); expect(quietStarts()).toEqual([]);
/// ```
#[test]
fn the_recovery_checks_files_out_without_quiet() {
    let world: World = world("merge-recovery-no-quiet");
    std::fs::write(world.repo.join("f.txt"), b"f.txt feature\n").expect("the file Git wrote");
    std::fs::remove_file(world.repo.join("gone.txt")).expect("the file Git removed");
    let _record: PathBuf = record_of(
        &world,
        dead_owner("88888888-0000-4000-8000-000000000008"),
        Some("refs/heads/main"),
    );
    let (mut recording, log) =
        crate::the_real_git_and_the_stand_ins_a_control_starts::recording_git::recording_context(
            world.parent.as_path(),
        );
    // The checkout and the index update hand their paths on standard input, which a request makes in the common directory.
    recording.common_dir = Some(world.git_dir.clone());
    let recording_place: RecoveryPlace = RecoveryPlace {
        git: recording,
        cwd: world.repo.clone(),
        common_dir: world.git_dir.clone(),
        git_dir: world.git_dir.clone(),
    };
    let outcomes =
        recover_interrupted_merges(&recording_place, world.git_dir.as_path(), &mut Vec::new())
            .expect("recovery");
    assert_eq!(outcomes[0].action, MergeRecoveryAction::Completed);
    let checkouts: Vec<String> =
        crate::the_real_git_and_the_stand_ins_a_control_starts::recording_git::recorded_starts(
            log.as_path(),
        )
        .into_iter()
        .filter(|start| {
            return start.contains("checkout-index");
        })
        .collect();
    assert_eq!(
        checkouts.len(),
        1,
        "one start checks the files out: {checkouts:?}"
    );
    assert_eq!(
        crate::the_real_git_and_the_stand_ins_a_control_starts::recording_git::quiet_starts(
            log.as_path()
        ),
        Vec::<String>::new(),
        "no start carries --quiet or -q"
    );
    remove(world.parent.as_path());
}
