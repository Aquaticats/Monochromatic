//! What:
//!  A backup push the resident service made after a commit returned and the remote refused,
//! shown by the next wrapper command in the repository.
//! Why:
//!  The service pushes after the commit command exited,
//! so nothing the commit printed can carry the refusal.
//! Without a record shown by a later command the person would never learn that their backup is missing
//!  (`push_failure_notice.rs`).
//! The remote here is a real bare repository whose `pre-receive` hook refuses every push,
//! the service is a real process,
//! and the commands are the built wrapper;
//! nothing is a stand-in.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await commitThroughService(); await untilRecorded(); expect(stderrOf(await run('git status'))).toContain('backup push');
//! ```

use super::commit::{
    remove_settled,
    wrapped_commit,
};
use super::support::wrapped;
/// The bounded wait for a command whose standard error goes nowhere,
/// which the shared reading cannot make because it captures both streams.
use super::support_a_full_standard_error::wait_bounded;
/// The harness's own reading of the bound one command's line states.
use super::support_observation_bound::line_bound_of;
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::{
    Fixture,
    FixtureService,
    ServiceEnd,
    wait_for_the_service_to_end,
};
use crate::support_fixture_service_start::{
    journal_of_a_worktree,
    start_fixture_service,
    stop_the_service,
};
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_direct,
    run_wrapped,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_waits_logs_and_checksums::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::claim_file_name;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use git_policy_cli::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_record_text::{
    ORPHAN_NOTICE_DIRECTORY,
    notice_directory,
};
use git_policy_cli::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_settings_and_watches::{
    Activation,
    ClientConfig,
};
use git_policy_cli::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_wake::wake;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::{
    SOCKET_DIRECTORY,
    socket_for,
    socket_path,
};
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_files_of_a_stopped_instance_note_beside_socket::note_path;
use git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind;
use git_policy_cli::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_rescue::SNAPSHOT_DIRECTORY;
use std::ffi::OsStr;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Output,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// What the remote's hook says when it refuses a push;
/// the test looks for it in what the person is shown.
const REFUSAL: &str = "refusing this push by test policy";

/// The longest a control waits for the service's push,
/// far beyond what a healthy run needs.
const PATIENCE: Duration = Duration::from_secs(60);

/// How many times a second the holding hook looks at its gate.
const HOLDING_HOOK_LOOKS_PER_SECOND: u64 = 20;

/// The pause between two looks of the holding hook,
/// as the shell word `sleep` reads it:
/// one second split by `HOLDING_HOOK_LOOKS_PER_SECOND`.
const HOLDING_HOOK_LOOK_PAUSE: &str = "0.05";

/// A repository with a tracked file,
/// a bare remote that has the branch,
/// and a service the commits go through.
struct Setup {
    fixture: Fixture,
    repo: PathBuf,
    remote: PathBuf,
    service: FixtureService,
}

fn setup(name: &str) -> Setup {
    return setup_with(name, &[]);
}

/// The same,
/// with variables the service starts with,
/// as the user manager's environment would give it.
fn setup_with(
    name: &str,
    service_environment: &[(&str, &str)],
) -> Setup {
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
    // Given directly: this control always starts its own service, whether or not the run gives every fixture one.
    for (variable, value) in service_environment {
        fixture
            .service_environment
            .lock()
            .expect("the service environment")
            .push((
                std::ffi::OsString::from(variable),
                std::ffi::OsString::from(value),
            ));
    }
    let service: FixtureService = start_fixture_service(&fixture);
    service.serve(&fixture, repo.join(".git").as_path());
    return Setup {
        fixture,
        repo,
        remote,
        service,
    };
}

/// The remote refuses every push from now on.
fn refuse_pushes(remote: &Path) {
    let hook: PathBuf = remote.join("hooks/pre-receive");
    std::fs::create_dir_all(hook.parent().expect("hooks directory")).expect("hooks");
    std::fs::write(&hook, format!("#!/bin/sh\necho '{REFUSAL}' >&2\nexit 1\n")).expect("hook");
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).expect("executable");
}

/// The remote takes pushes again.
fn accept_pushes(remote: &Path) {
    std::fs::remove_file(remote.join("hooks/pre-receive")).expect("hook removed");
}

/// Commits `content` to `a.txt` through the service and returns the new commit's name.
fn commit_through_service(
    setup: &Setup,
    content: &str,
) -> String {
    return commit_through_service_in(setup, setup.repo.as_path(), content);
}

/// The same in the worktree `directory` of the repository.
fn commit_through_service_in(
    setup: &Setup,
    directory: &Path,
    content: &str,
) -> String {
    std::fs::write(directory.join("a.txt"), content).expect("edit");
    let mut command: Command = wrapped_commit(
        &setup.fixture,
        directory,
        &["commit", "--quiet", "-m", content.trim(), "--", "a.txt"],
    );
    command.env("XDG_RUNTIME_DIR", &setup.service.runtime);
    // The bound is the one the command's own line states (`COMMIT_BOUND_SECONDS`), read by the harness's own reader of
    //  that line: the wait ends the commit where its line's `timeout` does, and its work goes on in the service.
    let within: Duration = line_bound_of(&command).kept;
    let output: Output =
        output_of_within_bound(&mut command, within).expect("the wrapped commit runs");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let named = git(&setup.fixture, directory, &["rev-parse", "HEAD"]);
    return String::from_utf8_lossy(&named.stdout).trim().to_string();
}

