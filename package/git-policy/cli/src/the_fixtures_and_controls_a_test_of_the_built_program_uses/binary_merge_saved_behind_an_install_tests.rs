//! What:
//!  A merge that meets another merge installing in the same worktree past its bound is saved on a side ref,
//!  exits 0 saying where it is,
//!  and the next command lands it on the head the other merge made.
//! Why:
//!  One merge installs in a worktree at a time;
//!  the merge that cannot install now keeps the rule that a merge never fails.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const first = pauseAtPhase('merge-intent'); const second = run(['merge','--no-ff','--message=test: merge two','two'], { CLI_GIT_TEST_ONLY_MERGE_INSTALL_CEILING_MS: '1200' });
//! expect(second.code).toBe(0); release(first); await wrapped(['status','--porcelain=v1']); expect(await writeTree(repo)).toEqual(await headTree(repo));
//! ```

use super::commit::{
    git_text,
    remove_settled,
    wrapped_commit,
};
use super::pull_isolation::diverged_with_remote;
use crate::support_running_a_command_and_reading_the_answer::git;
use super::merge_at_once_index::{
    INSTALL_CEILING_MILLIS,
    INSTALL_CEILING_VARIABLE,
    both_folders_are_present,
    finish_merge,
    installing_mark,
    spawn_to_logs,
    two_branches,
    wait_until_file,
};
use super::merge_isolation::records_in;
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_observation::{
    Observed,
    observe,
};
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::PHASE_SIGNAL_VARIABLE;
use std::path::PathBuf;
use std::process::{
    Child,
    Command,
};

/// What:
///  A merge that meets another merge installing in the same worktree past its bound is saved on a side ref,
///  exits 0 saying where it is,
///  and the next command merges the typed branch again on the head the other merge made.
/// Why:
///  One merge installs in a worktree at a time,
///  and the merge that cannot install now keeps the owner's rule that a merge never fails:
///  it exits 0 with its result kept,
///  and the next git command lands it on the branch as it stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const first = pauseAtPhase('merge-intent'); const second = run(['merge','--no-ff','--message=test: merge two','two'], { CLI_GIT_TEST_ONLY_MERGE_INSTALL_CEILING_MS: '1200' });
/// expect(second.code).toBe(0); expect(second.stderr).toContain('another merge is installing its result in this worktree');
/// release(first); await first; await wrapped(['status','--porcelain=v1']); expect(await writeTree(repo)).toEqual(await headTree(repo));
/// ```
#[test]
fn a_merge_saved_behind_an_install_lands_on_the_next_command() {
    let fixture: Fixture = fixture("merge-at-once-saved");
    let repo: PathBuf = two_branches(&fixture, "repo");
    let markers: PathBuf = fixture.root.join("markers");
    std::fs::create_dir(markers.as_path()).expect("the markers folder");
    let first_err: PathBuf = markers.join("first.stderr.log");
    let first_out: PathBuf = markers.join("first.stdout.log");
    let mut first: Command = wrapped_commit(
        &fixture,
        repo.as_path(),
        &["merge", "--no-ff", "--message=test: merge one", "one"],
    );
    let signal: String = format!("merge-intent:pause:{}", markers.display());
    first
        .env(PHASE_SIGNAL_VARIABLE, signal)
        .env("HOOK_TAG", "")
        .env("HOOK_MARKERS", "");
    let first_child: Child = spawn_to_logs(&mut first, first_out.as_path(), first_err.as_path());
    wait_until_file(
        markers.join("merge-intent.reached").as_path(),
        "the first merge's intent pause",
    );
    let mut second: Command = wrapped_commit(
        &fixture,
        repo.as_path(),
        &["merge", "--no-ff", "--message=test: merge two", "two"],
    );
    second.env(INSTALL_CEILING_VARIABLE, INSTALL_CEILING_MILLIS);
    let saved: Observed = observe(&mut second, b"");
    let said: String = String::from_utf8_lossy(saved.stderr.as_slice()).into_owned();
    assert_eq!(
        saved.code,
        Some(0),
        "the merge that cannot install exits 0: {said}"
    );
    assert!(
        said.contains("another merge is installing its result in this worktree"),
        "the line names the installing merge: {said}"
    );
    assert!(
        said.contains("saved on refs/cli-git/kept/"),
        "the line names the side ref: {said}"
    );
    assert!(
        said.contains("nothing of yours was changed"),
        "the line says nothing of the person's changed: {said}"
    );
    git(
        &fixture,
        repo.as_path(),
        &["config", "branch.main.remote", "."],
    );
    std::fs::write(markers.join("merge-intent.release"), b"").expect("the release");
    let _first_said: String = finish_merge(first_child, first_err.as_path(), "the first merge");
    let later: Observed = observe(
        &mut wrapped_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]),
        b"",
    );
    let later_said: String = String::from_utf8_lossy(later.stderr.as_slice()).into_owned();
    assert_eq!(
        later.code,
        Some(0),
        "the next command lands the saved merge: {later_said}"
    );
    let index_tree: String = git_text(&fixture, repo.as_path(), &["write-tree"])
        .trim()
        .to_owned();
    let head_tree: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD^{tree}"])
        .trim()
        .to_owned();
    assert_eq!(
        index_tree, head_tree,
        "the index equals the branch: {later_said}"
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["rev-list", "--merges", "--count", "HEAD"]
        )
        .trim(),
        "2",
        "both merges are in the branch"
    );
    both_folders_are_present(repo.as_path());
    assert!(
        !installing_mark(repo.as_path()).exists(),
        "the install mark is gone"
    );
    assert_eq!(
        records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path()
        ),
        Vec::<PathBuf>::new(),
        "no merge record is left"
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["for-each-ref", "--format=%(refname)", "refs/cli-git/kept"]
        ),
        "",
        "the side ref went when the merge landed"
    );
    remove_settled(&fixture);
}

