//! Controls of the clean plain worktree's recorded removal:
//! the record written before the first deletion,
//! the next try that finishes a removal a kill cut short,
//! the files that arrive after the removal began and keep the worktree,
//! and the older half-removed worktree named but never finished unasked.

use super::*;
use super::super::worktree_removal_of_a_plain_worktree_resume::finish_recorded_plain_removals;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_holds_the_worktree::hold;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::registration_of;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_when_every_condition_holds::remove_with;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_operations::LinuxOperations;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::RemovePlan;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    age,
    remove,
};

/// A repository with one tracked file and an ignore rule,
/// and a clean plain linked worktree `topic`.
fn a_plain_worktree(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("tracked.txt"), b"tracked\n").expect("a tracked file");
    std::fs::write(repo.join(".gitignore"), b"ignored/\n").expect("an ignore rule");
    git(repo.as_path(), &["add", "--", "tracked.txt", ".gitignore"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=tracked"]);
    let worktree: PathBuf = root.join("topic");
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "topic",
            worktree.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    age(worktree.join("tracked.txt").as_path());
    age(worktree.join(".gitignore").as_path());
    git(worktree.as_path(), &["update-index", "--refresh"]);
    return (root, repo, worktree);
}

/// The request a plain removal of `worktree` in `repo` is made of.
fn request_of<'a>(
    context: &'a crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext,
    common: &'a Path,
    plan: &'a RemovePlan,
) -> RemoveRequest<'a> {
    return RemoveRequest {
        context,
        plan,
        common_dir: common,
        last_look: None,
        remote_fetch_is_no_reason: false,
    };
}

/// A plan for an unforced removal of `worktree`.
fn plan_of(worktree: &Path) -> RemovePlan {
    return RemovePlan {
        target: worktree.to_path_buf(),
        operand: worktree.as_os_str().to_os_string(),
        force: false,
    };
}

/// Write the cleaned-up record of a plain removal that began and was killed,
/// with no list newer than the tree.
fn begin_and_kill(
    repo: &Path,
    worktree: &Path,
) {
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let canonical: PathBuf = std::fs::canonicalize(worktree).expect("canonical worktree");
    let registration =
        registration_of(common.as_path(), canonical.as_path(), canonical.as_os_str())
            .expect("the worktree's registration");
    let held: Held = hold(canonical.as_path(), &registration).expect("the held worktree");
    record_clean(
        common.as_path(),
        &registration,
        &held,
        canonical.as_path(),
        Some("2147483646:0"),
    )
    .expect("the clean record");
}

#[test]
fn a_clean_plain_worktree_is_removed_and_its_registration_goes() {
    let (root, repo, worktree) = a_plain_worktree("plain-remove-clean");
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let canonical: PathBuf = std::fs::canonicalize(worktree.as_path()).expect("canonical");
    let plan: RemovePlan = plan_of(canonical.as_path());
    let outcome: RemoveOutcome = remove_with(
        &LinuxOperations,
        &request_of(&git_context(), common.as_path(), &plan),
    );
    assert_eq!(
        outcome,
        RemoveOutcome::RemovedFileByFile,
        "a clean plain worktree is removed"
    );
    assert!(!canonical.exists(), "the worktree folder is gone");
    assert!(
        !repo.join(".git/worktrees/topic").exists(),
        "its registration is gone"
    );
    remove(root.as_path());
}

#[test]
fn a_kill_after_the_record_is_finished_by_the_next_removal() {
    let (root, repo, worktree) = a_plain_worktree("plain-remove-resume");
    begin_and_kill(repo.as_path(), worktree.as_path());
    std::fs::remove_file(worktree.join("tracked.txt")).expect("a deletion the kill left");
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let canonical: PathBuf = std::fs::canonicalize(worktree.as_path()).expect("canonical");
    let plan: RemovePlan = plan_of(canonical.as_path());
    let outcome: RemoveOutcome = remove_with(
        &LinuxOperations,
        &request_of(&git_context(), common.as_path(), &plan),
    );
    assert_eq!(
        outcome,
        RemoveOutcome::RemovedFileByFile,
        "the next removal ends it: {outcome:?}"
    );
    assert!(!canonical.exists(), "the worktree folder is gone");
    assert!(
        !repo.join(".git/worktrees/topic").exists(),
        "its registration is gone"
    );
    remove(root.as_path());
}

#[test]
fn a_kill_after_the_record_and_before_any_deletion_is_finished_too() {
    let (root, repo, worktree) = a_plain_worktree("plain-remove-resume-before-deletion");
    begin_and_kill(repo.as_path(), worktree.as_path());
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let canonical: PathBuf = std::fs::canonicalize(worktree.as_path()).expect("canonical");
    let plan: RemovePlan = plan_of(canonical.as_path());
    let outcome: RemoveOutcome = remove_with(
        &LinuxOperations,
        &request_of(&git_context(), common.as_path(), &plan),
    );
    assert_eq!(
        outcome,
        RemoveOutcome::RemovedFileByFile,
        "the next removal ends it: {outcome:?}"
    );
    assert!(!canonical.exists(), "the worktree folder is gone");
    assert!(
        !repo.join(".git/worktrees/topic").exists(),
        "its registration is gone"
    );
    remove(root.as_path());
}

