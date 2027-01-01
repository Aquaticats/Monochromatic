//! What:
//!  The commands other than `git commit` that add commits to a branch (merge,
//! pull's merge,
//! cherry-pick,
//! revert,
//! am) hand the push to the service when they leave the branch ahead of its upstream and not diverged from it.
//! Why:
//!  A clean `git merge` used to stay local until the next commit pushed it.
//! The owner chose that every command adding commits queues the push as a commit does (2026-11-02),
//! and that a rebase does not,
//! because a rebased branch would need a forced push.
//! The remote is a real bare repository,
//! the service a real process,
//! the commands the built wrapper.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await wrapped(['merge', 'topic']); await untilSettled(); expect(remoteTip('main')).toBe(localTip('main'));
//! ```

use super::commit::{
    remove_settled,
    wrapped_commit,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::{
    Fixture,
    FixtureService,
};
use crate::support_fixture_service_start::start_fixture_service;
use crate::support_observation::{
    Observed,
    observe,
    observe_without_waiting_for_the_after_commit_work,
};
use crate::support_observation_waiting_for_the_after_commit_work::settle_service_work;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
};
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::PHASE_SIGNAL_VARIABLE;
use git_policy_cli::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_queued_push_notices::PUSH_QUEUED_AFTER;
use std::ffi::OsStr;
use std::time::{
    Duration,
    Instant,
};
use std::path::{
    Path,
    PathBuf,
};

/// The switch a control sets to shorten the wait for a held index lock.
const MERGE_LOCK_CEILING_VARIABLE: &str = "CLI_GIT_TEST_ONLY_MERGE_LOCK_CEILING_MS";

/// The whole milliseconds the controls of this file give that wait.
const CONTROL_CEILING_MILLIS: &str = "1200";

/// The control ceiling as a span,
/// for the bounds these controls assert.
const CONTROL_CEILING: Duration = Duration::from_millis(1200);

/// How much longer than its ceiling a control's wait may take before it is a failure.
const CEILING_SLACK: Duration = Duration::from_secs(5);

/// A repository on `main` that tracks a bare remote's `main`,
/// a clone that stands for another person,
/// and a service.
struct World {
    fixture: Fixture,
    repo: PathBuf,
    remote: PathBuf,
    other: PathBuf,
    service: FixtureService,
}

/// The world with `main` published and a `topic` branch one commit ahead of it,
/// checked out `main`.
fn world(name: &str) -> World {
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
    git(
        &fixture,
        fixture.root.as_path(),
        &["clone", "--quiet", remote.to_str().expect("UTF-8"), "other"],
    );
    let other: PathBuf = fixture.root.join("other");
    git(&fixture, &repo, &["switch", "--quiet", "--create", "topic"]);
    std::fs::write(repo.join("b.txt"), "topic\n").expect("b");
    git(&fixture, &repo, &["add", "b.txt"]);
    git(
        &fixture,
        &repo,
        &["commit", "--quiet", "--message=topic work"],
    );
    git(&fixture, &repo, &["switch", "--quiet", "main"]);
    let service: FixtureService = start_fixture_service(&fixture);
    service.serve(&fixture, repo.join(".git").as_path());
    return World {
        fixture,
        repo,
        remote,
        other,
        service,
    };
}

/// Run a wrapped command in `directory` with the fixture service reachable,
/// and return what the caller saw.
fn wrapped_in(
    world: &World,
    directory: &Path,
    arguments: &[&str],
) -> Observed {
    return wrapped_in_with_environment(world, directory, arguments, &[]);
}

/// Run a wrapped command in `directory` under a control's own environment,
/// with the fixture service reachable,
/// and return what the caller saw.
fn wrapped_in_with_environment(
    world: &World,
    directory: &Path,
    arguments: &[&str],
    environment: &[(&str, &str)],
) -> Observed {
    let mut command = wrapped_commit(&world.fixture, directory, arguments);
    command.env("XDG_RUNTIME_DIR", &world.service.runtime);
    // What: each variable the control names reaches the wrapper process itself.
    // Why:  the recovery wait a control shortens runs in that process before it writes the index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [name, value] of environment) command.env(name, value);
    // ```
    for (name, value) in environment {
        // `.env` adds the variable to the child's environment.
        command.env(name, value);
    }
    return observe(&mut command, b"");
}

/// The same in the repository under test.
fn run(
    world: &World,
    arguments: &[&str],
) -> Observed {
    return wrapped_in(world, world.repo.as_path(), arguments);
}

/// The same in the repository under test under a control's own environment.
fn run_with_environment(
    world: &World,
    arguments: &[&str],
    environment: &[(&str, &str)],
) -> Observed {
    return wrapped_in_with_environment(world, world.repo.as_path(), arguments, environment);
}

/// What a ref holds in a repository,
/// trimmed.
fn tip(
    world: &World,
    repository: &Path,
    name: &str,
) -> String {
    return String::from_utf8_lossy(&git(&world.fixture, repository, &["rev-parse", name]).stdout)
        .trim()
        .to_owned();
}

/// How many push records of any state the service holds for the repository.
fn push_records(world: &World) -> usize {
    let work: PathBuf = world.repo.join(".git/monochromatic-git-policy-cli/work");
    return ["pending", "claimed", "recovering", "done", "failed"]
        .iter()
        .map(|state| {
            return std::fs::read_dir(work.join(state)).map_or(0, |listing| {
                return listing
                    .flatten()
                    .filter(|entry| {
                        return entry.file_name().to_string_lossy().starts_with("push-");
                    })
                    .count();
            });
        })
        .sum();
}

/// Assert the command succeeded,
/// wait for the service,
/// and assert the remote's `main` is the local one.
fn assert_pushed(
    world: &World,
    observed: &Observed,
) {
    let text: String = String::from_utf8_lossy(observed.stderr.as_slice()).into_owned();
    assert_eq!(observed.code, Some(0), "{text}");
    settle_service_work(world.repo.as_path());
    let local: String = tip(world, world.repo.as_path(), "main");
    assert_eq!(
        tip(world, world.remote.as_path(), "main"),
        local,
        "the remote follows the branch: {text}"
    );
}

/// Assert the command succeeded and nothing was queued or pushed.
fn assert_not_pushed(
    world: &World,
    observed: &Observed,
    remote_before: &str,
) {
    let text: String = String::from_utf8_lossy(observed.stderr.as_slice()).into_owned();
    assert_eq!(observed.code, Some(0), "{text}");
    settle_service_work(world.repo.as_path());
    assert_eq!(push_records(world), 0, "no push was handed over: {text}");
    assert_eq!(
        tip(world, world.remote.as_path(), "main"),
        remote_before,
        "the remote did not move: {text}"
    );
}

/// The commit `reference` holds in `directory`,
/// or nothing when the reference does not exist.
fn ref_tip_in(
    fixture: &Fixture,
    directory: &Path,
    reference: &str,
) -> Option<String> {
    let listed = git(
        fixture,
        directory,
        &["for-each-ref", "--format=%(objectname)", reference],
    );
    let text: String = String::from_utf8_lossy(&listed.stdout).trim().to_owned();
    return (!text.is_empty()).then_some(text);
}

