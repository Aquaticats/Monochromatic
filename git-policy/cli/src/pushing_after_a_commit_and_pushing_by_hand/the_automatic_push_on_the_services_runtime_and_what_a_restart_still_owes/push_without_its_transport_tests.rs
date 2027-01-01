//! Controls for the words a push stops with when the transport settings of its command are gone:
//! what they say,
//! and that the command they name pushes the branch as printed.

use super::*;
use std::path::PathBuf;

/// The longest the shell that runs the printed push command is waited for.
/// Why:
///  The shell runs one push of one commit into a disposable bare remote,
///  and the crate's own bound for one fixture Git command is `FIXTURE_GIT_BOUND`:
///  sixty seconds,
///  more than ten times the longest disk stall one `fsync` of a trivial command showed on this host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRINTED_COMMAND_BOUND = FIXTURE_GIT_BOUND;
/// ```
const PRINTED_COMMAND_BOUND: std::time::Duration =
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;

/// What:
///  A repository on `main`,
///  its bare origin,
///  the push's Git,
///  and the commit the branch names.
/// Why:
///   The command the words name must be run against a real repository and a real remote,
/// so the proof is that the remote holds the commit afterwards,
/// not that the line reads correctly.
struct World {
    /// The root of this control's fixtures.
    root: PathBuf,
    /// The working repository.
    repo: PathBuf,
    /// Its bare origin.
    origin: PathBuf,
    /// The commit the branch names.
    commit: String,
}

/// Build the world of one control.
fn world(name: &str) -> World {
    let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture(name);
    let origin: PathBuf = root.join("origin.git");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        root.as_path(),
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            origin.to_str().expect("a root that is text"),
        ],
    );
    let repo: PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository(root.as_path(), "repo");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        repo.as_path(),
        &[
            "remote",
            "add",
            "origin",
            origin.to_str().expect("a root that is text"),
        ],
    );
    let commit: String =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    return World {
        root,
        repo,
        origin,
        commit,
    };
}

/// The push's Git,
/// asking the fixture's own real Git with no configuration of the account's.
fn push_git(world: &World) -> PushGit {
    return PushGit {
        global_prefix: Vec::new(),
        real_git: PathBuf::from(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT),
        cwd: world.repo.clone(),
        environment: monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::scratch_environment(),
        lfs: false,
    };
}

/// The push record an earlier `git push` of this branch would have written.
fn push_item(world: &World) -> WorkItem {
    return WorkItem {
        kind: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::Push,
        repository: world.repo.clone(),
        git_dir: world.repo.join(".git"),
        branch_ref: String::from("refs/heads/main"),
        oid: world.commit.clone(),
        parent: String::new(),
        created: String::from("2026-11-12T12:00:00.000Z"),
        tries: 0,
        transport: true,
    };
}

/// The words for the push of `world`,
/// as the person's next command shows them,
/// for the settings that are gone.
fn words_of(
    world: &World,
    gone: TransportGone,
) -> String {
    let git: PushGit = push_git(world);
    let item: WorkItem = push_item(world);
    return monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(super::words(&git, &item, gone))
        .expect("the plan asks only the local repository");
}

