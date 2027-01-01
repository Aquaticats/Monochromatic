//! Binary-level controls for an explicit `git push` that lost a race to another session:
//!  the built executable merges what landed on the remote,
//! publishes the merge through its own push,
//! and leaves every other failure exactly as Git reported it.
//! A recording `pre-receive` hook in the bare origin (a server-side hook,
//! which a local-path remote runs itself) shows
//!  which pushes reached the origin and whether each carried the marker of a stacked push.
//! No hook of the pushing repository is used:
//! the wrapper runs no configured hook.

/// The harness's own reading of the bound one command's line states,
/// and the wait it keeps over a child with two pipes of its own.
use super::support_observation_bound::{
    line_bound_of,
    wait_under_bound,
};
/// The fixture's wrapped Git command builder,
/// which gives the command a hermetic environment and the wrapper first on `PATH`.
use crate::support::wrapped;
use crate::support_fixture_directories::{
    fixture,
    remove,
};
use crate::support_fixture_service::Fixture;
/// The observed ending of a bounded command,
/// and the bounded observer that gives it a time bound and captures both streams.
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_observation_bound_what_the_wait_answers_with::Answer;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_direct,
    run_wrapped,
    stderr_of,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::ffi::OsStr;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// A repository,
/// its bare origin,
/// a second clone that wins races,
/// and the hook's record.
struct Race {
    /// The pushing repository.
    repo: PathBuf,
    /// The bare origin.
    origin: PathBuf,
    /// The clone another session pushes from.
    rival: PathBuf,
    /// The file the origin's `pre-receive` hook appends to.
    record: PathBuf,
}

/// Install a `pre-receive` hook in the bare origin that records the marker and every received object,
/// and exits with `exit_when_stacked` when it runs inside a stacked push and `0` otherwise.
fn install_hook(
    origin: &Path,
    record: &Path,
    exit_when_stacked: i32,
) {
    let hooks: PathBuf = origin.join("hooks");
    std::fs::create_dir_all(&hooks).expect("hooks directory");
    let hook: PathBuf = hooks.join("pre-receive");
    let source = format!(
        "#!/bin/sh\n\
         printf 'marker=%s\\n' \"${{CLI_GIT_STACKED_PUSH-unset}}\" >> '{record}'\n\
         while read old_oid new_oid ref_name; do printf 'pushed=%s\\n' \"$new_oid\" >> '{record}'; done\n\
         [ \"${{CLI_GIT_STACKED_PUSH-}}\" = 1 ] && exit {exit_when_stacked}\n\
         exit 0\n",
        record = record.display(),
    );
    std::fs::write(&hook, source).expect("hook source");
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).expect("hook mode");
}

/// Commit `text` to `name` with real Git,
/// so no auto-push runs.
fn commit(
    fixture: &Fixture,
    repo: &Path,
    name: &str,
    text: &str,
) {
    std::fs::write(repo.join(name), text).expect("fixture file");
    git(fixture, repo, &["add", "--", name]);
    git(
        fixture,
        repo,
        &[
            "commit",
            "--quiet",
            &format!("--message={name}"),
            "--",
            name,
        ],
    );
}

/// Build the fixture:
/// `main` on the origin,
/// one clone that wins races,
/// and the pushing repository one commit ahead of an origin that has since moved.
fn race(
    fixture: &Fixture,
    hook_exit_when_stacked: i32,
) -> Race {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    let origin: PathBuf = fixture.root.join("origin.git");
    git(
        fixture,
        fixture.root.as_path(),
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            "origin.git",
        ],
    );
    git(
        fixture,
        repo.as_path(),
        &["remote", "add", "origin", origin.to_str().expect("utf-8")],
    );
    git(
        fixture,
        repo.as_path(),
        &["push", "--quiet", "origin", "main"],
    );
    let rival: PathBuf = fixture.root.join("rival");
    git(
        fixture,
        fixture.root.as_path(),
        &["clone", "--quiet", origin.to_str().expect("utf-8"), "rival"],
    );
    commit(fixture, rival.as_path(), "rival.txt", "rival\n");
    git(
        fixture,
        rival.as_path(),
        &["push", "--quiet", "origin", "HEAD:main"],
    );
    commit(fixture, repo.as_path(), "local.txt", "local\n");
    let record: PathBuf = fixture.root.join("hook-record.txt");
    install_hook(origin.as_path(), record.as_path(), hook_exit_when_stacked);
    return Race {
        repo,
        origin,
        rival,
        record,
    };
}

/// The commit a ref names in a repository.
fn oid(
    fixture: &Fixture,
    repo: &Path,
    name: &str,
) -> String {
    return String::from_utf8_lossy(&git(fixture, repo, &["rev-parse", name]).stdout)
        .trim()
        .to_owned();
}

/// Whether `ancestor` is reachable from `descendant` in the origin.
fn reachable(
    fixture: &Fixture,
    race: &Race,
    ancestor: &str,
    descendant: &str,
) -> bool {
    let mut command: std::process::Command = crate::support_native_git_command::direct(fixture);
    command
        .current_dir(&race.origin)
        .args(["merge-base", "--is-ancestor", ancestor, descendant]);
    // The wait reads only the status, and its bound is the one the command's own line states
    //  (`NATIVE_GIT_BOUND_SECONDS`, the supervisor's shared backstop), read by the harness's own reader of that line.
    let within: Duration = line_bound_of(&command).kept;
    return output_of_within_bound(&mut command, within)
        .expect("git")
        .status
        .success();
}

/// The hook's record,
/// one entry per line.
fn record_lines(race: &Race) -> Vec<String> {
    return std::fs::read_to_string(&race.record)
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect();
}

/// How many times the hook ran,
/// one `marker=` line each.
fn hook_runs(race: &Race) -> usize {
    return record_lines(race)
        .iter()
        .filter(|line| {
            return line.starts_with("marker=");
        })
        .count();
}

/// Whether a push that carried the stacked-push marker reached the hook.
fn stacked_push_ran(race: &Race) -> bool {
    return record_lines(race).iter().any(|line| {
        return line == "marker=1";
    });
}

/// A push that lost a race is published as a merge,
/// and Git's own report of the loss is still on standard error.
#[test]
fn a_push_that_lost_a_race_is_published_as_a_merge_through_the_gates() {
    let fixture = fixture("stack-lost-race");
    let race = race(&fixture, 0);
    let landed = oid(&fixture, race.repo.as_path(), "HEAD");
    let observed = run_wrapped(
        &fixture,
        race.repo.as_path(),
        &["push", "origin", "HEAD:main"],
    );
    let stderr = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{stderr}");
    assert!(
        stderr.contains("[rejected]"),
        "Git's own report is unchanged: {stderr}"
    );
    assert!(
        stderr.contains("monochromatic-git-policy-cli: push: origin/main had new commits"),
        "{stderr}"
    );
    let published = oid(&fixture, race.origin.as_path(), "main");
    assert!(reachable(&fixture, &race, &landed, &published));
    assert!(reachable(
        &fixture,
        &race,
        &oid(&fixture, race.rival.as_path(), "HEAD"),
        &published
    ));
    let lines = record_lines(&race);
    // Only the stacked merge push reaches the origin's hook: Git rejects the typed push before it sends anything,
    //  and the wrapper's dry-run probes send nothing.
    assert_eq!(hook_runs(&race), 1, "{lines:?}");
    assert!(
        stacked_push_ran(&race),
        "the merge went through a stacked push: {lines:?}"
    );
    assert!(
        lines.contains(&format!("pushed={published}")),
        "the origin's hook saw the merge: {lines:?}"
    );
    remove(&fixture);
}

/// A gate that refuses the merge stops the stacking:
/// the origin is untouched and the refusal's status stands.
#[test]
fn a_gate_that_refuses_the_merge_stops_the_stacking() {
    let fixture = fixture("stack-gate-refuses");
    let race = race(&fixture, 1);
    let before = oid(&fixture, race.origin.as_path(), "main");
    let observed = run_wrapped(
        &fixture,
        race.repo.as_path(),
        &["push", "origin", "HEAD:main"],
    );
    let stderr = stderr_of(&observed);
    assert_eq!(observed.code, Some(1), "{stderr}");
    assert_eq!(oid(&fixture, race.origin.as_path(), "main"), before);
    assert!(!stderr.contains("had new commits"), "{stderr}");
    assert!(
        stacked_push_ran(&race),
        "the merge was pushed through a stacked push and the origin's hook refused it: {:?}",
        record_lines(&race)
    );
    remove(&fixture);
}

/// A dry run is forwarded as it is:
/// nothing is published and no stacked push runs.
#[test]
fn a_dry_run_runs_no_stacked_push() {
    let fixture = fixture("stack-ineligible");
    let race = race(&fixture, 0);
    let before = oid(&fixture, race.origin.as_path(), "main");
    let observed = run_wrapped(
        &fixture,
        race.repo.as_path(),
        &["push", "--dry-run", "origin", "HEAD:main"],
    );
    assert_eq!(oid(&fixture, race.origin.as_path(), "main"), before);
    assert!(!stderr_of(&observed).contains("had new commits"));
    assert!(
        !stacked_push_ran(&race),
        "a dry run runs no stacked push: {:?}",
        record_lines(&race)
    );
    remove(&fixture);
}

/// A real conflict publishes nothing and names the paths.
#[test]
fn a_conflict_publishes_nothing_and_names_the_paths() {
    let fixture = fixture("stack-conflict");
    let race = race(&fixture, 0);
    commit(&fixture, race.rival.as_path(), "same.txt", "rival side\n");
    git(
        &fixture,
        race.rival.as_path(),
        &["push", "--quiet", "origin", "HEAD:main"],
    );
    commit(&fixture, race.repo.as_path(), "same.txt", "local side\n");
    let before = oid(&fixture, race.origin.as_path(), "main");
    let observed = run_wrapped(
        &fixture,
        race.repo.as_path(),
        &["push", "origin", "HEAD:main"],
    );
    let stderr = stderr_of(&observed);
    assert_eq!(observed.code, Some(1), "{stderr}");
    assert!(stderr.contains("conflicts in: same.txt"), "{stderr}");
    assert_eq!(oid(&fixture, race.origin.as_path(), "main"), before);
    remove(&fixture);
}

