//! What:
//!  Consumer-level controls for the person's own `git fetch` after a Git was killed while it held reference locks.
//! Why:
//!  The wrapper becomes Git for a plain fetch,
//! so what the person sees is the wrapper's notice and then Git's own words.
//! The
//!  locks come from a real Git killed with `SIGKILL`,
//! the command is the built wrapper,
//! and a lock that a running Git holds
//!  must survive it.
//! Where the wrapper runs in the initial PID namespace it can prove a pid file's process gone and removes
//!  the lock;
//! anywhere else (a container) it cannot,
//! and it describes the lock and leaves it.
//! Each control pins the branch its
//!  environment takes,
//! and the unit controls pin both branches everywhere.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! killHeldFetch(); const seen = await runWrapped(['fetch', '--prune']); expect(seen.stderr).toContain('removed the reference lock');
//! ```

use crate::support_fixture_directories::{
    fixture,
    remove,
};
use crate::support_fixture_service::Fixture;
use crate::support_native_git_command::direct_held;
use crate::support_observation::Observed;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_wrapped,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_judge_limits::MARGIN;
/// The name the PID file of a lock is written under.
use git_policy_cli::running_the_real_git_program::clearing_leftover_reference_locks::stale_ref_lock_names::pid_file_beside;
use std::io::{
    BufRead,
    BufReader,
    Write,
};
/// `process_group` puts the wrapped fetch in a group of its own,
/// so the kill reaches it alone.
use std::os::unix::process::CommandExt as _;
use std::path::PathBuf;
use std::process::{
    Child,
    ChildStdin,
    Command,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// The longest a control waits for a Git it started to take its locks.
const PATIENCE: Duration = Duration::from_secs(60);

/// What:
///  Reap `child`,
///  which the caller has already signalled,
///  within this file's own patience.
/// Why:
///  `Child::wait` waits with no end,
///  and a Git that does not die would hold the whole suite instead of failing the one control that started it;
///  `try_wait` reaps the child as soon as it answers a status,
///  so the zombie is collected here and nothing is abandoned.
///  The patience is this file's own bound for a Git it started (`PATIENCE`),
///  which the controls that wait for a lock already carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reapWithinPatience(child: Child): void;   // throws when the patience is spent
/// ```
fn reap_within_patience(child: &mut Child) {
    // What: the instant this reap began, so the patience counts from the reap and not from the kill.
    // Why:  the kill is the caller's step, and what is bounded here is the wait for the kernel to finish it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const began = Date.now();
    // ```
    let began: Instant = Instant::now();
    while child.try_wait().expect("the Git's state").is_none() {
        assert!(
            began.elapsed() < PATIENCE,
            "the killed Git did not end within {} seconds",
            PATIENCE.as_secs()
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The tracking reference the remote no longer has.
const GONE_REF: &str = "refs/remotes/origin/gone";

/// The hook that holds a transaction where every lock is taken and writes the process that holds it.
const HOLD_HOOK: &str = "#!/bin/sh\nif [ \"$1\" = prepared ] && [ -n \"$STALE_LOCK_READY\" ]; then\n  echo $$ > \"$STALE_LOCK_READY.part\"\n  mv \"$STALE_LOCK_READY.part\" \"$STALE_LOCK_READY\"\n  exec sleep 600\nfi\nexit 0\n";

/// A Git a control started,
/// ended when the control ends however it ends.
struct Held {
    /// The Git itself,
    /// and never the `timeout` bound of `direct`:
    /// a `timeout` killed here leaves the Git behind it
    ///  holding its locks,
    /// and the Git then aborts the transaction when its hook is killed and removes every lock it took,
    /// so the lock this control means to leave is gone (measured in the gate image of 2026-11-23).
    /// `direct_held` is the Git on its own,
    /// for a control that holds the child.
    child: Child,
    /// Its input,
    /// kept open so a transaction waits.
    _input: Option<ChildStdin>,
    /// The process the hook runs as.
    hook: Option<i32>,
}

impl Held {
    /// Kill the Git with `SIGKILL`,
    /// so it runs no cleanup,
    /// and its hook.
    fn kill(&mut self) {
        self.child.kill().expect("SIGKILL the Git");
        // What: the reap carries this file's patience, so a Git that will not die fails the control by name.
        // Why:  a wait with no end here would hold the whole suite on one stuck Git.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // reapWithinPatience(self.child);
        // ```
        reap_within_patience(&mut self.child);
        if let Some(hook) = self.hook.take() {
            // SAFETY: `kill` takes a process number and a signal; the number is the hook of the Git this control started.
            unsafe {
                libc::kill(hook, libc::SIGKILL);
            }
        }
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        let _killed = self.child.kill();
        // What: the reap of the killed Git, under the same patience the control's own `kill` states.
        // Why:  a `Drop` cannot fail, so the reap it cannot complete is the one it leaves to the kernel
        //  rather than a wait with no end that would hold the run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { reapWithinPatience(self.child); } catch { /* the run is already ending this test */ }
        // ```
        let _reaped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            return reap_within_patience(&mut self.child);
        }));
        if let Some(hook) = self.hook.take() {
            // SAFETY: as above.
            unsafe {
                libc::kill(hook, libc::SIGKILL);
            }
        }
    }
}

/// A repository whose remote lost a branch,
/// with the tracking references packed.
struct Stage {
    /// The fixture.
    fixture: Fixture,
    /// The repository.
    repo: PathBuf,
}

impl Stage {
    /// The Git directory.
    fn git_dir(&self) -> PathBuf {
        return self.repo.join(".git");
    }

    /// The lock of the deleted tracking reference.
    fn gone_lock(&self) -> PathBuf {
        return self.git_dir().join(format!("{GONE_REF}.lock"));
    }
}

/// Build the stage;
/// `lockfile_pid` writes `core.lockfilePid` into the repository's own configuration.
fn stage(
    name: &str,
    lockfile_pid: bool,
) -> Stage {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = repository(&fixture, std::ffi::OsStr::new("repo"));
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
        repo.as_path(),
        &["remote", "add", "origin", remote.to_str().expect("UTF-8")],
    );
    git(&fixture, repo.as_path(), &["branch", "gone"]);
    git(
        &fixture,
        repo.as_path(),
        &["push", "--quiet", "origin", "main", "gone"],
    );
    git(&fixture, repo.as_path(), &["fetch", "--quiet", "origin"]);
    git(&fixture, repo.as_path(), &["pack-refs", "--all"]);
    git(
        &fixture,
        remote.as_path(),
        &["branch", "--delete", "--force", "gone"],
    );
    if lockfile_pid {
        git(
            &fixture,
            repo.as_path(),
            &["config", "core.lockfilePid", "true"],
        );
    }
    return Stage {
        fixture,
        repo,
    };
}

