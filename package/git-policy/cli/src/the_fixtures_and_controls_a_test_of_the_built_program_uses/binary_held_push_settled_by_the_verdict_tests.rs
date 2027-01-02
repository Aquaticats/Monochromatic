//! What:
//!  A landed commit whose command died before it settled the push record it holds,
//!  and what the branch's backup does about it.
//! Why:
//!  The service holds a landed commit's push before it answers,
//! and the command that landed the commit is the one that promotes or forgets that record.
//! A command that stops first leaves a record nothing in the process table will settle,
//! so the branch's backup waits on a command that cannot answer,
//! and every command said the push was held without naming what would ever make it
//! (`doc/handover/questions-for-the-owner.md`,
//! "A commit whose command died before its checks ran now stays local").
//! Both halves are checked here against real Git,
//! a real bare remote and a real service:
//! a record whose own words say the checks passed is released and pushed,
//! a record whose words say they were refused stays local and is named,
//! and a record with no verdict names the command that ended and the push that sends the commit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! killTheWrapperAfterItsVerdict(); const said = await status(); expect(said).toContain('is queued for its push'); await untilOnRemote();
//! ```

use super::commit::remove_settled;
/// The harness's own reading of the bound one command's line states.
use super::support_observation_bound::line_bound_of;
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::{
    Fixture,
    FixtureService,
};
use crate::support_fixture_service_start::{
    start_fixture_service,
    start_the_service,
    stop_the_service,
};
use crate::support_observation::Observed;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_wrapped,
};
use git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::record_verdict;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    DONE,
    HELD,
    PENDING,
    state_directory,
};
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::{
    Verdict,
    holding_in,
};
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use git_policy_cli::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_queued_push_notices::PUSH_QUEUED_AFTER;
use std::ffi::OsStr;
use std::path::PathBuf;
use std::process::{
    Command,
    Output,
};
use std::time::{
    Duration,
    Instant,
};

/// The longest a control waits for anything,
/// far beyond what a healthy run needs.
const PATIENCE: Duration = Duration::from_secs(60);

/// The fault point after the service answered and before the wrapper's gate ran,
/// which leaves a landed commit whose checks nothing ever ran.
const AFTER_ANSWER: &str = "after-answer";

/// A repository with one tracked file,
/// a bare remote that has the branch,
/// and a service the commits go through.
struct Setup {
    fixture: Fixture,
    repo: PathBuf,
    remote: PathBuf,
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
    let service: FixtureService = start_fixture_service(&fixture);
    service.serve(&fixture, repo.join(".git").as_path());
    return Setup {
        fixture,
        repo,
        remote,
        service,
    };
}

fn git_dir(setup: &Setup) -> PathBuf {
    return setup.repo.join(".git");
}

/// The held records this worktree holds,
/// as the queue names them.
fn held_push_records(setup: &Setup) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(state_directory(
        work_directory(git_dir(setup).as_path()).as_path(),
        HELD,
    ))
    .map(|listing| {
        return listing
            .flatten()
            .map(|entry| {
                return entry.file_name().to_string_lossy().into_owned();
            })
            .collect();
    })
    .unwrap_or_default();
    names.retain(|name| {
        return name.starts_with("push-");
    });
    names.sort();
    return names;
}

/// The records waiting for the service,
/// as the queue names them.
fn pending_push_records(setup: &Setup) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(state_directory(
        work_directory(git_dir(setup).as_path()).as_path(),
        PENDING,
    ))
    .map(|listing| {
        return listing
            .flatten()
            .map(|entry| {
                return entry.file_name().to_string_lossy().into_owned();
            })
            .collect();
    })
    .unwrap_or_default();
    names.retain(|name| {
        return name.starts_with("push-");
    });
    names.sort();
    return names;
}

