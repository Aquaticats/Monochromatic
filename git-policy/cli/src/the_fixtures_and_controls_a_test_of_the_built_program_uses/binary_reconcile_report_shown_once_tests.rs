//! What:
//!  The report a reconcile owes the person when it published a merge but could not move the local branch,
//! or moved it beside uncommitted work.
//! Why:
//!  `SPEC.md` "Reconcile and bounds" says the report names the reason,
//! with the overlapping paths,
//! and that the note names `git merge --ff-only <remote>/<branch>`.
//! The push runs in the service after the commit command returned,
//! so the words have to reach the person through a record the next command shows,
//! once.
//! Everything here is real:
//! a bare remote,
//! a second clone that advances it,
//! a real service,
//! and the built wrapper.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await otherCloneAdvances(); await commitThroughService(); expect(await status()).toContain('git merge --ff-only -- origin/main');
//! ```

use super::commit::remove_settled;
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::{
    Fixture,
    FixtureService,
};
use crate::support_fixture_service_start::start_fixture_service;
use crate::support_observation::Observed;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_direct,
    run_wrapped,
};
use git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    DONE,
    FAILED,
    RECOVERING,
};
/// The crate's command wait that keeps a ceiling.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use git_policy_cli::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_record_text::notice_directory;
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};
use std::time::{
    Duration,
    Instant,
};

/// The longest a control waits for anything.
const PATIENCE: Duration = Duration::from_secs(90);

/// What:
///  The bound one commit of these controls runs under,
///  read as a span from the text its own command line states.
/// Why:
///  `COMMIT_BOUND_SECONDS` is this target's own bound for one commit under host load (`binary_commit_tests.rs`),
///  and the command line `wrapped_commit` builds carries exactly that `timeout`,
///  so the control's wait names that same bound rather than a number of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aCommitCeiling(): number { return Number(COMMIT_BOUND_SECONDS) * 1000; }   // throws when it is no number
/// ```
fn a_commit_ceiling() -> Duration {
    // What: the bound as a count of seconds, parsed from the text the command line takes.
    // Why:  a text and a span are not one type, and this is the one place the conversion happens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = Number(COMMIT_BOUND_SECONDS);
    // ```
    let seconds: u64 = super::commit::COMMIT_BOUND_SECONDS
        .parse()
        .expect("the commit bound is a count of seconds");
    // What: the span those seconds name.
    // Why:  the wait below takes a span.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return seconds * 1000;
    // ```
    return Duration::from_secs(seconds);
}

/// A repository with one tracked file,
/// a bare remote that has the branch,
/// a second clone that can move it,
/// and a service the commits go through.
struct Setup {
    fixture: Fixture,
    repo: PathBuf,
    remote: PathBuf,
    other: PathBuf,
    service: FixtureService,
}

fn setup(name: &str) -> Setup {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    let remote: PathBuf = fixture.root.join("remote.git");
    git(
        &fixture,
        fixture.root.as_path(),
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            remote.to_str().expect("UTF-8"),
        ],
    );
    std::fs::write(repo.join("a.txt"), "base\n").expect("a");
    git(&fixture, &repo, &["add", "a.txt"]);
    git(&fixture, &repo, &["commit", "--quiet", "--message=base"]);
    git(
        &fixture,
        &repo,
        &["remote", "add", "origin", remote.to_str().expect("UTF-8")],
    );
    git(
        &fixture,
        &repo,
        &["push", "--quiet", "--set-upstream", "origin", "main"],
    );
    // The second clone is made by the first control that moves the remote: a clone made here would lack the commits the
    //  repository under test pushes before that, and its push would be refused for the wrong reason.
    let other: PathBuf = fixture.root.join("other");
    let service: FixtureService = start_fixture_service(&fixture);
    service.serve(&fixture, repo.join(".git").as_path());
    return Setup {
        fixture,
        repo,
        remote,
        other,
        service,
    };
}

fn git_dir(setup: &Setup) -> PathBuf {
    return setup.repo.join(".git");
}

fn stderr_of(observed: &Observed) -> String {
    return String::from_utf8_lossy(observed.stderr.as_slice()).into_owned();
}

/// The second clone adds a file and pushes it,
/// so the next push of the branch is refused as stale and reconciled.
fn advance_the_remote(
    setup: &Setup,
    file: &str,
    content: &str,
) {
    if !setup.other.exists() {
        git(
            &setup.fixture,
            setup.fixture.root.as_path(),
            &[
                "clone",
                "--quiet",
                setup.remote.to_str().expect("UTF-8"),
                setup.other.to_str().expect("UTF-8"),
            ],
        );
    }
    std::fs::write(setup.other.join(file), content).expect("the other clone's file");
    git(&setup.fixture, setup.other.as_path(), &["add", file]);
    git(
        &setup.fixture,
        setup.other.as_path(),
        &["commit", "--quiet", "--message=remote side"],
    );
    git(
        &setup.fixture,
        setup.other.as_path(),
        &["push", "--quiet", "origin", "main"],
    );
}