/// The whole message of the commit `commit` in `repo`.
fn message_of(
    fixture: &Fixture,
    repo: &Path,
    commit: &str,
) -> String {
    return String::from_utf8_lossy(
        &git(
            fixture,
            repo,
            &["log", "--max-count=1", "--format=%B", commit],
        )
        .stdout,
    )
    .trim_end()
    .to_owned();
}

/// The fixture of a typed push that lost a race on a branch this worktree does not have checked out:
/// `main` is checked out,
/// `feat/topic` is one commit ahead of an origin `feat/topic` that the rival clone moved,
/// and the origin's hook records every push it receives.
fn a_branch_that_is_not_checked_out(
    fixture: &Fixture,
    hook_exit_when_stacked: i32,
) -> Race {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    let origin: PathBuf = fixture.root.join("origin.git");
    git(
        fixture,
        fixture.root.as_path(),
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            "origin.git",
        ],
    );
    commit(fixture, repo.as_path(), "base.txt", "base\n");
    git(
        fixture,
        repo.as_path(),
        &["remote", "add", "origin", origin.to_str().expect("utf-8")],
    );
    git(
        fixture,
        repo.as_path(),
        &["push", "--quiet", "--set-upstream", "origin", "main"],
    );
    git(
        fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "feat/topic"],
    );
    commit(fixture, repo.as_path(), "feature.txt", "feature\n");
    git(
        fixture,
        repo.as_path(),
        &["push", "--quiet", "--set-upstream", "origin", "feat/topic"],
    );
    let rival: PathBuf = fixture.root.join("rival");
    git(
        fixture,
        fixture.root.as_path(),
        &["clone", "--quiet", origin.to_str().expect("utf-8"), "rival"],
    );
    git(
        fixture,
        rival.as_path(),
        &["switch", "--quiet", "feat/topic"],
    );
    commit(fixture, rival.as_path(), "rival.txt", "rival\n");
    git(
        fixture,
        rival.as_path(),
        &["push", "--quiet", "origin", "feat/topic"],
    );
    commit(fixture, repo.as_path(), "local.txt", "local\n");
    // The worktree goes back to `main`, so the branch the push sends is one no worktree holds.
    git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    let record: PathBuf = fixture.root.join("hook-record.txt");
    install_hook(origin.as_path(), record.as_path(), hook_exit_when_stacked);
    return Race {
        repo,
        origin,
        rival,
        record,
    };
}

/// What:
///  A typed push of a branch this worktree does not have checked out,
///  whose origin side a rival clone moved under it:
///  the merge the wrapper publishes names the branch that was pushed,
///  says what really happened,
///  and leaves `main` and the checkout where they were.
/// Why:
///   The merge commit stands on `origin/feat/topic` for good,
///  so a subject naming `main` and a body saying a commit landed there and the remote advanced after it
///  are two published statements no rewrite can correct
///  (`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md`,
///  "A typed push of a branch that was not checked out published a merge labelled with the checked-out branch").
#[test]
fn a_typed_push_of_a_branch_that_is_not_checked_out_is_named_after_that_branch() {
    let fixture = fixture("stack-not-checked-out");
    let race = a_branch_that_is_not_checked_out(&fixture, 0);
    let main_before: String = oid(&fixture, race.repo.as_path(), "refs/heads/main");
    let local_tip: String = oid(&fixture, race.repo.as_path(), "refs/heads/feat/topic");
    let rival_tip: String = oid(&fixture, race.rival.as_path(), "refs/heads/feat/topic");
    let observed = run_wrapped(
        &fixture,
        race.repo.as_path(),
        &["push", "origin", "feat/topic"],
    );
    let stderr = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{stderr}");
    let published: String = oid(&fixture, race.origin.as_path(), "refs/heads/feat/topic");
    let message: String = message_of(&fixture, race.origin.as_path(), published.as_str());
    assert_eq!(
        message.lines().next(),
        Some("Merge origin/feat/topic into feat/topic"),
        "the subject names the branch the merge landed on: {message}"
    );
    assert!(
        !message.contains("main"),
        "no line of the message names the branch this worktree has checked out: {message}"
    );
    assert!(
        message.contains("because origin/feat/topic had commits feat/topic did not have."),
        "the body says what happened to the branch that was pushed: {message}"
    );
    assert!(
        !message.contains("advanced after the commit landed"),
        "no commit of the person's landed here, so the body claims none: {message}"
    );
    assert!(
        !message.contains("Published to"),
        "the subject already names the ref the merge landed on: {message}"
    );
    assert!(
        reachable(&fixture, &race, local_tip.as_str(), published.as_str())
            && reachable(&fixture, &race, rival_tip.as_str(), published.as_str()),
        "the merge holds the pushed tip and the tip the remote moved to"
    );
    assert!(
        stderr.contains("origin/feat/topic had new commits, so the merge"),
        "{stderr}"
    );
    assert!(
        stderr.contains("of feat/topic and origin/feat/topic was published"),
        "the line names the branch that was pushed: {stderr}"
    );
    assert_eq!(
        oid(&fixture, race.repo.as_path(), "refs/heads/feat/topic"),
        published,
        "the pushed branch follows the merge although no worktree has it checked out"
    );
    assert!(
        stderr.contains("feat/topic was fast-forwarded to it."),
        "the report says the pushed branch followed the merge: {stderr}"
    );
    assert!(
        !stderr.contains("from a checkout of feat/topic"),
        "no recipe asks for a move that already happened: {stderr}"
    );
    assert_eq!(
        oid(&fixture, race.repo.as_path(), "refs/heads/main"),
        main_before,
        "the branch this worktree has checked out did not move"
    );
    assert_eq!(
        oid(&fixture, race.repo.as_path(), "HEAD"),
        main_before,
        "the checkout is where it was"
    );
    remove(&fixture);
}

/// What:
///  A typed push of a branch another linked worktree has checked out:
///  the merge is published under the pushed branch,
///  the branch follows it in that worktree and its files follow,
///  and this worktree's branch and checkout stay where they were.
/// Why:
///   A branch checked out elsewhere must not be moved without that worktree's files following
///  (`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md`),
///  and the branch a worktree did not have checked out here must not be moved by mistake.
#[test]
fn a_typed_push_advances_the_pushed_branch_in_another_linked_worktree() {
    let fixture = fixture("stack-other-worktree");
    let race = a_branch_that_is_not_checked_out(&fixture, 0);
    let main_before: String = oid(&fixture, race.repo.as_path(), "refs/heads/main");
    let local_tip: String = oid(&fixture, race.repo.as_path(), "refs/heads/feat/topic");
    let rival_tip: String = oid(&fixture, race.rival.as_path(), "refs/heads/feat/topic");
    let linked: PathBuf = fixture.root.join("linked-topic");
    git(
        &fixture,
        race.repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            linked.to_str().expect("utf-8 path"),
            "feat/topic",
        ],
    );
    let observed = run_wrapped(
        &fixture,
        race.repo.as_path(),
        &["push", "origin", "feat/topic"],
    );
    let stderr = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{stderr}");
    let published: String = oid(&fixture, race.origin.as_path(), "refs/heads/feat/topic");
    assert!(
        reachable(&fixture, &race, local_tip.as_str(), published.as_str())
            && reachable(&fixture, &race, rival_tip.as_str(), published.as_str()),
        "the merge holds the pushed tip and the tip the remote moved to"
    );
    assert_eq!(
        oid(&fixture, race.repo.as_path(), "refs/heads/feat/topic"),
        published,
        "the pushed branch follows the merge"
    );
    assert_eq!(
        oid(&fixture, linked.as_path(), "HEAD"),
        published,
        "the linked worktree follows the branch it has checked out"
    );
    assert_eq!(
        std::fs::read_to_string(linked.join("rival.txt")).expect("rival.txt"),
        "rival\n",
        "the linked worktree's files follow the branch"
    );
    assert_eq!(
        std::fs::read_to_string(linked.join("local.txt")).expect("local.txt"),
        "local\n",
        "the pushed commit's file is still there"
    );
    assert_eq!(
        oid(&fixture, race.repo.as_path(), "refs/heads/main"),
        main_before,
        "the branch this worktree has checked out did not move"
    );
    assert_eq!(
        oid(&fixture, race.repo.as_path(), "HEAD"),
        main_before,
        "this checkout is where it was"
    );
    assert!(
        stderr.contains("the worktree at "),
        "the report names the worktree that followed: {stderr}"
    );
    remove(&fixture);
}

