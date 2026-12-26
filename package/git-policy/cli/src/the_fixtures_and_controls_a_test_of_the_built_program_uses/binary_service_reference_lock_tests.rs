//! What:
//!  A commit whose branch write meets a reference lock,
//!  which is the file a killed Git leaves beside a reference.
//! Why:
//!  Git refuses a reference update at once when a lock file stands,
//!  and the service read that refusal as a branch that moved:
//!  three refusals later the commit ended with "the branch changed 3 times while this commit was being prepared",
//!  which was false,
//!  and the lock file that blocked it was never named
//!  (2026-11-09,
//!  a `git update-ref --stdin` of the service killed while it held `refs/heads/main.lock`).
//!  A live holder lets go within its step,
//!  so the landing waits for one and lands,
//!  and a lock nothing proves gone is named with the command that clears it
//!  (`SPEC.md`,
//!  "A landing whose branch write a lock refuses").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! plant('refs/heads/main.lock'); const refused = commit(); expect(refused.stderr).toContain('rm -- '); rm(lock); expect(commit().code).toBe(0);
//! ```

use super::commit::{
    git_text,
    remove_settled,
};
use super::support::{
    bounded_for,
    give_service_environment,
    wrapper_first_path,
};
/// The full pipe nobody drains,
/// the bytes it still holds and the bounded wait for a command given one.
use super::support_a_full_standard_error::{
    PipeNobodyDrains,
    pending_bytes,
    started_on_a_full_pipe,
    wait_bounded,
};
use super::support_fixture_service_log::service_log;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::text_without_the_paths_a_fixture_chose::without_the_paths;
use crate::support_fixture_directories::{
    fixture,
    paths_the_fixture_chose,
};
use crate::support_fixture_service::{
    Fixture,
    FixtureService,
};
use crate::support_fixture_service_start::start_fixture_service;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
};
use std::ffi::OsStr;
/// The descriptor whose waiting bytes a control counts.
use std::os::fd::AsRawFd;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

/// The longest a control waits for anything,
/// far beyond a healthy run.
const PATIENCE: Duration = Duration::from_secs(60);

/// The longest a commit that meets a reference lock,
/// and the command that settles it,
/// may run here.
/// A settlement does what the landing that met the lock would have done,
/// installs the index entries and marks the batch done included,
/// so it costs what a landing costs,
/// and a commit that meets a lock pays for the hold on top of that.
/// Measured on the shared development host:
/// with the load average between 85 and 150 these controls took 9 to 54 s each,
/// and at 132 to 162 each commit and each settlement took 60 to 204 s while still finishing
/// (the same controls passed alone at 179 and 204 s).
/// Five minutes is that measurement plus half,
/// and it is a guard against a hang,
/// not a measure of the work.
/// It is deliberately not the text of the shared bound of one Git command:
/// that text is the supervisor's own backstop,
/// and a command carrying it must show work every few seconds,
/// which a commit answered by the service cannot
/// (`shared_bound_misuse`,
/// `binary_supervisor.rs`).
const SETTLE_BOUND_SECONDS: &str = "300";

/// The longest a control waits for a settlement on a shared host.
///  It ends before the runner ends the control (`.config/nextest.toml`,
///  five minutes),
///  so a settlement that never comes is told with what the service said.
const SETTLE_PATIENCE: Duration = Duration::from_secs(200);

/// The file the commits change.
const FILE: &str = "f.txt";

/// What:
///  A repository with one tracked file,
///  and the branch the commits of a control go to.
/// Why:
///   A control that starts its service with a fault of its own makes the repository first,
///  and every other control of this file wants the same one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aRepositoryWithOneTrackedFile = (fixture) => { const repo = repository(fixture, 'repo'); write(`${repo}/f.txt`, 'base\n'); git('add', '--', 'f.txt'); git('commit', '--quiet', '-m', 'base'); return repo };
/// ```
fn a_repository_with_one_tracked_file(fixture: &Fixture) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::write(repo.join(FILE), "base\n").expect("the file");
    git(fixture, &repo, &["add", "--", FILE]);
    git(fixture, &repo, &["commit", "--quiet", "--message=base"]);
    return repo;
}