/// Create `feature` at `origin/main` with `origin/main` as its upstream and check it out,
/// then move `origin/main` on by a commit from the other clone when `move_main` is true.
fn followed_branch(
    world: &World,
    move_main: bool,
) {
    git(
        &world.fixture,
        &world.repo,
        &[
            "switch",
            "--quiet",
            "--create",
            "feature",
            "--track",
            "origin/main",
        ],
    );
    if !move_main {
        return;
    }
    std::fs::write(world.other.join("main-moved.txt"), "main moved\n")
        .expect("the moved main file");
    git(&world.fixture, &world.other, &["add", "main-moved.txt"]);
    git(
        &world.fixture,
        &world.other,
        &["commit", "--quiet", "--message=main moved"],
    );
    git(
        &world.fixture,
        &world.other,
        &["push", "--quiet", "origin", "main"],
    );
    git(
        &world.fixture,
        &world.repo,
        &["fetch", "--quiet", "origin", "main"],
    );
}

/// Run `command` on the checked out `feature` branch,
/// wait for the service,
/// and return the tip of `feature` afterwards.
fn run_command_and_tip(
    world: &World,
    command: &str,
) -> String {
    let patch: PathBuf = world.fixture.root.join("feature.patch");
    let observed: Observed = match command {
        "cherry-pick" => run(world, &["cherry-pick", "topic"]),
        "revert" => run(world, &["revert", "--no-edit", "HEAD"]),
        "am" => {
            let bytes = git(
                &world.fixture,
                &world.repo,
                &["format-patch", "--stdout", "main..topic"],
            )
            .stdout;
            std::fs::write(&patch, bytes).expect("the patch file");
            run(world, &["am", patch.to_str().expect("UTF-8")])
        }
        "merge" => run(world, &["merge", "--no-ff", "--no-edit", "topic"]),
        other => panic!("unknown command {other}"),
    };
    let text: String = String::from_utf8_lossy(observed.stderr.as_slice()).into_owned();
    assert_eq!(observed.code, Some(0), "{command}: {text}");
    settle_service_work(world.repo.as_path());
    return tip(world, world.repo.as_path(), "refs/heads/feature");
}

/// Run `command` on a new followed branch and assert the remote's own-name branch received its commit,
/// leaving the remote's default branch where it was.
fn assert_followed_branch_pushed(
    world: &World,
    command: &str,
    move_main: bool,
) {
    followed_branch(world, move_main);
    let main_before: Option<String> =
        ref_tip_in(&world.fixture, world.remote.as_path(), "refs/heads/main");
    let local: String = run_command_and_tip(world, command);
    assert_eq!(
        ref_tip_in(&world.fixture, world.remote.as_path(), "refs/heads/feature").as_deref(),
        Some(local.as_str()),
        "{command}: the remote's branch of its own name holds the new commit"
    );
    assert_eq!(
        ref_tip_in(&world.fixture, world.remote.as_path(), "refs/heads/main"),
        main_before,
        "{command}: nothing was pushed to the remote's default branch"
    );
}

/// A merge commit is pushed once the command returns.
#[test]
fn a_merge_commit_is_pushed() {
    let world: World = world("trigger-merge");
    let observed: Observed = run(&world, &["merge", "--no-ff", "--no-edit", "topic"]);
    assert_pushed(&world, &observed);
    remove_settled(&world.fixture);
}

/// A fast-forward merge moves the tip without making a commit,
/// and is pushed too.
#[test]
fn a_fast_forward_merge_is_pushed() {
    let world: World = world("trigger-fast-forward");
    let observed: Observed = run(&world, &["merge", "--ff-only", "topic"]);
    assert_pushed(&world, &observed);
    remove_settled(&world.fixture);
}

/// A cherry-pick is pushed.
#[test]
fn a_cherry_pick_is_pushed() {
    let world: World = world("trigger-cherry-pick");
    let observed: Observed = run(&world, &["cherry-pick", "topic"]);
    assert_pushed(&world, &observed);
    remove_settled(&world.fixture);
}

/// A revert is pushed.
#[test]
fn a_revert_is_pushed() {
    let world: World = world("trigger-revert");
    git(
        &world.fixture,
        &world.repo,
        &["merge", "--quiet", "--ff-only", "topic"],
    );
    git(
        &world.fixture,
        &world.repo,
        &["push", "--quiet", "origin", "main"],
    );
    let observed: Observed = run(&world, &["revert", "--no-edit", "HEAD"]);
    assert_pushed(&world, &observed);
    remove_settled(&world.fixture);
}

/// A mailbox patch applied with `am` is pushed.
#[test]
fn an_applied_patch_is_pushed() {
    let world: World = world("trigger-am");
    let patch = git(
        &world.fixture,
        &world.repo,
        &["format-patch", "--stdout", "main..topic"],
    )
    .stdout;
    let file: PathBuf = world.fixture.root.join("topic.patch");
    std::fs::write(&file, patch).expect("patch");
    let observed: Observed = run(&world, &["am", file.to_str().expect("UTF-8")]);
    assert_pushed(&world, &observed);
    remove_settled(&world.fixture);
}

/// `git pull` that merges what another person pushed is pushed,
/// on top of the local commit.
#[test]
fn a_pull_that_merges_is_pushed() {
    let world: World = world("trigger-pull-merge");
    std::fs::write(world.other.join("c.txt"), "remote\n").expect("c");
    git(&world.fixture, &world.other, &["add", "c.txt"]);
    git(
        &world.fixture,
        &world.other,
        &["commit", "--quiet", "--message=remote work"],
    );
    git(
        &world.fixture,
        &world.other,
        &["push", "--quiet", "origin", "main"],
    );
    std::fs::write(world.repo.join("d.txt"), "local\n").expect("d");
    git(&world.fixture, &world.repo, &["add", "d.txt"]);
    git(
        &world.fixture,
        &world.repo,
        &["commit", "--quiet", "--message=local work"],
    );
    let observed: Observed = run(&world, &["pull", "--no-rebase", "--no-edit"]);
    assert_pushed(&world, &observed);
    remove_settled(&world.fixture);
}

/// `git pull --rebase` is a rebase,
/// which the owner excludes:
/// the rewritten branch is not handed over.
#[test]
fn a_pull_that_rebases_is_not_pushed() {
    let world: World = world("trigger-pull-rebase");
    std::fs::write(world.other.join("c.txt"), "remote\n").expect("c");
    git(&world.fixture, &world.other, &["add", "c.txt"]);
    git(
        &world.fixture,
        &world.other,
        &["commit", "--quiet", "--message=remote work"],
    );
    git(
        &world.fixture,
        &world.other,
        &["push", "--quiet", "origin", "main"],
    );
    std::fs::write(world.repo.join("d.txt"), "local\n").expect("d");
    git(&world.fixture, &world.repo, &["add", "d.txt"]);
    git(
        &world.fixture,
        &world.repo,
        &["commit", "--quiet", "--message=local work"],
    );
    let remote_before: String = tip(&world, world.remote.as_path(), "main");
    let observed: Observed = run(&world, &["pull", "--rebase"]);
    assert_not_pushed(&world, &observed, remote_before.as_str());
    remove_settled(&world.fixture);
}

/// A rebase is not handed over.
#[test]
fn a_rebase_is_not_pushed() {
    let world: World = world("trigger-rebase");
    std::fs::write(world.repo.join("d.txt"), "local\n").expect("d");
    git(&world.fixture, &world.repo, &["add", "d.txt"]);
    git(
        &world.fixture,
        &world.repo,
        &["commit", "--quiet", "--message=local work"],
    );
    git(&world.fixture, &world.repo, &["switch", "--quiet", "topic"]);
    let remote_before: String = tip(&world, world.remote.as_path(), "main");
    let observed: Observed = run(&world, &["rebase", "main"]);
    assert_not_pushed(&world, &observed, remote_before.as_str());
    remove_settled(&world.fixture);
}