/// Whether the bare remote holds `commit`.
/// The question is asked of real Git and a "no" is an answer,
/// not a failure of the command.
fn remote_has(
    setup: &Setup,
    commit: &str,
) -> bool {
    let mut asking: Command = crate::support_native_git_command::direct(&setup.fixture);
    asking.current_dir(setup.remote.as_path()).args([
        "cat-file",
        "-e",
        format!("{commit}^{{commit}}").as_str(),
    ]);
    // The bound is the one the command's own line states (`NATIVE_GIT_BOUND_SECONDS`, the supervisor's shared
    //  backstop), read by the harness's own reader of that line, so this wait ends the query where the line does.
    let within: Duration = line_bound_of(&asking).kept;
    let asked: Output = output_of_within_bound(&mut asking, within).expect("real Git answers");
    return asked.status.success();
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

fn stderr_of(observed: &Observed) -> String {
    return String::from_utf8_lossy(observed.stderr.as_slice()).into_owned();
}

/// What:
///  Stops the fixture's service and starts it again,
/// so its look at the start settles the records the command left before this test looks.
/// Why:
///  The running service may already have taken a cleared record,
/// and the restarted service looks on purpose whether or not it did.
fn let_the_service_look_first(setup: &Setup) {
    stop_the_service(&setup.fixture);
    start_the_service(&setup.fixture, git_dir(setup).as_path());
}

/// The text of the push record of `commit` once the service settled it in done,
/// or the empty text while it is not there yet.
fn settled_push_record(
    setup: &Setup,
    commit: &str,
) -> String {
    let done: PathBuf = state_directory(work_directory(git_dir(setup).as_path()).as_path(), DONE);
    let Ok(listing) = std::fs::read_dir(done) else {
        return String::new();
    };
    let prefix: String = format!("push-{commit}-");
    for entry in listing.flatten() {
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with(prefix.as_str()) {
            if let Ok(text) = std::fs::read_to_string(entry.path()) {
                return text;
            }
        }
    }
    return String::new();
}

/// What:
///  Commits `content` to `a.txt` and ends the wrapper at the instant `fault` names,
/// so the commit is on the branch and its push record is where the command left it.
/// Why:
///   A fault point is the only way to stand inside a window of the command that lasts microseconds;
/// it is inert unless the variable names it,
/// so no command of a person reaches it.
fn commit_and_die_at(
    setup: &Setup,
    content: &str,
    fault: &str,
) -> String {
    std::fs::write(setup.repo.join("a.txt"), content).expect("edit");
    let mut command: Command = super::commit::wrapped_commit(
        &setup.fixture,
        setup.repo.as_path(),
        &["commit", "--quiet", "-m", content.trim(), "--", "a.txt"],
    );
    command.env("XDG_RUNTIME_DIR", &setup.service.runtime);
    command.env(
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::FAULT_VARIABLE,
        fault,
    );
    // The bound is the one the command's own line states (`COMMIT_BOUND_SECONDS`, through `wrapped_commit`), read by the
    //  harness's own reader of that line, so this wait ends the commit where its line's `timeout` does.
    let within: Duration = line_bound_of(&command).kept;
    let output: Output =
        output_of_within_bound(&mut command, within).expect("the wrapped commit runs");
    assert!(
        !output.status.success(),
        "the wrapper was killed at the fault point: {:?}",
        output.status
    );
    let named = git(&setup.fixture, &setup.repo, &["rev-parse", "HEAD"]);
    return String::from_utf8_lossy(&named.stdout).trim().to_string();
}

/// What:
///  The command that releases an old held push says it once,
/// although the record is old enough for the look at queued pushes to name it too.
/// Why:
///   The released record keeps the time it was held at,
/// and both looks run in one command.
/// The runtime directory is a plain file,
/// so no service takes the record between the two looks,
/// and the service is stopped before the pass is written,
/// because a running one would release a passed record as soon as it looked.
#[test]
fn a_released_push_is_named_once_by_the_command_that_releases_it() {
    let setup: Setup = setup("held-by-verdict-pass-said-once");
    let _commit: String = commit_and_die_at(&setup, "one\n", AFTER_ANSWER);
    stop_the_service(&setup.fixture);
    let work_dir: PathBuf = work_directory(git_dir(&setup).as_path());
    let record_name: String = held_push_records(&setup)[0].clone();
    let record_path: PathBuf = state_directory(work_dir.as_path(), HELD).join(record_name.as_str());
    let record: String =
        std::fs::read_to_string(record_path.as_path()).expect("the record is readable");
    let written: bool = record_verdict(
        work_dir.as_path(),
        record_name.as_str(),
        holding_in(record.as_str()).holder.as_str(),
        Verdict::Passed,
        "",
    );
    assert!(
        written,
        "the passed verdict is written as the killed command would have written it"
    );
    std::fs::File::options()
        .write(true)
        .open(record_path.as_path())
        .expect("the record opens")
        .set_modified(std::time::SystemTime::now() - PUSH_QUEUED_AFTER * 2)
        .expect("the record is aged");
    let no_runtime: PathBuf = setup.fixture.root.join("not-a-directory");
    std::fs::write(no_runtime.as_path(), "").expect("a file where a directory would be");
    let mut command: Command = super::support::bounded_for(
        &setup.fixture,
        setup.fixture.root.join("bin/git").as_path(),
        super::support::wrapper_first_path(&setup.fixture).as_os_str(),
        super::commit::COMMIT_BOUND_SECONDS,
    );
    command
        .current_dir(setup.repo.as_path())
        .args(["status", "--short"])
        .env("XDG_RUNTIME_DIR", no_runtime.as_path());
    let within: Duration = line_bound_of(&command).kept;
    let output: Output = output_of_within_bound(&mut command, within).expect("the status runs");
    let text: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(
        text.matches("is queued for its push").count(),
        1,
        "one line for one record: {text}"
    );
    assert!(
        text.contains("this command released it"),
        "and it is the release's own: {text}"
    );
    assert!(
        held_push_records(&setup).is_empty(),
        "the record left the held state: {text}"
    );
    assert_eq!(
        pending_push_records(&setup).len(),
        1,
        "the command made the record runnable: {text}"
    );
    remove_settled(&setup.fixture);
}

/// What:
///  A landed commit whose command recorded the gate's pass and then died is backed up once the service or the next command looks.
/// Why:
///   The checks cleared the commit,
/// so the hold may end,
/// and the words the record keeps are the only statement left that they did:
/// the service releases it on its own look,
/// and the next command agrees with Git once the commit is on the remote.
#[test]
fn a_commit_whose_command_left_a_pass_is_backed_up_by_the_next_command() {
    let setup: Setup = setup("held-by-verdict-pass");
    let commit: String = commit_and_die_at(
        &setup,
        "one\n",
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::AFTER_THE_VERDICT,
    );
    let_the_service_look_first(&setup);
    wait_until("the service pushed the cleared commit", &|| {
        return remote_has(&setup, commit.as_str());
    });
    wait_until(
        "the pushed record settled with the gate's passed verdict",
        &|| {
            return settled_push_record(&setup, commit.as_str()).contains("\"verdict\":\"passed\"");
        },
    );
    assert!(
        held_push_records(&setup).is_empty(),
        "the record left the held state"
    );
    assert!(
        pending_push_records(&setup).is_empty(),
        "and left the queue"
    );
    // Every later command agrees with Git, and `git status` shows nothing left to push.
    let after: Observed = run_wrapped(&setup.fixture, setup.repo.as_path(), &["status", "--short"]);
    assert_eq!(after.code, Some(0), "{}", stderr_of(&after));
    assert!(
        !stderr_of(&after).contains(commit.as_str()),
        "the commit on the remote is not said to be held: {}",
        stderr_of(&after)
    );
    let status: String = String::from_utf8_lossy(
        &git(
            &setup.fixture,
            &setup.repo,
            &["status", "--porcelain=v1", "--branch"],
        )
        .stdout,
    )
    .into_owned();
    assert_eq!(
        status.trim_end(),
        "## main...origin/main",
        "Git shows nothing left to push"
    );
    remove_settled(&setup.fixture);
}

/// The configuration that makes the commit-time policy refuse content it would only warn about.
const STRICT_FINAL_NEWLINE: &str = "{ \"policies\": { \"final-newline\": \"error\" } }\n";

/// What:
///  A landed commit whose command recorded the gate's refusal and then died stays local,
/// and every command names what holds it.
/// Why:
///   A commit a policy blocked stays local,
/// so the record must never become runnable;
/// the verdict the next push of the branch stops
///  before is written from the words the record kept,
/// and the commit never reaches the remote.
#[test]
fn a_commit_whose_command_left_a_refusal_stays_local_and_is_named() {
    let setup: Setup = setup("held-by-verdict-refusal");
    std::fs::write(
        setup.repo.join("monochromatic-git-policy-cli.config.jsonc"),
        STRICT_FINAL_NEWLINE,
    )
    .expect("the configuration");
    git(
        &setup.fixture,
        &setup.repo,
        &["add", "monochromatic-git-policy-cli.config.jsonc"],
    );
    git(
        &setup.fixture,
        &setup.repo,
        &["commit", "--quiet", "--message=the strict configuration"],
    );
    // Two commits a person's own Git made, so neither went through a gate: the second carries content the strict policy refuses, and
    //  the amend below keeps that content while changing only `a.txt`, so the pre-commit pass sees nothing to refuse.
    std::fs::write(setup.repo.join("a.txt"), "before\n").expect("a");
    git(
        &setup.fixture,
        &setup.repo,
        &["commit", "--quiet", "--message=before", "a.txt"],
    );
    std::fs::write(setup.repo.join("bad.txt"), "no final newline").expect("bad.txt");
    git(&setup.fixture, &setup.repo, &["add", "bad.txt"]);
    git(
        &setup.fixture,
        &setup.repo,
        &["commit", "--quiet", "--message=refused content"],
    );
    // The amend lands a commit the gate then refuses, and the fault ends the command between that refusal and its verdict.
    std::fs::write(setup.repo.join("a.txt"), "amended\n").expect("a");
    let mut amend: Command = super::commit::wrapped_commit(
        &setup.fixture,
        setup.repo.as_path(),
        &[
            "commit",
            "--amend",
            "--no-edit",
            "-m",
            "amended",
            "--",
            "a.txt",
        ],
    );
    amend.env("XDG_RUNTIME_DIR", &setup.service.runtime);
    amend.env(
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::FAULT_VARIABLE,
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::AFTER_THE_VERDICT,
    );
    // The bound is the one the command's own line states (`COMMIT_BOUND_SECONDS`, through `wrapped_commit`), read by the
    //  harness's own reader of that line, so this wait ends the amend where its line's `timeout` does.
    let refused_within: Duration = line_bound_of(&amend).kept;
    let refused: Output =
        output_of_within_bound(&mut amend, refused_within).expect("the wrapped amend runs");
    assert!(
        !refused.status.success(),
        "the wrapper was killed at the fault point: {:?}",
        refused.status
    );
    let refused_commit: String =
        String::from_utf8_lossy(&git(&setup.fixture, &setup.repo, &["rev-parse", "HEAD"]).stdout)
            .trim()
            .to_string();
    let record: String = std::fs::read_to_string(
        state_directory(work_directory(git_dir(&setup).as_path()).as_path(), HELD)
            .join(held_push_records(&setup)[0].as_str()),
    )
    .expect("the record is readable");
    assert!(
        record.contains("\"verdict\":\"blocked\""),
        "the record says the gate refused the backup: {record}"
    );
    assert!(
        record.contains("final-newline"),
        "and keeps the gate's own words: {record}"
    );
    // The next command settles the record into the verdict, and the commit stays where it is.
    let said: Observed = run_wrapped(&setup.fixture, setup.repo.as_path(), &["status", "--short"]);
    let text: String = stderr_of(&said);
    assert!(
        held_push_records(&setup).is_empty(),
        "the record left the held state: {text}"
    );
    assert!(
        pending_push_records(&setup).is_empty(),
        "and never became runnable: {text}"
    );
    assert!(
        text.contains("main is held back by the commit"),
        "the commit is named as one that holds the branch back: {text}"
    );
    assert!(
        text.contains(refused_commit.as_str()),
        "the line names the commit: {text}"
    );
    assert!(
        text.contains("final-newline"),
        "the line names the check: {text}"
    );
    assert!(
        text.contains("a person's `git push` still sends it"),
        "the line names the way out: {text}"
    );
    assert!(
        !remote_has(&setup, refused_commit.as_str()),
        "a commit a policy blocked stays local"
    );
    remove_settled(&setup.fixture);
}

/// What:
///  A landed commit whose command died before its checks ran names that command and what sends it.
/// Why:
///   Nothing may publish a commit whose checks never ran,
/// and the person must still be told which commit waits,
/// which command ended,
/// and what sends it instead,
/// rather than a next push nothing in this worktree makes.
#[test]
fn a_commit_whose_command_died_before_its_checks_names_what_sends_it() {
    let setup: Setup = setup("held-by-no-verdict");
    let commit: String = commit_and_die_at(&setup, "one\n", AFTER_ANSWER);
    let record: String = std::fs::read_to_string(
        state_directory(work_directory(git_dir(&setup).as_path()).as_path(), HELD)
            .join(held_push_records(&setup)[0].as_str()),
    )
    .expect("the record is readable");
    assert!(
        record.contains("\"verdict\":\"undecided\""),
        "the command died before it decided: {record}"
    );
    let said: Observed = run_wrapped(&setup.fixture, setup.repo.as_path(), &["status", "--short"]);
    let text: String = stderr_of(&said);
    assert!(
        text.contains(commit.as_str()),
        "the commit is named: {text}"
    );
    assert!(
        text.contains("the command that landed it"),
        "the line names what holds it: {text}"
    );
    assert!(text.contains("ended before its checks ran"), "{}", text);
    assert!(
        text.contains("a push you make of refs/heads/main sends it"),
        "the remedy is named: {text}"
    );
    assert_eq!(
        held_push_records(&setup).len(),
        1,
        "no verdict was written, so the commit stays local"
    );
    assert!(
        !remote_has(&setup, commit.as_str()),
        "and nothing published it"
    );
    remove_settled(&setup.fixture);
}