/// What:
///  The words name the repository,
///  the branch,
///  why the settings are gone,
///  and the command that pushes instead,
///  as the last line and nothing else on it.
/// Why:
///   A person copies the line,
/// and a control runs exactly what was printed,
/// so the command may carry no other text.
#[test]
fn the_words_name_the_push_and_the_command_that_makes_it() {
    let world: World = world("transport-gone");
    let words: String = words_of(&world, TransportGone::TheServiceWasStartedAgain);
    assert!(
        words.contains(world.repo.to_str().expect("a path that is text")),
        "{words}"
    );
    assert!(words.contains("refs/heads/main"), "{words}");
    assert!(
        words.contains("held only in the memory of the commit service"),
        "{words}"
    );
    assert!(
        words.contains("nothing was sent through another transport"),
        "{words}"
    );
    let last: &str = words
        .rsplit('\n')
        .next()
        .expect("the words have a last line");
    assert!(
        last.starts_with(&format!("Run this in {}: ", world.repo.display())),
        "{last}"
    );
    let command: &str = last.split_once(": ").expect("the line names a command").1;
    assert_eq!(
        command,
        format!("git push --set-upstream origin refs/heads/main:refs/heads/main"),
        "the command is the one this push would have run: the branch, its remote and the upstream a branch without one takes"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(world.root.as_path());
}

/// What:
///  The command the words print pushes the branch,
///  run exactly as printed.
/// Why:
///   A message that hands a person a command that fails is worse than no command:
/// the push it replaces was stopped so that the commit could still reach the remote by hand.
#[test]
fn the_command_that_is_printed_pushes_the_branch() {
    let world: World = world("transport-gone-runs");
    let words: String = words_of(&world, TransportGone::TheServiceWasStartedAgain);
    let command: String = words
        .rsplit('\n')
        .next()
        .expect("the words have a last line")
        .split_once(": ")
        .expect("the line names a command")
        .1
        .to_string();
    // What: a `Command` is the description of a program to start: the program, its directory, its environment and its
    //       arguments, all put in before it runs.
    // Why: the bounded helper below starts a command it is handed, so the shell line printed to the person is built first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command('/bin/sh', { cwd: world.repo, args: ['-c', command] });
    // ```
    let mut run_command: std::process::Command = std::process::Command::new("/bin/sh");
    run_command
        .current_dir(world.repo.as_path())
        .arg("-c")
        .arg(command.as_str())
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG);
    // What: `output_of_within_bound` starts the command and waits for its output on this thread; at the bound it ends
    //       the child and names the program and the bound it waited for.
    // Why: `Command::output` waits with no end, and a printed command that hung would hold the whole run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const run = outputOfWithinBound(runCommand, PRINTED_COMMAND_BOUND);
    // ```
    let run = monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound(
        &mut run_command,
        PRINTED_COMMAND_BOUND,
    )
    .expect("the printed command runs");
    assert!(
        run.status.success(),
        "the printed command pushes: {}\n{}",
        String::from_utf8_lossy(run.stdout.as_slice()),
        String::from_utf8_lossy(run.stderr.as_slice())
    );
    let on_the_remote: std::process::Output =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git_output(
            world.origin.as_path(),
            &["rev-parse", "refs/heads/main"],
        );
    assert_eq!(
        String::from_utf8_lossy(on_the_remote.stdout.as_slice()).trim(),
        world.commit,
        "the remote holds the commit the stopped push would have sent"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(world.root.as_path());
}

/// What:
///  A branch with no upstream and no `origin` has nowhere to be pushed,
///  so the words name no command rather than one that cannot work.
/// Why:
///   The push this replaces would have been skipped for the same reason,
/// and a command naming a remote that does not exist sends the person to a second failure.
#[test]
fn a_branch_with_nowhere_to_go_names_no_command() {
    let world: World = world("transport-gone-nowhere");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        world.repo.as_path(),
        &["remote", "remove", "origin"],
    );
    let words: String = words_of(&world, TransportGone::TheServiceWasStartedAgain);
    assert!(words.contains("names no remote to push to"), "{words}");
    assert!(
        !words.contains("git push"),
        "no command is printed: {words}"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(world.root.as_path());
}

/// What:
///  A transport setting the request could not carry is told apart from a service that was started again:
///  the words say the value is not text and never reached the service,
///  and still print the command that pushes the branch.
/// Why:
///   A value that is not valid text cannot travel in a request line,
/// so the push stops for a reason that no restart explains;
/// words that blamed a restart would send the person to restart a service that is running.
#[test]
fn the_words_name_a_value_that_could_not_travel_apart_from_a_restart() {
    let world: World = world("transport-unspellable");
    let words: String = words_of(&world, TransportGone::TheValueCouldNotTravel);
    assert!(words.contains("not valid text"), "{words}");
    assert!(words.contains("could not travel"), "{words}");
    assert!(
        !words.contains("started again"),
        "no restart is blamed for a value the request could not carry: {words}"
    );
    assert!(
        words.contains("nothing was sent through another transport"),
        "{words}"
    );
    let last: &str = words
        .rsplit('\n')
        .next()
        .expect("the words have a last line");
    assert!(
        last.starts_with(&format!("Run this in {}: ", world.repo.display())),
        "the command is printed: {last}"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(world.root.as_path());
}

/// What:
///  The reason a push stops is read from the record and from the list this service holds:
///  a command that chose no transport may run,
///  one whose list is gone stops for a restart,
///  and one whose chosen value could not travel stops for that.
/// Why:
///   The decision used to sit inline where the push runs,
/// and the two reasons it picks between owe a person different next steps;
///  a wrong answer would blame a restart that never happened or let the manager's transport speak.
#[test]
fn the_reason_a_push_stops_is_read_from_the_record_and_the_list_it_holds() {
    use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::{
        PushPrograms,
        of,
    };
    let chosen: Vec<(std::ffi::OsString, std::ffi::OsString)> = vec![(
        std::ffi::OsString::from("GIT_SSH_COMMAND"),
        std::ffi::OsString::from("ssh -i /nowhere/key"),
    )];
    let carried: PushPrograms = of(chosen.as_slice());
    assert_eq!(
        super::gone(None, false),
        None,
        "a command that chose no transport never stops here"
    );
    assert_eq!(
        super::gone(Some(&carried), false),
        None,
        "a list alone does not stop a push"
    );
    assert_eq!(
        super::gone(None, true),
        Some(TransportGone::TheServiceWasStartedAgain),
        "a service that holds no list took the choice away"
    );
    assert_eq!(
        super::gone(Some(&carried), true),
        None,
        "the list holds the chosen value, so the push runs with it"
    );
    let unspellable: PushPrograms = of(&[(std::ffi::OsString::from("GIT_SSH_COMMAND"), {
        use std::os::unix::ffi::OsStringExt;
        std::ffi::OsString::from_vec(b"ssh -i /nowhere/\xff".to_vec())
    })]);
    assert_eq!(
        super::gone(Some(&unspellable), true),
        Some(TransportGone::TheValueCouldNotTravel),
        "the name travelled and the value could not, which is its own reason"
    );
}

/// Publish the record's commit under another branch of the remote.
fn publish_elsewhere(world: &World) {
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        world.repo.as_path(),
        &["push", "--quiet", "origin", "main:refs/heads/other"],
    );
}

/// The command is planned for what the branch names now,
/// not for the commit the record was written for:
/// the remote holds that one,
/// and the branch has moved on.
#[test]
fn a_branch_that_moved_past_a_published_record_still_names_its_command() {
    let world: World = world("transport-gone-moved-on");
    publish_elsewhere(&world);
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        world.repo.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=later"],
    );
    let words: String = words_of(&world, TransportGone::TheServiceWasStartedAgain);
    assert!(
        words.contains("git push --set-upstream origin refs/heads/main:refs/heads/main"),
        "{words}"
    );
}