/// A merge that stops on a conflict adds nothing and queues nothing.
#[test]
fn a_conflicting_merge_is_not_pushed() {
    let world: World = world("trigger-conflict");
    git(&world.fixture, &world.repo, &["switch", "--quiet", "topic"]);
    std::fs::write(world.repo.join("a.txt"), "topic side\n").expect("a");
    git(
        &world.fixture,
        &world.repo,
        &["commit", "--quiet", "--all", "--message=topic edit"],
    );
    git(&world.fixture, &world.repo, &["switch", "--quiet", "main"]);
    std::fs::write(world.repo.join("a.txt"), "main side\n").expect("a");
    git(
        &world.fixture,
        &world.repo,
        &["commit", "--quiet", "--all", "--message=main edit"],
    );
    git(
        &world.fixture,
        &world.repo,
        &["push", "--quiet", "origin", "main"],
    );
    let remote_before: String = tip(&world, world.remote.as_path(), "main");
    let observed: Observed = run(&world, &["merge", "--no-edit", "topic"]);
    assert_eq!(observed.code, Some(1));
    settle_service_work(world.repo.as_path());
    assert_eq!(push_records(&world), 0);
    assert_eq!(tip(&world, world.remote.as_path(), "main"), remote_before);
    remove_settled(&world.fixture);
}

/// A merge that finds nothing to merge leaves the tip where it was and queues nothing.
#[test]
fn a_merge_that_moves_nothing_is_not_pushed() {
    let world: World = world("trigger-up-to-date");
    git(
        &world.fixture,
        &world.repo,
        &["merge", "--quiet", "--ff-only", "topic"],
    );
    git(
        &world.fixture,
        &world.repo,
        &["push", "--quiet", "origin", "main"],
    );
    let remote_before: String = tip(&world, world.remote.as_path(), "main");
    let observed: Observed = run(&world, &["merge", "topic"]);
    assert_not_pushed(&world, &observed, remote_before.as_str());
    remove_settled(&world.fixture);
}

/// A branch that has diverged from its upstream (the remote moved and was fetched) is not handed over:
/// the push would be rejected,
/// and the owner asked for ahead and not diverged.
#[test]
fn a_merge_into_a_diverged_branch_is_not_pushed() {
    let world: World = world("trigger-diverged");
    std::fs::write(world.other.join("c.txt"), "remote\n").expect("c");
    git(&world.fixture, &world.other, &["add", "c.txt"]);
    git(
        &world.fixture,
        &world.other,
        &["commit", "--quiet", "--message=remote work"],
    );
    git(
        &world.fixture,
        &world.other,
        &["push", "--quiet", "origin", "main"],
    );
    git(&world.fixture, &world.repo, &["fetch", "--quiet", "origin"]);
    let remote_before: String = tip(&world, world.remote.as_path(), "main");
    let observed: Observed = run(&world, &["merge", "--no-ff", "--no-edit", "topic"]);
    assert_not_pushed(&world, &observed, remote_before.as_str());
    remove_settled(&world.fixture);
}

/// A cherry-pick on a new branch tracking `origin/main` reaches the remote's own-name branch
/// after `origin/main` has moved.
#[test]
fn a_cherry_pick_on_a_followed_branch_after_origin_main_moved_is_pushed() {
    let world: World = world("trigger-followed-moved-cherry-pick");
    assert_followed_branch_pushed(&world, "cherry-pick", true);
    remove_settled(&world.fixture);
}

/// A revert on a new branch tracking `origin/main` reaches the remote's own-name branch
/// after `origin/main` has moved.
#[test]
fn a_revert_on_a_followed_branch_after_origin_main_moved_is_pushed() {
    let world: World = world("trigger-followed-moved-revert");
    assert_followed_branch_pushed(&world, "revert", true);
    remove_settled(&world.fixture);
}

/// An applied patch on a new branch tracking `origin/main` reaches the remote's own-name branch
/// after `origin/main` has moved.
#[test]
fn an_applied_patch_on_a_followed_branch_after_origin_main_moved_is_pushed() {
    let world: World = world("trigger-followed-moved-am");
    assert_followed_branch_pushed(&world, "am", true);
    remove_settled(&world.fixture);
}

/// A merge on a new branch tracking `origin/main` reaches the remote's own-name branch
/// after `origin/main` has moved.
#[test]
fn a_merge_on_a_followed_branch_after_origin_main_moved_is_pushed() {
    let world: World = world("trigger-followed-moved-merge");
    assert_followed_branch_pushed(&world, "merge", true);
    remove_settled(&world.fixture);
}

/// A cherry-pick on a new branch tracking `origin/main` reaches the remote's own-name branch
/// while `origin/main` stays where it was.
#[test]
fn a_cherry_pick_on_a_followed_branch_while_origin_main_stayed_is_pushed() {
    let world: World = world("trigger-followed-stayed-cherry-pick");
    assert_followed_branch_pushed(&world, "cherry-pick", false);
    remove_settled(&world.fixture);
}

/// A revert on a new branch tracking `origin/main` reaches the remote's own-name branch
/// while `origin/main` stays where it was.
#[test]
fn a_revert_on_a_followed_branch_while_origin_main_stayed_is_pushed() {
    let world: World = world("trigger-followed-stayed-revert");
    assert_followed_branch_pushed(&world, "revert", false);
    remove_settled(&world.fixture);
}

/// An applied patch on a new branch tracking `origin/main` reaches the remote's own-name branch
/// while `origin/main` stays where it was.
#[test]
fn an_applied_patch_on_a_followed_branch_while_origin_main_stayed_is_pushed() {
    let world: World = world("trigger-followed-stayed-am");
    assert_followed_branch_pushed(&world, "am", false);
    remove_settled(&world.fixture);
}

/// A merge on a new branch tracking `origin/main` reaches the remote's own-name branch
/// while `origin/main` stays where it was.
#[test]
fn a_merge_on_a_followed_branch_while_origin_main_stayed_is_pushed() {
    let world: World = world("trigger-followed-stayed-merge");
    assert_followed_branch_pushed(&world, "merge", false);
    remove_settled(&world.fixture);
}

/// A new branch that is only brought up to `origin/main` holds nothing of its own,
/// so no branch of its name is made at the remote.
#[test]
fn a_followed_branch_fast_forwarded_to_origin_main_makes_no_branch_at_the_remote() {
    let world: World = world("trigger-followed-fast-forward");
    followed_branch(&world, true);
    let observed: Observed = run(&world, &["merge", "--ff-only", "origin/main"]);
    let text: String = String::from_utf8_lossy(observed.stderr.as_slice()).into_owned();
    assert_eq!(observed.code, Some(0), "{text}");
    settle_service_work(world.repo.as_path());
    assert_eq!(
        tip(&world, world.repo.as_path(), "refs/heads/feature"),
        tip(&world, world.repo.as_path(), "refs/remotes/origin/main"),
        "the branch stands at the branch it follows"
    );
    assert_eq!(
        ref_tip_in(&world.fixture, world.remote.as_path(), "refs/heads/feature"),
        None,
        "no branch was made at the remote"
    );
    remove_settled(&world.fixture);
}

