//! Controls for the awaited Git questions a restart decides an open batch with:
//! they decide what the synchronous questions decide,
//! for a branch at the old value,
//! at the new one,
//! past it,
//! gone and elsewhere,
//! and a Git that gives no answer decides nothing on either face.

/// The awaited decision of an open batch lives beside the synchronous one,
/// in the file the restart's branch questions are kept in.
use super::branch_questions::decision_for_awaiting;
use super::*;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_text,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_context,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  An intent of one batch that names `repository` and `reference`,
///  the branch value before the batch and the commit it landed.
/// Why:
///  The decision reads four fields of an intent,
/// and a control makes them itself so it needs no journal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const intent = { seq: 1, repository, commonDir: join(repository, '.git'), reference: 'refs/heads/main', old, new, ids: [], commits: [], paths: [], derived: false, cleanup: null, index: join(repository, '.git/index'), gitDir: join(repository, '.git') };
/// ```
fn an_intent(
    repository: &Path,
    reference: &str,
    old: &str,
    new: &str,
) -> Intent {
    let common: PathBuf = repository.join(".git");
    return Intent {
        seq: 1,
        repository: repository.to_path_buf(),
        common_dir: common.clone(),
        reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text(reference),
        old: old.to_string(),
        new: new.to_string(),
        ids: Vec::new(),
        commits: Vec::new(),
        holders: Vec::new(),
        paths: Vec::new(),
        derived: false,
        cleanup: None,
        index: common.join("index"),
        git_dir: common,
        transports: Vec::new(),
        staging_index: None,
        captures: Vec::new(),
        corrections: Vec::new(),
    };
}

/// The decision one intent gets through both faces.
fn both_decisions(
    git: &GitContext,
    intent: &Intent,
) -> (Option<Recovery>, Option<Recovery>) {
    let synchronous: Option<Recovery> = decision_for(git, intent);
    let awaited: Option<Recovery> =
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(decision_for_awaiting(git, intent))
            .expect("the runtime");
    return (synchronous, awaited);
}

/// What:
///  Both faces decide one open batch the same way,
///  and the awaited face decides it inside the runtime,
/// where the synchronous face cannot start Git at all.
/// Why:
///  The decision is the difference between finishing a batch whose commit landed and dropping one that never did,
/// so a face that decided differently would forget a record of a commit the person made or keep
///  one that will never land.
/// Every arm is here:
/// the branch at the new commit,
/// the branch past it,
/// at the old one,
/// gone,
/// and moved elsewhere,
/// because only the first two are decided by the same answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.deepEqual(...bothDecisions(git, intent)); assert.equal(awaited, 'finish');
/// ```
#[test]
fn the_awaited_decision_is_the_one_the_synchronous_face_makes() {
    let root: PathBuf = fixture("finish-awaiting-decision");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let context: GitContext = git_context();
    let old: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    let tree: String = git_text(repo.as_path(), &["rev-parse", "HEAD^{tree}"]);
    let new: String = git_text(
        repo.as_path(),
        &["commit-tree", "-m", "the batch", tree.as_str()],
    );
    let past: String = git_text(
        repo.as_path(),
        &[
            "commit-tree",
            "-p",
            new.as_str(),
            "-m",
            "after the batch",
            tree.as_str(),
        ],
    );
    let elsewhere: String = git_text(
        repo.as_path(),
        &["commit-tree", "-m", "elsewhere", tree.as_str()],
    );
    let intent: Intent = an_intent(
        repo.as_path(),
        "refs/heads/main",
        old.as_str(),
        new.as_str(),
    );
    git(
        repo.as_path(),
        &["update-ref", "refs/heads/main", new.as_str()],
    );
    assert_eq!(
        both_decisions(&context, &intent).0,
        Some(Recovery::Finish),
        "a branch at the batch's commit holds the batch"
    );
    assert_eq!(
        both_decisions(&context, &intent),
        (Some(Recovery::Finish), Some(Recovery::Finish)),
        "both faces finish a batch the branch shows"
    );
    git(
        repo.as_path(),
        &["update-ref", "refs/heads/main", past.as_str()],
    );
    assert_eq!(
        both_decisions(&context, &intent),
        (Some(Recovery::Finish), Some(Recovery::Finish)),
        "both faces finish a batch a later commit sits on top of"
    );
    git(
        repo.as_path(),
        &["update-ref", "refs/heads/main", old.as_str()],
    );
    assert_eq!(
        both_decisions(&context, &intent),
        (Some(Recovery::Drop), Some(Recovery::Drop)),
        "both faces drop a batch the branch never moved for"
    );
    git(
        repo.as_path(),
        &["update-ref", "refs/heads/main", elsewhere.as_str()],
    );
    assert_eq!(
        both_decisions(&context, &intent),
        (Some(Recovery::Drop), Some(Recovery::Drop)),
        "both faces drop a batch the branch moved away from"
    );
    git(repo.as_path(), &["update-ref", "-d", "refs/heads/main"]);
    assert_eq!(
        both_decisions(&context, &intent),
        (Some(Recovery::Drop), Some(Recovery::Drop)),
        "both faces drop a batch whose branch is gone"
    );
    remove(root.as_path());
}

