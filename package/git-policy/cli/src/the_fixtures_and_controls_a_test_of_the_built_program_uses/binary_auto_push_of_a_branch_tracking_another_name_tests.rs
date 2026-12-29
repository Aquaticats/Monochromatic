//! What:
//!  The backup push of a branch made with `git worktree add -b <branch> <path> origin/main`:
//!  its upstream has another name,
//!  so the push goes to its own name on `origin`,
//!  the remote it tracks,
//!  leaves the branch it tracks and the settings where they were,
//!  and reconciles with that branch of its own name when it moved on meanwhile.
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

/// When the remote's branch of the branch's own name moved on meanwhile,
/// the auto-push reconciles with that branch and publishes a merge into it,
/// never merging the differently named branch the worktree tracks,
/// and the branch still follows `main`.
#[test]
fn a_branch_whose_upstream_has_another_name_reconciles_with_its_own_remote_branch() {
    let world: World = world("auto-push-other-name-moved");
    let branch: &str = "feature";
    let other: PathBuf = world.fixture.root.join("other");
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
    git(
        &world.fixture,
        other.as_path(),
        &["switch", "--quiet", "--create", branch],
    );
    std::fs::write(other.join("remote.txt"), "remote side\n").expect("the remote file");
    git(&world.fixture, other.as_path(), &["add", "remote.txt"]);
    git(
        &world.fixture,
        other.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=remote side",
            "--",
            "remote.txt",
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
        "local side\n",
    );
    let remote_branch: String = format!("refs/heads/{branch}");
    let published: String = ref_tip(
        &world.fixture,
        world.remote.as_path(),
        remote_branch.as_str(),
    )
    .expect("the remote's branch exists after the push");
    assert_ne!(
        published, other_tip,
        "the remote's branch moved past the commit the other clone pushed"
    );
    for ancestor in [other_tip.as_str(), commit.as_str()] {
        git(
            &world.fixture,
            world.remote.as_path(),
            &["merge-base", "--is-ancestor", ancestor, published.as_str()],
        );
    }
    let local_branch: String = format!("refs/heads/{branch}");
    assert_eq!(
        oid(&world.fixture, &world.repo, local_branch.as_str()),
        published,
        "the local branch followed the published merge"
    );
    assert_backed_up_under_its_own_name(&world, linked.as_path(), branch, published.as_str());
    remove_settled(&world.fixture);
}