/// A new branch tracking `origin/main` whose own-name remote branch exists and is an ancestor
/// fast-forwards that remote branch.
#[test]
fn a_followed_branch_whose_own_name_branch_is_an_ancestor_is_pushed() {
    let world: World = world("trigger-followed-ancestor");
    followed_branch(&world, false);
    let base: String = tip(&world, world.repo.as_path(), "refs/heads/feature");
    git(
        &world.fixture,
        &world.repo,
        &["push", "--quiet", "origin", "feature:refs/heads/feature"],
    );
    git(
        &world.fixture,
        &world.repo,
        &["update-ref", "refs/remotes/origin/feature", base.as_str()],
    );
    let local: String = run_command_and_tip(&world, "merge");
    assert_eq!(
        ref_tip_in(&world.fixture, world.remote.as_path(), "refs/heads/feature").as_deref(),
        Some(local.as_str()),
        "the remote's branch of its own name followed the new commit"
    );
    remove_settled(&world.fixture);
}

/// A new branch tracking `origin/main` whose own-name remote branch holds other commits
/// is judged against that branch and stays local.
#[test]
fn a_followed_branch_whose_own_name_branch_holds_other_commits_is_not_pushed() {
    let world: World = world("trigger-followed-foreign");
    git(
        &world.fixture,
        &world.other,
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::write(world.other.join("other.txt"), "other work\n").expect("the other work");
    git(&world.fixture, &world.other, &["add", "other.txt"]);
    git(
        &world.fixture,
        &world.other,
        &["commit", "--quiet", "--message=other work"],
    );
    git(
        &world.fixture,
        &world.other,
        &["push", "--quiet", "origin", "feature:refs/heads/feature"],
    );
    let foreign: String = tip(&world, world.other.as_path(), "refs/heads/feature");
    git(
        &world.fixture,
        &world.repo,
        &["fetch", "--quiet", "origin", "feature"],
    );
    followed_branch(&world, false);
    let local: String = run_command_and_tip(&world, "cherry-pick");
    assert_ne!(local, foreign, "the local branch took its new commit");
    assert_eq!(
        ref_tip_in(&world.fixture, world.remote.as_path(), "refs/heads/feature").as_deref(),
        Some(foreign.as_str()),
        "the remote's branch of its own name kept its other commits"
    );
    assert!(
        trigger_record(&world).contains("\"reason\":\"not-ahead\""),
        "{}",
        trigger_record(&world)
    );
    remove_settled(&world.fixture);
}

/// Create `loose`,
/// a branch with no upstream,
/// at `main`,
/// and check it out.
fn new_branch(world: &World) {
    git(
        &world.fixture,
        &world.repo,
        &["switch", "--quiet", "--create", "loose"],
    );
}

/// Whether the remote holds a branch `loose`.
fn remote_has_loose(world: &World) -> bool {
    return !git(
        &world.fixture,
        world.remote.as_path(),
        &["for-each-ref", "refs/heads/loose"],
    )
    .stdout
    .is_empty();
}

/// The configuration of `loose`'s upstream,
/// as `remote merge`,
/// and nothing when it names none.
fn upstream_of_loose(world: &World) -> String {
    return String::from_utf8_lossy(
        &git(
            &world.fixture,
            &world.repo,
            &[
                "for-each-ref",
                "--format=%(upstream:remotename) %(upstream:remoteref)",
                "refs/heads/loose",
            ],
        )
        .stdout,
    )
    .trim()
    .to_owned();
}

/// What the trigger recorded in the repository under test.
fn trigger_record(world: &World) -> String {
    return std::fs::read_to_string(
        world
            .repo
            .join(".git/monochromatic-git-policy-cli-push-trigger.jsonl"),
    )
    .expect("the trigger's record");
}

/// Assert the command succeeded,
/// wait for the service,
/// and assert `loose` stands on the remote at the local tip with its upstream set.
fn assert_loose_pushed(
    world: &World,
    observed: &Observed,
) {
    let text: String = String::from_utf8_lossy(observed.stderr.as_slice()).into_owned();
    assert_eq!(observed.code, Some(0), "{text}");
    settle_service_work(world.repo.as_path());
    assert!(
        remote_has_loose(world),
        "the branch is on the remote: {text}"
    );
    assert_eq!(
        tip(world, world.remote.as_path(), "loose"),
        tip(world, world.repo.as_path(), "loose"),
        "{text}"
    );
    assert_eq!(
        upstream_of_loose(world),
        "origin refs/heads/loose",
        "{text}"
    );
    assert!(
        trigger_record(world).contains("\"reason\":\"no-upstream\""),
        "{}",
        trigger_record(world)
    );
}

/// A new branch that only got merges stands on the remote with its upstream set:
/// a fast-forward onto unpublished commits,
/// then a merge commit,
/// each pushed.
#[test]
fn a_new_branch_that_only_got_merges_is_pushed_with_its_upstream() {
    let world: World = world("trigger-no-upstream");
    git(
        &world.fixture,
        &world.repo,
        &["switch", "--quiet", "--create", "side", "topic"],
    );
    std::fs::write(world.repo.join("c.txt"), "side\n").expect("c");
    git(&world.fixture, &world.repo, &["add", "c.txt"]);
    git(
        &world.fixture,
        &world.repo,
        &["commit", "--quiet", "--message=side work"],
    );
    git(&world.fixture, &world.repo, &["switch", "--quiet", "main"]);
    new_branch(&world);
    let forwarded: Observed = run(&world, &["merge", "--ff-only", "topic"]);
    assert_loose_pushed(&world, &forwarded);
    let merged: Observed = run(&world, &["merge", "--no-ff", "--no-edit", "side"]);
    assert_loose_pushed(&world, &merged);
    remove_settled(&world.fixture);
}

/// A pull into a new branch is a merge of it,
/// and is pushed the same way.
#[test]
fn a_pull_into_a_branch_without_an_upstream_is_pushed() {
    let world: World = world("trigger-no-upstream-pull");
    new_branch(&world);
    let observed: Observed = run(&world, &["pull", "--no-ff", "--no-edit", ".", "topic"]);
    assert_loose_pushed(&world, &observed);
    remove_settled(&world.fixture);
}

/// The merge the wrapper completes from objects,
/// over staged changes,
/// is pushed from a new branch too.
#[test]
fn a_completed_merge_into_a_branch_without_an_upstream_is_pushed() {
    let world: World = world("trigger-no-upstream-isolated");
    new_branch(&world);
    std::fs::write(world.repo.join("own.txt"), "own\n").expect("file");
    git(&world.fixture, &world.repo, &["add", "own.txt"]);
    git(
        &world.fixture,
        &world.repo,
        &["commit", "--quiet", "--message=own side"],
    );
    std::fs::write(world.repo.join("staged.txt"), "staged\n").expect("file");
    git(&world.fixture, &world.repo, &["add", "staged.txt"]);
    let observed: Observed = run(&world, &["merge", "--no-ff", "--no-edit", "topic"]);
    assert_loose_pushed(&world, &observed);
    remove_settled(&world.fixture);
}

/// A fast-forward of a new branch onto a commit the remote already holds adds nothing to back up:
/// no remote branch is made and no upstream is set.
#[test]
fn a_new_branch_brought_to_a_published_commit_is_not_pushed() {
    let world: World = world("trigger-no-upstream-published");
    new_branch(&world);
    git(&world.fixture, &world.repo, &["switch", "--quiet", "main"]);
    git(
        &world.fixture,
        &world.repo,
        &["merge", "--quiet", "--ff-only", "topic"],
    );
    git(
        &world.fixture,
        &world.repo,
        &["push", "--quiet", "origin", "main"],
    );
    git(&world.fixture, &world.repo, &["switch", "--quiet", "loose"]);
    let observed: Observed = run(&world, &["merge", "--ff-only", "main"]);
    let text: String = String::from_utf8_lossy(observed.stderr.as_slice()).into_owned();
    assert_eq!(observed.code, Some(0), "{text}");
    settle_service_work(world.repo.as_path());
    assert!(
        trigger_record(&world).contains("\"reason\":\"no-upstream\""),
        "the service was asked"
    );
    assert!(!remote_has_loose(&world), "no branch of nothing new");
    assert_eq!(upstream_of_loose(&world), "");
    remove_settled(&world.fixture);
}

/// The branch of its own name standing at the merged commit already:
/// the push creates nothing and gives the branch its upstream.
#[test]
fn a_new_branch_the_remote_holds_under_its_own_name_takes_it_as_upstream() {
    let world: World = world("trigger-no-upstream-own-name");
    git(
        &world.fixture,
        &world.repo,
        &["push", "--quiet", "origin", "topic:loose"],
    );
    new_branch(&world);
    let observed: Observed = run(&world, &["merge", "--ff-only", "topic"]);
    assert_loose_pushed(&world, &observed);
    remove_settled(&world.fixture);
}

/// A repository without a remote has nowhere to push:
/// the merge says nothing and hands no push over.
#[test]
fn a_merge_in_a_repository_without_a_remote_says_nothing() {
    let world: World = world("trigger-no-remote");
    git(&world.fixture, &world.repo, &["remote", "remove", "origin"]);
    new_branch(&world);
    let observed: Observed = run(&world, &["merge", "--no-ff", "--no-edit", "topic"]);
    let text: String = String::from_utf8_lossy(observed.stderr.as_slice()).into_owned();
    assert_eq!(observed.code, Some(0), "{text}");
    settle_service_work(world.repo.as_path());
    assert!(
        trigger_record(&world).contains("\"reason\":\"no-push-remote\""),
        "{}",
        trigger_record(&world)
    );
    assert_eq!(push_records(&world), 0, "no push was handed over");
    let later: Observed = run(&world, &["status"]);
    let said: String = String::from_utf8_lossy(later.stderr.as_slice()).into_owned();
    assert!(!said.contains("auto-push"), "{said}");
    remove_settled(&world.fixture);
}

/// Under a `push.default` that sends a branch with no upstream nowhere,
/// the merge pushes nothing and the next command says why.
fn a_merge_is_skipped_under(
    name: &str,
    mode: &str,
) {
    let world: World = world(name);
    git(
        &world.fixture,
        &world.repo,
        &["config", "push.default", mode],
    );
    new_branch(&world);
    let observed: Observed = run(&world, &["merge", "--no-ff", "--no-edit", "topic"]);
    assert_eq!(observed.code, Some(0));
    settle_service_work(world.repo.as_path());
    assert!(!remote_has_loose(&world), "{mode} pushes nothing");
    assert_eq!(upstream_of_loose(&world), "");
    let later: Observed = run(&world, &["status"]);
    let said: String = String::from_utf8_lossy(later.stderr.as_slice()).into_owned();
    assert!(
        said.contains(format!("`push.default` is `{mode}`").as_str()),
        "{said}"
    );
    remove_settled(&world.fixture);
}

/// `nothing` pushes no branch.
#[test]
fn a_merge_on_a_new_branch_is_skipped_under_push_default_nothing() {
    a_merge_is_skipped_under("trigger-no-upstream-nothing", "nothing");
}

/// `upstream` pushes a branch only to the branch it tracks.
#[test]
fn a_merge_on_a_new_branch_is_skipped_under_push_default_upstream() {
    a_merge_is_skipped_under("trigger-no-upstream-upstream", "upstream");
}

/// A cherry-pick,
/// a revert and an applied patch on a new branch are pushed as a merge is:
/// each adds a commit (the owner's answer of 2026-11-02).
#[test]
fn a_cherry_pick_on_a_branch_without_an_upstream_is_pushed() {
    let world: World = world("trigger-no-upstream-pick");
    new_branch(&world);
    let observed: Observed = run(&world, &["cherry-pick", "topic"]);
    assert_loose_pushed(&world, &observed);
    remove_settled(&world.fixture);
}

/// A revert adds a commit to a new branch and publishes it.
#[test]
fn a_revert_on_a_branch_without_an_upstream_is_pushed() {
    let world: World = world("trigger-no-upstream-revert");
    new_branch(&world);
    let observed: Observed = run(&world, &["revert", "--no-edit", "HEAD"]);
    assert_loose_pushed(&world, &observed);
    remove_settled(&world.fixture);
}

/// A mailbox patch applied to a new branch publishes it.
#[test]
fn an_applied_patch_on_a_branch_without_an_upstream_is_pushed() {
    let world: World = world("trigger-no-upstream-am");
    let patch = git(
        &world.fixture,
        &world.repo,
        &["format-patch", "--stdout", "main..topic"],
    )
    .stdout;
    let file: PathBuf = world.fixture.root.join("topic.patch");
    std::fs::write(&file, patch).expect("patch");
    new_branch(&world);
    let observed: Observed = run(&world, &["am", file.to_str().expect("UTF-8")]);
    assert_loose_pushed(&world, &observed);
    remove_settled(&world.fixture);
}

/// A merge that native Git refuses only because the index holds staged changes is completed by the wrapper from objects
/// (`merge_isolation.rs`);
/// it is a command that adds a commit like any other,
/// and it is pushed,
/// leaving the staged file staged.
#[test]
fn a_merge_the_wrapper_completes_with_staged_changes_is_pushed() {
    let world: World = world("trigger-isolated-merge");
    std::fs::write(world.repo.join("main-side.txt"), "main\n").expect("file");
    git(&world.fixture, &world.repo, &["add", "main-side.txt"]);
    git(
        &world.fixture,
        &world.repo,
        &["commit", "--quiet", "--message=main side"],
    );
    git(
        &world.fixture,
        &world.repo,
        &["push", "--quiet", "origin", "main"],
    );
    std::fs::write(world.repo.join("staged.txt"), "staged\n").expect("file");
    git(&world.fixture, &world.repo, &["add", "staged.txt"]);
    let observed: Observed = run(&world, &["merge", "--no-ff", "--no-edit", "topic"]);
    assert_pushed(&world, &observed);
    let status: String = String::from_utf8_lossy(
        &git(&world.fixture, &world.repo, &["status", "--porcelain"]).stdout,
    )
    .into_owned();
    assert_eq!(
        status.trim(),
        "A  staged.txt",
        "the staged file is still staged"
    );
    remove_settled(&world.fixture);
}

/// The ending of a stopped cherry-pick counts as the command that adds the commit:
/// `--continue` moves the tip and is pushed.
#[test]
fn a_cherry_pick_continued_after_a_conflict_is_pushed() {
    let world: World = world("trigger-continue");
    git(&world.fixture, &world.repo, &["switch", "--quiet", "topic"]);
    std::fs::write(world.repo.join("a.txt"), "topic side\n").expect("a");
    git(
        &world.fixture,
        &world.repo,
        &["commit", "--quiet", "--all", "--message=topic edit"],
    );
    git(&world.fixture, &world.repo, &["switch", "--quiet", "main"]);
    std::fs::write(world.repo.join("a.txt"), "main side\n").expect("a");
    git(
        &world.fixture,
        &world.repo,
        &["commit", "--quiet", "--all", "--message=main edit"],
    );
    git(
        &world.fixture,
        &world.repo,
        &["push", "--quiet", "origin", "main"],
    );
    let remote_before: String = tip(&world, world.remote.as_path(), "main");
    let stopped: Observed = run(&world, &["cherry-pick", "topic"]);
    assert_eq!(stopped.code, Some(1));
    settle_service_work(world.repo.as_path());
    assert_eq!(
        tip(&world, world.remote.as_path(), "main"),
        remote_before,
        "a stopped pick pushes nothing"
    );
    std::fs::write(world.repo.join("a.txt"), "resolved\n").expect("a");
    git(&world.fixture, &world.repo, &["add", "a.txt"]);
    let mut command = wrapped_commit(
        &world.fixture,
        world.repo.as_path(),
        &["cherry-pick", "--continue"],
    );
    command
        .env("XDG_RUNTIME_DIR", &world.service.runtime)
        .env("GIT_EDITOR", "true");
    let continued: Observed = observe(&mut command, b"");
    assert_pushed(&world, &continued);
    remove_settled(&world.fixture);
}

/// The user's own configuration file,
/// holding a setting that Git accepts and the in-process reader cannot prove harmless (the live report had `core.fsmonitor = true`,
/// which starts a daemon and so cannot be used in a fixture;
/// `diff.dirstat` is the same kind of key for the reader).
fn user_configuration(world: &World) -> PathBuf {
    let file: PathBuf = world.fixture.root.join("user.gitconfig");
    std::fs::write(&file, "[diff]\n\tdirstat = changes\n").expect("user configuration");
    return file;
}

/// The repository of the live report:
/// `extensions.worktreeConfig`,
/// `push.default = matching`,
/// a linked worktree,
/// and a user whose own configuration file holds a setting the reader declines.
/// The merge made through the wrapper is pushed,
/// and the trigger's record says it was handed over.
/// Before,
/// the watch never started and nothing said why.
#[test]
fn a_merge_is_pushed_for_a_user_whose_configuration_the_reader_cannot_prove() {
    let world: World = world("trigger-user-configuration");
    git(
        &world.fixture,
        &world.repo,
        &["config", "extensions.worktreeConfig", "true"],
    );
    git(
        &world.fixture,
        &world.repo,
        &["config", "push.default", "matching"],
    );
    git(
        &world.fixture,
        &world.repo,
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            world.fixture.root.join("linked").to_str().expect("UTF-8"),
        ],
    );
    let file: PathBuf = user_configuration(&world);
    let mut command = wrapped_commit(
        &world.fixture,
        world.repo.as_path(),
        &["merge", "--no-ff", "--no-edit", "topic"],
    );
    command
        .env("XDG_RUNTIME_DIR", &world.service.runtime)
        .env("GIT_CONFIG_GLOBAL", &file);
    let observed: Observed = observe(&mut command, b"");
    assert_pushed(&world, &observed);
    let record: String = std::fs::read_to_string(
        world
            .repo
            .join(".git/monochromatic-git-policy-cli-push-trigger.jsonl"),
    )
    .expect("the trigger's record");
    assert!(
        record.contains("\"outcome\":\"handed-over\"") && record.contains("\"command\":\"merge\""),
        "{record}"
    );
    remove_settled(&world.fixture);
}

