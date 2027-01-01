//! What:
//!  A removal of a worktree waits,
//!  within the same bound as the wrapper's own service wait,
//!  for the background worker chromapm started for that folder,
//!  and goes on quietly when chromapm is missing or too old to answer.
//! Why:
//!  Chromapm's worker links packages in the worktree from a detached process outside the wrapper's commit service,
//!  so a removal that does not wait leaves files behind or has its folder made again.
//!  The wrapper asks chromapm through `chromapm fetch status --folder <folder>`,
//!  and reads the line that names a running worker,
//!  copied from `package/chromapm/cli/src/toolchain/commands/the_fetch_verb.rs`.

use super::support::wrapped;
use crate::support_fixture_directories::{
    fixture,
    remove,
};
use crate::support_fixture_service::Fixture;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_observation_waiting_for_the_after_commit_work::settle_service_work;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    stderr_of,
};
use git_policy_cli::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leaves_a_subvolume_for_the_service::DELETING_PREFIX;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::{
    OWN_SERVICE_RELINK_WAIT,
    WAITING_NOTICE_VARIABLE,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use std::ffi::OsStr;
use std::fs::File;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// How long a control waits for a stand-in call or a child's end.
const WAIT: Duration = Duration::from_secs(30);

/// The pause between two looks of one control's wait.
const PAUSE: Duration = Duration::from_millis(20);

/// What:
///  A repository with one tracked file and an ordinary linked worktree `../topic`,
///  and that worktree's physical path.
/// Why:
///  Every removal control here removes the same plain worktree.
fn a_plain_worktree(fixture: &Fixture) -> (PathBuf, PathBuf) {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::write(repo.join("tracked.txt"), b"tracked\n").expect("a tracked file");
    git(fixture, repo.as_path(), &["add", "--", "tracked.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=tracked"],
    );
    git(
        fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../topic"],
    );
    let linked: PathBuf =
        std::fs::canonicalize(fixture.root.join("topic")).expect("the linked worktree");
    return (repo, linked);
}

/// What:
///  A stand-in `chromapm` that says a worker runs until `finished` exists,
///  then says nothing is being fetched,
///  and records its fetch-status starts and forget calls.
/// Why:
///  The running and finished lines are copies of what the real chromapm prints
///  (`package/chromapm/cli/src/toolchain/commands/the_fetch_verb.rs`),
///  and the stand-in's file lets the control move the worker's end while the removal waits.
fn write_waiting_worker_stand_in(
    fixture: &Fixture,
    finished: &Path,
    status_calls: &Path,
    forget_calls: &Path,
) {
    let script: String = format!(
        "#!/bin/sh\nif [ \"$1\" = \"fetch\" ] && [ \"$2\" = \"status\" ]; then\n  printf '%s\\n' \"$*\" >> '{status_calls}'\n  if [ -e '{finished}' ]; then\n    printf '%s\\n' 'chromapm fetch: nothing is being fetched in the folder'\n    exit 0\n  fi\n  printf '%s\\n' 'chromapm fetch: relinking packages: running'\n  printf '%s\\n' 'chromapm fetch: worker is running'\n  exit 0\nfi\nif [ \"$1\" = \"forget\" ]; then\n  printf '%s\\n' \"$2\" >> '{forget_calls}'\n  exit 0\nfi\nexit 1\n",
        status_calls = status_calls.display(),
        finished = finished.display(),
        forget_calls = forget_calls.display(),
    );
    executable(
        fixture.root.join("bin/chromapm").as_path(),
        script.as_bytes(),
    );
}

/// Wait,
/// bounded,
/// until `file` holds a line.
fn wait_for_a_line(
    file: &Path,
    what: &str,
) {
    let began: Instant = Instant::now();
    loop {
        if std::fs::read_to_string(file)
            .unwrap_or_default()
            .lines()
            .next()
            .is_some()
        {
            return;
        }
        assert!(
            began.elapsed() < WAIT,
            "{what} was not recorded within {WAIT:?}"
        );
        std::thread::sleep(PAUSE);
    }
}

/// Wait,
/// bounded,
/// until no hidden deletion folder stands in `parent`.
fn wait_for_hidden_gone(parent: &Path) {
    let began: Instant = Instant::now();
    loop {
        let mut hidden: bool = false;
        if let Ok(listing) = std::fs::read_dir(parent) {
            for entry in listing.flatten() {
                let name: String = entry.file_name().to_string_lossy().into_owned();
                if name.starts_with(DELETING_PREFIX) {
                    hidden = true;
                }
            }
        }
        if !hidden {
            return;
        }
        assert!(
            began.elapsed() < WAIT,
            "the hidden folders stayed within {WAIT:?}"
        );
        std::thread::sleep(PAUSE);
    }
}

/// What:
///  A search path that holds the fixture's Git wrapper and no chromapm.
/// Why:
///  A removal on a computer without chromapm must go on as today and say nothing about it.
fn path_without_chromapm(fixture: &Fixture) -> String {
    let programs: PathBuf = fixture.root.join("bin-without-chromapm");
    std::fs::create_dir(programs.as_path()).expect("a folder of programs without chromapm");
    std::os::unix::fs::symlink(fixture.root.join("bin/git"), programs.join("git"))
        .expect("the wrapper named git");
    return format!("{}:/usr/bin:/bin", programs.display());
}

/// A removal waits for a chromapm worker that ends and then removes the folder whole.
#[test]
fn a_removal_waits_for_the_chromapm_worker_that_ends_and_removes_the_folder_whole() {
    let fixture: Fixture = fixture("removal-waits-chromapm-worker");
    let finished: PathBuf = fixture.root.join("worker-finished");
    let status_calls: PathBuf = fixture.root.join("chromapm-status-calls");
    let forget_calls: PathBuf = fixture.root.join("chromapm-forget-calls");
    write_waiting_worker_stand_in(
        &fixture,
        finished.as_path(),
        status_calls.as_path(),
        forget_calls.as_path(),
    );
    let (repo, linked) = a_plain_worktree(&fixture);
    let stderr_path: PathBuf = fixture.root.join("removal-stderr");
    let stderr_file: File = File::create(stderr_path.as_path()).expect("the removal's stderr");
    let mut command = wrapped(&fixture);
    command
        .current_dir(repo.as_path())
        .args(["worktree", "remove", "../topic"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(stderr_file));
    let mut child: Child = spawn_owned(&mut command).expect("the removal starts");
    wait_for_a_line(status_calls.as_path(), "chromapm fetch status call");
    assert!(
        child.try_wait().expect("the removal's state").is_none(),
        "the removal waits while chromapm's worker runs"
    );
    assert!(
        linked.exists(),
        "the worktree stays while chromapm's worker runs"
    );
    std::fs::write(finished.as_path(), b"done\n").expect("the worker finishes");
    let status = wait_within(child, WAIT).expect("the removal ends after the worker");
    let said: String = std::fs::read_to_string(stderr_path.as_path()).unwrap_or_default();
    assert_eq!(status.code(), Some(0), "the removal went through: {said}");
    assert!(
        !linked.exists(),
        "the worktree folder is gone whole after the wait: {said}"
    );
    settle_service_work(repo.as_path());
    wait_for_a_line(forget_calls.as_path(), "chromapm forget call");
    wait_for_hidden_gone(fixture.root.as_path());
    assert!(
        !linked.exists(),
        "nothing of the worktree was left under its name"
    );
    remove(&fixture);
}

/// A chromapm worker that never ends keeps the worktree at the bound and names whom the removal waited for.
#[test]
fn a_removal_refuses_when_the_chromapm_worker_never_ends() {
    let fixture: Fixture = fixture("removal-waits-chromapm-forever");
    let finished: PathBuf = fixture.root.join("worker-finished");
    let status_calls: PathBuf = fixture.root.join("chromapm-status-calls");
    let forget_calls: PathBuf = fixture.root.join("chromapm-forget-calls");
    write_waiting_worker_stand_in(
        &fixture,
        finished.as_path(),
        status_calls.as_path(),
        forget_calls.as_path(),
    );
    let (repo, linked) = a_plain_worktree(&fixture);
    let began: Instant = Instant::now();
    let removed: Observed = observe(
        wrapped(&fixture)
            .env(WAITING_NOTICE_VARIABLE, "1")
            .current_dir(repo.as_path())
            .args(["worktree", "remove", "../topic"]),
        b"",
    );
    let elapsed: Duration = began.elapsed();
    let said: String = stderr_of(&removed);
    assert_eq!(removed.code, Some(1), "the refusal answers: {said}");
    assert!(linked.exists(), "the worktree stays: {said}");
    assert!(
        elapsed >= OWN_SERVICE_RELINK_WAIT,
        "the removal waited the bound ({elapsed:?}): {said}"
    );
    assert!(
        elapsed < OWN_SERVICE_RELINK_WAIT + Duration::from_secs(10),
        "the refusal came near the bound ({elapsed:?}): {said}"
    );
    assert!(
        said.contains("chromapm"),
        "the refusal names chromapm's worker: {said}"
    );
    assert!(
        said.contains("worker"),
        "the refusal names the worker it waited for: {said}"
    );
    assert!(
        said.contains("typed again"),
        "the refusal says the same command can be typed again: {said}"
    );
    assert!(
        said.contains("still waiting"),
        "the wait past the notice says what it waits for: {said}"
    );
    remove(&fixture);
}

/// An old chromapm that refuses `fetch status` leaves the removal as today,
/// quiet.
#[test]
fn an_old_chromapm_is_asked_and_the_removal_goes_on_quietly() {
    let fixture: Fixture = fixture("removal-chromapm-old");
    let asked: PathBuf = fixture.root.join("chromapm-old-asked");
    let script: String = format!(
        "#!/bin/sh\nif [ \"$1\" = \"fetch\" ]; then\n  : > '{}'\n  exit 2\nfi\nif [ \"$1\" = \"forget\" ]; then exit 0; fi\nexit 1\n",
        asked.display()
    );
    executable(
        fixture.root.join("bin/chromapm").as_path(),
        script.as_bytes(),
    );
    let (repo, linked) = a_plain_worktree(&fixture);
    let removed: Observed = observe(
        wrapped(&fixture)
            .current_dir(repo.as_path())
            .args(["worktree", "remove", "../topic"]),
        b"",
    );
    let said: String = stderr_of(&removed);
    assert_eq!(removed.code, Some(0), "{said}");
    assert!(
        asked.exists(),
        "the old chromapm was asked for its fetch status"
    );
    assert!(
        !said.contains("chromapm"),
        "an old chromapm gives no line: {said}"
    );
    assert!(!linked.exists(), "the worktree is removed");
    settle_service_work(repo.as_path());
    remove(&fixture);
}

/// A forced removal deletes the worktree whatever it holds and asks chromapm nothing.
#[test]
fn a_forced_removal_does_not_wait_for_the_chromapm_worker() {
    let fixture: Fixture = fixture("removal-force-chromapm-worker");
    let (repo, linked) = a_plain_worktree(&fixture);
    let finished: PathBuf = fixture.root.join("worker-finished");
    let status_calls: PathBuf = fixture.root.join("chromapm-force-status-calls");
    let forget_calls: PathBuf = fixture.root.join("chromapm-force-forget-calls");
    write_waiting_worker_stand_in(
        &fixture,
        finished.as_path(),
        status_calls.as_path(),
        forget_calls.as_path(),
    );
    let began: Instant = Instant::now();
    let removed: Observed = observe(
        wrapped(&fixture)
            .env(WAITING_NOTICE_VARIABLE, "1")
            .current_dir(repo.as_path())
            .args(["worktree", "remove", "--force", "../topic"]),
        b"",
    );
    let elapsed: Duration = began.elapsed();
    let said: String = stderr_of(&removed);
    assert_eq!(
        removed.code,
        Some(0),
        "the forced removal goes through: {said}"
    );
    assert!(!linked.exists(), "the worktree is gone: {said}");
    assert!(
        !status_calls.exists(),
        "a forced removal asks chromapm no fetch status: {said}"
    );
    assert!(
        elapsed < OWN_SERVICE_RELINK_WAIT,
        "the forced removal did not wait ({elapsed:?}): {said}"
    );
    settle_service_work(repo.as_path());
    wait_for_a_line(forget_calls.as_path(), "chromapm forget call");
    remove(&fixture);
}

/// An old chromapm that answers `fetch status` without the worker line neither waits nor refuses.
/// The status line is the one chromapm printed before the worker line was added
/// (`package/chromapm/cli/src/toolchain/commands/the_fetch_verb.rs` in 0.3.0-alpha.27).
#[test]
fn an_old_chromapm_without_the_worker_line_neither_waits_nor_refuses() {
    let fixture: Fixture = fixture("removal-chromapm-old-line");
    let (repo, linked) = a_plain_worktree(&fixture);
    let asked: PathBuf = fixture.root.join("chromapm-old-line-asked");
    let script: String = format!(
        "#!/bin/sh\nif [ \"$1\" = \"fetch\" ] && [ \"$2\" = \"status\" ]; then\n  printf '%s\\n' \"$*\" >> '{}'\n  printf '%s\\n' 'chromapm fetch: relinking packages: running'\n  exit 0\nfi\nif [ \"$1\" = \"forget\" ]; then exit 0; fi\nexit 1\n",
        asked.display()
    );
    executable(
        fixture.root.join("bin/chromapm").as_path(),
        script.as_bytes(),
    );
    let began: Instant = Instant::now();
    let removed: Observed = observe(
        wrapped(&fixture)
            .env(WAITING_NOTICE_VARIABLE, "1")
            .current_dir(repo.as_path())
            .args(["worktree", "remove", "../topic"]),
        b"",
    );
    let elapsed: Duration = began.elapsed();
    let said: String = stderr_of(&removed);
    assert_eq!(
        removed.code,
        Some(0),
        "the old chromapm leaves the removal as today: {said}"
    );
    assert!(!linked.exists(), "the worktree is removed: {said}");
    assert!(
        asked.exists(),
        "the old chromapm was asked for its fetch status"
    );
    assert!(
        !said.contains("chromapm"),
        "an old chromapm gives no line: {said}"
    );
    assert!(
        elapsed < OWN_SERVICE_RELINK_WAIT,
        "the removal did not wait for the old chromapm ({elapsed:?}): {said}"
    );
    settle_service_work(repo.as_path());
    remove(&fixture);
}

/// A removal on a computer without chromapm goes on as today and says nothing about it.
#[test]
fn a_missing_chromapm_leaves_the_removal_as_today_quiet() {
    let fixture: Fixture = fixture("removal-chromapm-missing");
    let (repo, linked) = a_plain_worktree(&fixture);
    let removed: Observed = observe(
        wrapped(&fixture)
            .env("PATH", path_without_chromapm(&fixture))
            .current_dir(repo.as_path())
            .args(["worktree", "remove", "../topic"]),
        b"",
    );
    let said: String = stderr_of(&removed);
    assert_eq!(removed.code, Some(0), "{said}");
    assert!(
        !said.contains("chromapm"),
        "a missing chromapm gives no line: {said}"
    );
    assert!(!linked.exists(), "the worktree is removed");
    settle_service_work(repo.as_path());
    remove(&fixture);
}