/// A conflict on a branch no worktree has checked out publishes nothing,
/// moves no branch or worktree,
/// and names the branch and the way forward in words.
#[test]
fn a_conflict_on_a_branch_not_checked_out_names_the_branch_and_the_way_forward() {
    let fixture = fixture("stack-conflict-not-checked-out");
    let race = a_branch_that_is_not_checked_out(&fixture, 0);
    commit(&fixture, race.rival.as_path(), "same.txt", "rival side\n");
    git(
        &fixture,
        race.rival.as_path(),
        &["push", "--quiet", "origin", "feat/topic"],
    );
    git(
        &fixture,
        race.repo.as_path(),
        &["switch", "--quiet", "feat/topic"],
    );
    commit(&fixture, race.repo.as_path(), "same.txt", "local side\n");
    git(
        &fixture,
        race.repo.as_path(),
        &["switch", "--quiet", "main"],
    );
    let remote_before: String = oid(&fixture, race.origin.as_path(), "refs/heads/feat/topic");
    let local_before: String = oid(&fixture, race.repo.as_path(), "refs/heads/feat/topic");
    let main_before: String = oid(&fixture, race.repo.as_path(), "refs/heads/main");
    let observed = run_wrapped(
        &fixture,
        race.repo.as_path(),
        &["push", "origin", "feat/topic"],
    );
    let stderr = stderr_of(&observed);
    assert_eq!(observed.code, Some(1), "{stderr}");
    assert!(stderr.contains("conflicts in: same.txt"), "{stderr}");
    assert!(
        stderr.contains("merging origin/feat/topic into feat/topic conflicts in: same.txt"),
        "the conflict names the pushed branch: {stderr}"
    );
    assert!(
        stderr.contains("no branch or worktree was moved"),
        "the refusal says nothing was moved: {stderr}"
    );
    assert!(
        stderr.contains(
            "merge origin/feat/topic into feat/topic in a worktree that has feat/topic checked out"
        ),
        "the way forward names the branch and where to merge it: {stderr}"
    );
    assert_eq!(
        oid(&fixture, race.origin.as_path(), "refs/heads/feat/topic"),
        remote_before,
        "the remote is unchanged"
    );
    assert_eq!(
        oid(&fixture, race.repo.as_path(), "refs/heads/feat/topic"),
        local_before,
        "the pushed branch is unchanged"
    );
    assert_eq!(
        oid(&fixture, race.repo.as_path(), "refs/heads/main"),
        main_before,
        "the checked-out branch is unchanged"
    );
    remove(&fixture);
}

/// A hook that holds the first push that reaches the origin and lets every later one through:
/// the push the person typed stands in the origin's `pre-receive` after advertising the value it sends,
/// which is the window the commit's own auto-push lands in.
/// `mkdir` decides which push is the first,
/// because it is the one step two hooks cannot both win.
pub(super) fn install_holding_hook(
    origin: &Path,
    gate: &Path,
    started: &Path,
) {
    let hook: PathBuf = origin.join("hooks").join("pre-receive");
    std::fs::write(
        &hook,
        format!(
            "#!/bin/sh\n\
             if [ -e '{gate}' ] && mkdir '{first}' 2>/dev/null; then\n\
             : > '{started}'\n\
             while [ -e '{gate}' ]; do sleep 0.01; done\n\
             fi\n\
             exit 0\n",
            gate = gate.display(),
            started = started.display(),
            first = started.with_extension("first").display(),
        ),
    )
    .expect("hook source");
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).expect("hook mode");
}