/// Waits until the condition holds;
/// the service's push has no signal a control could block on.
fn wait_until(
    what: &str,
    condition: &dyn Fn() -> bool,
) {
    let began: Instant = Instant::now();
    while !condition() {
        assert!(began.elapsed() < PATIENCE, "never happened: {what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn common_dir(setup: &Setup) -> PathBuf {
    return setup.repo.join(".git");
}

/// How many failure records wait in the main worktree.
fn waiting_records(setup: &Setup) -> usize {
    return waiting_records_in(common_dir(setup).as_path());
}

/// How many failure records wait under the Git directory of one worktree.
fn waiting_records_in(git_dir: &Path) -> usize {
    return std::fs::read_dir(notice_directory(git_dir)).map_or(0, |listing| {
        return listing.flatten().count();
    });
}

/// Waits until the service has pushed `commit` and the item is settled.
fn wait_until_settled(
    setup: &Setup,
    commit: &str,
) {
    wait_until_settled_in(common_dir(setup).as_path(), "refs/heads/main", commit);
}

/// The same for the work records of `branch` under the Git directory of one worktree.
fn wait_until_settled_in(
    git_dir: &Path,
    branch: &str,
    commit: &str,
) {
    let work: PathBuf = git_dir.join("monochromatic-git-policy-cli/work");
    wait_until("the service settled the push", &|| {
        // The record's own id, which carries the branch as well as the commit.
        let record: WorkItem = WorkItem {
            kind: WorkKind::Push,
            repository: PathBuf::new(),
            git_dir: PathBuf::new(),
            branch_ref: String::from(branch),
            oid: String::from(commit),
            parent: String::new(),
            created: String::new(),
            tries: 0,
            transport: false,
        };
        return ["done", "failed"].iter().any(|state| {
            return work.join(state).join(record.id()).exists();
        });
    });
}

fn stderr_text(observed: &Observed) -> String {
    return String::from_utf8_lossy(observed.stderr.as_slice()).into_owned();
}

/// A push the remote refused after the commit returned is shown by the next wrapper command,
/// with the branch,
/// the commit,
///  Git's own reason,
/// the fact that the commit is saved here,
/// and what to do.
#[test]
fn a_rejected_service_push_is_shown_on_the_next_command() {
    let setup: Setup = setup("push-failure-shown");
    refuse_pushes(setup.remote.as_path());
    let commit: String = commit_through_service(&setup, "second\n");
    wait_until_settled(&setup, commit.as_str());
    let shown: Observed = run_wrapped(&setup.fixture, &setup.repo, &["status", "--short"]);
    let text: String = stderr_text(&shown);
    assert_eq!(shown.code, Some(0), "{text}");
    let short: String = String::from_utf8_lossy(
        &git(
            &setup.fixture,
            &setup.repo,
            &["rev-parse", "--short", "HEAD"],
        )
        .stdout,
    )
    .trim()
    .to_string();
    for expected in [
        "branch main",
        short.as_str(),
        REFUSAL,
        "saved in this repository",
        "`git push`",
    ] {
        assert!(text.contains(expected), "missing {expected:?} in: {text}");
    }
    remove_settled(&setup.fixture);
}

/// The failure is shown once:
/// the command after the one that showed it prints nothing about it.
#[test]
fn a_shown_failure_is_not_shown_again() {
    let setup: Setup = setup("push-failure-once");
    refuse_pushes(setup.remote.as_path());
    let commit: String = commit_through_service(&setup, "second\n");
    wait_until_settled(&setup, commit.as_str());
    let first: String = stderr_text(&run_wrapped(
        &setup.fixture,
        &setup.repo,
        &["status", "--short"],
    ));
    assert!(first.contains(REFUSAL), "{first}");
    let second: Observed = run_wrapped(&setup.fixture, &setup.repo, &["status", "--short"]);
    assert_eq!(stderr_text(&second), "", "the same failure again");
    let third: Observed = run_wrapped(&setup.fixture, &setup.repo, &["log", "--oneline"]);
    assert_eq!(
        stderr_text(&third),
        "",
        "the same failure again, in another command"
    );
    assert_eq!(waiting_records(&setup), 0);
    remove_settled(&setup.fixture);
}

/// The words the service's skipped push gives for the setting these tests make:
/// the reason names the setting and the value
///  that leaves the branch no destination.
const SKIP_REASON: &str = "`push.default` is `nothing`";

/// A push the service skips because `push.default=nothing` leaves the branch no destination is told to the person by the next
///  wrapper command,
/// with the branch,
/// the commit,
/// the reason and what to do,
/// and the remote has not received the commit.
#[test]
fn a_skipped_service_push_is_shown_on_the_next_command() {
    let setup: Setup = setup("push-skip-shown");
    git(
        &setup.fixture,
        &setup.repo,
        &["config", "push.default", "nothing"],
    );
    let commit: String = commit_through_service(&setup, "second\n");
    wait_until_settled(&setup, commit.as_str());
    let shown: Observed = run_wrapped(&setup.fixture, &setup.repo, &["status", "--short"]);
    let text: String = stderr_text(&shown);
    assert_eq!(shown.code, Some(0), "{text}");
    let short: String = String::from_utf8_lossy(
        &git(
            &setup.fixture,
            &setup.repo,
            &["rev-parse", "--short", "HEAD"],
        )
        .stdout,
    )
    .trim()
    .to_string();
    for expected in [
        "branch main",
        short.as_str(),
        SKIP_REASON,
        "saved in this repository",
        "`git push <remote> -- main`",
    ] {
        assert!(text.contains(expected), "missing {expected:?} in: {text}");
    }
    let remote_tip = git(
        &setup.fixture,
        setup.remote.as_path(),
        &["rev-parse", "refs/heads/main"],
    );
    assert_ne!(
        String::from_utf8_lossy(&remote_tip.stdout).trim(),
        commit,
        "nothing was pushed"
    );
    let again: Observed = run_wrapped(&setup.fixture, &setup.repo, &["status", "--short"]);
    assert_eq!(stderr_text(&again), "", "a skip is shown once");
    remove_settled(&setup.fixture);
}

/// A skipped push is not a successful one:
/// it leaves an earlier unshown failure of the branch in place,
/// and adds its own record.
#[test]
fn a_skipped_service_push_keeps_an_earlier_failure() {
    let setup: Setup = setup("push-skip-keeps-failure");
    refuse_pushes(setup.remote.as_path());
    let failed: String = commit_through_service(&setup, "second\n");
    wait_until_settled(&setup, failed.as_str());
    assert_eq!(waiting_records(&setup), 1, "the refusal was recorded");
    git(
        &setup.fixture,
        &setup.repo,
        &["config", "push.default", "nothing"],
    );
    // Real Git commits directly: a wrapper command would show the waiting record before the second push could run.
    std::fs::write(setup.repo.join("a.txt"), "third\n").expect("edit");
    git(
        &setup.fixture,
        &setup.repo,
        &["commit", "--quiet", "--all", "--message=third"],
    );
    let named = git(&setup.fixture, &setup.repo, &["rev-parse", "HEAD"]);
    let skipped: String = String::from_utf8_lossy(&named.stdout).trim().to_string();
    push_through_service(&setup, skipped.as_str());
    assert_eq!(
        waiting_records(&setup),
        2,
        "the refusal stays, and the skip is recorded beside it"
    );
    let shown: String = stderr_text(&run_wrapped(
        &setup.fixture,
        &setup.repo,
        &["status", "--short"],
    ));
    for expected in [REFUSAL, SKIP_REASON] {
        assert!(shown.contains(expected), "missing {expected:?} in: {shown}");
    }
    remove_settled(&setup.fixture);
}

/// What:
///  A branch made from `origin/main`,
///  committed to and skipped by the automatic push because `push.default` is `nothing`,
///  then merged into `main` and pushed:
///  the commit is on `refs/remotes/origin/main`,
///  so the next command prints no notice and the record is gone.
/// Why:
///  This is the observed state of 2026-12-29:
///  the service had skipped the branch's push,
///  and the commit became reachable from `origin/main` through the merge;
///  the notice must not say a commit exists only on this computer when a remote has it.
#[test]
fn a_skipped_push_record_of_a_commit_origin_main_has_is_not_shown_on_the_next_command() {
    let setup: Setup = setup("push-skip-reached-origin-main");
    let branch: &str = "test/from-origin-main";
    let linked: PathBuf = setup.fixture.root.join("linked-from-origin-main");
    git(
        &setup.fixture,
        &setup.repo,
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
    // The setting under which the automatic push sends no branch, so the skip is recorded.
    git(
        &setup.fixture,
        &setup.repo,
        &["config", "push.default", "nothing"],
    );
    let own: PathBuf = linked_git_dir(&setup, linked.as_path());
    setup.service.serve(&setup.fixture, own.as_path());
    let commit: String = commit_through_service_in(&setup, linked.as_path(), "second\n");
    wait_until_settled_in(
        &own,
        format!("refs/heads/{branch}").as_str(),
        commit.as_str(),
    );
    wait_until("the skipped push was recorded", &|| {
        return waiting_records_in(own.as_path()) == 1;
    });
    git(
        &setup.fixture,
        &setup.repo,
        &["merge", "--quiet", "--ff-only", branch],
    );
    git(
        &setup.fixture,
        &setup.repo,
        &["push", "--quiet", "origin", "main"],
    );
    let tracking = git(
        &setup.fixture,
        &setup.repo,
        &["rev-parse", "refs/remotes/origin/main"],
    );
    assert_eq!(
        String::from_utf8_lossy(tracking.stdout.as_slice()).trim(),
        commit,
        "the committed branch reached origin/main"
    );
    let removed: Observed = run_wrapped(
        &setup.fixture,
        &setup.repo,
        &[
            "worktree",
            "remove",
            "--force",
            linked.to_str().expect("UTF-8"),
        ],
    );
    assert_eq!(removed.code, Some(0), "{}", stderr_text(&removed));
    let shown: Observed = run_wrapped(&setup.fixture, &setup.repo, &["status", "--short"]);
    let text: String = stderr_text(&shown);
    assert_eq!(shown.code, Some(0), "{text}");
    assert!(
        !text.contains("The backup push of branch"),
        "the commit is on origin/main, so no notice: {text}"
    );
    assert!(
        !text.contains("exists only on this computer"),
        "the notice claims the commit is only here: {text}"
    );
    remove_settled(&setup.fixture);
}

/// The push record the wrapper's commit leaves for `commit`.
fn push_item(
    setup: &Setup,
    commit: &str,
) -> WorkItem {
    return WorkItem {
        kind: WorkKind::Push,
        repository: setup.repo.to_path_buf(),
        git_dir: common_dir(setup).to_path_buf(),
        branch_ref: String::from("refs/heads/main"),
        oid: commit.to_string(),
        parent: String::new(),
        created: now_iso(),
        tries: 0,
        transport: false,
    };
}

/// Wakes the fixture's service for the repository,
/// as the wrapper's commit does.
fn wake_service(setup: &Setup) {
    let config: ClientConfig = ClientConfig {
        address: Bind::Path(socket_for(
            setup.service.runtime.as_path(),
            setup.repo.join(".git").as_path(),
        )),
        activation: Activation::Managed,
        start_wait: PATIENCE,
        heartbeat_silence: PATIENCE,
        start_watch: None,
        keep_fresh: None,
        answer_ceiling: monochromatic_waits_logs_and_checksums::how_long_the_program_waits_for_git_steps::longest_waits::ANSWER_CEILING,
        withdraw_ceiling: monochromatic_waits_logs_and_checksums::how_long_the_program_waits_for_git_steps::longest_waits::WITHDRAW_CEILING,
        extra_wait: monochromatic_waits_logs_and_checksums::how_long_the_program_waits_for_git_steps::longest_waits::SHORT_EXTRA_WAIT,
        start_ceiling: monochromatic_waits_logs_and_checksums::how_long_the_program_waits_for_git_steps::longest_waits::START_CEILING,
        waiting_notice_after: PATIENCE,
    };
    wake(
        &config,
        common_dir(setup).as_path(),
        None,
        &[],
        &mut std::io::sink(),
    )
    .expect("the service takes the wake");
}

/// Hands the service a push of `commit` as the wrapper's commit does,
/// without running a wrapper command,
/// and returns once the service has settled it.
fn push_through_service(
    setup: &Setup,
    commit: &str,
) {
    enqueue(
        work_directory(common_dir(setup).as_path()).as_path(),
        &push_item(setup, commit),
    )
    .expect("the push is recorded for the service");
    wake_service(setup);
    wait_until_settled(setup, commit);
}

/// A claim a service left when it was killed mid-push,
/// whose lease is almost over,
/// is not run when the next service wakes for it,
/// because its holder might still be running;
/// nothing else wakes the service,
/// yet the push is made once the lease is over:
/// the service looks again by itself.
#[test]
fn a_claim_left_by_a_killed_service_is_pushed_once_its_lease_is_over() {
    let setup: Setup = setup("push-claim-left");
    std::fs::write(setup.repo.join("a.txt"), "second\n").expect("edit");
    git(
        &setup.fixture,
        &setup.repo,
        &["commit", "--quiet", "--all", "--message=second"],
    );
    let named = git(&setup.fixture, &setup.repo, &["rev-parse", "HEAD"]);
    let commit: String = String::from_utf8_lossy(&named.stdout).trim().to_string();
    let item: WorkItem = push_item(&setup, commit.as_str());
    let work: PathBuf = work_directory(common_dir(&setup).as_path());
    enqueue(work.as_path(), &item).expect("the push is recorded for the service");
    // The killed service had claimed it, and last renewed its claim a lease minus a few seconds ago.
    // Why the wall clock alone: `rewound` moves the monotonic clock too, which sits at a host's uptime
    // and saturates at zero on a host younger than the age, leaving the claim younger by that uptime.
    // A reading with no boot ID is judged by the wall clock, which works on a host of any uptime.
    let last_renewal: ClaimTime = ClaimTime::read()
        .wall_stepped_back(CLAIM_LEASE - Duration::from_secs(4))
        .in_boot("");
    let claimed: PathBuf = work.join("claimed").join(claim_file_name(
        item.id().as_str(),
        "0123456789abcdef0123456789abcdef",
        &last_renewal,
    ));
    std::fs::rename(work.join("pending").join(item.id()), claimed.as_path())
        .expect("claimed by the dead service");
    wake_service(&setup);
    let settled = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        wait_until_settled(&setup, commit.as_str());
    }));
    if settled.is_err() {
        let states: Vec<String> = ["pending", "claimed", "done", "failed"]
            .iter()
            .map(|state| {
                let names: Vec<String> = std::fs::read_dir(work.join(state))
                    .map(|entries| {
                        return entries
                            .flatten()
                            .map(|entry| return entry.file_name().to_string_lossy().into_owned())
                            .collect();
                    })
                    .unwrap_or_default();
                return format!("{state}={names:?}");
            })
            .collect();
        panic!(
            "the service never settled the push of {} in {work:?}: {states:?}; the services said: {}",
            item.id(),
            crate::support_fixture_service_log::service_log(setup.fixture.root.as_path())
        );
    }
    assert!(
        work.join("done").join(item.id()).exists(),
        "the push was made and settled as done"
    );
    let remote_tip = git(
        &setup.fixture,
        setup.remote.as_path(),
        &["rev-parse", "refs/heads/main"],
    );
    assert_eq!(
        String::from_utf8_lossy(&remote_tip.stdout).trim(),
        commit,
        "the remote has the commit"
    );
    assert_eq!(waiting_records(&setup), 0, "nothing failed");
    remove_settled(&setup.fixture);
}