#[test]
fn an_edited_untracked_or_ignored_file_between_the_tries_keeps_the_worktree() {
    for (label, path, bytes) in [
        ("edited", "tracked.txt", b"mine\n".as_slice()),
        ("untracked", "notes.txt", b"mine\n".as_slice()),
        ("ignored", "ignored/precious.txt", b"precious\n".as_slice()),
    ] {
        let (root, repo, worktree) = a_plain_worktree(label);
        begin_and_kill(repo.as_path(), worktree.as_path());
        std::fs::remove_file(worktree.join("tracked.txt")).expect("a deletion the kill left");
        std::thread::sleep(std::time::Duration::from_millis(40));
        let placed: PathBuf = worktree.join(path);
        if let Some(parent) = placed.parent() {
            std::fs::create_dir_all(parent).expect("a folder");
        }
        std::fs::write(placed.as_path(), bytes).expect("the file between the tries");
        let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
        let canonical: PathBuf = std::fs::canonicalize(worktree.as_path()).expect("canonical");
        let plan: RemovePlan = plan_of(canonical.as_path());
        let outcome: RemoveOutcome = remove_with(
            &LinuxOperations,
            &request_of(&git_context(), common.as_path(), &plan),
        );
        assert!(
            matches!(outcome, RemoveOutcome::Refused(_)),
            "{label}: a newer file keeps it: {outcome:?}"
        );
        assert!(placed.exists(), "{label}: the file is still there");
        remove(root.as_path());
    }
}

#[test]
fn an_older_half_removed_plain_worktree_is_named_and_never_finished_unasked() {
    let (root, repo, worktree) = a_plain_worktree("plain-old-half-removed");
    std::fs::remove_file(worktree.join("tracked.txt")).expect("a deletion no record names");
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let canonical: PathBuf = std::fs::canonicalize(worktree.as_path()).expect("canonical");
    let plan: RemovePlan = plan_of(canonical.as_path());
    let outcome: RemoveOutcome = remove_with(
        &LinuxOperations,
        &request_of(&git_context(), common.as_path(), &plan),
    );
    let RemoveOutcome::Refused(report) = outcome else {
        panic!("an older half-removed worktree is refused, but it was {outcome:?}");
    };
    assert!(report.contains("half removed"), "{report}");
    assert!(
        report.contains("git worktree remove --force --"),
        "{report}"
    );
    assert!(canonical.exists(), "the worktree stays");
    assert!(
        repo.join(".git/worktrees/topic").exists(),
        "its registration stays"
    );
    remove(root.as_path());
}

#[test]
fn a_record_whose_folder_is_gone_finishes_its_registration_on_the_next_command() {
    let (root, repo, worktree) = a_plain_worktree("plain-finish-registration");
    begin_and_kill(repo.as_path(), worktree.as_path());
    std::fs::remove_dir_all(worktree.as_path()).expect("the folder gone as a kill leaves it");
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    finish_recorded_plain_removals(common.as_path());
    assert!(
        !repo.join(".git/worktrees/topic").exists(),
        "the registration the record named is finished"
    );
    remove(root.as_path());
}

/// A new worktree at the place of a finished one is judged by itself:
/// the record of the old removal names another registration and goes.
#[test]
fn a_new_worktree_at_the_same_place_is_no_leftover_of_the_old_removal() {
    let (root, repo, worktree) = a_plain_worktree("plain-same-place-again");
    begin_and_kill(repo.as_path(), worktree.as_path());
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let canonical: PathBuf = std::fs::canonicalize(worktree.as_path()).expect("canonical");
    let record: PathBuf = record_path(common.as_path(), canonical.as_path());
    std::fs::remove_dir_all(worktree.as_path()).expect("the folder gone as the removal leaves it");
    mark_destroyed(record.as_path());
    git(repo.as_path(), &["worktree", "prune", "--expire=now"]);
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            canonical.to_str().expect("a UTF-8 fixture path"),
            "topic",
        ],
    );
    // Files as young as the index are left to Git, so these are aged as the other controls age theirs.
    age(canonical.join("tracked.txt").as_path());
    age(canonical.join(".gitignore").as_path());
    git(canonical.as_path(), &["update-index", "--refresh"]);
    let plan: RemovePlan = plan_of(canonical.as_path());
    let outcome: RemoveOutcome = remove_with(
        &LinuxOperations,
        &request_of(&git_context(), common.as_path(), &plan),
    );
    assert_eq!(
        outcome,
        RemoveOutcome::RemovedFileByFile,
        "the new worktree goes like any clean one: {outcome:?}"
    );
    assert!(!record.exists(), "no record of either removal is left");
    remove(root.as_path());
}

/// A removal whose process still runs clears its registration itself,
/// so another command leaves both alone.
#[test]
fn a_removal_that_still_runs_is_finished_by_nobody_else() {
    let (root, repo, worktree) = a_plain_worktree("plain-owner-still-runs");
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let canonical: PathBuf = std::fs::canonicalize(worktree.as_path()).expect("canonical");
    let registration =
        registration_of(common.as_path(), canonical.as_path(), canonical.as_os_str())
            .expect("the worktree's registration");
    let held: Held = hold(canonical.as_path(), &registration).expect("the held worktree");
    let owner: String = format!(
        "{}:{}",
        std::process::id(),
        current_birth_identity().expect("this process's identity")
    );
    record_clean(
        common.as_path(),
        &registration,
        &held,
        canonical.as_path(),
        Some(owner.as_str()),
    )
    .expect("the clean record");
    std::fs::remove_dir_all(worktree.as_path()).expect("the folder the removal took");
    let record: PathBuf = record_path(common.as_path(), canonical.as_path());
    mark_destroyed(record.as_path());
    finish_recorded_plain_removals(common.as_path());
    assert!(
        repo.join(".git/worktrees/topic").exists(),
        "the registration stays for the removal that still runs"
    );
    assert!(record.exists(), "its record stays too");
    remove(root.as_path());
}