/// A command that leaves nothing to push says why in the repository's record,
/// and prints nothing:
/// the merge finds nothing to merge,
/// so the tip did not move.
#[test]
fn a_declined_trigger_leaves_its_reason_in_the_record() {
    let world: World = world("trigger-record");
    git(
        &world.fixture,
        &world.repo,
        &["merge", "--quiet", "--ff-only", "topic"],
    );
    git(
        &world.fixture,
        &world.repo,
        &["push", "--quiet", "origin", "main"],
    );
    let observed: Observed = run(&world, &["merge", "topic"]);
    assert_eq!(observed.code, Some(0));
    let record: String = std::fs::read_to_string(
        world
            .repo
            .join(".git/monochromatic-git-policy-cli-push-trigger.jsonl"),
    )
    .expect("the trigger's record");
    assert!(
        record.contains("\"outcome\":\"declined\"")
            && record.contains("\"reason\":\"tip-unchanged\""),
        "{record}"
    );
    assert!(
        record.contains("\"branch\":\"refs/heads/main\""),
        "{record}"
    );
    let text: String = String::from_utf8_lossy(observed.stderr.as_slice()).into_owned();
    assert!(
        !text.contains("tip-unchanged"),
        "the terminal is not told: {text}"
    );
    remove_settled(&world.fixture);
}