/// What:
///  A pull saved behind an installing merge lands on the next command,
///  and its line names the pulled commit rather than a typed branch.
/// Why:
///  A pull has no typed branch name,
///  and its saved record must keep the commit that was fetched
///  and land the merge after the installing merge.
#[test]
fn a_pull_saved_behind_an_install_lands_and_names_the_pulled_commit() {
    let fixture: Fixture = fixture("pull-behind-install");
    let repo: PathBuf = diverged_with_remote(&fixture);
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "side"],
    );
    std::fs::write(repo.join("side.txt"), b"side\n").expect("side.txt");
    git(&fixture, repo.as_path(), &["add", "--", "side.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=side"],
    );
    git(&fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    let pulled_short: String = git_text(
        &fixture,
        repo.as_path(),
        &["rev-parse", "--short", "feature"],
    )
    .trim()
    .to_owned();
    let markers: PathBuf = fixture.root.join("markers-pull-install");
    std::fs::create_dir(markers.as_path()).expect("the markers folder");
    let first_err: PathBuf = markers.join("first.stderr.log");
    let first_out: PathBuf = markers.join("first.stdout.log");
    let mut first: Command = wrapped_commit(
        &fixture,
        repo.as_path(),
        &["merge", "--no-ff", "--message=test: merge side", "side"],
    );
    first.env(
        PHASE_SIGNAL_VARIABLE,
        format!("merge-intent:pause:{}", markers.display()),
    );
    let first_child: Child = spawn_to_logs(&mut first, first_out.as_path(), first_err.as_path());
    wait_until_file(
        markers.join("merge-intent.reached").as_path(),
        "the first merge's intent pause",
    );
    let mut pull: Command = wrapped_commit(
        &fixture,
        repo.as_path(),
        &["pull", "--no-rebase", "--no-edit"],
    );
    pull.env(INSTALL_CEILING_VARIABLE, INSTALL_CEILING_MILLIS);
    let saved: Observed = observe(&mut pull, b"");
    let said: String = String::from_utf8_lossy(saved.stderr.as_slice()).into_owned();
    assert_eq!(
        saved.code,
        Some(0),
        "the pull that cannot install exits 0: {said}"
    );
    assert!(
        said.contains("another merge is installing its result in this worktree"),
        "the line names the installing merge: {said}"
    );
    assert!(
        said.contains("saved on refs/cli-git/kept/"),
        "the line names the pull's side ref: {said}"
    );
    git(
        &fixture,
        repo.as_path(),
        &["config", "branch.main.remote", "."],
    );
    std::fs::write(markers.join("merge-intent.release"), b"").expect("the release");
    let _first_said: String = finish_merge(first_child, first_err.as_path(), "the first merge");
    let later: Observed = observe(
        &mut wrapped_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]),
        b"",
    );
    let later_said: String = String::from_utf8_lossy(later.stderr.as_slice()).into_owned();
    assert_eq!(
        later.code,
        Some(0),
        "the next command lands the saved pull: {later_said}"
    );
    assert!(
        later_said.contains(&format!("the pulled commit {pulled_short}")),
        "the line names the pulled commit: {later_said}"
    );
    assert!(
        !later_said.contains("the typed branch"),
        "a pull names no typed branch: {later_said}"
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["rev-list", "--merges", "--count", "HEAD"]
        )
        .trim(),
        "2",
        "the installing merge and the pulled merge are both in the branch: {later_said}"
    );
    assert_eq!(
        std::fs::read_to_string(repo.join("f.txt")).expect("f.txt"),
        "f.txt feature\n",
        "the pulled branch's file is in the checkout"
    );
    assert!(
        repo.join("side.txt").exists(),
        "the installing merge's file is in the checkout"
    );
    remove_settled(&fixture);
}
