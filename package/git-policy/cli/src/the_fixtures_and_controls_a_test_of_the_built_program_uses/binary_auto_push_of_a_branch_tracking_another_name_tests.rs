//! What:
//!  The backup push of a branch made with `git worktree add -b <branch> <path> origin/main`:
//!  its upstream has another name,
//!  so the push goes to its own name on `origin`,
//!  the remote it tracks,
//!  leaves the branch it tracks and the settings where they were,
//!  and reconciles with that branch of its own name only when this branch is known to have had it.
//! Why:
//!  A worktree added from `origin/main` tracks `main`,
//!  so under Git's default `simple` a plain push leaves the branch out,
//!  while the owner decided on 2026-12-29 that the automatic push backs it up under its own name;
//!  the built wrapper,
//!  a real commit service and a real bare remote prove what reaches the remote.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await wrapped('worktree', 'add', '-b', 'feature', path, 'origin/main');
//! await wrappedCommit({ cwd: path }); await untilSettled(path);
//! expect(remoteTip('feature')).toBe(commit); expect(remoteTip('main')).toBe(base);
//! ```

use super::commit::{
    remove_settled,
    wrapped_commit,
};
use super::support_observation_bound::line_bound_of;
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_fixture_service_start::service_runtime;
use crate::support_observation::observe;
use crate::support_observation_waiting_for_the_after_commit_work::settle_service_work;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_wrapped,
};
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Output;
use std::time::Duration;

/// The fault point after the service answered and before the wrapper's gate promoted the push.
const AFTER_ANSWER: &str = "after-answer";

/// A repository on `main` tracking a bare remote's `main`,
/// and the commit `main` holds there.
struct World {
    /// The fixture root that is removed when the control ends.
    fixture: Fixture,
    /// The main worktree.
    repo: PathBuf,
    /// The bare remote named `origin`.
    remote: PathBuf,
    /// The commit `main` held before the control's worktree was added.
    base: String,
}

/// The repository and bare remote every control of this file starts from.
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
    let base: String = oid(&fixture, &repo, "refs/heads/main");
    return World {
        fixture,
        repo,
        remote,
        base,
    };
}

/// The commit `reference` names in `directory`.
fn oid(
    fixture: &Fixture,
    directory: &Path,
    reference: &str,
) -> String {
    return String::from_utf8_lossy(&git(fixture, directory, &["rev-parse", reference]).stdout)
        .trim()
        .to_owned();
}

/// The object `reference` holds in `directory`,
/// or nothing when the reference is absent.
fn ref_tip(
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

/// The trimmed standard output of one native Git question.
fn text_of(output: &std::process::Output) -> String {
    return String::from_utf8_lossy(&output.stdout).trim().to_owned();
}

/// Add a linked worktree on a new branch tracking `origin/main`,
/// through the built wrapper,
/// and return its path.
fn linked_worktree_tracking_origin_main(
    fixture: &Fixture,
    repo: &Path,
    branch: &str,
) -> PathBuf {
    let linked: PathBuf = fixture.root.join("feature-worktree");
    let shown = run_wrapped(
        fixture,
        repo,
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            branch,
            linked.to_str().expect("UTF-8"),
            "origin/main",
        ],
    );
    assert_eq!(
        shown.code,
        Some(0),
        "the worktree add ended well: {}",
        String::from_utf8_lossy(&shown.stderr)
    );
    return linked;
}

/// Commit `content` as `file` in `linked` through the commit service,
/// wait until the service settles the push,
/// and return the new commit's name.
fn commit_through_service(
    fixture: &Fixture,
    linked: &Path,
    file: &str,
    content: &str,
) -> String {
    std::fs::write(linked.join(file), content).expect("the new file");
    git(fixture, linked, &["add", file]);
    let runtime: PathBuf = service_runtime(fixture).expect("the fixture's service runtime");
    let mut command = wrapped_commit(
        fixture,
        linked,
        &["commit", "--quiet", "-m", content.trim(), "--", file],
    );
    command.env("XDG_RUNTIME_DIR", runtime.as_path());
    let shown = observe(&mut command, b"");
    assert_eq!(
        shown.code,
        Some(0),
        "the wrapped commit ended well: {}",
        String::from_utf8_lossy(&shown.stderr)
    );
    settle_service_work(linked);
    return oid(fixture, linked, "HEAD");
}