/// A merge that stops on a conflict records that Git failed,
/// so a missing push after a failed command is explained too.
#[test]
fn a_failed_command_is_recorded_as_such() {
    let world: World = world("trigger-failed-record");
    git(&world.fixture, &world.repo, &["switch", "--quiet", "topic"]);
    std::fs::write(world.repo.join("a.txt"), "topic side\n").expect("a");
    git(
        &world.fixture,
        &world.repo,
        &["commit", "--quiet", "--all", "--message=topic edit"],
    );
    git(&world.fixture, &world.repo, &["switch", "--quiet", "main"]);
    std::fs::write(world.repo.join("a.txt"), "main side\n").expect("a");
    git(
        &world.fixture,
        &world.repo,
        &["commit", "--quiet", "--all", "--message=main edit"],
    );
    let observed: Observed = run(&world, &["merge", "--no-edit", "topic"]);
    assert_eq!(observed.code, Some(1));
    let record: String = std::fs::read_to_string(
        world
            .repo
            .join(".git/monochromatic-git-policy-cli-push-trigger.jsonl"),
    )
    .expect("the trigger's record");
    assert!(
        record.contains("\"reason\":\"command-failed\"") && record.contains("status 1"),
        "{record}"
    );
    // The file is shared by every worktree: the line names the worktree and the branch the failed command ran on.
    assert!(
        record.contains("\"branch\":\"refs/heads/main\""),
        "the branch is named: {record}"
    );
    let root: String = world.repo.to_string_lossy().into_owned();
    assert!(
        record.contains(
            format!(
                "\"worktree\":{}",
                git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote(root.as_str())
            )
            .as_str()
        ),
        "the worktree is named: {record}"
    );
    assert!(
        record.contains("\"instance\":\"") && record.contains("\"level\":\"info\""),
        "{record}"
    );
    remove_settled(&world.fixture);
}

/// A watch that cannot start (the head is detached) leaves its reason in the record too,
/// though the command itself runs.
#[test]
fn a_watch_that_could_not_start_is_recorded() {
    let world: World = world("trigger-detached-record");
    git(
        &world.fixture,
        &world.repo,
        &["switch", "--quiet", "--detach"],
    );
    let observed: Observed = run(&world, &["merge", "--no-ff", "--no-edit", "topic"]);
    assert_eq!(
        observed.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(observed.stderr.as_slice())
    );
    let record: String = std::fs::read_to_string(
        world
            .repo
            .join(".git/monochromatic-git-policy-cli-push-trigger.jsonl"),
    )
    .expect("the trigger's record");
    assert!(
        record.contains("\"reason\":\"head-detached\"") && record.contains("\"command\":\"merge\""),
        "{record}"
    );
    let root: String = world.repo.to_string_lossy().into_owned();
    assert!(
        record.contains(
            format!(
                "\"worktree\":{}",
                git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote(root.as_str())
            )
            .as_str()
        ),
        "the worktree is named: {record}"
    );
    remove_settled(&world.fixture);
}