/// A later push of the branch that goes through clears a failure nobody has seen yet,
/// so the person is not told about a backup that has since been made.
#[test]
fn a_later_successful_push_clears_the_unshown_failure() {
    let setup: Setup = setup("push-failure-cleared");
    refuse_pushes(setup.remote.as_path());
    let failed: String = commit_through_service(&setup, "second\n");
    wait_until_settled(&setup, failed.as_str());
    assert_eq!(waiting_records(&setup), 1, "the refusal was recorded");
    accept_pushes(setup.remote.as_path());
    // Real Git commits directly: a wrapper command would show the waiting record before the push could clear it.
    std::fs::write(setup.repo.join("a.txt"), "third\n").expect("edit");
    git(
        &setup.fixture,
        &setup.repo,
        &["commit", "--quiet", "--all", "--message=third"],
    );
    let named = git(&setup.fixture, &setup.repo, &["rev-parse", "HEAD"]);
    let pushed: String = String::from_utf8_lossy(&named.stdout).trim().to_string();
    push_through_service(&setup, pushed.as_str());
    assert_eq!(
        waiting_records(&setup),
        0,
        "the push that went through cleared the record"
    );
    let after: Observed = run_wrapped(&setup.fixture, &setup.repo, &["status", "--short"]);
    assert_eq!(stderr_text(&after), "");
    remove_settled(&setup.fixture);
}

/// A command whose output a program reads gets exactly Git's bytes on both streams and leaves the record for a person:
///  porcelain status,
/// null-separated status and plumbing all pass untouched,
/// and the next ordinary command still shows it.
#[test]
fn machine_read_output_is_untouched_and_keeps_the_failure_for_a_person() {
    let setup: Setup = setup("push-failure-porcelain");
    refuse_pushes(setup.remote.as_path());
    let commit: String = commit_through_service(&setup, "second\n");
    wait_until_settled(&setup, commit.as_str());
    std::fs::write(setup.repo.join("untracked.txt"), "new\n").expect("untracked");
    for arguments in [
        &["status", "--porcelain=v2", "--branch"][..],
        &["status", "-z"],
        &["rev-parse", "HEAD"],
        &["log", "-1", "--format=%H"],
    ] {
        let wrapped: Observed = run_wrapped(&setup.fixture, &setup.repo, arguments);
        let direct: Observed = run_direct(&setup.fixture, &setup.repo, arguments);
        assert_eq!(wrapped.stdout, direct.stdout, "{arguments:?}");
        assert_eq!(stderr_text(&wrapped), stderr_text(&direct), "{arguments:?}");
        assert_eq!(
            waiting_records(&setup),
            1,
            "{arguments:?} took the record meant for a person"
        );
    }
    let human: String = stderr_text(&run_wrapped(
        &setup.fixture,
        &setup.repo,
        &["status", "--short"],
    ));
    assert!(human.contains(REFUSAL), "{human}");
    remove_settled(&setup.fixture);
}

/// A command whose standard error is the null device shows no notice and takes none,
///  as a prompt's own status call is,
/// and the record is still there for the next command whose standard error a person reads.
/// Why:
///   A record goes only once its words are out,
///  and a write to the null device is answered as delivered while every byte is discarded,
///  so a command that meant nothing by its standard error would take the person's only statement
///  that the commit is on this computer alone (`standard_error_a_reader_can_read.rs`).
///  The read of `0.6.1-alpha.57` found exactly that in a `status --short --branch 2>/dev/null`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('nowhere', () => { commitThroughService(); expect(waitingRecords()).toBe(1); expect(statusWithStderrOnDevNull()).toBe(0); expect(waitingRecords()).toBe(1); expect(stderrOf(status())).toContain(REFUSAL); expect(waitingRecords()).toBe(0) })
/// ```
#[test]
fn a_command_whose_standard_error_goes_nowhere_leaves_the_notice_for_the_next_one() {
    let setup: Setup = setup("push-failure-stderr-nowhere");
    refuse_pushes(setup.remote.as_path());
    let commit: String = commit_through_service(&setup, "second\n");
    wait_until_settled(&setup, commit.as_str());
    assert_eq!(
        waiting_records(&setup),
        1,
        "the service left one notice for the person"
    );
    let status: Option<i32> = status_whose_standard_error_goes_nowhere(&setup);
    assert_eq!(status, Some(0), "the status call itself ran");
    assert_eq!(
        waiting_records(&setup),
        1,
        "the record whose words the null device threw away is still there"
    );
    let shown: String = stderr_text(&run_wrapped(
        &setup.fixture,
        &setup.repo,
        &["status", "--short"],
    ));
    assert!(
        shown.contains(REFUSAL),
        "the next command whose standard error is read shows it: {shown}"
    );
    assert_eq!(
        waiting_records(&setup),
        0,
        "and the command that showed it took it"
    );
    remove_settled(&setup.fixture);
}