/// Commit `content` as `file` in `linked` through the commit service,
/// ending the wrapper after the service answered so the push record stays held.
fn commit_through_service_and_die_after_the_answer(
    fixture: &Fixture,
    linked: &Path,
    file: &str,
    content: &str,
) -> String {
    std::fs::write(linked.join(file), content).expect("the new file");
    git(fixture, linked, &["add", file]);
    let runtime: PathBuf = service_runtime(fixture).expect("the fixture's service runtime");
    let mut command = wrapped_commit(
        fixture,
        linked,
        &["commit", "--quiet", "-m", content.trim(), "--", file],
    );
    command.env("XDG_RUNTIME_DIR", runtime.as_path());
    command.env(
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::FAULT_VARIABLE,
        AFTER_ANSWER,
    );
    let within: Duration = line_bound_of(&command).kept;
    let output: Output =
        output_of_within_bound(&mut command, within).expect("the wrapped commit runs");
    assert!(
        !output.status.success(),
        "the wrapper was killed at the fault point: {:?}",
        output.status
    );
    return oid(fixture, linked, "HEAD");
}

/// What the branch still tracks and what the remote is told after a push:
/// the own-name branch on the remote at `remote_tip`,
/// `main` unmoved,
/// the upstream settings unchanged,
/// and no notice of a push that was not made.
fn assert_backed_up_under_its_own_name(
    world: &World,
    linked: &Path,
    branch: &str,
    remote_tip: &str,
) {
    let remote_branch: String = format!("refs/heads/{branch}");
    assert_eq!(
        ref_tip(
            &world.fixture,
            world.remote.as_path(),
            remote_branch.as_str()
        )
        .as_deref(),
        Some(remote_tip),
        "the remote's branch of the same name holds what the auto-push published"
    );
    assert_eq!(
        ref_tip(&world.fixture, world.remote.as_path(), "refs/heads/main").as_deref(),
        Some(world.base.as_str()),
        "the branch the worktree started from did not move"
    );
    let remote_key: String = format!("branch.{branch}.remote");
    assert_eq!(
        text_of(&git(
            &world.fixture,
            linked,
            &["config", "--get", remote_key.as_str()],
        )),
        "origin",
        "the remote the branch tracks is unchanged"
    );
    let merge_key: String = format!("branch.{branch}.merge");
    assert_eq!(
        text_of(&git(
            &world.fixture,
            linked,
            &["config", "--get", merge_key.as_str()],
        )),
        "refs/heads/main",
        "the branch is still tracked as the person's settings say it is"
    );
    let upstream_question: String = format!("{branch}@{{upstream}}");
    assert_eq!(
        text_of(&git(
            &world.fixture,
            linked,
            &["rev-parse", "--abbrev-ref", upstream_question.as_str()],
        )),
        "origin/main",
        "the branch still follows main"
    );
    let shown = run_wrapped(&world.fixture, linked, &["status", "--short"]);
    let text: String = String::from_utf8_lossy(&shown.stderr).into_owned();
    assert_eq!(shown.code, Some(0), "{text}");
    assert!(
        !text.contains("was not made") && !text.contains("was not pushed"),
        "no notice of a push that was not made: {text}"
    );
}

/// A first commit on a linked worktree whose branch tracks `main` reaches the remote's branch of its own name,
/// leaves `main` and the branch's settings where they were,
/// and prints no notice of a push that was not made.
#[test]
fn a_branch_whose_upstream_has_another_name_is_pushed_under_its_own_name() {
    let world: World = world("auto-push-other-name-first");
    let branch: &str = "feature";
    let linked: PathBuf = linked_worktree_tracking_origin_main(&world.fixture, &world.repo, branch);
    let remote_branch: String = format!("refs/heads/{branch}");
    assert_eq!(
        ref_tip(&world.fixture, &world.remote, remote_branch.as_str()),
        None,
        "the remote holds no branch of that name before the first push"
    );
    let commit: String = commit_through_service(
        &world.fixture,
        linked.as_path(),
        "feature.txt",
        "feature work\n",
    );
    assert_backed_up_under_its_own_name(&world, linked.as_path(), branch, commit.as_str());
    remove_settled(&world.fixture);
}