/// Make `main` and `topic` edit one line differently,
/// publish `main`,
/// and merge `topic` into the branch `branch`,
/// which parks the merge;
/// then let `topic` take that branch's line,
/// so the parked merge lands on the next command.
fn park_a_merge_on(
    world: &World,
    branch: &str,
) {
    git(&world.fixture, &world.repo, &["switch", "--quiet", "topic"]);
    std::fs::write(world.repo.join("a.txt"), "topic side\n").expect("a");
    git(
        &world.fixture,
        &world.repo,
        &["commit", "--quiet", "--all", "--message=topic edit"],
    );
    git(&world.fixture, &world.repo, &["switch", "--quiet", branch]);
    std::fs::write(world.repo.join("a.txt"), "own side\n").expect("a");
    git(
        &world.fixture,
        &world.repo,
        &["commit", "--quiet", "--all", "--message=own edit"],
    );
    if branch == "main" {
        git(
            &world.fixture,
            &world.repo,
            &["push", "--quiet", "origin", "main"],
        );
    }
    let parked: Observed = run(world, &["merge", "--no-edit", "topic"]);
    assert_eq!(parked.code, Some(1), "the merge is parked");
    settle_service_work(world.repo.as_path());
    assert_eq!(push_records(world), 0, "a parked merge pushes nothing");
    git(&world.fixture, &world.repo, &["switch", "--quiet", "topic"]);
    std::fs::write(world.repo.join("a.txt"), "own side\n").expect("a");
    git(
        &world.fixture,
        &world.repo,
        &[
            "commit",
            "--quiet",
            "--all",
            "--message=topic takes the own line",
        ],
    );
    git(&world.fixture, &world.repo, &["switch", "--quiet", branch]);
}

/// The merge a later `status` lands is pushed by that command,
/// as the merge itself would have pushed it.
#[test]
fn a_parked_merge_a_later_command_lands_is_pushed() {
    let world: World = world("trigger-parked");
    park_a_merge_on(&world, "main");
    let remote_before: String = tip(&world, world.remote.as_path(), "main");
    let later: Observed = run(&world, &["status", "--short"]);
    assert_ne!(
        tip(&world, world.repo.as_path(), "main"),
        remote_before,
        "the later command landed the merge"
    );
    assert_pushed(&world, &later);
    remove_settled(&world.fixture);
}

/// The same on a branch with no upstream.
#[test]
fn a_parked_merge_landed_on_a_branch_without_an_upstream_is_pushed() {
    let world: World = world("trigger-parked-no-upstream");
    new_branch(&world);
    park_a_merge_on(&world, "loose");
    let later: Observed = run(&world, &["status", "--short"]);
    assert_loose_pushed(&world, &later);
    remove_settled(&world.fixture);
}

/// A merge saved because another program holds the index is finished by a later command,
/// which pushes it.
#[test]
fn a_merge_saved_behind_a_held_index_is_pushed_by_the_command_that_finishes_it() {
    let world: World = world("trigger-saved");
    let lock: PathBuf = world.repo.join(".git/index.lock");
    let whole: Vec<u8> = std::fs::read(world.repo.join(".git/index")).expect("the whole index");
    std::fs::write(&lock, whole).expect("another program's lock");
    let saved: Observed = run(&world, &["merge", "--no-ff", "--no-edit", "topic"]);
    let text: String = String::from_utf8_lossy(saved.stderr.as_slice()).into_owned();
    assert_eq!(saved.code, Some(0), "{text}");
    settle_service_work(world.repo.as_path());
    let remote_before: String = tip(&world, world.remote.as_path(), "main");
    assert_eq!(
        tip(&world, world.repo.as_path(), "main"),
        remote_before,
        "the merge is saved and the branch has not moved: {text}"
    );
    std::fs::remove_file(&lock).expect("the other program lets go");
    let later: Observed = run(&world, &["status", "--short"]);
    assert_ne!(
        tip(&world, world.repo.as_path(), "main"),
        remote_before,
        "the later command finished the merge"
    );
    assert_pushed(&world, &later);
    remove_settled(&world.fixture);
}

/// A saved merge somebody has since put on the branch without the wrapper:
/// the command that settles its record finds the branch naming it and pushes it.
#[test]
fn a_saved_merge_the_branch_already_names_is_pushed_by_the_command_that_settles_it() {
    let world: World = world("trigger-saved-landed");
    let lock: PathBuf = world.repo.join(".git/index.lock");
    let whole: Vec<u8> = std::fs::read(world.repo.join(".git/index")).expect("the whole index");
    std::fs::write(&lock, whole).expect("another program's lock");
    let saved: Observed = run(&world, &["merge", "--no-ff", "--no-edit", "topic"]);
    assert_eq!(saved.code, Some(0));
    settle_service_work(world.repo.as_path());
    std::fs::remove_file(&lock).expect("the other program lets go");
    let kept: String = String::from_utf8_lossy(
        &git(
            &world.fixture,
            &world.repo,
            &["for-each-ref", "--format=%(refname)", "refs/cli-git/kept"],
        )
        .stdout,
    )
    .trim()
    .to_owned();
    git(
        &world.fixture,
        &world.repo,
        &["merge", "--quiet", "--ff-only", kept.as_str()],
    );
    let later: Observed = run(&world, &["status", "--short"]);
    assert_pushed(&world, &later);
    remove_settled(&world.fixture);
}

/// A branch `side` that changes the last line of `lines.txt`,
/// and an unsaved edit of the person's to its first line,
/// so a merge of `side` carries the person's work.
fn a_merge_that_carries_an_edit(world: &World) {
    std::fs::write(
        world.repo.join("lines.txt"),
        "one\ntwo\nthree\nfour\nfive\n",
    )
    .expect("lines");
    git(&world.fixture, &world.repo, &["add", "lines.txt"]);
    git(
        &world.fixture,
        &world.repo,
        &["commit", "--quiet", "--message=lines"],
    );
    git(
        &world.fixture,
        &world.repo,
        &["push", "--quiet", "origin", "main"],
    );
    git(
        &world.fixture,
        &world.repo,
        &["switch", "--quiet", "--create", "side"],
    );
    std::fs::write(
        world.repo.join("lines.txt"),
        "one\ntwo\nthree\nfour\nfive side\n",
    )
    .expect("lines");
    git(
        &world.fixture,
        &world.repo,
        &["commit", "--quiet", "--all", "--message=side line"],
    );
    git(&world.fixture, &world.repo, &["switch", "--quiet", "main"]);
    std::fs::write(
        world.repo.join("lines.txt"),
        "one mine\ntwo\nthree\nfour\nfive\n",
    )
    .expect("the person's edit");
}

/// Kill a wrapped `merge --no-ff side` at `phase`.
fn kill_the_merge_at(
    world: &World,
    phase: &str,
) {
    let markers: PathBuf = world.fixture.root.join("markers");
    std::fs::create_dir(&markers).expect("markers");
    let mut command = wrapped_commit(
        &world.fixture,
        world.repo.as_path(),
        &["merge", "--no-ff", "--no-edit", "side"],
    );
    command.env("XDG_RUNTIME_DIR", &world.service.runtime).env(
        PHASE_SIGNAL_VARIABLE,
        format!("{phase}:kill:{}", markers.display()),
    );
    let killed: Observed = observe(&mut command, b"");
    assert_ne!(killed.code, Some(0), "the merge was killed");
    assert!(
        markers.join(format!("{phase}.reached")).exists(),
        "{phase} was reached"
    );
}