/// What:
///  A `status --short --branch` whose standard error is the null device,
/// run as a prompt or an editor runs it.
/// Why:
///  The shared reading captures both streams,
///  so a control that needs a standard error going nowhere hands its command the null device instead,
///  and waits for it as the stalled-standard-error controls do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const statusWithStderrOnDevNull = (setup) => waitBounded(spawnOwned(wrapped.cwd(repo).args(['status','--short','--branch']).stderr('ignore')))
/// ```
fn status_whose_standard_error_goes_nowhere(setup: &Setup) -> Option<i32> {
    let mut command: Command = wrapped(&setup.fixture);
    command
        .current_dir(&setup.repo)
        .args(["status", "--short", "--branch"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let child: Child = spawn_owned(&mut command).expect("the status call starts");
    let status: std::process::ExitStatus = wait_bounded(child, PATIENCE, "the status call");
    return status.code();
}

/// The commit name in the notice has the length Git gives it,
/// `core.abbrev` honored,
/// and the text does not call the commit the reader's own,
/// because the command that shows it may be anyone's.
#[test]
fn the_notice_names_the_commit_as_git_abbreviates_it() {
    let setup: Setup = setup("push-failure-abbrev");
    git(
        &setup.fixture,
        &setup.repo,
        &["config", "core.abbrev", "12"],
    );
    refuse_pushes(setup.remote.as_path());
    let commit: String = commit_through_service(&setup, "second\n");
    wait_until_settled(&setup, commit.as_str());
    let text: String = stderr_text(&run_wrapped(
        &setup.fixture,
        &setup.repo,
        &["status", "--short"],
    ));
    assert!(
        text.contains(&format!("commit {}, so", &commit[..12])),
        "twelve characters, as core.abbrev asks: {text}"
    );
    assert!(!text.contains("your commit"), "{text}");
    remove_settled(&setup.fixture);
}

/// A linked worktree on a branch of its own.
fn linked_worktree(
    setup: &Setup,
    branch: &str,
) -> PathBuf {
    let path: PathBuf = setup.fixture.root.join(format!("linked-{branch}"));
    git(
        &setup.fixture,
        &setup.repo,
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            branch,
            path.to_str().expect("UTF-8"),
        ],
    );
    return path;
}

/// The Git directory of a linked worktree,
/// which holds its own work records and notices.
fn linked_git_dir(
    setup: &Setup,
    linked: &Path,
) -> PathBuf {
    let named = git(&setup.fixture, linked, &["rev-parse", "--absolute-git-dir"]);
    return PathBuf::from(String::from_utf8_lossy(&named.stdout).trim());
}

/// What:
///  A `pre-receive` hook of the bare remote that records the refs a push asks it to take,
///  marks `started`,
///  and holds that push until `gate` is removed,
///  refusing once `PATIENCE` has passed.
/// Why:
///  The backup push runs in the commit service beside the removal a person asked for,
///  so the control needs the remote to hold the push open while the worktree is still there,
///  and to let it finish once the worktree is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // pre-receive: record refs, touch started, while (exists(gate) && looks < 60*20) sleep(0.05); exit(!exists(gate))
/// ```
fn hold_pushes_at_the_remote(
    remote: &Path,
    gate: &Path,
    started: &Path,
    refs_record: &Path,
) {
    let hook: PathBuf = remote.join("hooks/pre-receive");
    std::fs::create_dir_all(hook.parent().expect("hooks directory")).expect("hooks");
    let limit: u64 = PATIENCE.as_secs() * HOLDING_HOOK_LOOKS_PER_SECOND;
    let source: String = format!(
        "#!/bin/sh\n\
         while read -r old new ref; do\n\
         printf '%s %s %s\\n' \"$old\" \"$new\" \"$ref\" >> '{refs}'\n\
         done\n\
         printf '%s' \"${{GIT_WORK_TREE:-$PWD}}\" > '{started}.root'\n\
         : > '{started}'\n\
         looks=0\n\
         while [ -e '{gate}' ] && [ \"$looks\" -lt {limit} ]; do\n\
         sleep {pause}\n\
         looks=$((looks + 1))\n\
         done\n\
         [ ! -e '{gate}' ]\n",
        refs = refs_record.display(),
        started = started.display(),
        gate = gate.display(),
        limit = limit,
        pause = HOLDING_HOOK_LOOK_PAUSE,
    );
    std::fs::write(hook.as_path(), source.as_str()).expect("hook source");
    std::fs::set_permissions(hook.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("hook mode");
}

/// A failed push is recorded under the Git directory of the worktree that made the commit and shown to the commands of
///  that worktree,
/// and not to commands of another worktree of the repository,
/// which keep their own output;
/// the text names the branch.
#[test]
fn a_failed_push_is_shown_in_the_worktree_that_made_the_commit() {
    let setup: Setup = setup("push-failure-worktree");
    let linked: PathBuf = linked_worktree(&setup, "feature");
    let own: PathBuf = linked_git_dir(&setup, linked.as_path());
    // The linked worktree has a service of its own.
    setup.service.serve(&setup.fixture, own.as_path());
    refuse_pushes(setup.remote.as_path());
    let commit: String = commit_through_service_in(&setup, linked.as_path(), "second\n");
    wait_until_settled_in(own.as_path(), "refs/heads/feature", commit.as_str());
    assert_eq!(
        waiting_records_in(own.as_path()),
        1,
        "the refusal was recorded in the worktree's own Git directory"
    );
    assert_eq!(
        waiting_records(&setup),
        0,
        "nothing was recorded in the main worktree"
    );
    let elsewhere: Observed = run_wrapped(&setup.fixture, &setup.repo, &["status", "--short"]);
    assert_eq!(
        stderr_text(&elsewhere),
        "",
        "another worktree is not shown a commit it did not make"
    );
    assert_eq!(
        waiting_records_in(own.as_path()),
        1,
        "the other worktree left the record for its owner"
    );
    let owner: String = stderr_text(&run_wrapped(
        &setup.fixture,
        &linked,
        &["status", "--short"],
    ));
    assert!(
        owner.contains("branch feature") && owner.contains(REFUSAL),
        "{owner}"
    );
    assert_eq!(waiting_records_in(own.as_path()), 0, "shown once");
    remove_settled(&setup.fixture);
}

/// A push stopped at its deadline in the service names a remedy that reaches the service:
/// the variable of a terminal never does,
/// so the text gives the user manager's command and the restart,
/// and does not tell the person to set a variable.
#[test]
fn a_deadline_notice_names_a_remedy_that_reaches_the_service() {
    let setup: Setup = setup_with(
        "push-failure-deadline",
        &[("CLI_GIT_PUSH_DEADLINE_SECONDS", "1")],
    );
    let slow: PathBuf = setup.fixture.root.join("slow-receive-pack");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        slow.as_path(),
        b"#!/bin/sh\nsleep 30\nexec git-receive-pack \"$@\"\n",
    );
    git(
        &setup.fixture,
        &setup.repo,
        &[
            "config",
            "remote.origin.receivepack",
            slow.to_str().expect("UTF-8"),
        ],
    );
    let commit: String = commit_through_service(&setup, "second\n");
    wait_until_settled(&setup, commit.as_str());
    let text: String = stderr_text(&run_wrapped(
        &setup.fixture,
        &setup.repo,
        &["status", "--short"],
    ));
    assert!(
        text.contains("made no progress for 1 seconds and was stopped"),
        "{text}"
    );
    assert!(
        text.contains("set `CLI_GIT_PUSH_DEADLINE_SECONDS="),
        "the variable is named for the command that starts the service: {text}"
    );
    assert!(
        !text.contains("systemctl"),
        "no service manager command reaches a person: {text}"
    );
    assert!(
        text.contains(monochromatic_waits_logs_and_checksums::the_checked_message_values_and_the_commands_a_failure_gives::service_messages_what_a_failure_gives_a_person::STOP_THE_SERVICE_COMMAND),
        "{text}"
    );
    assert!(
        !text.contains("set CLI_GIT_PUSH_DEADLINE_SECONDS to allow longer"),
        "a variable of the terminal never reaches the service: {text}"
    );
    remove_settled(&setup.fixture);
}

/// A push work record for the branch of a linked worktree,
/// left pending under that worktree's own Git directory.
fn leave_pending_push(
    setup: &Setup,
    linked: &Path,
    own: &Path,
    branch: &str,
) -> String {
    // What: A commit on the linked branch that no remote-tracking reference has.
    // Why:  A pending push whose commit the remote already holds ends without a notice,
    //       so these controls need a commit that exists only on this computer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFile(join(linked, 'pending.txt'), 'pending\n'); git(linked, ['add', 'pending.txt']); git(linked, ['commit', '-m', 'pending']);
    // ```
    std::fs::write(linked.join("pending.txt"), "pending\n").expect("pending.txt");
    git(&setup.fixture, linked, &["add", "pending.txt"]);
    git(
        &setup.fixture,
        linked,
        &["commit", "--quiet", "--message=pending"],
    );
    let named = git(&setup.fixture, linked, &["rev-parse", "HEAD"]);
    let commit: String = String::from_utf8_lossy(&named.stdout).trim().to_string();
    let item: WorkItem = WorkItem {
        kind: WorkKind::Push,
        repository: linked.to_path_buf(),
        git_dir: own.to_path_buf(),
        branch_ref: format!("refs/heads/{branch}"),
        oid: commit.clone(),
        parent: String::new(),
        created: now_iso(),
        tries: 0,
        transport: false,
    };
    enqueue(work_directory(own).as_path(), &item).expect("the push is recorded");
    return commit;
}

/// A failure nobody has seen yet survives the removal of the worktree it belongs to:
/// the next command anywhere shows it,
/// so the person learns that the backup of that branch is missing.
#[test]
fn a_failed_push_of_a_branch_no_worktree_holds_is_shown_anywhere() {
    let setup: Setup = setup("push-failure-orphan");
    let linked: PathBuf = linked_worktree(&setup, "feature");
    let own: PathBuf = linked_git_dir(&setup, linked.as_path());
    setup.service.serve(&setup.fixture, own.as_path());
    refuse_pushes(setup.remote.as_path());
    let commit: String = commit_through_service_in(&setup, linked.as_path(), "second\n");
    wait_until_settled_in(own.as_path(), "refs/heads/feature", commit.as_str());
    let removed: Observed = run_wrapped(
        &setup.fixture,
        &setup.repo,
        &[
            "worktree",
            "remove",
            "--force",
            linked.to_str().expect("UTF-8"),
        ],
    );
    assert_eq!(removed.code, Some(0), "{}", stderr_text(&removed));
    let shown: String = stderr_text(&run_wrapped(
        &setup.fixture,
        &setup.repo,
        &["status", "--short"],
    ));
    assert!(
        shown.contains("branch feature") && shown.contains(REFUSAL),
        "{shown}"
    );
    let again: String = stderr_text(&run_wrapped(
        &setup.fixture,
        &setup.repo,
        &["status", "--short"],
    ));
    assert_eq!(again, "", "shown once");
    remove_settled(&setup.fixture);
}

/// A push the service had not run yet when its worktree was removed is not lost without a word:
/// the next command anywhere names the branch and the commit.
#[test]
fn a_push_pending_when_its_worktree_is_removed_is_reported() {
    let setup: Setup = setup("push-pending-removed");
    let linked: PathBuf = linked_worktree(&setup, "feature");
    let own: PathBuf = linked_git_dir(&setup, linked.as_path());
    let commit: String = leave_pending_push(&setup, linked.as_path(), own.as_path(), "feature");
    let removed: Observed = run_wrapped(
        &setup.fixture,
        &setup.repo,
        &["worktree", "remove", linked.to_str().expect("UTF-8")],
    );
    assert_eq!(removed.code, Some(0), "{}", stderr_text(&removed));
    assert!(!own.exists(), "the worktree is gone");
    let shown: String = stderr_text(&run_wrapped(
        &setup.fixture,
        &setup.repo,
        &["status", "--short"],
    ));
    assert!(
        shown.contains("branch feature")
            && shown.contains(&commit[..7])
            && shown.contains("removed"),
        "{shown}"
    );
    remove_settled(&setup.fixture);
}

/// The same for a worktree whose directory was deleted by hand and that `git worktree prune` then forgets.
#[test]
fn a_push_pending_when_its_worktree_is_pruned_is_reported() {
    let setup: Setup = setup("push-pending-pruned");
    let linked: PathBuf = linked_worktree(&setup, "feature");
    let own: PathBuf = linked_git_dir(&setup, linked.as_path());
    let commit: String = leave_pending_push(&setup, linked.as_path(), own.as_path(), "feature");
    std::fs::remove_dir_all(&linked).expect("the worktree directory is deleted by hand");
    let pruned: Observed = run_wrapped(&setup.fixture, &setup.repo, &["worktree", "prune"]);
    assert_eq!(pruned.code, Some(0), "{}", stderr_text(&pruned));
    assert!(!own.exists(), "the registration is gone");
    let shown: String = stderr_text(&run_wrapped(
        &setup.fixture,
        &setup.repo,
        &["status", "--short"],
    ));
    assert!(
        shown.contains("branch feature")
            && shown.contains(&commit[..7])
            && shown.contains("removed"),
        "{shown}"
    );
    remove_settled(&setup.fixture);
}

/// A record that cannot be saved before the removal is told on standard error before Git runs,
/// and the removal still happens.
#[test]
fn a_record_that_cannot_be_saved_before_a_removal_is_told_to_the_person() {
    let setup: Setup = setup("push-pending-unsaved");
    let linked: PathBuf = linked_worktree(&setup, "feature");
    let own: PathBuf = linked_git_dir(&setup, linked.as_path());
    leave_pending_push(&setup, linked.as_path(), own.as_path(), "feature");
    let common: PathBuf = setup.repo.join(".git");
    std::fs::create_dir_all(common.join("monochromatic-git-policy-cli"))
        .expect("the wrapper's directory");
    std::fs::write(
        common.join(SNAPSHOT_DIRECTORY),
        "a file where the directory belongs",
    )
    .expect("blocker");
    let removed: Observed = run_wrapped(
        &setup.fixture,
        &setup.repo,
        &["worktree", "remove", linked.to_str().expect("UTF-8")],
    );
    assert_eq!(
        removed.code,
        Some(0),
        "the removal the person asked for still happens: {}",
        stderr_text(&removed)
    );
    let said: String = stderr_text(&removed);
    assert!(
        said.contains("could not all be saved") && said.contains(own.to_string_lossy().as_ref()),
        "{said}"
    );
    remove_settled(&setup.fixture);
}

/// A record of a removed worktree that cannot be kept for the person is told on standard error by the next command,
/// and shown by the one after it once the cause is gone.
#[test]
fn a_record_of_a_removed_worktree_that_cannot_be_kept_is_told_and_shown_later() {
    let setup: Setup = setup("push-pending-unkept");
    let linked: PathBuf = linked_worktree(&setup, "feature");
    let own: PathBuf = linked_git_dir(&setup, linked.as_path());
    let commit: String = leave_pending_push(&setup, linked.as_path(), own.as_path(), "feature");
    let removed: Observed = run_wrapped(
        &setup.fixture,
        &setup.repo,
        &["worktree", "remove", linked.to_str().expect("UTF-8")],
    );
    assert_eq!(removed.code, Some(0), "{}", stderr_text(&removed));
    let blocker: PathBuf = setup.repo.join(".git").join(ORPHAN_NOTICE_DIRECTORY);
    std::fs::create_dir_all(blocker.parent().expect("parent")).expect("the wrapper's directory");
    std::fs::write(&blocker, "a file where the directory belongs").expect("blocker");
    let told: String = stderr_text(&run_wrapped(
        &setup.fixture,
        &setup.repo,
        &["status", "--short"],
    ));
    assert!(
        told.contains("had not finished when its worktree was removed, and noting that failed"),
        "{told}"
    );
    std::fs::remove_file(&blocker).expect("the cause is fixed");
    let shown: String = stderr_text(&run_wrapped(
        &setup.fixture,
        &setup.repo,
        &["status", "--short"],
    ));
    assert!(
        shown.contains("branch feature")
            && shown.contains(&commit[..7])
            && shown.contains("removed"),
        "{shown}"
    );
    remove_settled(&setup.fixture);
}

/// A removal Git refuses leaves the worktree and its work as they were:
/// nothing is reported for a worktree that still exists.
#[test]
fn a_refused_removal_reports_nothing_and_keeps_the_pending_push() {
    let setup: Setup = setup("push-pending-kept");
    // What: The fixture's service is stopped before any wrapped command runs.
    // Why:  A wrapped command starts a service for every worktree under the fixture root, and the linked worktree's
    //       first look claims the pending record, so the removal's own refusal would be measured against a service's work.
    stop_the_service(&setup.fixture);
    let linked: PathBuf = linked_worktree(&setup, "feature");
    let own: PathBuf = linked_git_dir(&setup, linked.as_path());
    leave_pending_push(&setup, linked.as_path(), own.as_path(), "feature");
    std::fs::write(linked.join("untracked.txt"), "not committed\n")
        .expect("an untracked file makes the removal refuse");
    let refused: Observed = run_wrapped(
        &setup.fixture,
        &setup.repo,
        &["worktree", "remove", linked.to_str().expect("UTF-8")],
    );
    assert_ne!(
        refused.code,
        Some(0),
        "Git refuses to remove a worktree with untracked files"
    );
    let shown: String = stderr_text(&run_wrapped(
        &setup.fixture,
        &setup.repo,
        &["status", "--short"],
    ));
    assert_eq!(shown, "", "the worktree still exists, so nothing was lost");
    assert!(
        own.join("monochromatic-git-policy-cli/work/pending")
            .read_dir()
            .expect("the work directory")
            .count()
            >= 1,
        "the pending push is still queued"
    );
    remove_settled(&setup.fixture);
}

/// What:
///  A commit made in a linked worktree through the service whose backup push is held at the remote
///  can still be removed unforced while the remote holds that push,
///  and the released push then reaches the branch's exact commit.
/// Why:
///  The service push must not run its Git children with the removable worktree as their working directory:
///  a process whose working directory is inside the worktree is a holder the removal guard rightly refuses,
///  and the Pi finish path removes the worktree right after committing (issue 7160).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// commitThroughService(linked); await hookHolds(); const removed = wrapped('worktree', 'remove', linked); expect(removed.code).toBe(0); unlink(gate); expect(remoteTip('feature')).toBe(commit);
/// ```
#[test]
fn a_held_service_push_lets_its_committed_worktree_be_removed() {
    verify_push_does_not_hold_the_checkout(setup("push-held-worktree-removal"));
}

/// An explicit empty global configuration must allow the same independent removal.
#[test]
fn a_null_global_config_does_not_hold_the_worktree_during_a_service_push() {
    verify_push_does_not_hold_the_checkout(setup_with(
        "push-held-null-global",
        &[(
            "GIT_CONFIG_GLOBAL",
            crate::support_program_names_and_time_bound::FIXTURE_GLOBAL_CONFIG,
        )],
    ));
}

/// Hold the server gate through removal and check the exact branch afterwards.
fn verify_push_does_not_hold_the_checkout(setup: Setup) {
    let linked: PathBuf = linked_worktree(&setup, "feature");
    let own: PathBuf = linked_git_dir(&setup, linked.as_path());
    setup.service.serve(&setup.fixture, own.as_path());
    let gate: PathBuf = setup.fixture.root.join("push-gate");
    let started: PathBuf = setup.fixture.root.join("push-started");
    let refs: PathBuf = setup.fixture.root.join("push-refs");
    std::fs::write(&gate, b"").expect("the gate holds the next push");
    hold_pushes_at_the_remote(
        setup.remote.as_path(),
        gate.as_path(),
        started.as_path(),
        refs.as_path(),
    );
    let commit: String = commit_through_service_in(&setup, linked.as_path(), "second\n");
    wait_until("the remote's hook took the backup push", &|| {
        return started.exists();
    });
    let taken: String =
        std::fs::read_to_string(&refs).expect("the hook recorded the refs it was asked to take");
    assert!(
        taken.lines().any(|line| {
            let mut fields = line.split_whitespace();
            let _old = fields.next();
            return fields.next() == Some(commit.as_str())
                && fields.next() == Some("refs/heads/feature");
        }),
        "the held push is the one for the committed branch and commit: {taken}"
    );
    assert!(
        gate.exists(),
        "the remote still holds the push before the removal"
    );
    let removed: Observed = run_wrapped(
        &setup.fixture,
        &setup.repo,
        &["worktree", "remove", linked.to_str().expect("UTF-8")],
    );
    let said: String = stderr_text(&removed);
    assert_eq!(
        removed.code,
        Some(0),
        "an unforced removal through the wrapper must succeed while the remote still holds the backup push: {said}"
    );
    assert!(!linked.exists(), "the worktree is removed: {said}");
    assert!(!own.exists(), "its registration is removed: {said}");
    assert!(
        gate.exists(),
        "the remote still held the push through the removal"
    );
    std::fs::remove_file(&gate).expect("the gate releases the push");
    wait_until(
        "the remote takes the released push at the branch's exact commit",
        &|| {
            let named = run_direct(
                &setup.fixture,
                setup.remote.as_path(),
                &["rev-parse", "--verify", "refs/heads/feature"],
            );
            return named.code == Some(0)
                && String::from_utf8_lossy(named.stdout.as_slice()).trim() == commit.as_str();
        },
    );
    let delivered = git(
        &setup.fixture,
        setup.remote.as_path(),
        &["rev-parse", "refs/heads/feature"],
    );
    assert_eq!(
        String::from_utf8_lossy(delivered.stdout.as_slice()).trim(),
        commit,
        "the remote's feature branch holds the released push's exact commit"
    );
    remove_settled(&setup.fixture);
}

/// Verify that a linked checkout's configuration still selects its own remote.
/// Its main checkout has the same remote name with a different URL.
fn push_using_worktree_configuration(
    fixture_name: &str,
    relative: bool,
) {
    let setup = setup(fixture_name);
    let linked = linked_worktree(&setup, "feature");
    let own = linked_git_dir(&setup, &linked);
    let destination = setup.fixture.root.join("linked-backup.git");
    git(
        &setup.fixture,
        &setup.fixture.root,
        &[
            "init",
            "--bare",
            "--quiet",
            destination.to_str().expect("UTF-8"),
        ],
    );
    git(
        &setup.fixture,
        &setup.repo,
        &["config", "extensions.worktreeConfig", "true"],
    );
    let address = if relative {
        "../linked-backup.git"
    } else {
        destination.to_str().expect("UTF-8")
    };
    git(
        &setup.fixture,
        &linked,
        &["config", "--worktree", "remote.origin.pushurl", address],
    );
    setup.service.serve(&setup.fixture, &own);
    let commit = commit_through_service_in(&setup, &linked, "linked only\n");
    wait_until_settled_in(&own, "refs/heads/feature", &commit);
    let actual = git(
        &setup.fixture,
        &destination,
        &["rev-parse", "refs/heads/feature"],
    );
    assert_eq!(
        String::from_utf8_lossy(&actual.stdout).trim(),
        commit,
        "the destination set in this worktree must receive its exact commit"
    );
    let other = run_direct(
        &setup.fixture,
        &setup.remote,
        &["show-ref", "--verify", "--quiet", "refs/heads/feature"],
    );
    assert_eq!(
        other.code,
        Some(1),
        "the main checkout's destination must not receive the worktree's ref"
    );
    remove_settled(&setup.fixture);
}

/// A worktree-specific address must win even when the transfer starts outside the checkout.
#[test]
fn a_service_push_uses_the_linked_worktrees_own_remote() {
    push_using_worktree_configuration("linked-push-url", false);
}

/// An address relative to the linked worktree still means the same repository.
#[test]
fn a_service_push_keeps_a_relative_address_relative_to_its_worktree() {
    push_using_worktree_configuration("relative-linked-push-url", true);
}

/// The same service and the same upload gate for both changes to a checkout.
fn hold_the_linked_upload(setup: &Setup) -> (PathBuf, PathBuf, PathBuf, PathBuf) {
    git(
        &setup.fixture,
        &setup.repo,
        &["config", "lfs.url", "http://127.0.0.1:9/never-contacted"],
    );
    super::support::decline_in_process_lfs_scan(&setup.fixture, &setup.repo);
    let linked = linked_worktree(setup, "feature");
    let own = linked_git_dir(setup, &linked);
    setup.service.serve(&setup.fixture, &own);

    // Use the same bounded local gate as the pre-receive test.
    // This time only the LFS stand-in has it and no request reaches the network.
    let gate = setup.fixture.root.join("upload-held");
    let started = setup.fixture.root.join("upload-started");
    let helper = setup.fixture.root.join("helper");
    std::fs::write(&gate, b"").expect("hold the upload");
    hold_pushes_at_the_remote(&helper, &gate, &started, &helper.join("nothing-on-stdin"));
    let programs = setup.fixture.root.join("bin");
    std::fs::create_dir_all(&programs).expect("helper folder");
    std::fs::hard_link(helper.join("hooks/pre-receive"), programs.join("git-lfs"))
        .expect("the gate is the LFS helper");
    return (linked, own, gate, started);
}

/// Hold the upload that must precede the Git push,
/// remove the checkout,
/// and require the same remote to receive the original object after the gate opens.
#[test]
fn the_service_push_survives_removal_while_the_lfs_upload_is_still_held() {
    let setup = setup("remove-during-lfs");
    let (linked, own, gate, started) = hold_the_linked_upload(&setup);
    let commit = commit_through_service_in(&setup, &linked, "second\n");
    wait_until("the LFS upload started", &|| return started.exists());
    let removed = run_wrapped(
        &setup.fixture,
        &setup.repo,
        &["worktree", "remove", linked.to_str().expect("UTF-8")],
    );
    std::fs::remove_file(&gate).expect("release the LFS helper");
    assert_eq!(removed.code, Some(0), "{}", stderr_text(&removed));
    assert!(!linked.exists() && !own.exists());
    wait_until(
        "Git delivered the same object after the LFS helper exited",
        &|| {
            let seen = run_direct(
                &setup.fixture,
                &setup.remote,
                &["rev-parse", "--verify", "refs/heads/feature"],
            );
            return seen.code == Some(0)
                && String::from_utf8_lossy(&seen.stdout).trim() == commit.as_str();
        },
    );
    remove_settled(&setup.fixture);
}

/// What:
///  A held service push survives the next command and the sweep without being called lost,
///  then arrives,
///  its service ends by itself,
///  and no file of the removed worktree's service or its snapshot stays behind.
/// Why:
///  A snapshot's claimed push is a push in flight only while the process the claim names runs:
///  the next command must not settle it as lost,
///  and the sweep must not end the service that runs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// removeWorktree(); nextCommand(); sweep(); releaseUpload(); expect(remoteTip).toBe(commit); await serviceEnd(); expect(filesLeft()).toEqual([]);
/// ```
/// What:
///  Runs `service stop-units-of-removed-worktrees` in the fixture
///  with the state folder the fixture's own service journal is in.
/// Why:
///  the fixture starts its service with `--journal` under `<fixture>/state`,
///  while the hermetic environment sets HOME to `<fixture>/home` and no XDG_STATE_HOME,
///  so a sweep without it looks in `<fixture>/home/.local/state`
///  and never sees the journal under `<fixture>/state`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runTheFixtureSweep(setup) // wrapped git with XDG_STATE_HOME=<fixture>/state
/// ```
fn run_the_fixture_sweep(setup: &Setup) -> Observed {
    let mut command: std::process::Command = wrapped(&setup.fixture);
    command
        .current_dir(&setup.repo)
        .env("XDG_STATE_HOME", setup.fixture.root.join("state"))
        .args([
            "monochromatic-git-policy-cli",
            "service",
            "stop-units-of-removed-worktrees",
        ]);
    return observe(&mut command, b"");
}

/// What a journal folder and every entry in it look like right now to the sweep:
/// each entry's age,
/// the folder's age,
/// and for each finished record its text,
/// the reading it carries and whether a client of it may still read it.
/// Why:
///  a sweep that keeps a journal names no record in its output,
/// so a red control prints this beside what the sweep itself said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// describeJournal(journal) // 'folder … | 7.done age=… kept=… stamp=… text=…'
/// ```
fn describe_journal(journal: &Path) -> String {
    use git_policy_cli::the_background_commit_helper::landing_commits::service_journal_file_names::DONE_EXTENSION;
    use git_policy_cli::the_background_commit_helper::landing_commits::service_journal_record_age::{
        a_client_may_still_read,
        a_client_may_still_read_finished_batch,
        modified_time_of,
        stamp_of,
    };
    use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
    let now: ClaimTime = ClaimTime::read();
    let age_of = |path: &Path| -> String {
        return match modified_time_of(path) {
            Ok(time) => format!("{:?}", time.elapsed()),
            Err(error) => format!("unreadable: {error}"),
        };
    };
    let mut parts: Vec<String> = vec![format!(
        "folder age={} kept={}",
        age_of(journal),
        a_client_may_still_read(None, modified_time_of(journal), &now)
    )];
    if let Ok(entries) = std::fs::read_dir(journal) {
        for entry in entries.flatten() {
            let path: PathBuf = entry.path();
            let name: String = entry.file_name().to_string_lossy().into_owned();
            let kind: &str = match entry.file_type() {
                Ok(kind) if kind.is_dir() => "dir",
                Ok(_) => "file",
                Err(_) => "unknown",
            };
            if path
                .extension()
                .and_then(|extension| return extension.to_str())
                == Some(DONE_EXTENSION)
            {
                let text: String = std::fs::read_to_string(path.as_path())
                    .unwrap_or_else(|error| format!("<unreadable: {error}>"));
                parts.push(format!(
                    "{name} ({kind}) age={} kept={} stamp={:?} text={text:?}",
                    age_of(path.as_path()),
                    a_client_may_still_read_finished_batch(path.as_path(), &now),
                    stamp_of(text.as_str())
                ));
            } else {
                let inner: Vec<String> = std::fs::read_dir(path.as_path())
                    .map(|listed| {
                        return listed
                            .flatten()
                            .map(|found| {
                                return found.file_name().to_string_lossy().into_owned();
                            })
                            .collect();
                    })
                    .unwrap_or_default();
                parts.push(format!(
                    "{name} ({kind}) age={} inner={inner:?}",
                    age_of(path.as_path())
                ));
            }
        }
    }
    return parts.join(" | ");
}

#[test]
fn a_held_service_push_passes_the_next_command_and_the_sweep_and_leaves_nothing_behind() {
    let setup = setup("remove-during-lfs-next-sweep");
    let (linked, own, gate, started) = hold_the_linked_upload(&setup);
    let instance: String = instance_of(own.as_path());
    let journal: PathBuf = journal_of_a_worktree(&setup.fixture, own.as_path());
    let commit = commit_through_service_in(&setup, &linked, "second\n");
    wait_until("the LFS upload started", &|| return started.exists());
    let removed = run_wrapped(
        &setup.fixture,
        &setup.repo,
        &["worktree", "remove", linked.to_str().expect("UTF-8")],
    );
    let removed_said: String = stderr_text(&removed);
    assert_eq!(removed.code, Some(0), "{removed_said}");
    assert!(!linked.exists() && !own.exists());
    let snapshot: PathBuf = setup
        .repo
        .join(".git")
        .join(SNAPSHOT_DIRECTORY)
        .join(instance.as_str());
    let next = run_wrapped(&setup.fixture, &setup.repo, &["status", "--short"]);
    let next_said: String = stderr_text(&next);
    assert_eq!(next.code, Some(0), "{next_said}");
    assert!(
        !next_said.contains("may exist only") && !next_said.contains("had not finished"),
        "the next command must not call the live push lost: {next_said}"
    );
    assert!(
        snapshot.exists(),
        "the snapshot stays while the claim's process lives"
    );
    let swept = run_the_fixture_sweep(&setup);
    let swept_said: String = stderr_text(&swept);
    assert_eq!(swept.code, Some(0), "{swept_said}");
    let socket: PathBuf = socket_path(&setup.service.runtime, instance.as_str());
    assert!(
        socket.exists(),
        "the sweep left the service still serving its live push: {swept_said}"
    );
    assert!(
        note_path(&setup.service.runtime, instance.as_str()).exists(),
        "the sweep left the live service's note: {swept_said}"
    );
    std::fs::remove_file(&gate).expect("release the LFS helper");
    wait_until(
        "Git delivered the same object after the LFS helper exited",
        &|| {
            let seen = run_direct(
                &setup.fixture,
                &setup.remote,
                &["rev-parse", "--verify", "refs/heads/feature"],
            );
            return seen.code == Some(0)
                && String::from_utf8_lossy(&seen.stdout).trim() == commit.as_str();
        },
    );
    let ended = wait_for_the_service_to_end(&setup.fixture, own.as_path(), Duration::from_secs(90));
    assert!(
        matches!(ended, ServiceEnd::Ended(_)),
        "the service of the removed worktree ended by itself once the push arrived"
    );
    assert!(
        !snapshot.exists(),
        "the snapshot goes once the push arrived"
    );
    assert!(
        journal.exists(),
        "the journal stays until its last record is older than A_FINISHED_RECORD_IS_READ: {}",
        journal.display()
    );
    // The command after the push is read before the journal is aged:
    //  a wrapped command may write into the state folders it walks,
    //  and a write after the aging would make the journal young again
    //  whatever its records say.
    let after = run_wrapped(&setup.fixture, &setup.repo, &["status", "--short"]);
    let after_said: String = stderr_text(&after);
    assert_eq!(after.code, Some(0), "{after_said}");
    assert!(
        !after_said.contains("may exist only") && !after_said.contains("had not finished"),
        "the arrived push is not called lost by the command after it: {after_said}"
    );
    // Every entry of the journal and the folder itself are aged past the longest a client may read a finished record:
    //  the modification times, and the stamp a finished record carries,
    //  because the sweep judges a finished record by its stamp first
    //  (`service_journal_record_age.rs`, `a_client_may_still_read_finished_batch`).
    //  The binary target cannot reach the library controls' `age_a_journal` (`#[cfg(test)]` there),
    //  and that helper ages only times, which is enough for the planted records of those controls
    //  and not for the stamped records a real service writes,
    //  so both ages are set here, on the fixture's own files,
    //  as `binary_service_finished_record_retention_tests.rs` ages the records it plants.
    let aged_to: std::time::SystemTime = std::time::SystemTime::now()
        - monochromatic_waits_logs_and_checksums::how_long_the_program_waits_for_git_steps::longest_waits::A_FINISHED_RECORD_IS_READ
        - Duration::from_secs(1);
    // A boot that is not this boot's, as the retention controls plant.
    let an_earlier_boot: &str = "0000000000000000000000000000000b";
    let written_long_ago: git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime =
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime::read()
            .in_boot(an_earlier_boot)
            .rewound(
                monochromatic_waits_logs_and_checksums::how_long_the_program_waits_for_git_steps::longest_waits::A_FINISHED_RECORD_IS_READ
                    + Duration::from_secs(60),
            );
    for entry in std::fs::read_dir(journal.as_path())
        .expect("the journal reads")
        .flatten()
    {
        let path: PathBuf = entry.path();
        let is_finished: bool = path
            .extension()
            .and_then(|extension| return extension.to_str())
            == Some(git_policy_cli::the_background_commit_helper::landing_commits::service_journal_file_names::DONE_EXTENSION);
        if is_finished {
            let text: String =
                std::fs::read_to_string(path.as_path()).expect("a finished record reads");
            let stamp_key: String = format!(
                "{}=",
                git_policy_cli::the_background_commit_helper::landing_commits::service_journal_record_age::STAMP_KEY
            );
            if git_policy_cli::the_background_commit_helper::landing_commits::service_journal_record_age::stamp_of(text.as_str()).is_some() {
                let kept_lines: Vec<&str> = text
                    .lines()
                    .filter(|line| return !line.starts_with(stamp_key.as_str()))
                    .collect();
                std::fs::write(
                    path.as_path(),
                    format!(
                        "{}\n{}",
                        kept_lines.join("\n"),
                        git_policy_cli::the_background_commit_helper::landing_commits::service_journal_record_age::stamp_line(&written_long_ago)
                    ),
                )
                .expect("the finished record's stamp is aged");
            }
        }
        std::fs::File::open(path.as_path())
            .expect("a journal entry to age")
            .set_modified(aged_to)
            .expect("the journal entry's time is aged");
    }
    std::fs::File::open(journal.as_path())
        .expect("the journal folder to age")
        .set_modified(aged_to)
        .expect("the journal folder's time is aged");
    // The record an earlier release left of the unit texts for this instance,
    //  at the folder and under the ending that release wrote it:
    //  the paths are spelled out here because only this release's sweep removes them.
    let unit_record: PathBuf = setup
        .service
        .runtime
        .join("systemd/user")
        .join(SOCKET_DIRECTORY)
        .join(format!("{instance}.units-the-manager-read"));
    std::fs::create_dir_all(unit_record.parent().expect("unit notes folder"))
        .expect("unit notes folder");
    std::fs::write(unit_record.as_path(), b"the unit text record").expect("unit text record");
    let process_note: PathBuf = socket
        .parent()
        .unwrap_or(setup.service.runtime.as_path())
        .join(format!("{instance}.pid"));
    let before_cleared: String = describe_journal(journal.as_path());
    let pre_cleared: String = format!(
        "socket={} note={} pid-note={} unit-record={}",
        socket.exists(),
        note_path(&setup.service.runtime, instance.as_str()).exists(),
        process_note.exists(),
        unit_record.exists()
    );
    let cleared = run_the_fixture_sweep(&setup);
    let cleared_said: String = stderr_text(&cleared);
    assert_eq!(cleared.code, Some(0), "{cleared_said}");
    let cleared_stdout: String = String::from_utf8_lossy(cleared.stdout.as_slice()).into_owned();
    let after_cleared: String = describe_journal(journal.as_path());
    let journal_entries: Vec<String> = std::fs::read_dir(journal.as_path())
        .map(|entries| {
            return entries
                .flatten()
                .map(|entry| return entry.file_name().to_string_lossy().into_owned())
                .collect();
        })
        .unwrap_or_default();
    let kept_work: String =
        git_policy_cli::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_files_of_a_stopped_instance::work_a_person_may_want(
            journal.ancestors().nth(3),
            instance.as_str(),
        )
        .map_or_else(
            || return String::from("nothing a person may want"),
            |kept| return format!("{} ({})", kept.entry, kept.reason),
        );
    let journal_says: String = format!(
        "holds {:?}; kept as work: {kept_work}; before sweeping: {before_cleared} [{pre_cleared}]; sweep stdout={cleared_stdout:?} stderr={cleared_said:?}; after sweeping: {after_cleared}",
        journal_entries
    );
    for (what, path) in [
        ("socket", socket),
        (
            "worktree note",
            note_path(&setup.service.runtime, instance.as_str()),
        ),
        ("process note", process_note),
        ("journal", journal),
        ("unit record", unit_record),
    ] {
        assert!(
            !path.exists(),
            "the {what} of the removed worktree is gone: {} ({journal_says})",
            path.display()
        );
    }
    assert!(!snapshot.exists(), "the snapshot is gone");
    remove_settled(&setup.fixture);
}

/// A repository can keep its own relative receiver command even for an absolute remote.
/// Starting in a different directory must never select a different program.
#[test]
fn an_absolute_remote_can_need_the_checkout_for_its_receive_program() {
    let setup = setup("relative-receive-program");
    let linked = linked_worktree(&setup, "feature");
    let own = linked_git_dir(&setup, &linked);
    let root = git(&setup.fixture, &linked, &["--exec-path"]);
    let executable =
        PathBuf::from(String::from_utf8_lossy(&root.stdout).trim()).join("git-receive-pack");
    std::os::unix::fs::symlink(executable, linked.join("git-receive-pack"))
        .expect("receiver in this checkout only");
    git(
        &setup.fixture,
        &linked,
        &["config", "remote.origin.receivepack", "./git-receive-pack"],
    );
    setup.service.serve(&setup.fixture, &own);
    let commit = commit_through_service_in(&setup, &linked, "relative receiver\n");
    wait_until_settled_in(&own, "refs/heads/feature", &commit);
    let result = run_direct(
        &setup.fixture,
        &setup.remote,
        &["rev-parse", "--verify", "refs/heads/feature"],
    );
    assert_eq!(
        result.code,
        Some(0),
        "the configured receiver must be found"
    );
    assert_eq!(String::from_utf8_lossy(&result.stdout).trim(), commit);
    remove_settled(&setup.fixture);
}

/// A live switch in the main checkout must not retarget a transfer chosen for the linked checkout.
/// The conditional include starts inactive in both checkouts.
#[test]
fn a_branch_switch_in_the_main_tree_cannot_redirect_a_linked_transfer() {
    let setup = setup("main-switch-during-upload");
    let alternate = setup.fixture.root.join("alternate.git");
    git(
        &setup.fixture,
        &setup.fixture.root,
        &["init", "--bare", "--quiet", "alternate.git"],
    );
    let include = setup.fixture.root.join("other-settings");
    git(
        &setup.fixture,
        &setup.repo,
        &[
            "config",
            "--file",
            include.to_str().expect("UTF-8"),
            "remote.origin.pushurl",
            alternate.to_str().expect("UTF-8"),
        ],
    );
    git(
        &setup.fixture,
        &setup.repo,
        &[
            "config",
            "includeIf.onbranch:other.path",
            include.to_str().expect("UTF-8"),
        ],
    );
    let (linked, own, gate, started) = hold_the_linked_upload(&setup);
    let commit = commit_through_service_in(&setup, &linked, "branch switch\n");
    wait_until("LFS is holding the push before Git starts", &|| {
        return started.exists();
    });
    git(
        &setup.fixture,
        &setup.repo,
        &["switch", "--quiet", "--create", "other"],
    );
    std::fs::remove_file(&gate).expect("release the held upload");
    wait_until_settled_in(&own, "refs/heads/feature", &commit);
    let wrong = run_direct(
        &setup.fixture,
        &alternate,
        &["show-ref", "--quiet", "--verify", "refs/heads/feature"],
    );
    assert_eq!(
        wrong.code,
        Some(1),
        "the main branch's other destination got a linked push"
    );
    let delivered = git(
        &setup.fixture,
        &setup.remote,
        &["rev-parse", "refs/heads/feature"],
    );
    assert_eq!(String::from_utf8_lossy(&delivered.stdout).trim(), commit);
    remove_settled(&setup.fixture);
}

/// The upload helper records its effective checkout before touching the marker.
fn held_upload_root(started: &Path) -> PathBuf {
    wait_until("the LFS helper recorded its worktree", &|| {
        return started.exists();
    });
    return PathBuf::from(
        std::fs::read_to_string(started.with_extension("root")).expect("helper worktree"),
    );
}

/// The effective upload file must remain the linked checkout's even when another
/// checkout changes between the wrapper choosing a remote and Git LFS reading it.
#[test]
fn a_main_checkout_edit_cannot_redirect_a_linked_lfs_upload() {
    let setup = setup("changing-lfs-settings");
    let (linked, own, gate, started) = hold_the_linked_upload(&setup);
    let original = b"[lfs]\npushurl = https://one.invalid/linked\n";
    let file = setup.repo.join(".lfsconfig");
    std::fs::write(&file, original).expect("main settings");
    std::fs::write(linked.join(".lfsconfig"), original).expect("same linked settings");
    let commit = commit_through_service_in(&setup, &linked, "stable LFS settings\n");
    let root = held_upload_root(&started);
    std::fs::write(&file, b"[lfs]\npushurl = https://other.invalid/main\n")
        .expect("change main settings");
    let during = std::fs::read(root.join(".lfsconfig"));
    std::fs::remove_file(&gate).expect("release the held upload");
    wait_until_settled_in(&own, "refs/heads/feature", &commit);
    assert_eq!(during.expect("settings for the held upload"), original);
    assert_ne!(root, linked, "a stable endpoint can let the checkout go");
    assert!(
        !root.exists(),
        "the private upload files must go away with the child"
    );
    remove_settled(&setup.fixture);
}

/// With no working file Git LFS can read an index entry or a committed file.
/// A different worktree has its own index and can be on another commit.
#[test]
fn a_linked_lfs_file_only_in_the_index_keeps_the_checkout() {
    let setup = setup("index-only-lfs-settings");
    let (linked, own, gate, started) = hold_the_linked_upload(&setup);
    let file = linked.join(".lfsconfig");
    std::fs::write(&file, b"[lfs]\npushurl = https://index.invalid/linked\n")
        .expect("index settings");
    git(&setup.fixture, &linked, &["add", "--", ".lfsconfig"]);
    std::fs::remove_file(&file).expect("leave only the staged settings");
    let commit = commit_through_service_in(&setup, &linked, "staged LFS settings\n");
    let root = held_upload_root(&started);
    std::fs::remove_file(&gate).expect("release the held upload");
    wait_until_settled_in(&own, "refs/heads/feature", &commit);
    assert_eq!(
        root, linked,
        "the staged file belongs to the linked worktree"
    );
    remove_settled(&setup.fixture);
}