/// What:
///  A commit the service pushed to the branch's own remote branch is not named held,
///  and a later commit whose command died before its gate is still named held.
/// Why:
///  The branch follows `main` while the service pushes to `origin/<branch>`,
///  so the held line must settle on that remote-tracking reference,
///  and a commit that is absent from it must still be named.
#[test]
fn a_pushed_commit_is_not_named_held_while_a_second_held_commit_is() {
    let world: World = world("auto-push-other-name-lines");
    let branch: &str = "feature";
    let linked: PathBuf = linked_worktree_tracking_origin_main(&world.fixture, &world.repo, branch);
    let first: String = commit_through_service_and_die_after_the_answer(
        &world.fixture,
        linked.as_path(),
        "first.txt",
        "first work\n",
    );
    let second: String = commit_through_service(
        &world.fixture,
        linked.as_path(),
        "second.txt",
        "second work\n",
    );
    let remote_branch: String = format!("refs/heads/{branch}");
    assert_eq!(
        ref_tip(&world.fixture, &world.remote, remote_branch.as_str()).as_deref(),
        Some(second.as_str()),
        "the service push carried both commits to the branch's own remote branch"
    );
    let settled = run_wrapped(&world.fixture, linked.as_path(), &["status", "--short"]);
    let text: String = String::from_utf8_lossy(&settled.stderr).into_owned();
    assert!(
        !text.contains(first.as_str()),
        "the pushed commit is not named held or queued: {text}"
    );
    let third: String = commit_through_service_and_die_after_the_answer(
        &world.fixture,
        linked.as_path(),
        "third.txt",
        "third work\n",
    );
    let held = run_wrapped(&world.fixture, linked.as_path(), &["status", "--short"]);
    let held_text: String = String::from_utf8_lossy(&held.stderr).into_owned();
    assert!(
        held_text.contains(third.as_str()),
        "the second held commit is named: {held_text}"
    );
    assert!(
        !held_text.contains(first.as_str()) && !held_text.contains(second.as_str()),
        "the pushed commits are not named held: {held_text}"
    );
    remove_settled(&world.fixture);
}

/// Clone `world.remote` into a fresh folder of the fixture named `name`.
fn clone_other(
    world: &World,
    name: &str,
) -> PathBuf {
    let other: PathBuf = world.fixture.root.join(name);
    git(
        &world.fixture,
        world.fixture.root.as_path(),
        &[
            "clone",
            "--quiet",
            world.remote.to_str().expect("UTF-8"),
            other.to_str().expect("UTF-8"),
        ],
    );
    return other;
}

/// Switch `other` to a new branch `branch` with `file` committed and push it to `origin`.
fn commit_and_push_branch(
    world: &World,
    other: &Path,
    branch: &str,
    file: &str,
    content: &str,
) -> String {
    git(
        &world.fixture,
        other,
        &["switch", "--quiet", "--create", branch],
    );
    std::fs::write(other.join(file), content).expect("the branch file");
    git(&world.fixture, other, &["add", file]);
    git(
        &world.fixture,
        other,
        &["commit", "--quiet", "--message=branch work", "--", file],
    );
    git(
        &world.fixture,
        other,
        &["push", "--quiet", "origin", branch],
    );
    return oid(&world.fixture, other, "HEAD");
}

/// The working tree of `directory` holds no uncommitted change.
fn assert_clean_worktree(
    fixture: &Fixture,
    directory: &Path,
    what: &str,
) {
    let status = git(fixture, directory, &["status", "--porcelain=v1"]);
    assert!(
        status.stdout.is_empty(),
        "{what}: {}",
        String::from_utf8_lossy(&status.stdout)
    );
}