/// A merge whose branch moved and whose carried edit cannot go back,
/// because another program holds the index,
/// is on its branch:
/// the command that finds it so hands its push over,
/// lock or no lock.
#[test]
fn a_merge_on_its_branch_with_the_index_held_is_pushed() {
    let world: World = world("trigger-landed-held");
    a_merge_that_carries_an_edit(&world);
    kill_the_merge_at(&world, "merge-applied");
    let lock: PathBuf = world.repo.join(".git/index.lock");
    std::fs::write(&lock, b"").expect("another program's lock");
    let began: Instant = Instant::now();
    let later: Observed = run_with_environment(
        &world,
        &["status", "--short"],
        &[(MERGE_LOCK_CEILING_VARIABLE, CONTROL_CEILING_MILLIS)],
    );
    let took: Duration = began.elapsed();
    assert!(
        took >= CONTROL_CEILING && took < CONTROL_CEILING + CEILING_SLACK,
        "the lock is waited for to the control's ceiling, not the shipping minute: {took:?}"
    );
    assert_pushed(&world, &later);
    assert!(lock.exists(), "the lock stood throughout");
    std::fs::remove_file(&lock).expect("unlock");
    let _finished: Observed = run(&world, &["status", "--short"]);
    remove_settled(&world.fixture);
}

/// A merge that never reached its branch hands nothing over,
/// although another commit moved the branch and the index is held:
/// no command that adds commits asked for that commit to be pushed.
#[test]
fn a_merge_that_did_not_land_pushes_nothing_of_a_branch_somebody_else_moved() {
    let world: World = world("trigger-moved-held");
    a_merge_that_carries_an_edit(&world);
    let remote_before: String = tip(&world, world.remote.as_path(), "main");
    kill_the_merge_at(&world, "merge-cleared");
    git(
        &world.fixture,
        &world.repo,
        &["commit", "--quiet", "--allow-empty", "--message=another's"],
    );
    let lock: PathBuf = world.repo.join(".git/index.lock");
    std::fs::write(&lock, b"").expect("another program's lock");
    let began: Instant = Instant::now();
    let later: Observed = run_with_environment(
        &world,
        &["status", "--short"],
        &[(MERGE_LOCK_CEILING_VARIABLE, CONTROL_CEILING_MILLIS)],
    );
    let took: Duration = began.elapsed();
    assert!(
        took >= CONTROL_CEILING && took < CONTROL_CEILING + CEILING_SLACK,
        "the lock is waited for to the control's ceiling, not the shipping minute: {took:?}"
    );
    assert_not_pushed(&world, &later, remote_before.as_str());
    std::fs::remove_file(&lock).expect("unlock");
    let _finished: Observed = run(&world, &["status", "--short"]);
    remove_settled(&world.fixture);
}

/// Run a wrapped command that is killed at `phase`,
/// and require the phase to have been reached.
fn run_killed_at(
    world: &World,
    phase: &str,
    arguments: &[&str],
) {
    let markers: PathBuf = world.fixture.root.join(format!("markers-{phase}"));
    std::fs::create_dir(&markers).expect("markers");
    let mut command = wrapped_commit(&world.fixture, world.repo.as_path(), arguments);
    command.env("XDG_RUNTIME_DIR", &world.service.runtime).env(
        PHASE_SIGNAL_VARIABLE,
        format!("{phase}:kill:{}", markers.display()),
    );
    // Nothing is waited for here: what the killed command left may wait for the next command.
    let killed: Observed = observe_without_waiting_for_the_after_commit_work(&mut command, b"");
    assert_ne!(killed.code, Some(0), "the command was killed");
    assert!(
        markers.join(format!("{phase}.reached")).exists(),
        "{phase} was reached: {}",
        String::from_utf8_lossy(killed.stderr.as_slice())
    );
}

/// Leave `main` published,
/// with a file staged so a merge of `topic` goes the wrapper's own way.
/// Where `the_service_knows` the repository,
/// the commit goes through the wrapper,
/// which is how a running service learns to look at it by itself.
fn a_merge_the_wrapper_completes(
    world: &World,
    the_service_knows: bool,
) {
    std::fs::write(world.repo.join("main-side.txt"), "main\n").expect("file");
    git(&world.fixture, &world.repo, &["add", "main-side.txt"]);
    let commit: &[&str] = &[
        "commit",
        "--quiet",
        "--message=main side",
        "--",
        "main-side.txt",
    ];
    if the_service_knows {
        let made: Observed = run(world, commit);
        assert_eq!(
            made.code,
            Some(0),
            "{}",
            String::from_utf8_lossy(made.stderr.as_slice())
        );
        settle_service_work(world.repo.as_path());
    } else {
        git(&world.fixture, &world.repo, commit);
    }
    git(
        &world.fixture,
        &world.repo,
        &["push", "--quiet", "origin", "main"],
    );
    std::fs::write(world.repo.join("staged.txt"), "staged\n").expect("file");
    git(&world.fixture, &world.repo, &["add", "staged.txt"]);
}

/// A merge is killed once its branch has moved,
/// and the command that finishes it is killed once the step `phase` is reached:
/// a later command still finds the push owed,
/// and the merge is pushed.
fn the_push_survives_a_finishing_command_killed_at(
    name: &str,
    phase: &str,
    the_service_knows: bool,
) {
    let world: World = world(name);
    a_merge_the_wrapper_completes(&world, the_service_knows);
    let remote_before: String = tip(&world, world.remote.as_path(), "main");
    run_killed_at(
        &world,
        "merge-applied",
        &["merge", "--no-ff", "--no-edit", "topic"],
    );
    assert_ne!(
        tip(&world, world.repo.as_path(), "main"),
        remote_before,
        "the killed merge had moved the branch"
    );
    run_killed_at(&world, phase, &["status", "--short"]);
    if !the_service_knows {
        // A service that was never woken for this repository takes the record when a command wakes it, which a command does
        //  once the record has waited this long.
        std::thread::sleep(PUSH_QUEUED_AFTER + Duration::from_secs(1));
    }
    // A plain `status` is read by a person, so it says what waits and wakes the service.
    let later: Observed = run(&world, &["status"]);
    assert_pushed(&world, &later);
    remove_settled(&world.fixture);
}

/// Between the push record and the merge record's removal both stand.
#[test]
fn a_finishing_command_killed_between_the_two_records_still_owes_the_push() {
    the_push_survives_a_finishing_command_killed_at(
        "trigger-killed-between",
        "merge-push-owed",
        true,
    );
}

/// Once the merge record is gone the push record stands,
/// also where no running service knew the repository.
#[test]
fn a_finishing_command_killed_after_the_merge_record_went_still_owes_the_push() {
    the_push_survives_a_finishing_command_killed_at(
        "trigger-killed-removed",
        "merge-record-removed",
        false,
    );
}

/// The merge's own command,
/// killed once it removed its record,
/// left the push record behind too.
#[test]
fn a_merge_killed_after_its_record_went_still_owes_the_push() {
    let world: World = world("trigger-own-killed");
    a_merge_the_wrapper_completes(&world, true);
    run_killed_at(
        &world,
        "merge-record-removed",
        &["merge", "--no-ff", "--no-edit", "topic"],
    );
    let later: Observed = run(&world, &["status", "--short"]);
    assert_pushed(&world, &later);
    remove_settled(&world.fixture);
}