/// Wait,
/// bounded,
/// until the origin's hook has taken the push `held`,
/// and give the push back.
/// A push that ended before the hook took it fails the control at once with what it printed:
/// in the gate of 2026-12-24 a control waited here for a minute and could only say that nothing had come.
pub(super) fn wait_for_the_hook(
    started: &Path,
    held: std::process::Child,
    command: &std::process::Command,
) -> std::process::Child {
    let began: std::time::Instant = std::time::Instant::now();
    // The state of a process stands after the name in brackets, and `Z` is one that ended and was not waited for yet:
    // the wait below still has to find it.
    let state: PathBuf = PathBuf::from(format!("/proc/{}/stat", held.id()));
    while !started.exists() {
        let ended: bool = match std::fs::read_to_string(state.as_path()) {
            Ok(text) => text
                .rsplit_once(") ")
                .is_some_and(|(_, rest)| return rest.starts_with('Z')),
            Err(_) => false,
        };
        let late: bool = began.elapsed() >= std::time::Duration::from_secs(60);
        if (ended || late) && !started.exists() {
            let group: libc::pid_t =
                libc::pid_t::try_from(held.id()).expect("a pid fits the pid type");
            let answer: Answer = wait_under_bound(held, Some(group), line_bound_of(command), b"");
            panic!(
                "the origin's hook never took the push, which ended with {} after {} ms: {}{}",
                answer.status,
                began.elapsed().as_millis(),
                String::from_utf8_lossy(answer.stdout.as_slice()),
                String::from_utf8_lossy(answer.stderr.as_slice())
            );
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    return held;
}

/// A push held in the origin's hook while another push of the very same commit lands ends with success,
/// because the origin then holds what it sends:
/// the commit's own auto-push is what landed it first in production.
#[test]
fn a_push_the_auto_push_landed_while_it_waited_ends_with_success() {
    let fixture = fixture("stack-published-first");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    let origin: PathBuf = fixture.root.join("origin.git");
    git(
        &fixture,
        fixture.root.as_path(),
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            "origin.git",
        ],
    );
    git(
        &fixture,
        repo.as_path(),
        &["remote", "add", "origin", origin.to_str().expect("utf-8")],
    );
    git(
        &fixture,
        repo.as_path(),
        &["push", "--quiet", "--set-upstream", "origin", "main"],
    );
    commit(&fixture, repo.as_path(), "next.txt", "next\n");
    let pushed = oid(&fixture, repo.as_path(), "HEAD");
    let gate: PathBuf = fixture.root.join("gate");
    let started: PathBuf = fixture.root.join("hook-started.txt");
    std::fs::write(&gate, b"").expect("gate");
    install_holding_hook(origin.as_path(), gate.as_path(), started.as_path());
    let mut held_command: std::process::Command = super::support::bounded_for(
        &fixture,
        fixture.root.join("bin/git").as_path(),
        super::support::wrapper_first_path(&fixture).as_os_str(),
        "120",
    );
    held_command
        .current_dir(repo.as_path())
        .args(["push"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let typed: std::process::Child =
        spawn_owned(&mut held_command).expect("the wrapped push starts");
    let held_group: libc::pid_t =
        libc::pid_t::try_from(typed.id()).expect("a pid fits the pid type");
    let held: std::process::Child = wait_for_the_hook(started.as_path(), typed, &held_command);
    // The auto-push of the same commit lands it, so the origin no longer stands where the held push found it.
    git(
        &fixture,
        repo.as_path(),
        &["push", "--quiet", "origin", "HEAD:refs/heads/main"],
    );
    std::fs::remove_file(&gate).expect("gate released");
    // The held push keeps the two pipes this control reads, so this site takes the third shape a `.wait_with_output()`
    //  site may take, with the harness's own wait over both pipes rather than the status alone (`wait_within`): the child
    //  is not rebuilt but read where it stands, in the process group `spawn_owned` gave it, and the wait ends it at the
    //  bound the command's own line states (`bounded_for`'s 120 seconds, read by `line_bound_of`), counted from the
    //  child's own start as that line's `timeout` counts.
    let answer: Answer =
        wait_under_bound(held, Some(held_group), line_bound_of(&held_command), b"");
    let output: std::process::Output = std::process::Output {
        status: answer.status,
        stdout: answer.stdout,
        stderr: answer.stderr,
    };
    let report: String = format!(
        "{}{}",
        String::from_utf8_lossy(output.stdout.as_slice()),
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    assert_eq!(
        oid(&fixture, origin.as_path(), "main"),
        pushed,
        "the origin holds the pushed commit"
    );
    assert!(
        report.contains("cannot lock ref"),
        "the origin refused the held push's stale expectation: {report}"
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "the origin holds what this push sends: {report}"
    );
    assert!(
        report.contains("already holds everything this push sends"),
        "{report}"
    );
    remove(&fixture);
}

/// What:
///  A typed push of a branch another linked worktree is bisecting:
///  the merge is published,
///  the branch and that worktree stay where the bisect expects them,
///  and the report says why the branch was not moved.
/// Why:
///   A branch a worktree is bisecting or rebasing is listed as detached there,
///  and Git's own branch move refuses it because the operation would find a tip it does not expect at its end.
#[test]
fn a_typed_push_does_not_move_a_branch_another_worktree_is_bisecting() {
    let fixture = fixture("stack-bisect-other-worktree");
    let race = a_branch_that_is_not_checked_out(&fixture, 0);
    let local_tip: String = oid(&fixture, race.repo.as_path(), "refs/heads/feat/topic");
    let rival_tip: String = oid(&fixture, race.rival.as_path(), "refs/heads/feat/topic");
    let linked: PathBuf = fixture.root.join("linked-topic");
    git(
        &fixture,
        race.repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            linked.to_str().expect("utf-8 path"),
            "feat/topic",
        ],
    );
    git(
        &fixture,
        linked.as_path(),
        &["bisect", "start", "HEAD", "HEAD~1"],
    );
    let observed = run_wrapped(
        &fixture,
        race.repo.as_path(),
        &["push", "origin", "feat/topic"],
    );
    let stderr = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{stderr}");
    let published: String = oid(&fixture, race.origin.as_path(), "refs/heads/feat/topic");
    assert!(
        reachable(&fixture, &race, local_tip.as_str(), published.as_str())
            && reachable(&fixture, &race, rival_tip.as_str(), published.as_str()),
        "the merge holds the pushed tip and the tip the remote moved to"
    );
    assert_eq!(
        oid(&fixture, race.repo.as_path(), "refs/heads/feat/topic"),
        local_tip,
        "the branch another worktree is bisecting did not move"
    );
    assert_eq!(
        oid(&fixture, linked.as_path(), "HEAD"),
        local_tip,
        "the worktree that is bisecting stayed where the bisect expects"
    );
    assert!(
        stderr.contains("is bisecting feat/topic"),
        "the report names the worktree and what it is doing: {stderr}"
    );
    assert!(
        stderr.contains("is not moved"),
        "the report says why the branch is not moved: {stderr}"
    );
    remove(&fixture);
}

/// What:
///  A typed push of a branch no worktree has checked out,
///  run from a detached `HEAD`:
///  the branch follows the published merge by its ref,
///  and `HEAD` stays where it was.
/// Why:
///   The branch still names the tip the push sent,
///  so moving it loses nothing whatever `HEAD` names.
///  Refusing it as a detached `HEAD` would leave the person with a branch behind the merge they just published.
#[test]
fn a_typed_push_from_a_detached_head_moves_the_pushed_branch_and_leaves_head() {
    let fixture = fixture("stack-detached-head-other-branch");
    let race = a_branch_that_is_not_checked_out(&fixture, 0);
    git(
        &fixture,
        race.repo.as_path(),
        &["switch", "--quiet", "--detach", "main"],
    );
    let head: String = oid(&fixture, race.repo.as_path(), "HEAD");
    let observed = run_wrapped(
        &fixture,
        race.repo.as_path(),
        &["push", "origin", "feat/topic"],
    );
    let stderr = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{stderr}");
    assert_eq!(
        oid(&fixture, race.repo.as_path(), "refs/heads/feat/topic"),
        oid(&fixture, race.origin.as_path(), "refs/heads/feat/topic"),
        "the pushed branch follows the merge: {stderr}"
    );
    assert_eq!(
        oid(&fixture, race.repo.as_path(), "HEAD"),
        head,
        "the detached HEAD stays"
    );
    assert!(
        stderr.contains("feat/topic was fast-forwarded to it"),
        "{stderr}"
    );
    remove(&fixture);
}

/// Make the pushing repository stand on a branch whose commit conflicts with the remote's `main`,
/// while `HEAD:main` is the refspec the push sends.
fn head_main_conflict_race(fixture: &Fixture) -> Race {
    let race = race(fixture, 0);
    git(
        fixture,
        race.repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    commit(fixture, race.repo.as_path(), "same.txt", "local side\n");
    commit(fixture, race.rival.as_path(), "same.txt", "rival side\n");
    git(
        fixture,
        race.rival.as_path(),
        &["push", "--quiet", "origin", "HEAD:main"],
    );
    return race;
}

/// The push lost a race beside a registered worktree whose folder is gone,
/// so the merge is published and the pushed branch follows it.
#[test]
fn a_typed_push_reconcile_succeeds_beside_a_deleted_registered_worktree() {
    let fixture = fixture("stack-deleted-registered-worktree");
    let race = race(&fixture, 0);
    let linked: PathBuf = fixture.root.join("deleted-worktree");
    git(
        &fixture,
        race.repo.as_path(),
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
    let observed = run_wrapped(
        &fixture,
        race.repo.as_path(),
        &["push", "origin", "HEAD:main"],
    );
    let stderr = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{stderr}");
    assert_eq!(
        oid(&fixture, race.repo.as_path(), "refs/heads/main"),
        oid(&fixture, race.origin.as_path(), "refs/heads/main"),
        "the branch follows the published merge: {stderr}"
    );
    assert!(stderr.contains("was published"), "{stderr}");
    remove(&fixture);
}

/// The push lost a race while a registered worktree whose folder is gone is rebasing the pushed branch:
/// the merge is published and the branch stays put for the rebase.
#[test]
fn a_typed_push_reconcile_refuses_to_move_a_branch_a_deleted_worktree_is_rebasing() {
    let fixture = fixture("stack-deleted-rebasing-worktree");
    let race = a_branch_that_is_not_checked_out(&fixture, 0);
    commit(&fixture, race.repo.as_path(), "feature.txt", "main side\n");
    let linked: PathBuf = fixture.root.join("deleted-rebasing-worktree");
    git(
        &fixture,
        race.repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            linked.to_str().expect("utf-8"),
            "feat/topic",
        ],
    );
    let stopped = run_direct(&fixture, linked.as_path(), &["rebase", "main"]);
    assert_ne!(stopped.code, Some(0), "the rebase stops on the conflict");
    std::fs::remove_dir_all(&linked).expect("the worktree folder is gone");
    let branch_before = oid(&fixture, race.repo.as_path(), "refs/heads/feat/topic");
    let observed = run_wrapped(
        &fixture,
        race.repo.as_path(),
        &["push", "origin", "feat/topic"],
    );
    let stderr = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{stderr}");
    assert_eq!(
        oid(&fixture, race.repo.as_path(), "refs/heads/feat/topic"),
        branch_before,
        "the branch stays where the stopped rebase left it: {stderr}"
    );
    assert!(stderr.contains("is rebasing feat/topic"), "{stderr}");
    assert!(stderr.contains("was published"), "{stderr}");
    remove(&fixture);
}

/// A conflicting `git push origin HEAD:main` from a feature branch tells the person
/// to merge the remote's branch into the pushed branch and push the same way again.
#[test]
fn a_typed_push_reconcile_head_main_conflict_names_the_pushed_branch() {
    let fixture = fixture("stack-head-main-conflict");
    let race = head_main_conflict_race(&fixture);
    let observed = run_wrapped(
        &fixture,
        race.repo.as_path(),
        &["push", "origin", "HEAD:main"],
    );
    let stderr = stderr_of(&observed);
    assert_ne!(observed.code, Some(0), "{stderr}");
    assert!(stderr.contains("conflicts in: same.txt"), "{stderr}");
    assert!(
        stderr.contains("merge origin/main into feature"),
        "{stderr}"
    );
    assert!(stderr.contains("push again the same way"), "{stderr}");
    remove(&fixture);
}

/// A conflicting `git push origin HEAD:main` from a detached `HEAD` names the present commit.
#[test]
fn a_typed_push_reconcile_head_main_conflict_from_a_detached_head_names_the_present_commit() {
    let fixture = fixture("stack-head-main-conflict-detached");
    let race = head_main_conflict_race(&fixture);
    git(
        &fixture,
        race.repo.as_path(),
        &["switch", "--quiet", "--detach"],
    );
    let observed = run_wrapped(
        &fixture,
        race.repo.as_path(),
        &["push", "origin", "HEAD:main"],
    );
    let stderr = stderr_of(&observed);
    assert_ne!(observed.code, Some(0), "{stderr}");
    assert!(stderr.contains("conflicts in: same.txt"), "{stderr}");
    assert!(
        stderr.contains("merge origin/main into the present commit"),
        "{stderr}"
    );
    remove(&fixture);
}

/// When the pushed branch has been deleted locally by the time the merge is published,
/// the report says it does not exist rather than that it moved.
#[test]
fn a_typed_push_reconcile_names_a_branch_that_does_not_exist_locally() {
    let fixture = fixture("stack-branch-does-not-exist-locally");
    let race = a_branch_that_is_not_checked_out(&fixture, 0);
    let hook: PathBuf = race.origin.join("hooks").join("pre-receive");
    let script = format!(
        "#!/bin/sh\n\
         while read old_oid new_oid ref_name; do :; done\n\
         if [ \"${{CLI_GIT_STACKED_PUSH-}}\" = 1 ]; then\n\
         env -u GIT_DIR -u GIT_WORK_TREE -u GIT_INDEX_FILE -u GIT_COMMON_DIR -u GIT_QUARANTINE_PATH /usr/bin/git -C '{}' update-ref -d refs/heads/feat/topic\n\
         fi\n\
         exit 0\n",
        race.repo.display()
    );
    std::fs::write(&hook, script).expect("hook source");
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).expect("hook mode");
    let local_tip: String = oid(&fixture, race.repo.as_path(), "refs/heads/feat/topic");
    let observed = run_wrapped(
        &fixture,
        race.repo.as_path(),
        &["push", "origin", "feat/topic"],
    );
    let stderr = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{stderr}");
    assert!(stderr.contains("the branch does not exist"), "{stderr}");
    assert!(stderr.contains("was published"), "{stderr}");
    let missing = run_direct(
        &fixture,
        race.repo.as_path(),
        &["rev-parse", "--verify", "--quiet", "refs/heads/feat/topic"],
    );
    assert_ne!(missing.code, Some(0), "no local feat/topic branch appears");
    let published: String = oid(&fixture, race.origin.as_path(), "refs/heads/feat/topic");
    assert!(
        reachable(&fixture, &race, local_tip.as_str(), published.as_str()),
        "the merge is published: {stderr}"
    );
    remove(&fixture);
}

/// How one control names the repository its typed push works in.
enum RepositoryNaming {
    /// From the repository's own top level.
    Inside,
    /// From the fixture folder with one absolute `-C <repository>` option.
    DashCAbsolute,
    /// From the fixture folder with one relative `-C repo` option.
    DashCRelative,
    /// From the fixture folder with two relative `-C` options,
    /// `-C . -C repo`.
    TwoDashCOptions,
    /// From the fixture folder with `--git-dir <git-dir>` and `--work-tree <repository>`.
    GitDirAndWorkTreeOptions,
    /// From the fixture folder with `GIT_DIR` and `GIT_WORK_TREE` in the environment.
    GitDirAndWorkTreeEnvironment,
}

/// Run `git push origin HEAD:main` for one race fixture in the way `naming` names the repository,
/// and answer its status and raw standard error.
fn run_typed_push_after_a_moved_remote(
    fixture: &Fixture,
    race: &Race,
    naming: &RepositoryNaming,
) -> (Option<i32>, String) {
    let mut command: std::process::Command = wrapped(fixture);
    let repo_text: String = race
        .repo
        .to_str()
        .expect("utf-8 repository path")
        .to_owned();
    let git_dir_text: String = race
        .repo
        .join(".git")
        .to_str()
        .expect("utf-8 Git directory path")
        .to_owned();
    let mut arguments: Vec<String> = Vec::new();
    match naming {
        RepositoryNaming::Inside => {
            command.current_dir(race.repo.as_path());
            arguments.push(String::from("push"));
        }
        RepositoryNaming::DashCAbsolute => {
            command.current_dir(fixture.root.as_path());
            arguments.push(String::from("-C"));
            arguments.push(repo_text.clone());
            arguments.push(String::from("push"));
        }
        RepositoryNaming::DashCRelative => {
            command.current_dir(fixture.root.as_path());
            arguments.push(String::from("-C"));
            arguments.push(String::from("repo"));
            arguments.push(String::from("push"));
        }
        RepositoryNaming::TwoDashCOptions => {
            command.current_dir(fixture.root.as_path());
            arguments.push(String::from("-C"));
            arguments.push(String::from("."));
            arguments.push(String::from("-C"));
            arguments.push(String::from("repo"));
            arguments.push(String::from("push"));
        }
        RepositoryNaming::GitDirAndWorkTreeOptions => {
            command.current_dir(fixture.root.as_path());
            arguments.push(String::from("--git-dir"));
            arguments.push(git_dir_text);
            arguments.push(String::from("--work-tree"));
            arguments.push(repo_text);
            arguments.push(String::from("push"));
        }
        RepositoryNaming::GitDirAndWorkTreeEnvironment => {
            command.current_dir(fixture.root.as_path());
            command.env("GIT_DIR", git_dir_text.as_str());
            command.env("GIT_WORK_TREE", repo_text.as_str());
            arguments.push(String::from("push"));
        }
    }
    arguments.push(String::from("origin"));
    arguments.push(String::from("HEAD:main"));
    command.args(arguments.as_slice());
    let observed: Observed = observe(&mut command, b"");
    let said: String = String::from_utf8_lossy(observed.stderr.as_slice()).into_owned();
    return (observed.code, said);
}

/// Assert that `code` and `said` report the merge `race` should have published,
/// and that the pushed tip and the rival tip are both in the published merge.
/// Answers the published merge object name.
fn assert_a_moved_remote_push_published_its_merge(
    fixture: &Fixture,
    race: &Race,
    landed: &str,
    rival_tip: &str,
    code: Option<i32>,
    said: &str,
) -> String {
    assert_eq!(code, Some(0), "{said}");
    assert!(
        said.contains("[rejected]"),
        "Git's own report is unchanged: {said}"
    );
    assert!(
        said.contains("monochromatic-git-policy-cli: push: ")
            && said.contains("/main had new commits"),
        "{said}"
    );
    let published: String = oid(fixture, race.origin.as_path(), "main");
    assert!(
        reachable(fixture, race, landed, published.as_str()),
        "the merge holds the pushed tip: {said}"
    );
    assert!(
        reachable(fixture, race, rival_tip, published.as_str()),
        "the merge holds the tip the remote moved to: {said}"
    );
    let lines: Vec<String> = record_lines(race);
    assert_eq!(hook_runs(race), 1, "{lines:?}");
    assert!(
        stacked_push_ran(race),
        "the merge went through a stacked push: {lines:?}"
    );
    assert!(
        lines.contains(&format!("pushed={published}")),
        "the origin's hook saw the merge: {lines:?}"
    );
    return published;
}

/// What `said` prints with the fixture root replaced by `<fixture>` and any object name by `<object>`.
/// Why:
///  Two independent fixture folders hold different paths and make different commits,
///  while the same repository and remote print every other word the same.
fn report_apart_from_paths_and_object_names(
    fixture: &Fixture,
    said: &str,
) -> String {
    let root_text: &str = fixture.root.to_str().expect("utf-8 fixture root");
    let with_root_replaced: String = said.replace(root_text, "<fixture>");
    let bytes: &[u8] = with_root_replaced.as_bytes();
    let mut kept: String = String::new();
    let mut index: usize = 0;
    while index < bytes.len() {
        if bytes[index].is_ascii_hexdigit() {
            let start: usize = index;
            while index < bytes.len() && bytes[index].is_ascii_hexdigit() {
                index += 1;
            }
            let run: &str = &with_root_replaced[start..index];
            let bounded: bool = (start == 0 || !bytes[start - 1].is_ascii_alphanumeric())
                && (index == bytes.len() || !bytes[index].is_ascii_alphanumeric());
            if run.len() >= 7 && bounded {
                kept.push_str("<object>");
            } else {
                kept.push_str(run);
            }
        } else {
            let character: char = with_root_replaced[index..]
                .chars()
                .next()
                .expect("a character of the report");
            kept.push(character);
            index += character.len_utf8();
        }
    }
    return kept;
}

/// Run one push from outside with `naming`,
/// and assert the report and the merged origin match a push from inside.
fn assert_the_outside_push_matches_the_inside_push(
    name: &str,
    naming: RepositoryNaming,
) {
    let inside: Fixture = fixture(format!("{name}-inside").as_str());
    let inside_race: Race = race(&inside, 0);
    let inside_landed: String = oid(&inside, inside_race.repo.as_path(), "HEAD");
    let inside_rival: String = oid(&inside, inside_race.rival.as_path(), "HEAD");
    let (inside_code, inside_said): (Option<i32>, String) =
        run_typed_push_after_a_moved_remote(&inside, &inside_race, &RepositoryNaming::Inside);
    let _inside_published: String = assert_a_moved_remote_push_published_its_merge(
        &inside,
        &inside_race,
        inside_landed.as_str(),
        inside_rival.as_str(),
        inside_code,
        inside_said.as_str(),
    );
    let outside: Fixture = fixture(format!("{name}-outside").as_str());
    let outside_race: Race = race(&outside, 0);
    let outside_landed: String = oid(&outside, outside_race.repo.as_path(), "HEAD");
    let outside_rival: String = oid(&outside, outside_race.rival.as_path(), "HEAD");
    let (outside_code, outside_said): (Option<i32>, String) =
        run_typed_push_after_a_moved_remote(&outside, &outside_race, &naming);
    let _outside_published: String = assert_a_moved_remote_push_published_its_merge(
        &outside,
        &outside_race,
        outside_landed.as_str(),
        outside_rival.as_str(),
        outside_code,
        outside_said.as_str(),
    );
    assert_eq!(
        report_apart_from_paths_and_object_names(&outside, &outside_said),
        report_apart_from_paths_and_object_names(&inside, &inside_said),
        "the output a person sees from outside matches the output from inside apart from paths"
    );
    remove(&inside);
    remove(&outside);
}

/// A typed push with `-C <absolute repository>` from outside the repository
/// publishes the same merge as one typed inside it.
#[test]
fn a_typed_push_with_dash_c_from_outside_after_a_moved_remote_publishes_the_same_merge_as_inside() {
    assert_the_outside_push_matches_the_inside_push(
        "typed-push-dash-c-outside",
        RepositoryNaming::DashCAbsolute,
    );
}

/// A typed push with a relative `-C` from outside the repository publishes the merge after the remote moved.
#[test]
fn a_typed_push_with_a_relative_dash_c_from_outside_after_a_moved_remote_publishes_the_merge() {
    assert_the_outside_push_matches_the_inside_push(
        "typed-push-relative-dash-c-outside",
        RepositoryNaming::DashCRelative,
    );
}

/// A typed push with two relative `-C` options from outside the repository publishes the merge after the remote moved.
#[test]
fn a_typed_push_with_two_dash_c_options_from_outside_after_a_moved_remote_publishes_the_merge() {
    assert_the_outside_push_matches_the_inside_push(
        "typed-push-two-dash-c-outside",
        RepositoryNaming::TwoDashCOptions,
    );
}

/// A typed push with `--git-dir` and `--work-tree` from outside the repository
/// publishes the merge after the remote moved.
#[test]
fn a_typed_push_with_git_dir_and_work_tree_from_outside_after_a_moved_remote_publishes_the_merge() {
    assert_the_outside_push_matches_the_inside_push(
        "typed-push-git-dir-work-tree-outside",
        RepositoryNaming::GitDirAndWorkTreeOptions,
    );
}

/// A typed push with `GIT_DIR` and `GIT_WORK_TREE` in the environment from outside the repository
/// publishes the merge after the remote moved.
#[test]
fn a_typed_push_with_git_dir_and_work_tree_in_the_environment_from_outside_after_a_moved_remote_publishes_the_merge()
 {
    assert_the_outside_push_matches_the_inside_push(
        "typed-push-git-dir-work-tree-env-outside",
        RepositoryNaming::GitDirAndWorkTreeEnvironment,
    );
}

/// Run a typed push of `race`'s repository with `remote` as its remote operand,
/// from inside the repository or with `-C repo` from the fixture folder.
fn run_relative_remote_push(
    fixture: &Fixture,
    race: &Race,
    inside: bool,
    remote: &str,
) -> (Option<i32>, String) {
    let mut command: std::process::Command = wrapped(fixture);
    let mut arguments: Vec<String> = Vec::new();
    if inside {
        command.current_dir(race.repo.as_path());
    } else {
        command.current_dir(fixture.root.as_path());
        arguments.push(String::from("-C"));
        arguments.push(String::from("repo"));
    }
    arguments.push(String::from("push"));
    arguments.push(remote.to_owned());
    arguments.push(String::from("HEAD:main"));
    command.args(arguments.as_slice());
    let observed: Observed = observe(&mut command, b"");
    let said: String = String::from_utf8_lossy(observed.stderr.as_slice()).into_owned();
    return (observed.code, said);
}

/// Assert that a repository pushed with a relative remote after the remote moved
/// publishes the same merge from outside with `-C` as from inside.
fn assert_a_relative_remote_push_matches_inside(
    name: &str,
    configured: bool,
) {
    let remote: &str = if configured {
        "origin"
    } else {
        "../origin.git"
    };
    let inside: Fixture = fixture(format!("{name}-inside").as_str());
    let inside_race: Race = race(&inside, 0);
    if configured {
        git(
            &inside,
            inside_race.repo.as_path(),
            &["remote", "set-url", "origin", "../origin.git"],
        );
    }
    let inside_landed: String = oid(&inside, inside_race.repo.as_path(), "HEAD");
    let inside_rival: String = oid(&inside, inside_race.rival.as_path(), "HEAD");
    let (inside_code, inside_said): (Option<i32>, String) =
        run_relative_remote_push(&inside, &inside_race, true, remote);
    let _inside_published: String = assert_a_moved_remote_push_published_its_merge(
        &inside,
        &inside_race,
        inside_landed.as_str(),
        inside_rival.as_str(),
        inside_code,
        inside_said.as_str(),
    );
    let outside: Fixture = fixture(format!("{name}-outside").as_str());
    let outside_race: Race = race(&outside, 0);
    if configured {
        git(
            &outside,
            outside_race.repo.as_path(),
            &["remote", "set-url", "origin", "../origin.git"],
        );
    }
    let outside_landed: String = oid(&outside, outside_race.repo.as_path(), "HEAD");
    let outside_rival: String = oid(&outside, outside_race.rival.as_path(), "HEAD");
    let (outside_code, outside_said): (Option<i32>, String) =
        run_relative_remote_push(&outside, &outside_race, false, remote);
    let _outside_published: String = assert_a_moved_remote_push_published_its_merge(
        &outside,
        &outside_race,
        outside_landed.as_str(),
        outside_rival.as_str(),
        outside_code,
        outside_said.as_str(),
    );
    assert_eq!(
        report_apart_from_paths_and_object_names(&outside, &outside_said),
        report_apart_from_paths_and_object_names(&inside, &inside_said),
        "the report from outside matches the report from inside apart from paths"
    );
    remove(&inside);
    remove(&outside);
}

/// A typed relative remote with `-C repo` from outside publishes the same merge as from inside.
#[test]
fn a_typed_relative_remote_with_dash_c_from_outside_after_a_moved_remote_matches_inside() {
    assert_a_relative_remote_push_matches_inside("typed-relative-remote-dash-c", false);
}

/// A configured relative remote with `-C repo` from outside publishes the same merge as from inside.
#[test]
fn a_configured_relative_remote_with_dash_c_from_outside_after_a_moved_remote_matches_inside() {
    assert_a_relative_remote_push_matches_inside("configured-relative-remote-dash-c", true);
}

/// A stand-in real Git in the fixture that leaves the wrapper's hooks-off options out,
/// so a real `pre-push` hook of the fixture can write what its pushes see.
fn real_git_that_runs_hooks(fixture: &Fixture) -> PathBuf {
    let folder: PathBuf = fixture.root.join("real-git-with-hooks");
    std::fs::create_dir_all(folder.as_path()).expect("real Git folder");
    let shim: PathBuf = folder.join("git");
    let script: String = format!(
        "#!/bin/bash\n\
         args=()\n\
         while [ $# -gt 0 ]; do\n\
           if [ \"$1\" = \"-c\" ] && {{ [[ \"$2\" == core.hooksPath=* ]] || [[ \"$2\" == hook.* ]]; }}; then\n\
             shift 2\n\
           else\n\
             args+=(\"$1\"); shift\n\
           fi\n\
         done\n\
         exec {} \"${{args[@]}}\"\n",
        crate::support_program_names_and_time_bound::REAL_GIT
    );
    std::fs::write(shim.as_path(), script).expect("real Git shim");
    std::fs::set_permissions(shim.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("shim mode");
    std::os::unix::fs::symlink("/bin/sh", folder.join("sh")).expect("sh link");
    return folder;
}

/// Install a `pre-push` hook in `repo` that writes its folder and whether the two repository
/// variables are set,
/// and answer the file it writes to.
fn install_recording_pre_push_hook(
    fixture: &Fixture,
    repo: &Path,
) -> PathBuf {
    let hooks: PathBuf = repo.join(".git").join("hooks");
    std::fs::create_dir_all(hooks.as_path()).expect("hooks folder");
    let hook: PathBuf = hooks.join("pre-push");
    let record: PathBuf = fixture.root.join("pre-push-record");
    let source: String = format!(
        "#!/bin/sh\nprintf '%s|%s|%s\\n' \"$PWD\" \"${{GIT_DIR-unset}}\" \"${{GIT_WORK_TREE-unset}}\" >> '{}'\n",
        record.display()
    );
    std::fs::write(hook.as_path(), source).expect("hook source");
    std::fs::set_permissions(hook.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("hook mode");
    return record;
}

/// Run the race push with the fixture's hook-seeing real Git and answer its status and report.
fn run_race_push_through_hook_seeing_git(
    fixture: &Fixture,
    race: &Race,
    inside: bool,
    real_git_folder: &Path,
    record: &Path,
) -> (Option<i32>, String) {
    let mut path: std::ffi::OsString = fixture.root.join("bin").into_os_string();
    path.push(":");
    path.push(real_git_folder.as_os_str());
    let mut command: std::process::Command = crate::support::bounded_for(
        fixture,
        fixture.root.join("bin/git").as_path(),
        path.as_os_str(),
        crate::support_program_names_and_time_bound::TIME_BOUND_SECONDS,
    );
    command.env("HOOK_RECORD", record.as_os_str());
    let mut arguments: Vec<String> = Vec::new();
    if inside {
        command.current_dir(race.repo.as_path());
    } else {
        command.current_dir(fixture.root.as_path());
        arguments.push(String::from("-C"));
        arguments.push(String::from("repo"));
    }
    arguments.push(String::from("push"));
    arguments.push(String::from("origin"));
    arguments.push(String::from("HEAD:main"));
    command.args(arguments.as_slice());
    let observed: Observed = observe(&mut command, b"");
    let said: String = String::from_utf8_lossy(observed.stderr.as_slice()).into_owned();
    return (observed.code, said);
}

/// The hook's lines with the fixture root replaced by `<fixture>`.
fn hook_lines_of(
    fixture: &Fixture,
    record: &Path,
) -> Vec<String> {
    let root: String = fixture
        .root
        .to_str()
        .expect("utf-8 fixture root")
        .to_owned();
    return std::fs::read_to_string(record)
        .unwrap_or_default()
        .lines()
        .map(|line| return line.replace(root.as_str(), "<fixture>"))
        .collect();
}

/// The first push and the repeat through `-C repo` from outside run a `pre-push` hook
/// with the folder and repository variables a push from inside gets.
#[test]
fn a_pre_push_hook_of_a_push_from_outside_with_dash_c_sees_what_the_push_from_inside_sees() {
    let inside: Fixture = fixture("hook-dash-c-inside");
    let inside_race: Race = race(&inside, 0);
    let inside_folder: PathBuf = real_git_that_runs_hooks(&inside);
    let inside_record: PathBuf =
        install_recording_pre_push_hook(&inside, inside_race.repo.as_path());
    let (inside_code, inside_said): (Option<i32>, String) = run_race_push_through_hook_seeing_git(
        &inside,
        &inside_race,
        true,
        inside_folder.as_path(),
        inside_record.as_path(),
    );
    assert_eq!(inside_code, Some(0), "{inside_said}");
    let inside_lines: Vec<String> = hook_lines_of(&inside, inside_record.as_path());
    assert!(
        inside_lines.len() >= 2,
        "the first push and the repeat ran the hook: {inside_lines:?}"
    );
    let outside: Fixture = fixture("hook-dash-c-outside");
    let outside_race: Race = race(&outside, 0);
    let outside_folder: PathBuf = real_git_that_runs_hooks(&outside);
    let outside_record: PathBuf =
        install_recording_pre_push_hook(&outside, outside_race.repo.as_path());
    let (outside_code, outside_said): (Option<i32>, String) = run_race_push_through_hook_seeing_git(
        &outside,
        &outside_race,
        false,
        outside_folder.as_path(),
        outside_record.as_path(),
    );
    assert_eq!(outside_code, Some(0), "{outside_said}");
    let outside_lines: Vec<String> = hook_lines_of(&outside, outside_record.as_path());
    assert_eq!(
        outside_lines, inside_lines,
        "the hook of the push from outside sees the same folder and repository variables"
    );
    remove(&inside);
    remove(&outside);
}

/// What:
///  The upstream branch `repo` records for `branch`,
///  or empty text when it records none.
/// Why:
///  `for-each-ref` asks Git's own settings,
///  so a match shows both `branch.<name>.remote` and `branch.<name>.merge` name one branch.
fn upstream_of(
    fixture: &Fixture,
    repo: &Path,
    branch: &str,
) -> String {
    let reference: String = format!("refs/heads/{branch}");
    return String::from_utf8_lossy(
        &git(
            fixture,
            repo,
            &["for-each-ref", "--format=%(upstream)", reference.as_str()],
        )
        .stdout,
    )
    .trim()
    .to_owned();
}

/// What:
///  A plain typed push whose settings ask for an upstream records it on the merge the wrapper publishes
///  after the remote moved.
/// Why:
///  The merge push names the merge commit rather than the branch,
///  so Git records no upstream for it;
///  the branch the push sent follows the merge and must still carry the upstream the person asked for.
#[test]
fn a_plain_push_with_auto_setup_remote_after_a_moved_remote_records_the_upstream() {
    let fixture: Fixture = fixture("stack-auto-setup-upstream");
    let race: Race = race(&fixture, 0);
    git(
        &fixture,
        race.repo.as_path(),
        &["config", "push.autoSetupRemote", "true"],
    );
    let local_tip: String = oid(&fixture, race.repo.as_path(), "HEAD");
    let rival_tip: String = oid(&fixture, race.rival.as_path(), "HEAD");
    let observed: Observed = run_wrapped(&fixture, race.repo.as_path(), &["push"]);
    let stderr: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{stderr}");
    let published: String = oid(&fixture, race.origin.as_path(), "main");
    assert!(
        reachable(&fixture, &race, local_tip.as_str(), published.as_str()),
        "the local commit is published: {stderr}"
    );
    assert!(
        reachable(&fixture, &race, rival_tip.as_str(), published.as_str()),
        "the rival commit is kept: {stderr}"
    );
    assert_eq!(
        upstream_of(&fixture, race.repo.as_path(), "main"),
        format!("refs/remotes/origin/{}", "main"),
        "{stderr}"
    );
    remove(&fixture);
}

/// What:
///  An explicit `--set-upstream` push records its upstream on the same route,
///  after the remote moved and the wrapper published a merge.
/// Why:
///  The person wrote the option that asks Git to record the upstream,
///  and Git records it only from a refspec that names the branch.
#[test]
fn a_set_upstream_push_after_a_moved_remote_records_the_upstream() {
    let fixture: Fixture = fixture("stack-set-upstream-upstream");
    let race: Race = race(&fixture, 0);
    let local_tip: String = oid(&fixture, race.repo.as_path(), "HEAD");
    let rival_tip: String = oid(&fixture, race.rival.as_path(), "HEAD");
    let observed: Observed = run_wrapped(
        &fixture,
        race.repo.as_path(),
        &["push", "--set-upstream", "origin", "main"],
    );
    let stderr: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{stderr}");
    let published: String = oid(&fixture, race.origin.as_path(), "main");
    assert!(
        reachable(&fixture, &race, local_tip.as_str(), published.as_str()),
        "the local commit is published: {stderr}"
    );
    assert!(
        reachable(&fixture, &race, rival_tip.as_str(), published.as_str()),
        "the rival commit is kept: {stderr}"
    );
    assert_eq!(
        upstream_of(&fixture, race.repo.as_path(), "main"),
        format!("refs/remotes/origin/{}", "main"),
        "{stderr}"
    );
    remove(&fixture);
}

/// What:
///  A push whose settings ask for no upstream records none after the remote moved.
/// Why:
///  The merge the wrapper publishes must not add an upstream the person did not ask for.
#[test]
fn a_plain_push_asking_for_no_upstream_after_a_moved_remote_records_none() {
    let fixture: Fixture = fixture("stack-no-upstream");
    let race: Race = race(&fixture, 0);
    git(
        &fixture,
        race.repo.as_path(),
        &["config", "push.autoSetupRemote", "false"],
    );
    let local_tip: String = oid(&fixture, race.repo.as_path(), "HEAD");
    let rival_tip: String = oid(&fixture, race.rival.as_path(), "HEAD");
    let observed: Observed =
        run_wrapped(&fixture, race.repo.as_path(), &["push", "origin", "main"]);
    let stderr: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{stderr}");
    let published: String = oid(&fixture, race.origin.as_path(), "main");
    assert!(
        reachable(&fixture, &race, local_tip.as_str(), published.as_str()),
        "the local commit is published: {stderr}"
    );
    assert!(
        reachable(&fixture, &race, rival_tip.as_str(), published.as_str()),
        "the rival commit is kept: {stderr}"
    );
    assert_eq!(
        upstream_of(&fixture, race.repo.as_path(), "main"),
        "",
        "{stderr}"
    );
    remove(&fixture);
}

/// What:
///  A push whose merge was published records its upstream on the branch even when the remote
///  moves again right after that publication.
/// Why:
///  The upstream is a local setting,
///  so it is recorded without another push that could read the branch or publish what the person did not send.
#[test]
fn a_push_whose_remote_moves_after_its_merge_is_published_still_records_the_upstream() {
    let fixture: Fixture = fixture("stack-upstream-refused");
    let race: Race = race(&fixture, 0);
    git(
        &fixture,
        race.repo.as_path(),
        &["config", "push.autoSetupRemote", "true"],
    );
    let hook: PathBuf = race.origin.join("hooks").join("post-receive");
    let script: &str = "#!/bin/sh\n\
         real() { env -u GIT_DIR -u GIT_WORK_TREE -u GIT_INDEX_FILE -u GIT_COMMON_DIR -u GIT_QUARANTINE_PATH /usr/bin/git -c user.name=later -c user.email=later@example.invalid \"$@\"; }\n\
         tip=$(real rev-parse refs/heads/main)\n\
         later=$(real commit-tree \"$tip^{tree}\" -p \"$tip\" -m later)\n\
         real update-ref refs/heads/main \"$later\" \"$tip\"\n";
    std::fs::write(&hook, script).expect("hook source");
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).expect("hook mode");
    let local_tip: String = oid(&fixture, race.repo.as_path(), "HEAD");
    let observed: Observed = run_wrapped(&fixture, race.repo.as_path(), &["push"]);
    let stderr: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{stderr}");
    let published: String = oid(&fixture, race.origin.as_path(), "main");
    assert!(
        reachable(&fixture, &race, local_tip.as_str(), published.as_str()),
        "the local commit is published: {stderr}"
    );
    assert_eq!(
        upstream_of(&fixture, race.repo.as_path(), "main"),
        "refs/remotes/origin/main",
        "{stderr}"
    );
    assert!(
        !stderr.contains("Git recorded no upstream for the branch"),
        "{stderr}"
    );
    remove(&fixture);
}

/// The value `repo` has for configuration key `key`,
/// or empty text when it has none.
fn config_value(
    fixture: &Fixture,
    repo: &Path,
    key: &str,
) -> String {
    let observed: Observed = run_direct(fixture, repo, &["config", "--get", key]);
    if observed.code != Some(0) {
        return String::new();
    }
    return String::from_utf8_lossy(observed.stdout.as_slice())
        .trim()
        .to_owned();
}

/// A branch switched in by the origin's `post-receive` hook while the merge is published is not pushed,
/// and the pushed branch still gets its upstream.
#[test]
fn a_branch_switched_in_before_the_upstream_is_recorded_is_not_pushed() {
    let fixture: Fixture = fixture("stack-head-switch-upstream");
    let race: Race = race(&fixture, 0);
    git(
        &fixture,
        race.repo.as_path(),
        &["config", "push.autoSetupRemote", "true"],
    );
    git(&fixture, race.repo.as_path(), &["branch", "wip", "HEAD"]);
    let hook: PathBuf = race.origin.join("hooks").join("post-receive");
    let script: String = format!(
        "#!/bin/sh\n\
         env -u GIT_DIR -u GIT_WORK_TREE -u GIT_INDEX_FILE -u GIT_COMMON_DIR -u GIT_QUARANTINE_PATH /usr/bin/git -C '{}' switch --quiet wip\n",
        race.repo.display()
    );
    std::fs::write(&hook, script).expect("hook source");
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).expect("hook mode");
    let local_tip: String = oid(&fixture, race.repo.as_path(), "HEAD");
    let rival_tip: String = oid(&fixture, race.rival.as_path(), "HEAD");
    let observed: Observed = run_wrapped(&fixture, race.repo.as_path(), &["push"]);
    let stderr: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{stderr}");
    let published: String = oid(&fixture, race.origin.as_path(), "main");
    assert!(
        reachable(&fixture, &race, local_tip.as_str(), published.as_str()),
        "the local commit is published: {stderr}"
    );
    assert!(
        reachable(&fixture, &race, rival_tip.as_str(), published.as_str()),
        "the rival commit is kept: {stderr}"
    );
    let heads: String = String::from_utf8_lossy(
        &git(
            &fixture,
            race.origin.as_path(),
            &["for-each-ref", "--format=%(refname)", "refs/heads"],
        )
        .stdout,
    )
    .into_owned();
    assert!(
        !heads.contains("refs/heads/wip"),
        "the branch switched in was not pushed: {heads}\n{stderr}"
    );
    assert_eq!(
        upstream_of(&fixture, race.repo.as_path(), "main"),
        "refs/remotes/origin/main",
        "{stderr}"
    );
    remove(&fixture);
}

/// A push whose options or settings leave its judgement to Git still records its upstream after the merge,
/// and sets `branch.<name>.rebase` where `branch.autoSetupRebase` asks for it.
#[test]
fn a_set_upstream_push_left_to_git_records_the_upstream_and_its_rebase_setting() {
    let fixture: Fixture = fixture("stack-set-upstream-left-to-git");
    let race: Race = race(&fixture, 0);
    git(
        &fixture,
        race.repo.as_path(),
        &["config", "push.recurseSubmodules", "check"],
    );
    git(
        &fixture,
        race.repo.as_path(),
        &["config", "branch.autoSetupRebase", "always"],
    );
    let local_tip: String = oid(&fixture, race.repo.as_path(), "HEAD");
    let rival_tip: String = oid(&fixture, race.rival.as_path(), "HEAD");
    let observed: Observed = run_wrapped(
        &fixture,
        race.repo.as_path(),
        &["push", "--set-upstream", "origin", "main"],
    );
    let stderr: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{stderr}");
    let published: String = oid(&fixture, race.origin.as_path(), "main");
    assert!(
        reachable(&fixture, &race, local_tip.as_str(), published.as_str()),
        "the local commit is published: {stderr}"
    );
    assert!(
        reachable(&fixture, &race, rival_tip.as_str(), published.as_str()),
        "the rival commit is kept: {stderr}"
    );
    assert_eq!(
        upstream_of(&fixture, race.repo.as_path(), "main"),
        "refs/remotes/origin/main",
        "{stderr}"
    );
    assert_eq!(
        config_value(&fixture, race.repo.as_path(), "branch.main.rebase"),
        "true",
        "{stderr}"
    );
    remove(&fixture);
}

/// A `--set-upstream` push records the upstream on its branch even when the branch cannot follow the merge,
/// and overwrites an upstream the branch had.
#[test]
fn a_set_upstream_push_whose_branch_cannot_follow_the_merge_records_the_upstream() {
    let fixture: Fixture = fixture("stack-upstream-branch-stays");
    let race: Race = a_branch_that_is_not_checked_out(&fixture, 0);
    git(
        &fixture,
        race.repo.as_path(),
        &["config", "branch.feat/topic.merge", "refs/heads/other"],
    );
    commit(&fixture, race.repo.as_path(), "feature.txt", "main side\n");
    let linked: PathBuf = fixture.root.join("deleted-rebasing-worktree");
    git(
        &fixture,
        race.repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            linked.to_str().expect("utf-8"),
            "feat/topic",
        ],
    );
    let stopped = run_direct(&fixture, linked.as_path(), &["rebase", "main"]);
    assert_ne!(stopped.code, Some(0), "the rebase stops on the conflict");
    std::fs::remove_dir_all(&linked).expect("the worktree folder is gone");
    let branch_before: String = oid(&fixture, race.repo.as_path(), "refs/heads/feat/topic");
    let local_tip: String = branch_before.clone();
    let rival_tip: String = oid(&fixture, race.rival.as_path(), "refs/heads/feat/topic");
    let observed: Observed = run_wrapped(
        &fixture,
        race.repo.as_path(),
        &["push", "--set-upstream", "origin", "feat/topic"],
    );
    let stderr: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{stderr}");
    let published: String = oid(&fixture, race.origin.as_path(), "refs/heads/feat/topic");
    assert!(
        reachable(&fixture, &race, local_tip.as_str(), published.as_str()),
        "the local commit is published: {stderr}"
    );
    assert!(
        reachable(&fixture, &race, rival_tip.as_str(), published.as_str()),
        "the rival commit is kept: {stderr}"
    );
    assert_eq!(
        oid(&fixture, race.repo.as_path(), "refs/heads/feat/topic"),
        branch_before,
        "the branch stays where the stopped rebase left it: {stderr}"
    );
    assert_eq!(
        config_value(&fixture, race.repo.as_path(), "branch.feat/topic.remote"),
        "origin",
        "{stderr}"
    );
    assert_eq!(
        config_value(&fixture, race.repo.as_path(), "branch.feat/topic.merge"),
        "refs/heads/feat/topic",
        "the upstream is recorded on the branch that could not follow: {stderr}"
    );
    remove(&fixture);
}

/// `push.autoSetupRemote` leaves an upstream the branch already has as it is,
/// and the wrapper does not call it missing when the remote moves again.
#[test]
fn an_auto_setup_remote_push_leaves_an_existing_upstream_unchanged() {
    let fixture: Fixture = fixture("stack-auto-existing-upstream");
    let race: Race = race(&fixture, 0);
    git(
        &fixture,
        race.repo.as_path(),
        &["config", "push.autoSetupRemote", "true"],
    );
    git(
        &fixture,
        race.repo.as_path(),
        &["config", "push.default", "current"],
    );
    git(
        &fixture,
        race.repo.as_path(),
        &["config", "branch.main.remote", "origin"],
    );
    git(
        &fixture,
        race.repo.as_path(),
        &["config", "branch.main.merge", "refs/heads/other"],
    );
    let hook: PathBuf = race.origin.join("hooks").join("post-receive");
    let script: &str = "#!/bin/sh\n\
         real() { env -u GIT_DIR -u GIT_WORK_TREE -u GIT_INDEX_FILE -u GIT_COMMON_DIR -u GIT_QUARANTINE_PATH /usr/bin/git -c user.name=later -c user.email=later@example.invalid \"$@\"; }\n\
         tip=$(real rev-parse refs/heads/main)\n\
         later=$(real commit-tree \"$tip^{tree}\" -p \"$tip\" -m later)\n\
         real update-ref refs/heads/main \"$later\" \"$tip\"\n";
    std::fs::write(&hook, script).expect("hook source");
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).expect("hook mode");
    let local_tip: String = oid(&fixture, race.repo.as_path(), "HEAD");
    let observed: Observed = run_wrapped(&fixture, race.repo.as_path(), &["push"]);
    let stderr: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{stderr}");
    let published: String = oid(&fixture, race.origin.as_path(), "main");
    assert!(
        reachable(&fixture, &race, local_tip.as_str(), published.as_str()),
        "the local commit is published: {stderr}"
    );
    assert_eq!(
        config_value(&fixture, race.repo.as_path(), "branch.main.remote"),
        "origin",
        "{stderr}"
    );
    assert_eq!(
        config_value(&fixture, race.repo.as_path(), "branch.main.merge"),
        "refs/heads/other",
        "the existing upstream is unchanged: {stderr}"
    );
    assert!(
        !stderr.contains("Git recorded no upstream for the branch"),
        "an upstream that is there is not called missing: {stderr}"
    );
    remove(&fixture);
}

/// A push whose upstream cannot be written says so in one line with Git's reason and a command that records it,
/// and keeps the publication's status.
#[test]
fn a_push_whose_upstream_cannot_be_recorded_says_so_and_keeps_the_status() {
    let fixture: Fixture = fixture("stack-upstream-record-fails");
    let race: Race = race(&fixture, 0);
    git(
        &fixture,
        race.repo.as_path(),
        &["config", "branch.main.remote", "origin"],
    );
    git(
        &fixture,
        race.repo.as_path(),
        &["config", "branch.main.merge", "refs/heads/other"],
    );
    let lock: PathBuf = race.repo.join(".git").join("config.lock");
    std::fs::write(&lock, b"").expect("configuration lock");
    let local_tip: String = oid(&fixture, race.repo.as_path(), "HEAD");
    let observed: Observed = run_wrapped(
        &fixture,
        race.repo.as_path(),
        &["push", "--set-upstream", "origin", "main"],
    );
    let stderr: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{stderr}");
    let published: String = oid(&fixture, race.origin.as_path(), "main");
    assert!(
        reachable(&fixture, &race, local_tip.as_str(), published.as_str()),
        "the local commit is published: {stderr}"
    );
    assert!(
        stderr.contains("could not be recorded"),
        "the line says the upstream was not recorded: {stderr}"
    );
    assert!(
        stderr.contains("could not lock config file"),
        "the line quotes Git's reason: {stderr}"
    );
    assert!(
        stderr.contains("git config --replace-all"),
        "the line names a command that records the upstream: {stderr}"
    );
    assert!(
        !stderr.contains("Git recorded no upstream for the branch"),
        "the existing upstream is not called missing: {stderr}"
    );
    assert_eq!(
        config_value(&fixture, race.repo.as_path(), "branch.main.merge"),
        "refs/heads/other",
        "the existing upstream stays as it was: {stderr}"
    );
    remove(&fixture);
}

/// A push that is refused for a locked reference and sent again records its upstream on the branch once the repeat lands.
#[test]
fn a_repeated_push_records_the_upstream_after_the_remote_moved_behind_it() {
    let fixture: Fixture = fixture("stack-repeat-upstream");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    let origin: PathBuf = fixture.root.join("origin.git");
    git(
        &fixture,
        fixture.root.as_path(),
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            "origin.git",
        ],
    );
    git(
        &fixture,
        repo.as_path(),
        &["remote", "add", "origin", origin.to_str().expect("utf-8")],
    );
    git(
        &fixture,
        repo.as_path(),
        &["push", "--quiet", "origin", "main"],
    );
    let initial: String = oid(&fixture, repo.as_path(), "refs/heads/main");
    commit(&fixture, repo.as_path(), "z.txt", "z\n");
    let ancestor: String = oid(&fixture, repo.as_path(), "refs/heads/main");
    git(
        &fixture,
        repo.as_path(),
        &["push", "--quiet", "origin", "HEAD:refs/tmp/z"],
    );
    commit(&fixture, repo.as_path(), "y.txt", "y\n");
    let local_tip: String = oid(&fixture, repo.as_path(), "refs/heads/main");
    let pre: PathBuf = origin.join("hooks").join("pre-receive");
    let pre_script: String = format!(
        "#!/bin/sh\n\
         real() {{ env -u GIT_DIR -u GIT_WORK_TREE -u GIT_INDEX_FILE -u GIT_COMMON_DIR -u GIT_QUARANTINE_PATH /usr/bin/git -C '{}' \"$@\"; }}\n\
         current=$(real rev-parse refs/heads/main)\n\
         if [ \"$current\" = '{}' ]; then real update-ref refs/heads/main '{}' '{}'; fi\n\
         exit 0\n",
        origin.display(),
        initial,
        ancestor,
        initial
    );
    std::fs::write(&pre, pre_script).expect("hook source");
    std::fs::set_permissions(&pre, std::fs::Permissions::from_mode(0o755)).expect("hook mode");
    let post: PathBuf = origin.join("hooks").join("post-receive");
    let post_script: String = format!(
        "#!/bin/sh\n\
         real() {{ env -u GIT_DIR -u GIT_WORK_TREE -u GIT_INDEX_FILE -u GIT_COMMON_DIR -u GIT_QUARANTINE_PATH /usr/bin/git -C '{}' \"$@\"; }}\n\
         tip=$(real rev-parse refs/heads/main)\n\
         later=$(real commit-tree \"$tip^{{tree}}\" -p \"$tip\" -m later)\n\
         real update-ref refs/heads/main \"$later\" \"$tip\"\n",
        origin.display()
    );
    std::fs::write(&post, post_script).expect("hook source");
    std::fs::set_permissions(&post, std::fs::Permissions::from_mode(0o755)).expect("hook mode");
    let observed: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["push", "--set-upstream", "origin", "main"],
    );
    let stderr: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{stderr}");
    let published: String = oid(&fixture, origin.as_path(), "refs/heads/main");
    git(
        &fixture,
        origin.as_path(),
        &[
            "merge-base",
            "--is-ancestor",
            local_tip.as_str(),
            published.as_str(),
        ],
    );
    assert_eq!(
        upstream_of(&fixture, repo.as_path(), "main"),
        "refs/remotes/origin/main",
        "{stderr}"
    );
    assert!(
        !stderr.contains("Git recorded no upstream for the branch"),
        "{stderr}"
    );
    remove(&fixture);
}