/// A branch the remote already holds has nothing to push,
/// and the words say that and not that there is no remote.
#[test]
fn a_branch_the_remote_already_holds_is_not_told_it_has_no_remote() {
    let world: World = world("transport-gone-held");
    publish_elsewhere(&world);
    let words: String = words_of(&world, TransportGone::TheServiceWasStartedAgain);
    assert!(words.contains("already holds"), "{words}");
    assert!(!words.contains("names no remote"), "{words}");
}

/// Commit on `main` and hold that commit back,
/// as a post-commit gate that refused it does.
fn a_refused_commit_on_top(world: &World) -> String {
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        world.repo.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=refused"],
    );
    let refused: String =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let mut item: WorkItem = push_item(world);
    item.oid.clone_from(&refused);
    let work = crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(world.repo.join(".git").as_path());
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::hold(work.as_path(), &item, "")
        .expect("the push is held while the gate decides");
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::block(work.as_path(), &item, "a refusal");
    return refused;
}

/// The remote holds the commit below a refused one,
/// and the branch has no upstream:
/// the words say what holds the branch back and print nothing that sends it.
#[test]
fn a_refused_commit_is_in_no_command_of_a_branch_without_an_upstream() {
    let world: World = world("transport-gone-refused");
    publish_elsewhere(&world);
    let refused: String = a_refused_commit_on_top(&world);
    let words: String = words_of(&world, TransportGone::TheServiceWasStartedAgain);
    assert!(words.contains(refused.as_str()), "{words}");
    assert!(words.contains("held back"), "{words}");
    assert!(!words.contains("git push '"), "{words}");
    assert!(!words.contains("Run this"), "{words}");
}