/// What:
///  A Git that gives no answer decides nothing through either face.
/// Why:
///  The owner's rule is "never discard user data",
/// and a batch is dropped on an answer that the branch never moved:
/// a Git that could not be started has said nothing,
/// so both faces answer nothing and the intent is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const blind = { ...gitContext, realGit: '/nonexistent/git' }; assert.deepEqual(...bothDecisions(blind, intent), [undefined, undefined]);
/// ```
#[test]
fn a_git_that_gives_no_answer_decides_nothing_through_either_face() {
    let root: PathBuf = fixture("finish-awaiting-no-answer");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let mut context: GitContext = git_context();
    context.real_git = PathBuf::from("/nonexistent-git-for-a-control");
    let old: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    let new: String = git_text(
        repo.as_path(),
        &["commit-tree", "-m", "the batch", "HEAD^{tree}"],
    );
    let intent: Intent = an_intent(
        repo.as_path(),
        "refs/heads/main",
        old.as_str(),
        new.as_str(),
    );
    assert_eq!(
        both_decisions(&context, &intent),
        (None, None),
        "a Git that cannot be asked leaves the batch open on both faces"
    );
    remove(root.as_path());
}

/// What:
///  A live branch-moving Git child keeps an open batch held when its wait ends,
///  and once the child is gone the branch is read again and the batch is decided;
///  no file is left in the Git directory by either decision.
/// Why:
///  A killed service's `git update-ref` child can outlive it and move the branch after a recovery dropped the batch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = spawnGitNamedUpdateRef(repo); assert.equal(decisionFor(git, intent), 'hold'); stop(child); assert.equal(decisionFor(git, intent), 'drop'); assert.deepEqual(gitEntries(repo), before);
/// ```
#[test]
fn a_live_branch_move_child_holds_the_batch_and_no_file_is_left_in_git() {
    let root: PathBuf = fixture("finish-branch-move-child");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let context: GitContext = git_context();
    let old: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    let tree: String = git_text(repo.as_path(), &["rev-parse", "HEAD^{tree}"]);
    let new: String = git_text(
        repo.as_path(),
        &["commit-tree", "-m", "the batch", tree.as_str()],
    );
    let intent: Intent = an_intent(
        repo.as_path(),
        "refs/heads/main",
        old.as_str(),
        new.as_str(),
    );
    let before: Vec<std::ffi::OsString> = git_entries(repo.as_path());
    let executable: PathBuf = root.join("git");
    std::fs::copy("/bin/sh", &executable).expect("a copy named git");
    let mut command: std::process::Command = std::process::Command::new(&executable);
    command
        .args([
            "-c",
            "read _",
            "-C",
            repo.to_str().expect("the repository path"),
            "update-ref",
            "--stdin",
        ])
        .current_dir(repo.as_path())
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    let child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command)
        .expect("the branch moving child");
    drop(command);
    let pid: i64 = i64::from(child.id());
    let deadline: std::time::Instant =
        std::time::Instant::now() + std::time::Duration::from_secs(2);
    assert_eq!(
        crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_git_writer_look::branch_move_child_in_repository(intent.git_dir.as_path(), deadline),
        Some(pid),
        "the child in this repository is found"
    );
    assert!(
        !crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_git_writer_look::wait_for_process_to_end(pid, std::time::Instant::now()),
        "a running child has not ended"
    );
    let saved: Option<std::time::Duration> = crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::how_long_a_git_step_is_waited_for::REFERENCE_LOCK_WAIT_FOR_THIS_THREAD.with(|cell| return cell.replace(Some(std::time::Duration::from_millis(80))));
    assert_eq!(
        decision_for(&context, &intent),
        Some(Recovery::Hold),
        "a child still running at the bound keeps the batch held"
    );
    let mut running = child;
    let _killed = running.kill();
    let _reaped = monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(
        running,
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND,
    )
    .expect("the child is reaped");
    assert!(
        crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_git_writer_look::wait_for_process_to_end(pid, std::time::Instant::now()),
        "the ended child is no longer waited for"
    );
    assert_eq!(
        decision_for(&context, &intent),
        Some(Recovery::Drop),
        "with the child gone the branch never moved"
    );
    let ended: std::time::Instant = std::time::Instant::now();
    assert_eq!(
        decision_for(&context, &intent),
        Some(Recovery::Drop),
        "with no child the batch is decided at once"
    );
    assert!(
        ended.elapsed() < std::time::Duration::from_secs(1),
        "no child is not waited for"
    );
    crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::how_long_a_git_step_is_waited_for::REFERENCE_LOCK_WAIT_FOR_THIS_THREAD.with(|cell| cell.set(saved));
    assert_eq!(
        git_entries(repo.as_path()),
        before,
        "neither decision leaves a file in the Git directory"
    );
    remove(root.as_path());
}

/// The sorted names directly in a repository's Git directory.
fn git_entries(repo: &Path) -> Vec<std::ffi::OsString> {
    let mut names: Vec<std::ffi::OsString> = std::fs::read_dir(repo.join(".git"))
        .expect("the Git directory")
        .flatten()
        .map(|entry| return entry.file_name())
        .collect();
    names.sort();
    return names;
}