/// Commits `content` to `a.txt` through the service and returns the new commit's name.
fn commit_through(
    setup: &Setup,
    content: &str,
) -> String {
    std::fs::write(setup.repo.join("a.txt"), content).expect("edit");
    let mut command: Command = super::commit::wrapped_commit(
        &setup.fixture,
        setup.repo.as_path(),
        &["commit", "--quiet", "-m", content.trim(), "--", "a.txt"],
    );
    command.env("XDG_RUNTIME_DIR", &setup.service.runtime);
    // What: the bound this wait is given, declared on its own line so the wait's own argument list names it.
    // Why:  a helper call inside the wait's argument list is a bound a reader cannot find by name,
    //  and this crate's style is one declared ceiling handed to every call that waits under it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bound = a_commit_ceiling();
    // ```
    let bound: Duration = a_commit_ceiling();
    let output: Output = output_of_within_bound(&mut command, bound).expect(
        "the wrapped commit runs and ends within the bound every commit of this target carries",
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let named = git(&setup.fixture, &setup.repo, &["rev-parse", "HEAD"]);
    return String::from_utf8_lossy(&named.stdout).trim().to_string();
}

fn wait_until(
    what: &str,
    condition: &dyn Fn() -> bool,
) {
    let began: Instant = Instant::now();
    while !condition() {
        assert!(began.elapsed() < PATIENCE, "never happened: {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Whether the service holds a record of this repository in any state a push passes through.
fn push_still_running(setup: &Setup) -> bool {
    let work: PathBuf = work_directory(git_dir(setup).as_path());
    return [CLAIMED, RECOVERING].iter().any(|state| {
        let pending: PathBuf =
            git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::state_directory(
                work.as_path(),
                state,
            );
        return std::fs::read_dir(pending).is_ok_and(|listing| {
            return listing.flatten().any(|entry| {
                return entry.file_name().to_string_lossy().starts_with("push-");
            });
        });
    });
}

/// Waits until the service has settled the push of `commit`.
fn wait_until_settled(setup: &Setup) {
    wait_until("the service settled the push", &|| {
        let work: PathBuf = work_directory(git_dir(setup).as_path());
        let done: PathBuf =
            git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::state_directory(
                work.as_path(),
                DONE,
            );
        let failed: PathBuf =
            git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::state_directory(
                work.as_path(),
                FAILED,
            );
        let settled = |directory: &Path| {
            return std::fs::read_dir(directory).is_ok_and(|listing| {
                return listing.flatten().any(|entry| {
                    return entry.file_name().to_string_lossy().starts_with("push-");
                });
            });
        };
        return !push_still_running(setup)
            && (settled(done.as_path()) || settled(failed.as_path()));
    });
}

/// The report a reconcile owes when it published a merge and could not move the branch,
/// with the reason and the command that finishes the move,
/// is shown by the next command and only once.
#[test]
fn a_reconcile_that_could_not_move_the_branch_shows_its_report_once() {
    let setup: Setup = setup("reconcile-report-shown");
    advance_the_remote(&setup, "b.txt", "remote side\n");
    // The file the merge writes is untracked here, so Git refuses to overwrite it and the branch stays behind.
    std::fs::write(setup.repo.join("b.txt"), "local untracked data\n")
        .expect("an untracked file in the way");
    let commit: String = commit_through(&setup, "local side\n");
    wait_until_settled(&setup);
    // The merge was published and the branch was not moved: what Git shows is the state the report explains.
    let status: String = String::from_utf8_lossy(
        &git(
            &setup.fixture,
            &setup.repo,
            &["status", "--porcelain=v1", "--branch"],
        )
        .stdout,
    )
    .into_owned();
    assert!(
        status.contains("[behind 2]"),
        "the branch is behind the merge: {status}"
    );
    assert_eq!(
        std::fs::read_to_string(setup.repo.join("b.txt")).expect("the untracked file"),
        "local untracked data\n",
        "the person's file was not overwritten"
    );
    assert_eq!(
        std::fs::read_to_string(setup.repo.join("a.txt")).expect("a.txt"),
        "local side\n",
        "the branch was not moved"
    );
    let head: String =
        String::from_utf8_lossy(&git(&setup.fixture, &setup.repo, &["rev-parse", "HEAD"]).stdout)
            .trim()
            .to_string();
    assert_eq!(
        head, commit,
        "the branch stayed at the commit it was pushed from"
    );
    let shown: Observed = run_wrapped(&setup.fixture, setup.repo.as_path(), &["status", "--short"]);
    let text: String = stderr_of(&shown);
    assert_eq!(shown.code, Some(0), "{text}");
    assert!(
        text.contains("was not fast-forwarded") || text.contains("unchanged"),
        "the report says what became of the branch: {text}"
    );
    assert!(
        text.contains("b.txt"),
        "the report names the overlapping path: {text}"
    );
    assert!(
        text.contains("git merge --ff-only -- origin/main"),
        "the report names the command that finishes the move: {text}"
    );
    // Shown once: the record went with the words, and the command after it says nothing about the merge.
    let again: Observed = run_wrapped(&setup.fixture, setup.repo.as_path(), &["status", "--short"]);
    assert!(
        !stderr_of(&again).contains("git merge --ff-only"),
        "the report is shown once: {}",
        stderr_of(&again)
    );
    assert!(
        !notice_directory(git_dir(&setup).as_path()).is_dir()
            || std::fs::read_dir(notice_directory(git_dir(&setup).as_path()))
                .expect("the notice directory")
                .next()
                .is_none(),
        "no record waits"
    );
    remove_settled(&setup.fixture);
}

/// The report a reconcile owes when it did move the branch beside uncommitted work says the work was left as it is.
#[test]
fn a_reconcile_that_moved_the_branch_beside_uncommitted_work_says_so() {
    let setup: Setup = setup("reconcile-report-left-as-it-is");
    // A file the merge does not write, edited and not staged: the move changes none of it, so it follows.
    std::fs::write(setup.repo.join("c.txt"), "base c\n").expect("c.txt");
    git(&setup.fixture, &setup.repo, &["add", "c.txt"]);
    git(
        &setup.fixture,
        &setup.repo,
        &["commit", "--quiet", "--message=c base"],
    );
    git(
        &setup.fixture,
        &setup.repo,
        &["push", "--quiet", "origin", "main"],
    );
    advance_the_remote(&setup, "b.txt", "remote side\n");
    std::fs::write(setup.repo.join("c.txt"), "LOCAL UNCOMMITTED EDIT\n").expect("an unstaged edit");
    let commit: String = commit_through(&setup, "local side\n");
    wait_until_settled(&setup);
    let remote_tip: String = String::from_utf8_lossy(
        &git(
            &setup.fixture,
            setup.remote.as_path(),
            &["rev-parse", "refs/heads/main"],
        )
        .stdout,
    )
    .trim()
    .to_string();
    let head: String =
        String::from_utf8_lossy(&git(&setup.fixture, &setup.repo, &["rev-parse", "HEAD"]).stdout)
            .trim()
            .to_string();
    assert_ne!(head, commit, "the branch followed the merge");
    assert_eq!(head, remote_tip, "the branch is the published merge");
    assert_eq!(
        std::fs::read_to_string(setup.repo.join("c.txt")).expect("c.txt"),
        "LOCAL UNCOMMITTED EDIT\n",
        "the edit is intact"
    );
    let shown: Observed = run_wrapped(&setup.fixture, setup.repo.as_path(), &["status", "--short"]);
    let text: String = stderr_of(&shown);
    assert!(
        text.contains("your uncommitted changes were left as they are"),
        "the report says the work was left as it is: {text}"
    );
    remove_settled(&setup.fixture);
}

/// The commit `name` names in `repo`.
fn oid_in(
    fixture: &Fixture,
    repo: &Path,
    name: &str,
) -> String {
    return String::from_utf8_lossy(&git(fixture, repo, &["rev-parse", name]).stdout)
        .trim()
        .to_owned();
}

/// The text `spec` shows in `repo`.
fn show_in(
    fixture: &Fixture,
    repo: &Path,
    spec: &str,
) -> String {
    return String::from_utf8_lossy(&git(fixture, repo, &["show", spec]).stdout)
        .trim()
        .to_owned();
}

/// An automatic push that lost a race beside a registered worktree whose folder is gone
/// publishes its merge and moves the branch.
#[test]
fn an_automatic_push_reconcile_succeeds_beside_a_deleted_registered_worktree() {
    let setup = setup("auto-push-deleted-registered-worktree");
    let linked: PathBuf = setup.fixture.root.join("deleted-worktree");
    git(
        &setup.fixture,
        setup.repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "other",
            linked.to_str().expect("utf-8"),
            "HEAD",
        ],
    );
    std::fs::remove_dir_all(&linked).expect("the worktree folder is gone");
    advance_the_remote(&setup, "b.txt", "remote side\n");
    let commit: String = commit_through(&setup, "local side\n");
    wait_until_settled(&setup);
    let remote_tip: String = oid_in(&setup.fixture, setup.remote.as_path(), "refs/heads/main");
    let head: String = oid_in(&setup.fixture, setup.repo.as_path(), "HEAD");
    assert_ne!(head, commit, "the branch followed the published merge");
    assert_eq!(head, remote_tip, "the branch is the published merge");
    assert_eq!(
        show_in(&setup.fixture, setup.remote.as_path(), "main:b.txt"),
        "remote side"
    );
    assert_eq!(
        show_in(&setup.fixture, setup.remote.as_path(), "main:a.txt"),
        "local side"
    );
    remove_settled(&setup.fixture);
}

/// An automatic push that lost a race while a registered worktree whose folder is gone is rebasing the branch
/// publishes its merge and reports why the branch did not follow.
#[test]
fn an_automatic_push_reconcile_names_a_missing_worktree_rebasing_the_branch() {
    let setup = setup("auto-push-missing-rebasing-worktree");
    git(
        &setup.fixture,
        setup.repo.as_path(),
        &["switch", "--quiet", "--create", "feat"],
    );
    std::fs::write(setup.repo.join("feature.txt"), "feature\n").expect("feature.txt");
    git(
        &setup.fixture,
        setup.repo.as_path(),
        &["add", "--", "feature.txt"],
    );
    git(
        &setup.fixture,
        setup.repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=feature",
            "--",
            "feature.txt",
        ],
    );
    git(
        &setup.fixture,
        setup.repo.as_path(),
        &["push", "--quiet", "--set-upstream", "origin", "feat"],
    );
    git(
        &setup.fixture,
        setup.repo.as_path(),
        &["switch", "--quiet", "main"],
    );
    let linked: PathBuf = setup.fixture.root.join("deleted-rebasing-worktree");
    git(
        &setup.fixture,
        setup.repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            linked.to_str().expect("utf-8"),
            "feat",
        ],
    );
    std::fs::write(setup.repo.join("feature.txt"), "main side\n").expect("feature.txt");
    git(
        &setup.fixture,
        setup.repo.as_path(),
        &["add", "--", "feature.txt"],
    );
    git(
        &setup.fixture,
        setup.repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=main conflict",
            "--",
            "feature.txt",
        ],
    );
    let stopped = run_direct(&setup.fixture, linked.as_path(), &["rebase", "main"]);
    assert_ne!(stopped.code, Some(0), "the rebase stops on the conflict");
    std::fs::remove_dir_all(&linked).expect("the worktree folder is gone");
    let rival: PathBuf = setup.fixture.root.join("rival");
    git(
        &setup.fixture,
        setup.fixture.root.as_path(),
        &[
            "clone",
            "--quiet",
            setup.remote.to_str().expect("utf-8"),
            "rival",
        ],
    );
    git(
        &setup.fixture,
        rival.as_path(),
        &["switch", "--quiet", "feat"],
    );
    std::fs::write(rival.join("rival.txt"), "rival side\n").expect("rival.txt");
    git(&setup.fixture, rival.as_path(), &["add", "--", "rival.txt"]);
    git(
        &setup.fixture,
        rival.as_path(),
        &["commit", "--quiet", "--message=rival", "--", "rival.txt"],
    );
    git(
        &setup.fixture,
        rival.as_path(),
        &["push", "--quiet", "origin", "feat"],
    );
    git(
        &setup.fixture,
        setup.repo.as_path(),
        &["switch", "--quiet", "--ignore-other-worktrees", "feat"],
    );
    let local: String = commit_through(&setup, "local side\n");
    wait_until_settled(&setup);
    let published: String = oid_in(&setup.fixture, setup.remote.as_path(), "refs/heads/feat");
    assert_ne!(published, local, "the merge is published");
    assert_eq!(
        oid_in(&setup.fixture, setup.repo.as_path(), "refs/heads/feat"),
        local,
        "the branch stays for the rebase"
    );
    assert_eq!(
        show_in(&setup.fixture, setup.remote.as_path(), "feat:rival.txt"),
        "rival side"
    );
    assert_eq!(
        show_in(&setup.fixture, setup.remote.as_path(), "feat:a.txt"),
        "local side"
    );
    let shown: Observed = run_wrapped(&setup.fixture, setup.repo.as_path(), &["status", "--short"]);
    let text: String = stderr_of(&shown);
    assert!(
        text.contains("is rebasing feat"),
        "the report names the rebase: {text}"
    );
    assert!(
        text.contains("was published"),
        "the report says the merge is published: {text}"
    );
    remove_settled(&setup.fixture);
}