/// A repository with one tracked file,
/// a running service,
/// and the branch the commits go to.
fn scene(name: &str) -> (Fixture, PathBuf, FixtureService) {
    let fixture: Fixture = fixture(name);
    give_service_environment(
        &fixture,
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::STALL_VARIABLE,
        "held-after-the-branch-write",
    );
    give_service_environment(
        &fixture,
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::STALL_MILLISECONDS_VARIABLE,
        "120000",
    );
    let repo: PathBuf = a_repository_with_one_tracked_file(&fixture);
    let service: FixtureService = start_fixture_service(&fixture);
    service.serve(&fixture, repo.join(".git").as_path());
    return (fixture, repo, service);
}

/// Wait for a condition,
/// at most `PATIENCE`.
pub(super) fn wait_for(
    what: &str,
    condition: impl Fn() -> bool,
) {
    return wait_for_at_most(what, PATIENCE, condition);
}

/// Wait for a condition,
/// at most `patience`.
fn wait_for_at_most(
    what: &str,
    patience: Duration,
    condition: impl Fn() -> bool,
) {
    let began: Instant = Instant::now();
    while !condition() {
        assert!(began.elapsed() < patience, "never happened: {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Wait for a settlement,
/// at most `SETTLE_PATIENCE`,
/// and tell what is still held and what the service said when it does not come.
fn wait_for_a_settlement(
    fixture: &Fixture,
    repo: &Path,
    what: &str,
    condition: impl Fn() -> bool,
) {
    let began: Instant = Instant::now();
    while !condition() {
        if began.elapsed() >= SETTLE_PATIENCE {
            let held: Vec<PathBuf> =
                std::fs::read_dir(repo.join(".git/monochromatic-git-policy-cli/held-commits"))
                    .map(|entries| {
                        return entries.flatten().map(|entry| return entry.path()).collect();
                    })
                    .unwrap_or_default();
            panic!(
                "never happened: {what}; still held: {held:?}; {}",
                service_log(fixture.root.as_path())
            );
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// What:
///  A lock a killed Git left,
///  as old as one is when the next command meets it.
/// Why:
///  A lock younger than the judgement's margin is looked at again rather than judged,
///  so a lock written a moment ago makes the landing poll for the whole wait
///  and leaves the command's own process tree idle for seconds,
///  which the harness's hang guard reads as a deadlock.
///  A lock a killed Git left is seconds to days old,
///  and one two minutes old is judged at once,
///  so the control depends on the code and not on that wait.
fn plant_a_lock(path: &Path) {
    std::fs::create_dir_all(path.parent().expect("the lock's directory"))
        .expect("the lock's directory");
    let file: std::fs::File = std::fs::File::create(path).expect("the lock a killed Git leaves");
    let long_ago: std::time::SystemTime = std::time::SystemTime::now() - Duration::from_secs(120);
    file.set_modified(long_ago).expect("the lock's age");
}

/// The command a wrapped run of `arguments` in `repo` is started with.
fn wrapped_at_the_settle_bound(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
) -> std::process::Command {
    let program: PathBuf = fixture.root.join("bin/git");
    let mut command: std::process::Command = bounded_for(
        fixture,
        program.as_path(),
        wrapper_first_path(fixture).as_os_str(),
        SETTLE_BOUND_SECONDS,
    );
    command.current_dir(repo).args(arguments);
    return command;
}

/// Run a wrapped commit of `FILE` to its end,
/// with the bound a commit that meets a reference lock needs,
/// and return its exit status and what it wrote.
fn commit(
    fixture: &Fixture,
    repo: &Path,
    message: &str,
) -> (Option<i32>, String) {
    return commit_paths(fixture, repo, message, FILE);
}

/// Run a wrapped commit of one named path to its end,
/// with the bound a commit that meets a reference lock needs.
fn commit_paths(
    fixture: &Fixture,
    repo: &Path,
    message: &str,
    path: &str,
) -> (Option<i32>, String) {
    let mut command: std::process::Command = wrapped_at_the_settle_bound(
        fixture,
        repo,
        &["commit", "--quiet", "-m", message, "--", path],
    );
    let ended: Observed = observe(&mut command, b"");
    return (
        ended.code,
        String::from_utf8_lossy(ended.stderr.as_slice()).into_owned(),
    );
}

/// What:
///  The one held record of a worktree,
///  as the wrapper wrote it.
/// Why:
///  The record is what a settlement reads and what names the side reference,
///  so a control that asks about a held commit keeps the question to the state the wrapper left.
pub(super) fn held_record_of(repo: &Path) -> git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::Held{
    let (records, damaged) =
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::list(repo.join(".git").as_path());
    assert_eq!(damaged, Vec::<PathBuf>::new(), "every held record reads");
    assert_eq!(records.len(), 1, "one commit is held");
    return records[0].clone();
}

/// What:
///  A commit that meets a lock a live Git holds waits for it,
///  and lands once the holder lets go,
///  with nothing for the person to do.
/// Why:
///  A lock a live Git holds is released within its own step,
///  so failing the commit on it would fail a commit that only had to wait,
///  which the owner's rule forbids.
#[test]
fn a_commit_that_meets_a_live_reference_lock_waits_for_it_and_lands() {
    let (fixture, repo, service) = scene("reference-lock-waited");
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    std::fs::write(&lock, "").expect("the lock a live Git holds");
    std::fs::write(repo.join(FILE), "the edit\n").expect("the edit");
    let (code, said) = std::thread::scope(|scope| {
        let waiting = scope.spawn(|| {
            return commit(&fixture, repo.as_path(), "waits for the lock");
        });
        // The holder lets go once the landing says it waits for the lock, so the wait under control is the landing's own.
        wait_for("the landing to wait for the reference lock", || {
            return service_log(fixture.root.as_path())
                .contains("a reference lock stands in the way");
        });
        std::fs::remove_file(&lock).expect("the holder lets go");
        return waiting.join().expect("the commit ends");
    });
    assert_eq!(
        code,
        Some(0),
        "the commit lands once the lock is released: {said}"
    );
    assert_eq!(
        git_text(&fixture, &repo, &["log", "--format=%s", "-2"]),
        "waits for the lock\nbase\n"
    );
    let landed: String = format!("HEAD:{FILE}");
    assert_eq!(
        git_text(&fixture, &repo, &["show", landed.as_str()]),
        "the edit\n",
        "the captured bytes landed"
    );
    assert!(!lock.exists(), "no lock is left");
    drop(service);
    remove_settled(&fixture);
}

/// Run one wrapped command whose output a person reads,
/// with the bound a settlement needs,
/// and return its exit status and what it wrote on standard error.
fn command(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
) -> (Option<i32>, String) {
    let mut command: std::process::Command = wrapped_at_the_settle_bound(fixture, repo, arguments);
    let ended: Observed = observe(&mut command, b"");
    return (
        ended.code,
        String::from_utf8_lossy(ended.stderr.as_slice()).into_owned(),
    );
}

/// The subject of the commit the branch names.
fn head_subject(
    fixture: &Fixture,
    repo: &Path,
) -> String {
    return git_text(fixture, repo, &["log", "--format=%s", "-1"]);
}

/// What:
///  A commit that meets a lock nothing proves gone is made and held,
///  its command exits `0`,
///  says that the branch has not moved yet,
///  names the lock,
///  and the next command that finds the lock gone moves the branch.
/// Why:
///  The owner chose "Make it,
/// hold until lock goes" (2026-11-09),
///  and the rule it answers is "Commits should never fail.":
///  the commit is written and kept,
///  nothing of the person's is lost,
///  and no lock is removed on a guess.
#[test]
fn a_commit_that_meets_a_lock_nothing_proves_gone_is_held_and_moves_the_branch_when_it_goes() {
    let (fixture, repo, service) = scene("reference-lock-held");
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    plant_a_lock(lock.as_path());
    std::fs::write(repo.join(FILE), "the edit\n").expect("the edit");
    let (code, said) = commit(&fixture, repo.as_path(), "held behind the lock");
    assert_eq!(code, Some(0), "the commit is made and held: {said}");
    assert!(
        said.contains("has not moved yet"),
        "the branch has not moved: {said}"
    );
    assert!(
        said.contains(lock.display().to_string().as_str()),
        "the lock it waits for is named: {said}"
    );
    assert!(
        said.contains("lands by itself as soon as the lock is gone"),
        "what becomes of the commit is said: {said}"
    );
    assert!(
        said.contains("rm -- "),
        "the command that clears the lock is given: {said}"
    );
    assert_eq!(
        head_subject(&fixture, repo.as_path()),
        "base\n",
        "the branch has not moved yet"
    );
    assert!(
        lock.exists(),
        "a lock nothing proves gone is left where it is: {}",
        lock.display()
    );
    assert_eq!(
        git_text(&fixture, &repo, &["status", "--porcelain=v1"]),
        format!(" M {FILE}\n"),
        "the edit is still the person's"
    );
    // Every command while the commit is held says what it waits for and names the lock.
    let (still, told) = command(&fixture, repo.as_path(), &["status"]);
    assert_eq!(still, Some(0), "the command itself runs: {told}");
    assert!(
        told.contains(lock.display().to_string().as_str()),
        "the held commit's lock is named on the next command: {told}"
    );
    assert!(
        told.contains("has not moved yet"),
        "the next command says the branch has not moved: {told}"
    );
    // The lock goes, and the service lands the held commit by itself, once, with the bytes the commit captured.
    std::fs::remove_file(&lock).expect("the holder lets go");
    wait_for_a_settlement(&fixture, repo.as_path(), "the held commit to land", || {
        return head_subject(&fixture, repo.as_path()) == "held behind the lock\n";
    });
    let (moved, said_now) = command(&fixture, repo.as_path(), &["status"]);
    assert_eq!(
        moved,
        Some(0),
        "the command that resumes the commit runs: {said_now}"
    );
    assert_eq!(
        git_text(&fixture, &repo, &["show", format!("HEAD:{FILE}").as_str()]),
        "the edit\n",
        "the captured bytes landed"
    );
    // The settlement installs the entries under Git's index lock, which a landing holds from the index file it saw to the
    //  installation of the entries, so the index catches up even though commands ran while the lock stood.
    assert!(
        !said_now.contains("the next commit in this worktree sets them"),
        "nothing is left owed: {said_now}"
    );
    assert_eq!(
        git_text(&fixture, &repo, &["status", "--porcelain=v1"]),
        "",
        "the index caught up, and the commit's bytes are what the branch and the index hold: {}",
        service_log(fixture.root.as_path())
    );
    let (after, said_after) = command(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message=after the held commit",
        ],
    );
    assert_eq!(
        after,
        Some(0),
        "the next commit in the worktree is made: {said_after}"
    );
    assert_eq!(
        git_text(&fixture, &repo, &["log", "--format=%s", "-2"]),
        "after the held commit\nheld behind the lock\n"
    );
    assert_eq!(
        git_text(&fixture, &repo, &["show", format!("HEAD:{FILE}").as_str()]),
        "the edit\n",
        "the held commit's bytes stay on the branch"
    );
    assert_eq!(
        git_text(&fixture, &repo, &["status", "--porcelain=v1"]),
        "",
        "the index caught up, and the commit's own bytes are what the branch and the index hold"
    );
    assert!(!lock.exists(), "no lock is left by the settlement");
    drop(service);
    remove_settled(&fixture);
}

/// What:
///  A held commit lands on the branch another session moved while the lock stood,
///  with both sessions' work.
/// Why:
///  The branch can move before the lock goes,
///  and the rule for a commit that lands on a moved branch is the one in `doc/decision/cli-git-concurrent-commits.md`:
///  the change is carried onto the branch as it is now,
///  and nothing of either session is lost.
#[test]
fn a_held_commit_lands_on_the_branch_another_session_moved() {
    let (fixture, repo, service) = scene("reference-lock-held-moved");
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    plant_a_lock(lock.as_path());
    std::fs::write(repo.join(FILE), "the edit\n").expect("the edit");
    let (code, said) = commit(&fixture, repo.as_path(), "held behind the lock");
    assert_eq!(code, Some(0), "the commit is made and held: {said}");
    // Stop the service while another program moves the branch, so the branch moves before the held commit settles:
    //  the branch can move at any instant, and a held commit must carry its change onto it.
    let service_pid: i32 = {
        let held_service = fixture.service.lock().expect("the fixture's service");
        let running = held_service
            .as_ref()
            .expect("the service the command started");
        let children = running.children.lock().expect("the fixture's services");
        let key: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("the repository key");
        i32::try_from(children.get(&key).expect("the repository's service").id())
            .expect("a process id fits")
    };
    // SAFETY: the signal goes to the fixture service this control holds in `service`.
    assert_eq!(unsafe { libc::kill(service_pid, libc::SIGSTOP) }, 0);
    std::fs::remove_file(&lock).expect("the holder lets go");
    std::fs::write(repo.join("other.txt"), "the other edit\n").expect("another session's file");
    git(&fixture, &repo, &["add", "--", "other.txt"]);
    git(
        &fixture,
        &repo,
        &["commit", "--quiet", "--message=another session"],
    );
    // SAFETY: the signal goes to the fixture service this control holds in `service`.
    assert_eq!(unsafe { libc::kill(service_pid, libc::SIGCONT) }, 0);
    let (resumed, said_now) = command(&fixture, repo.as_path(), &["status"]);
    assert_eq!(
        resumed,
        Some(0),
        "the command that resumes the commit runs: {said_now}"
    );
    wait_for_at_most(
        "the held commit to land on the moved branch",
        SETTLE_PATIENCE,
        || {
            return git_text(&fixture, &repo, &["log", "--format=%s", "-3"])
                == "held behind the lock\nanother session\nbase\n";
        },
    );
    assert_eq!(
        git_text(&fixture, &repo, &["show", format!("HEAD:{FILE}").as_str()]),
        "the edit\n",
        "the held change landed"
    );
    assert_eq!(
        git_text(&fixture, &repo, &["show", "HEAD:other.txt"]),
        "the other edit\n",
        "the other session's work is kept"
    );
    drop(service);
    remove_settled(&fixture);
}

/// What:
///  A second commit made while the first is held waits beside it,
///  both are said on the commands that follow,
///  and both land in the order they were made once the lock goes.
/// Why:
///  A held commit is not one a restart decides from the branch:
///  dropping it would take a commit the person made.
///  Held commits must not collect without notice,
///  so the count and each one's line are said on every command,
///  and the settled branch carries exactly the two commits with their own bytes.
#[test]
fn two_held_commits_wait_beside_each_other_and_both_land_in_order() {
    let (fixture, repo, service) = scene("reference-lock-two-held");
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    let other: &str = "g.txt";
    plant_a_lock(lock.as_path());
    std::fs::write(repo.join(FILE), "the first edit\n").expect("the first edit");
    let (first, said) = commit(&fixture, repo.as_path(), "held first");
    assert_eq!(first, Some(0), "the first commit is made and held: {said}");
    std::fs::write(repo.join(other), "the second edit\n").expect("the second edit");
    git(&fixture, &repo, &["add", "--", other]);
    let (second, said_second) = commit_paths(&fixture, repo.as_path(), "held second", other);
    assert_eq!(
        second,
        Some(0),
        "the second commit is made and held beside the first: {said_second}"
    );
    assert!(
        said_second.contains("2 held commits"),
        "the count of held commits is said: {said_second}"
    );
    assert_eq!(
        head_subject(&fixture, repo.as_path()),
        "base\n",
        "the branch has not moved"
    );
    let (quiet, told) = command(&fixture, repo.as_path(), &["status"]);
    assert_eq!(quiet, Some(0), "the command itself runs: {told}");
    assert!(
        told.contains("2 held commits"),
        "the count is said on every command: {told}"
    );
    assert_eq!(
        told.matches("is held: the branch has not moved yet")
            .count(),
        2,
        "each held commit has its own line: {told}"
    );
    // The lock goes, and the next command lands both, in the order they were made.
    std::fs::remove_file(&lock).expect("the holder lets go");
    let (resumed, said_now) = command(&fixture, repo.as_path(), &["status"]);
    assert_eq!(
        resumed,
        Some(0),
        "the command that resumes them runs: {said_now}"
    );
    wait_for_a_settlement(
        &fixture,
        repo.as_path(),
        "both held commits to land",
        || {
            return git_text(&fixture, &repo, &["log", "--format=%s", "-3"])
                == "held second\nheld first\nbase\n";
        },
    );
    assert_eq!(
        git_text(&fixture, &repo, &["show", format!("HEAD:{FILE}").as_str()]),
        "the first edit\n",
        "the first commit's bytes landed"
    );
    assert_eq!(
        git_text(&fixture, &repo, &["show", format!("HEAD:{other}").as_str()]),
        "the second edit\n",
        "the second commit's bytes landed"
    );
    assert_eq!(
        git_text(&fixture, &repo, &["status", "--porcelain=v1"]),
        "",
        "the index caught up with both"
    );
    drop(service);
    remove_settled(&fixture);
}

/// What:
///  A commit real Git built,
///  held behind a lock,
///  is on the side reference the answer names,
///  and real Git's maintenance keeps it.
/// Why:
///  The answer says the commit is kept at `refs/worktree/cli-git-service/<batch>` either way,
///  and the owner's rule is "never discard user data":
///  an object no reference names is what `git gc --prune=now` removes,
///  and a settlement that finds it gone cannot move the branch to it.
///  `--verbose` is a line the service does not build itself,
///  so real Git builds this commit (`service_commit_request_of.rs`),
///  which is the arm whose commit has no reference of its own.
#[test]
fn a_held_commit_real_git_built_is_kept_on_the_side_reference_and_survives_a_prune() {
    let (fixture, repo, service) = scene("reference-lock-held-git-built");
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    plant_a_lock(lock.as_path());
    std::fs::write(repo.join(FILE), "the edit\n").expect("the edit");
    let (code, said) = command(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--verbose",
            "--message=held behind the lock",
            "--",
            FILE,
        ],
    );
    assert_eq!(code, Some(0), "the commit is made and held: {said}");
    assert!(said.contains("is held"), "the commit is held: {said}");
    let record: git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::Held = held_record_of(repo.as_path());
    let held: String = record.new.clone();
    let side: String = git_policy_cli::the_background_commit_helper::sending_the_commit_request_and_settling_what_landed::held_commit_settle_move::kept_reference(record.seq);
    assert_eq!(
        git_text(&fixture, &repo, &["rev-parse", side.as_str()]).trim(),
        held,
        "the side reference the answer names holds the held commit: {said}"
    );
    git(&fixture, &repo, &["gc", "--prune=now"]);
    assert_eq!(
        git_text(&fixture, &repo, &["cat-file", "-t", held.as_str()]),
        "commit\n",
        "the held commit survives a maintenance that drops what no reference names"
    );
    std::fs::remove_file(&lock).expect("the holder lets go");
    let (resumed, said_now) = command(&fixture, repo.as_path(), &["status"]);
    assert_eq!(
        resumed,
        Some(0),
        "the command that settles the commit runs: {said_now}"
    );
    wait_for_a_settlement(&fixture, repo.as_path(), "the held commit to land", || {
        return head_subject(&fixture, repo.as_path()) == "held behind the lock\n";
    });
    assert_eq!(
        git_text(&fixture, &repo, &["show", format!("HEAD:{FILE}").as_str()]),
        "the edit\n",
        "the commit kept on the side reference is the one that landed"
    );
    drop(service);
    remove_settled(&fixture);
}

/// What:
///  Every line the service writes about a batch names the repository that batch belongs to.
/// Why:
///   The host run of the 0.6.1-alpha.10 release printed,
///  among passing controls,
///  "batch 1794399384028651 was refused the write of refs/heads/main while the branch still names 3ad2a9ab2e32eaf6f484b23fafe0cba5c5172a98,
///  so a reference lock stands in the way",
///  from a control that held a lock on purpose and whose commits both landed.
///  Nothing in the line said which repository the service acted on,
///  so the coordinator and then the owner read it as a commit on this repository's own `main` that failed.
///  A line a fixture's service writes must never read as one about another repository,
///  so a line about a batch names the worktree the batch belongs to.
#[test]
fn every_line_about_a_batch_names_the_repository_the_batch_belongs_to() {
    let (fixture, repo, service) = scene("reference-lock-names-its-repository");
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    plant_a_lock(lock.as_path());
    std::fs::write(repo.join(FILE), "the edit\n").expect("the edit");
    let (code, said) = commit(&fixture, repo.as_path(), "held behind the lock");
    assert_eq!(code, Some(0), "the commit is made and held: {said}");
    let logged: String = service_log(fixture.root.as_path());
    // The phrase the service uses to name the repository of a batch, and not a path a line mentions on its way to something
    //  else: a lock's own path is inside the repository and says nothing about which repository the batch is in.
    let names_it: String = format!("in the repository at {}", repo.display());
    let about_a_batch: Vec<&str> = logged
        .lines()
        .filter(|line| {
            return line.contains("batch ");
        })
        .collect();
    assert!(
        !about_a_batch.is_empty(),
        "the service said something about the batch: {logged}"
    );
    for line in about_a_batch {
        assert!(
            line.contains(names_it.as_str()),
            "a line about a batch says `{names_it}`: {line}"
        );
    }
    drop(service);
    remove_settled(&fixture);
}

/// What:
///  A commit the service makes and keeps behind a lock is never worded as one it refused.
/// Why:
///   The owner's rule is "Commits should never fail",
///  and the alpha.10 host run's "was refused the write of refs/heads/main" belonged to a commit the service wrote,
///  kept and then landed.
///  The word refused belongs to the states where nothing was made,
///  so the line a lock raises says the commit is kept and the branch has not moved yet,
///  and says what the person may do.
#[test]
fn the_words_for_a_commit_a_lock_holds_never_call_it_refused() {
    let (fixture, repo, service) = scene("reference-lock-words-the-hold");
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    plant_a_lock(lock.as_path());
    std::fs::write(repo.join(FILE), "the edit\n").expect("the edit");
    let (code, said) = commit(&fixture, repo.as_path(), "held behind the lock");
    assert_eq!(code, Some(0), "the commit is made and held: {said}");
    let logged: String = service_log(fixture.root.as_path());
    // The lines about the batch itself, which are the ones that word what became of the commit: a wait for another program's
    //  index lock says `result=refused` and is about the lock, not about the commit.
    let about_a_batch: String = logged
        .lines()
        .filter(|line| {
            return line.contains("batch ");
        })
        .collect::<Vec<&str>>()
        .join("\n");
    // The words alone: every such line names the repository it is about, by design (the control above requires that), and
    //  that path begins with a folder this run names and this control does not, which may hold any word at all
    //  (`text_without_the_paths_a_fixture_chose.rs`).
    let words: String = without_the_paths(
        about_a_batch.as_str(),
        paths_the_fixture_chose(&fixture).as_slice(),
    );
    assert!(
        words.contains("a reference lock stands in the way"),
        "the lock the commit waits for is said: {logged}"
    );
    assert!(
        !words.contains("refus"),
        "a commit that is kept and lands is not one that was refused: {logged}"
    );
    assert!(
        words.contains("the commit ") && words.contains("is kept"),
        "the line says the commit is kept: {logged}"
    );
    assert!(
        words.contains("has not moved yet"),
        "the line says the branch has not moved yet: {logged}"
    );
    assert!(
        words.contains("removing the lock") && words.contains("rm -- "),
        "the line says what the person may do and gives the command: {logged}"
    );
    drop(service);
    remove_settled(&fixture);
}

/// What:
///  A commit that meets a lock nothing proves gone,
///  whose standard error is a full pipe nobody drains,
///  returns with success and keeps its commit.
/// Why:
///   The words that say the commit is held are the commit's own last note,
///  written where the service answered `held`,
///  and they used to be written on the command's own thread:
///  a reader that stopped draining held a commit that was already made (issue 6421).
///  They go to the thread that writes standard error,
///  so the command returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('held', () => { plantAnOldLock(); const { child, pipe } = startedOnAFullPipe(wrappedCommit(commit)); expect(waitBounded(child)).toBe(0); expect(heldRecordOf(repo)).toBeDefined() })
/// ```
#[test]
fn a_held_commit_returns_with_its_standard_error_full() {
    let (fixture, repo, service) = scene("reference-lock-held-stalled");
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    plant_a_lock(lock.as_path());
    std::fs::write(repo.join(FILE), "the edit\n").expect("the edit");
    let mut command: std::process::Command = wrapped_at_the_settle_bound(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "-m",
            "held behind the lock",
            "--",
            FILE,
        ],
    );
    let (child, pipe): (std::process::Child, PipeNobodyDrains) =
        started_on_a_full_pipe(&mut command);
    // The commit's own bound is `SETTLE_BOUND_SECONDS` (300 s), and a `SIGKILL`ed command is reaped in a
    //  grace past it, so a control that reached this bound fails with what it waited for.
    let status: std::process::ExitStatus =
        wait_bounded(child, SETTLE_PATIENCE, "the commit held behind the lock");
    assert_eq!(
        status.code(),
        Some(0),
        "the commit is made and held, so the command succeeds"
    );
    let held: git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::Held = held_record_of(repo.as_path());
    assert_eq!(
        git_text(&fixture, &repo, &["rev-parse", "HEAD"]).trim(),
        held.old,
        "the branch has not moved while the lock stands"
    );
    assert_eq!(
        pending_bytes(pipe.read_end.as_raw_fd()),
        pipe.capacity,
        "the pipe was read by nobody, so every byte this control put in it is still there"
    );
    drop(service);
    remove_settled(&fixture);
}