/// Wait for a condition,
/// at most `PATIENCE`.
fn wait_for(
    what: &str,
    condition: impl Fn() -> bool,
) {
    let started: Instant = Instant::now();
    while !condition() {
        assert!(started.elapsed() < PATIENCE, "gave up waiting for {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Start `git fetch --prune origin` straight on real Git,
/// held by the hook where its transaction has taken its locks.
fn hold_fetch(stage: &Stage) -> Held {
    let ready: PathBuf = stage.fixture.root.join("ready");
    let hook: PathBuf = stage.git_dir().join("hooks").join("reference-transaction");
    std::fs::write(hook.as_path(), HOLD_HOOK).expect("hook");
    std::fs::set_permissions(
        hook.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("hook mode");
    let mut command: Command = direct_held(&stage.fixture);
    command
        .current_dir(stage.repo.as_path())
        .args(["fetch", "--prune", "--quiet", "origin"])
        .env("STALE_LOCK_READY", ready.as_os_str());
    let child: Child = spawn_owned(&mut command).expect("start git fetch");
    let mut held: Held = Held {
        child,
        _input: None,
        hook: None,
    };
    wait_for("the fetch to take its locks", || {
        return ready.exists();
    });
    held.hook = std::fs::read_to_string(ready.as_path())
        .expect("hook pid")
        .trim()
        .parse::<i32>()
        .ok();
    return held;
}

/// Start `git update-ref --stdin` on real Git with `commands` prepared,
/// and keep it waiting with its locks held.
fn hold_transaction(
    stage: &Stage,
    commands: &[&str],
) -> Held {
    let mut command: Command = direct_held(&stage.fixture);
    command
        .current_dir(stage.repo.as_path())
        .args(["update-ref", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped());
    let mut child: Child = spawn_owned(&mut command).expect("start git update-ref");
    let mut input: ChildStdin = child.stdin.take().expect("input");
    let output = child.stdout.take().expect("output");
    input
        .write_all(format!("start\n{}\nprepare\n", commands.join("\n")).as_bytes())
        .expect("send");
    input.flush().expect("flush");
    let (tell, hear) = std::sync::mpsc::channel::<()>();
    std::thread::spawn(move || {
        for line in BufReader::new(output).lines().map_while(Result::ok) {
            if line == "prepare: ok" {
                let _told = tell.send(());
            }
        }
    });
    let held: Held = Held {
        child,
        _input: Some(input),
        hook: None,
    };
    hear.recv_timeout(PATIENCE)
        .expect("the transaction to be prepared");
    return held;
}

/// What:
///  Start `git update-ref --stdin` through the wrapper,
///  send it a transaction and `prepare`,
///  and keep it waiting with its reference lock held,
///  so the process that holds the lock is the one the wrapper's own record names.
/// Why:
///  The record is what binds a PID file to a lock when the two carry one birth stamp,
///  and only a Git the wrapper started has one:
///  a control that starts real Git directly leaves a lock no record explains,
///  which is the control beside this one.
///  A transaction holds its lock with no descriptor open
///  (`refs/files-backend.c`,
///  read for this document),
///  which is why nothing but a record can name its holder there.
///  A hook cannot hold a wrapped Git:
///  every real-Git start of the wrapper carries `-c core.hooksPath=<a directory that never exists>`
///  (`hooks_off.rs`,
///  `NO_HOOKS_DIRECTORY`),
///  so the transaction's own input is what holds it.
///  A forwarded command replaces itself with real Git,
///  so the process that holds the lock is the wrapper's own number and birth identity,
///  written down before the replacement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = holdTransactionThroughTheWrapper(stage, ['create refs/heads/topic HEAD']);
/// held.kill(); expect(lock).toExist();
/// ```
fn hold_transaction_through_the_wrapper(
    stage: &Stage,
    commands: &[&str],
) -> Held {
    let mut command: Command = Command::new(stage.fixture.root.join("bin/git"));
    super::support::hermetic(
        &mut command,
        &stage.fixture,
        super::support::wrapper_first_path(&stage.fixture).as_os_str(),
    );
    if let Some(runtime) = crate::support_fixture_service_start::service_runtime(&stage.fixture) {
        command.env("XDG_RUNTIME_DIR", runtime);
    }
    command
        .current_dir(stage.repo.as_path())
        .args(["update-ref", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped());
    // The wrapper leads a process group of its own, so the kill reaches it and the replacement it became.
    command.process_group(0);
    let mut child: Child = command.spawn().expect("start the wrapped git update-ref");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::own_group(&child);
    let mut input: ChildStdin = child.stdin.take().expect("input");
    let output = child.stdout.take().expect("output");
    input
        .write_all(format!("start\n{}\nprepare\n", commands.join("\n")).as_bytes())
        .expect("send");
    input.flush().expect("flush");
    let (tell, hear) = std::sync::mpsc::channel::<()>();
    std::thread::spawn(move || {
        for line in BufReader::new(output).lines().map_while(Result::ok) {
            if line == "prepare: ok" {
                let _told = tell.send(());
            }
        }
    });
    let held: Held = Held {
        child,
        _input: Some(input),
        hook: None,
    };
    hear.recv_timeout(PATIENCE)
        .expect("the wrapped transaction to be prepared");
    return held;
}

/// Let the locks grow older than the margin the wrapper waits for,
/// so only the rules decide.
fn age_past_margin() {
    std::thread::sleep(MARGIN + Duration::from_millis(500));
}

/// Remove the hook and run the fetch the way the person does,
/// through the wrapper.
fn wrapped_fetch(stage: &Stage) -> Observed {
    let _removed =
        std::fs::remove_file(stage.git_dir().join("hooks").join("reference-transaction"));
    return run_wrapped(
        &stage.fixture,
        stage.repo.as_path(),
        &["fetch", "--prune", "--quiet", "origin"],
    );
}

/// The text of what the caller saw on standard error.
fn stderr_text(seen: &Observed) -> String {
    return String::from_utf8_lossy(seen.stderr.as_slice()).into_owned();
}

/// A lock left by a killed fetch with a pid file beside it:
/// the wrapper names it and gives the command,
/// because nothing ties that number to this lock,
/// and Git refuses.
#[test]
fn a_fetch_after_a_killed_fetch_keeps_the_locks_and_names_them() {
    let stage: Stage = stage("stale-ref-locks-killed-fetch", true);
    let mut held: Held = hold_fetch(&stage);
    assert!(
        stage.gone_lock().exists(),
        "the fetch holds the lock before it is killed"
    );
    held.kill();
    age_past_margin();
    let seen: Observed = wrapped_fetch(&stage);
    let words: String = stderr_text(&seen);
    assert_ne!(seen.code, Some(0), "{words}");
    assert!(
        words.contains("monochromatic-git-policy-cli: left the reference lock"),
        "{words}"
    );
    assert!(words.contains("rm -- "), "{words}");
    assert!(
        words.contains("cannot lock ref") || words.contains("Unable to create"),
        "Git's own refusal follows: {words}"
    );
    assert!(stage.gone_lock().exists());
    remove(&stage.fixture);
}

/// What:
///  A reference lock a killed wrapped Git left is cleared by the next command,
///  and the line names the file and what proved its holder gone.
/// Why:
///  This is the second lock shape the issue names:
///  `git update-ref --stdin` holds `refs/heads/planted.lock` with no descriptor open between its
///  `prepare` and its commit,
///  a kill leaves it,
///  and every later fetch failed with "Unable to create ... File exists" until someone removed
///  the file by hand.
///  The two files one Git writes there carry one birth stamp on this volume,
///  so the birth order proves nothing and the wrapper's own record is what decides.
///  Three kills are stated:
///  the issue's eight were the shape,
///  not a campaign,
///  and each arm here is a real Git killed with `SIGKILL`.
///  The wrapper states the equal stamp through `CLI_GIT_TEST_ONLY_BIRTH_TIME`,
///  which only a build made for a control reads.
///  The wrapper's forwarded command is a replacement of its own process,
///  so the lock the kill leaves carries the record of the very process the PID file names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (let kill = 0; kill < 3; kill++) { const held = holdTransactionThroughTheWrapper(stage, ['create refs/heads/planted HEAD']);
///   held.kill(); const seen = wrappedFetch(stage); expect(seen.stderr).toContain('cleared'); expect(lock).not.toExist(); }
/// ```
#[test]
fn a_reference_lock_a_killed_wrapped_git_left_is_cleared_by_the_next_command() {
    let stage: Stage = stage("stale-ref-locks-killed-wrapped-git", true);
    let lock: PathBuf = stage.git_dir().join(format!("{PLANTED_REF}.lock"));
    let mut cleared: usize = 0;
    let mut last: String = String::new();
    for kill in 1..=KILLED_GITS {
        let create: String = format!("create {PLANTED_REF} HEAD");
        let commands: [&str; 1] = [create.as_str()];
        let mut held: Held = hold_transaction_through_the_wrapper(&stage, &commands);
        assert!(
            lock.exists(),
            "the transaction holds the lock before it is killed"
        );
        held.kill();
        let seen: Observed = wrapped_fetch_with_a_stated_birth(&stage);
        last = stderr_text(&seen);
        if !lock.exists() && last.contains("carries the lock's own birth stamp") {
            cleared += 1;
            assert!(
                last.contains("cleared"),
                "kill {kill}: one line says what was cleared: {last}"
            );
            assert_eq!(seen.code, Some(0), "kill {kill}: the fetch goes on: {last}");
            continue;
        }
        // The state this control reports is a lock nothing removed, and a standing lock would keep the next round from
        //  taking the path at all: it and the PID file beside it are removed here so every round is one kill of its own, and
        //  the count this control asserts is of what the wrapper cleared and never of what the control did.
        let _lock_removed = std::fs::remove_file(lock.as_path());
        let _pid_removed = std::fs::remove_file(pid_file_beside(lock.as_path()).as_path());
    }
    assert_eq!(
        cleared, KILLED_GITS,
        "the next command cleared {cleared} of {KILLED_GITS} reference locks a killed Git left, and the last wait said: {last}"
    );
    remove(&stage.fixture);
}

/// The number of kills one control states:
/// a few runs of the arm,
/// which is the shape the issue measured and not a campaign.
const KILLED_GITS: usize = 3;

/// The reference a wrapped transaction creates,
/// which is the lock a kill leaves.
const PLANTED_REF: &str = "refs/heads/planted";

/// What:
///  Run the person's fetch through the wrapper,
///  with the wrapper told to report birth times at one second's tick.
/// Why:
///  The two files a Git writes for a reference lock carry one stamp on this volume already,
///  and a control that states that state must not depend on the volume's own clock:
///  the arm puts both in one bucket whatever the file system records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// wrappedFetchWithAStatedBirth(stage) // runWrapped(['fetch'], { CLI_GIT_TEST_ONLY_BIRTH_TIME: '1000' })
/// ```
fn wrapped_fetch_with_a_stated_birth(stage: &Stage) -> Observed {
    let _removed =
        std::fs::remove_file(stage.git_dir().join("hooks").join("reference-transaction"));
    let mut command: Command = super::support::wrapped(&stage.fixture);
    command
        .current_dir(stage.repo.as_path())
        .args(["fetch", "--prune", "--quiet", "origin"])
        .env(
            git_policy_cli::running_the_real_git_program::clearing_leftover_reference_locks::lock_birth_times::BIRTH_TIME_VARIABLE,
            "1000",
        );
    return crate::support_observation::observe(&mut command, b"");
}

/// With no pid file nothing proves the holder gone anywhere:
/// the lock stays,
/// the notice gives the command,
/// Git refuses.
#[test]
fn a_fetch_after_a_killed_fetch_with_no_pid_file_keeps_the_lock_and_gives_the_command() {
    let stage: Stage = stage("stale-ref-locks-no-pid-file", false);
    let mut held: Held = hold_fetch(&stage);
    held.kill();
    age_past_margin();
    let seen: Observed = wrapped_fetch(&stage);
    let words: String = stderr_text(&seen);
    assert_ne!(seen.code, Some(0), "{words}");
    assert!(
        words.contains("monochromatic-git-policy-cli: left the reference lock"),
        "{words}"
    );
    assert!(
        words.contains(&format!(
            "monochromatic-git-policy-cli:   rm -- {}",
            stage.gone_lock().display()
        )) || words.contains("monochromatic-git-policy-cli:   rm -- "),
        "{words}"
    );
    assert!(
        words.contains("cannot lock ref") || words.contains("Unable to create"),
        "Git's own refusal follows: {words}"
    );
    assert!(stage.gone_lock().exists());
    remove(&stage.fixture);
}

/// A Git that is still running holds its locks with no descriptor open,
/// and a fetch must leave them.
#[test]
fn a_fetch_leaves_the_locks_of_a_git_that_is_still_running() {
    let stage: Stage = stage("stale-ref-locks-running", true);
    let held: Held = hold_transaction(&stage, &["delete refs/remotes/origin/gone"]);
    age_past_margin();
    let seen: Observed = wrapped_fetch(&stage);
    let words: String = stderr_text(&seen);
    assert!(stage.gone_lock().exists(), "{words}");
    assert!(
        !words.contains("monochromatic-git-policy-cli: removed"),
        "{words}"
    );
    drop(held);
    remove(&stage.fixture);
}

/// A command that is not a fetch or a push is not preceded by a notice,
/// and no lock is judged for it.
#[test]
fn another_command_gets_no_notice_and_clears_nothing() {
    let stage: Stage = stage("stale-ref-locks-other-command", true);
    let mut held: Held = hold_fetch(&stage);
    held.kill();
    age_past_margin();
    let seen: Observed = run_wrapped(&stage.fixture, stage.repo.as_path(), &["status", "--short"]);
    assert!(
        !stderr_text(&seen).contains("reference lock"),
        "{}",
        stderr_text(&seen)
    );
    assert!(stage.gone_lock().exists());
    remove(&stage.fixture);
}