/// What:
///  Assert that a foreign branch of the same name was not reconciled:
///  the local branch and worktree keep the local commit,
///  the remote branch keeps its own commits,
///  and the notice names the remote branch and the ways out.
/// Why:
///  These are the three places the automatic push could have fetched into,
///  merged or moved if the branch treated a foreign remote branch as its own.
fn assert_foreign_branch_was_not_reconciled(
    world: &World,
    linked: &Path,
    branch: &str,
    local_commit: &str,
    remote_tip: &str,
    main_tip: &str,
) {
    let local_branch: String = format!("refs/heads/{branch}");
    assert_eq!(
        oid(&world.fixture, &world.repo, local_branch.as_str()),
        local_commit,
        "the local branch kept the commit the automatic push could not place"
    );
    assert_eq!(
        oid(&world.fixture, linked, "HEAD"),
        local_commit,
        "the worktree kept its commit"
    );
    assert_clean_worktree(&world.fixture, linked, "the worktree stayed clean");
    let remote_branch: String = format!("refs/heads/{branch}");
    assert_eq!(
        ref_tip(
            &world.fixture,
            world.remote.as_path(),
            remote_branch.as_str()
        )
        .as_deref(),
        Some(remote_tip),
        "the remote's branch of the same name kept its other commits"
    );
    assert_eq!(
        ref_tip(&world.fixture, world.remote.as_path(), "refs/heads/main").as_deref(),
        Some(main_tip),
        "the branch the worktree tracks did not move"
    );
    let shown = run_wrapped(&world.fixture, linked, &["status", "--short"]);
    let text: String = String::from_utf8_lossy(&shown.stderr).into_owned();
    assert_eq!(shown.code, Some(0), "{text}");
    assert!(
        text.contains("with other commits is already on"),
        "the notice names the remote branch of this name: {text}"
    );
    assert!(
        text.contains("exists only here") || text.contains("only on this computer"),
        "the notice says the commit is only on this computer when it is: {text}"
    );
    assert!(
        text.contains("git push") && text.contains("git merge"),
        "the notice gives the ways out as commands: {text}"
    );
    remove_settled(&world.fixture);
}

/// What:
///  A foreign branch of the same name sharing a common ancestor is not merged,
///  fetched into the branch or moved;
///  the rejection stays and the notice names the ways out.
/// Why:
///  The branch was made from `origin/main` and never pushed to `origin/feature`,
///  so another branch of that name on the remote is not this branch's own.
#[test]
fn a_foreign_branch_of_the_same_name_with_a_common_ancestor_is_not_merged() {
    let world: World = world("auto-push-foreign-common-ancestor");
    let branch: &str = "feature";
    let other: PathBuf = clone_other(&world, "other");
    let other_tip: String =
        commit_and_push_branch(&world, other.as_path(), branch, "other.txt", "other work\n");
    let linked: PathBuf = linked_worktree_tracking_origin_main(&world.fixture, &world.repo, branch);
    let commit: String = commit_through_service(
        &world.fixture,
        linked.as_path(),
        "local.txt",
        "local work\n",
    );
    assert_foreign_branch_was_not_reconciled(
        &world,
        linked.as_path(),
        branch,
        commit.as_str(),
        other_tip.as_str(),
        world.base.as_str(),
    );
}

/// What:
///  A foreign branch of the same name with unrelated history is not merged,
///  fetched into the branch or moved.
/// Why:
///  Histories sharing no commit are merged only when the branch follows the remote branch,
///  or is known to have had it;
///  this branch was never pushed to it.
#[test]
fn a_foreign_branch_of_the_same_name_with_unrelated_history_is_not_merged() {
    let world: World = world("auto-push-foreign-unrelated");
    let branch: &str = "feature";
    let other: PathBuf = clone_other(&world, "other");
    git(
        &world.fixture,
        other.as_path(),
        &["switch", "--quiet", "--orphan", branch],
    );
    git(
        &world.fixture,
        other.as_path(),
        &["rm", "--quiet", "--cached", "-r", "--ignore-unmatch", "."],
    );
    std::fs::write(other.join("orphan.txt"), "unrelated work\n").expect("the orphan file");
    git(&world.fixture, other.as_path(), &["add", "orphan.txt"]);
    git(
        &world.fixture,
        other.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=unrelated work",
            "--",
            "orphan.txt",
        ],
    );
    git(
        &world.fixture,
        other.as_path(),
        &["push", "--quiet", "origin", branch],
    );
    let other_tip: String = oid(&world.fixture, other.as_path(), "HEAD");
    let linked: PathBuf = linked_worktree_tracking_origin_main(&world.fixture, &world.repo, branch);
    let commit: String = commit_through_service(
        &world.fixture,
        linked.as_path(),
        "local.txt",
        "local work\n",
    );
    assert_foreign_branch_was_not_reconciled(
        &world,
        linked.as_path(),
        branch,
        commit.as_str(),
        other_tip.as_str(),
        world.base.as_str(),
    );
}