/// With something below the refused commit still to send,
/// the command names the commit that may go and the branch stays as the service would leave it.
#[test]
fn the_command_for_a_held_back_branch_sends_only_what_may_go() {
    let world: World = world("transport-gone-pinned");
    let refused: String = a_refused_commit_on_top(&world);
    let words: String = words_of(&world, TransportGone::TheServiceWasStartedAgain);
    let last: &str = words.rsplit('\n').next().expect("a last line");
    assert!(last.starts_with("Only the commit "), "{words}");
    assert!(last.contains(world.commit.as_str()), "{words}");
    let command: &str = last.split_once(": ").expect("a command").1;
    assert!(!command.contains(refused.as_str()), "{command}");
    assert!(
        command.contains(&format!("{}:refs/heads/main", world.commit)),
        "{command}"
    );
}

/// Set one configuration value of the fixture and ask for the words.
fn words_with_the_setting(
    name: &str,
    key: &str,
    value: &str,
) -> String {
    let world: World = world(name);
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        world.repo.as_path(),
        &["config", key, value],
    );
    return words_of(&world, TransportGone::TheServiceWasStartedAgain);
}

/// A mirror remote is a reason of its own,
/// and the branch does name a remote.
#[test]
fn a_mirror_remote_is_given_as_the_reason() {
    let words: String =
        words_with_the_setting("transport-gone-mirror", "remote.origin.mirror", "true");
    assert!(words.contains("mirror"), "{words}");
    assert!(!words.contains("names no remote"), "{words}");
}

/// A `push.default` that pushes nowhere is given as the reason.
#[test]
fn a_push_default_that_pushes_nowhere_is_given_as_the_reason() {
    let words: String = words_with_the_setting("transport-gone-default", "push.default", "nothing");
    assert!(words.contains("`push.default` is `nothing`"), "{words}");
    assert!(!words.contains("names no remote"), "{words}");
}

/// A refspec that does not cover the branch is given as the reason.
#[test]
fn a_refspec_that_leaves_the_branch_out_is_given_as_the_reason() {
    let words: String = words_with_the_setting(
        "transport-gone-refspec",
        "remote.origin.push",
        "refs/heads/other:refs/heads/other",
    );
    assert!(words.contains("remote.origin.push"), "{words}");
    assert!(!words.contains("names no remote"), "{words}");
}

/// A question Git cannot answer is said as such.
#[test]
fn a_question_git_cannot_answer_is_given_as_the_reason() {
    let world: World = world("transport-gone-unreadable");
    std::fs::write(world.repo.join(".git/config"), "[broken\n").expect("a broken configuration");
    let words: String = words_of(&world, TransportGone::TheServiceWasStartedAgain);
    assert!(words.contains("could not be read"), "{words}");
    assert!(!words.contains("names no remote"), "{words}");
}