/// What:
///  A left-over branch whose work reached `main` in another form is not merged.
/// Why:
///  The branch on the remote holds other commits,
///  and this branch was never pushed to it;
///  the work already on `main` does not make it this branch's own remote branch.
#[test]
fn a_left_over_branch_whose_work_reached_main_in_another_form_is_not_merged() {
    let world: World = world("auto-push-left-over");
    let branch: &str = "feature";
    let other: PathBuf = clone_other(&world, "other");
    let left_over: String = commit_and_push_branch(
        &world,
        other.as_path(),
        branch,
        "left-over.txt",
        "left over work\n",
    );
    git(
        &world.fixture,
        other.as_path(),
        &["switch", "--quiet", "main"],
    );
    std::fs::write(other.join("left-over.txt"), "left over work\n").expect("the landed file");
    git(&world.fixture, other.as_path(), &["add", "left-over.txt"]);
    git(
        &world.fixture,
        other.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=left over work on main",
            "--",
            "left-over.txt",
        ],
    );
    git(
        &world.fixture,
        other.as_path(),
        &["push", "--quiet", "origin", "main"],
    );
    let main_tip: String = oid(&world.fixture, other.as_path(), "HEAD");
    git(
        &world.fixture,
        world.repo.as_path(),
        &["fetch", "--quiet", "origin"],
    );
    let linked: PathBuf = linked_worktree_tracking_origin_main(&world.fixture, &world.repo, branch);
    let commit: String = commit_through_service(
        &world.fixture,
        linked.as_path(),
        "local.txt",
        "local work\n",
    );
    assert_foreign_branch_was_not_reconciled(
        &world,
        linked.as_path(),
        branch,
        commit.as_str(),
        left_over.as_str(),
        main_tip.as_str(),
    );
}

/// What:
///  A foreign branch of the same name under `push.default=current` is not merged either.
/// Why:
///  `current` has pushed a branch to its own name for longer,
///  and the same rule holds there.
#[test]
fn a_foreign_branch_of_the_same_name_is_not_merged_under_push_default_current() {
    let world: World = world("auto-push-foreign-current");
    let branch: &str = "feature";
    let other: PathBuf = clone_other(&world, "other");
    let other_tip: String =
        commit_and_push_branch(&world, other.as_path(), branch, "other.txt", "other work\n");
    let linked: PathBuf = linked_worktree_tracking_origin_main(&world.fixture, &world.repo, branch);
    git(
        &world.fixture,
        linked.as_path(),
        &["config", "push.default", "current"],
    );
    let commit: String = commit_through_service(
        &world.fixture,
        linked.as_path(),
        "local.txt",
        "local work\n",
    );
    assert_foreign_branch_was_not_reconciled(
        &world,
        linked.as_path(),
        branch,
        commit.as_str(),
        other_tip.as_str(),
        world.base.as_str(),
    );
}

/// What:
///  Run one control of the branch's own earlier push:
///  the branch's first commit reached `origin/feature`,
///  another clone built on that commit and pushed it,
///  and the branch's second commit is reconciled with that branch.
/// Why:
///  The remote branch descends from a commit this branch pushed,
///  so it is the branch's own,
///  whether or not a fetch has moved the shared remote-tracking reference.
fn a_branchs_own_earlier_push_built_on_by_another_computer(
    name: &str,
    fetch_in_between: bool,
) {
    let world: World = world(name);
    let branch: &str = "feature";
    let linked: PathBuf = linked_worktree_tracking_origin_main(&world.fixture, &world.repo, branch);
    let first: String = commit_through_service(
        &world.fixture,
        linked.as_path(),
        "first.txt",
        "first work\n",
    );
    let remote_branch: String = format!("refs/heads/{branch}");
    assert_eq!(
        ref_tip(
            &world.fixture,
            world.remote.as_path(),
            remote_branch.as_str()
        )
        .as_deref(),
        Some(first.as_str()),
        "the branch's first commit reached the remote branch of its own name"
    );
    let other: PathBuf = clone_other(&world, "other");
    let track: String = format!("origin/{branch}");
    git(
        &world.fixture,
        other.as_path(),
        &[
            "switch",
            "--quiet",
            "--create",
            branch,
            "--track",
            track.as_str(),
        ],
    );
    std::fs::write(other.join("built-on.txt"), "built on the first push\n")
        .expect("the other computer's file");
    git(&world.fixture, other.as_path(), &["add", "built-on.txt"]);
    git(
        &world.fixture,
        other.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=built on the first push",
            "--",
            "built-on.txt",
        ],
    );
    git(
        &world.fixture,
        other.as_path(),
        &["push", "--quiet", "origin", branch],
    );
    let other_tip: String = oid(&world.fixture, other.as_path(), "HEAD");
    if fetch_in_between {
        git(
            &world.fixture,
            world.repo.as_path(),
            &["fetch", "--quiet", "origin"],
        );
        let tracking: String = format!("refs/remotes/origin/{branch}");
        assert_eq!(
            ref_tip(&world.fixture, world.repo.as_path(), tracking.as_str()).as_deref(),
            Some(other_tip.as_str()),
            "the fetch in another worktree moved the shared tracking reference"
        );
    }
    let second: String = commit_through_service(
        &world.fixture,
        linked.as_path(),
        "second.txt",
        "second work\n",
    );
    let published: String = ref_tip(
        &world.fixture,
        world.remote.as_path(),
        remote_branch.as_str(),
    )
    .expect("the remote's branch exists after the push");
    assert_eq!(published, second, "the branch followed the published merge");
    assert_ne!(
        published, other_tip,
        "the remote's branch moved past the commit the other computer pushed"
    );
    let parents_output = git(
        &world.fixture,
        world.remote.as_path(),
        &["rev-list", "--parents", "-n", "1", published.as_str()],
    );
    let parents_text = String::from_utf8_lossy(&parents_output.stdout);
    let parents: Vec<&str> = parents_text.split_whitespace().collect();
    assert_eq!(
        parents.len(),
        3,
        "the published commit is a merge of two parents: {parents:?}"
    );
    assert_eq!(
        parents[0], published,
        "the published commit is the merge itself"
    );
    assert!(
        parents[1..].contains(&other_tip.as_str()),
        "the merge keeps the commit the other computer pushed: {parents:?}"
    );
    let local_branch: String = format!("refs/heads/{branch}");
    assert_eq!(
        oid(&world.fixture, &world.repo, local_branch.as_str()),
        published,
        "the local branch followed the published merge"
    );
    assert_eq!(
        oid(&world.fixture, &linked, "HEAD"),
        published,
        "the worktree followed the published merge"
    );
    assert_clean_worktree(
        &world.fixture,
        linked.as_path(),
        "the worktree followed the merge",
    );
    assert_backed_up_under_its_own_name(&world, linked.as_path(), branch, published.as_str());
    remove_settled(&world.fixture);
}

/// A branch whose own earlier push another computer built on is reconciled without a fetch.
#[test]
fn a_branchs_own_earlier_push_built_on_by_another_computer_is_reconciled() {
    a_branchs_own_earlier_push_built_on_by_another_computer("auto-push-own-earlier-push", false);
}

/// A branch whose own earlier push another computer built on is reconciled after a fetch moved the tracking reference.
#[test]
fn a_branchs_own_earlier_push_built_on_by_another_computer_after_a_fetch_is_reconciled() {
    a_branchs_own_earlier_push_built_on_by_another_computer(
        "auto-push-own-earlier-push-fetched",
        true,
    );
}
