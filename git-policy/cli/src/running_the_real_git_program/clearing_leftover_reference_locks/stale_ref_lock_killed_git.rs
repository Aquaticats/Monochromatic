//! What:
//!  Real Git processes that hold reference locks in a disposable repository and are then killed with `SIGKILL`.
//! Why:
//!  The shape of a lock left by a killed Git is a fact about Git,
//! not about this crate,
//! so the controls produce it with Git:
//!  a `git fetch --prune` held by a `reference-transaction` hook at the point where it has taken its locks,
//! and a `git update-ref --stdin` transaction held after `prepare`.
//! Nothing here touches a real repository (rule THR).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const held = await startFetchHeldByHook(stage); held.kill('SIGKILL'); expect(lockFiles(stage.gitDir)).not.toEqual([]);
//! ```
#![cfg(unix)]

use crate::running_the_real_git_program::clearing_leftover_reference_locks::stale_ref_lock_stage::Stage;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use std::io::{
    BufRead,
    BufReader,
    Write,
};
use std::path::{
    Path,
    PathBuf,
};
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

/// The longest a control waits for a Git it started to reach the point where it holds its locks.
pub const HOLD_PATIENCE: Duration = Duration::from_secs(60);

/// The longest a control here waits for a Git or a helper it started and killed to be reaped.
/// Why:
///  The process is this control's own,
///  so its ending is the control's wait and not a promise of the code:
///  six times `STOP_GRACE`,
///  the grace a stopped child is given before it is killed (`push/child_watch_clock_marks_and_stopping.rs`),
///  because a child the kernel holds is reaped inside that grace,
///  and a control's wait is a multiple of the bound the code owes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KILLED_GIT_DEADLINE = STOP_GRACE.multipliedBy(6);
/// ```
const KILLED_GIT_DEADLINE: Duration = Duration::from_secs(
    monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::STOP_GRACE.as_secs() * 6,
);

/// A Git the control started and must end however the control ends.
pub struct Held {
    /// The Git process,
    /// until the control ends it and takes it out of here.
    child: Option<Child>,
    /// The input of a transaction held open,
    /// kept so the Git does not see the end of its input.
    _input: Option<ChildStdin>,
    /// The process number the hook wrote,
    /// when the Git is held by a hook.
    hook: Option<i32>,
}

impl Held {
    /// The process number of the Git.
    pub fn pid(&self) -> i32 {
        // What: `as_ref` borrows the child out of the `Option` without taking it.
        // Why: the number is read before the control kills the Git, so the value is still there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = this.child; return child.id;
        // ```
        let child: &Child = self.child.as_ref().expect("the Git is still held");
        return i32::try_from(child.id()).expect("process number");
    }

    /// Kill the Git with `SIGKILL` and wait for it,
    /// so it can run no cleanup,
    /// and end its hook.
    pub fn kill(&mut self) {
        // What: `take` moves the child out of its `Option` and leaves `None` behind, so the bounded helper can own it.
        // Why: a field may not be moved out of a value the control still holds, and the wait takes the child by value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = this.child; this.child = undefined;
        // ```
        if let Some(mut child) = self.child.take() {
            child.kill().expect("SIGKILL the Git");
            // What: `wait_within` reaps the Git on this thread at its bound, so a Git the kernel held fails this control
            //       instead of holding the run.
            // Why: `Child::wait` waits with no end.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const reaped = waitWithin(child, KILLED_GIT_DEADLINE);
            // ```
            monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(
                child,
                KILLED_GIT_DEADLINE,
            )
            .expect("reap the Git");
        }
        if let Some(hook) = self.hook.take() {
            // SAFETY: `kill` takes a process number and a signal and touches no memory; the number is the hook of the Git
            // this control started.
            unsafe {
                libc::kill(hook, libc::SIGKILL);
            }
        }
    }
}

/// Whatever the control did,
/// no process it started is left.
impl Drop for Held {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _killed = child.kill();
            let _reaped = monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(
                child,
                KILLED_GIT_DEADLINE,
            );
        }
        if let Some(hook) = self.hook.take() {
            // SAFETY: as above.
            unsafe {
                libc::kill(hook, libc::SIGKILL);
            }
        }
    }
}

/// Wait for a condition,
/// at most `HOLD_PATIENCE`.
fn wait_for(
    what: &str,
    condition: impl Fn() -> bool,
) {
    let started: Instant = Instant::now();
    while !condition() {
        assert!(
            started.elapsed() < HOLD_PATIENCE,
            "gave up waiting for {what}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// A Git command in the stage with no system or global configuration.
///  Every Git this module starts is started from it with `test_support::spawn_owned`,
///  so the Git leads a process group of its own that the test thread's fixtures kill when the thread ends,
///  and the hook or stand-in it leaves behind goes with it (issue 6474).
fn git_command(stage: &Stage) -> Command {
    let mut command: Command = Command::new(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT);
    command
        .current_dir(stage.repo.as_path())
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG)
        .env("GIT_AUTHOR_NAME", "Fixture")
        .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("GIT_COMMITTER_NAME", "Fixture")
        .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid");
    return command;
}

/// The hook that holds a transaction at its `prepared` state,
/// where every lock is taken,
/// and tells which process holds.
const HOLD_HOOK: &str = "#!/bin/sh\nif [ \"$1\" = prepared ] && [ -n \"$STALE_LOCK_READY\" ]; then\n  echo $$ > \"$STALE_LOCK_READY.part\"\n  mv \"$STALE_LOCK_READY.part\" \"$STALE_LOCK_READY\"\n  exec sleep 600\nfi\nexit 0\n";

/// Start `git fetch --prune origin` and hold it at the moment its transaction has taken its locks.
pub fn hold_fetch(stage: &Stage) -> Held {
    let hooks: PathBuf = stage.git_dir.join("hooks");
    executable(
        hooks.join("reference-transaction").as_path(),
        HOLD_HOOK.as_bytes(),
    );
    let mut command: Command = git_command(stage);
    command
        .args(["fetch", "--prune", "--quiet", "origin"])
        .env("STALE_LOCK_READY", stage.ready.as_os_str());
    let child: Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command).expect("start git fetch");
    let mut held: Held = Held {
        child: Some(child),
        _input: None,
        hook: None,
    };
    let ready: PathBuf = stage.ready.clone();
    wait_for("the fetch to take its locks", || {
        return ready.exists();
    });
    held.hook = std::fs::read_to_string(stage.ready.as_path())
        .expect("hook pid")
        .trim()
        .parse::<i32>()
        .ok();
    return held;
}

/// Start `git update-ref --stdin`,
/// send it `commands` and `prepare`,
/// and keep it waiting with its locks held.
pub fn hold_transaction(
    stage: &Stage,
    commands: &[&str],
) -> Held {
    let mut command: Command = git_command(stage);
    command
        .args(["update-ref", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped());
    let mut child: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command)
        .expect("start git update-ref");
    let mut input: ChildStdin = child.stdin.take().expect("the input");
    let output = child.stdout.take().expect("the output");
    let script: String = format!("start\n{}\nprepare\n", commands.join("\n"));
    input
        .write_all(script.as_bytes())
        .expect("send the transaction");
    input.flush().expect("flush the transaction");
    let (tell, hear) = std::sync::mpsc::channel::<()>();
    std::thread::spawn(move || {
        for line in BufReader::new(output).lines().map_while(Result::ok) {
            if line == "prepare: ok" {
                let _told = tell.send(());
            }
        }
    });
    let held: Held = Held {
        child: Some(child),
        _input: Some(input),
        hook: None,
    };
    hear.recv_timeout(HOLD_PATIENCE)
        .expect("the transaction to be prepared");
    return held;
}

/// A long-lived process whose command name is `git`,
/// that holds no lock:
/// a Git that waits for input.
pub fn idle_git(stage: &Stage) -> Held {
    let mut command: Command = git_command(stage);
    command
        .args(["update-ref", "--stdin"])
        .stdin(Stdio::piped());
    let mut child: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command)
        .expect("start git update-ref");
    let input: ChildStdin = child.stdin.take().expect("the input");
    return Held {
        child: Some(child),
        _input: Some(input),
        hook: None,
    };
}

/// Create a regular file with `content`.
pub fn write_file(
    path: &Path,
    content: &str,
) {
    std::fs::create_dir_all(path.parent().expect("parent")).expect("directories");
    std::fs::write(path, content).expect("write the file");
}

/// A helper process of a control,
/// ended when the control ends however it ends.
pub struct Helper(pub Child);

impl Helper {
    /// The process number as the pid files carry it.
    pub fn pid(&self) -> i64 {
        return i64::from(self.0.id());
    }
}

/// Whatever the control did,
/// the helper does not outlive it.
impl Drop for Helper {
    fn drop(&mut self) {
        let _killed = self.0.kill();
        // What: `try_wait` asks whether the child has ended without blocking, and the loop gives up at the control's
        //       deadline, where `wait_within` would take the child by value and a field cannot be moved out of a value
        //       being dropped.
        // Why: `Child::wait` waits with no end, and a helper the kernel held would hold the whole run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const began = Date.now();
        // while (Date.now() - began < KILLED_GIT_DEADLINE) {
        //   if (this.child.tryWait() !== undefined) return;
        //   sleep(LOOK_INTERVAL);
        // }
        // ```
        let began: Instant = Instant::now();
        while began.elapsed() < KILLED_GIT_DEADLINE {
            match self.0.try_wait() {
                Ok(Some(_status)) => return,
                Ok(None) => std::thread::sleep(
                    monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::LOOK_INTERVAL,
                ),
                Err(_error) => return,
            }
        }
    }
}

/// A judge that sees the processes of this kernel completely,
/// takes any lock as old enough,
/// and trusts local disks.
///  The scan for open holders is given no process:
/// every control of this module plants the processes it judges,
/// and a scan of the whole machine would let another program's Git veto a clearance
/// (a non-dumpable process denies its descriptors to its own account);
/// the veto keeps its own controls,
/// which name the holder they plant.
pub fn judge() -> crate::running_the_real_git_program::clearing_leftover_reference_locks::judging_one_reference_lock::Judge{
    return crate::running_the_real_git_program::clearing_leftover_reference_locks::judging_one_reference_lock::Judge {
        margin: Duration::ZERO,
        boot: None,
        scan_scope: Some(Vec::new()),
        ..crate::running_the_real_git_program::clearing_leftover_reference_locks::judging_one_reference_lock::Judge::here()
    };
}

/// Make a new commit and start `git push origin main`,
/// held at the moment its transaction has taken the lock of the tracking reference,
/// which is after the remote has taken the commit.
pub fn hold_push(stage: &Stage) -> Held {
    git(
        stage.repo.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=ahead"],
    );
    let hooks: PathBuf = stage.git_dir.join("hooks");
    executable(
        hooks.join("reference-transaction").as_path(),
        HOLD_HOOK.as_bytes(),
    );
    let mut command: Command = git_command(stage);
    command
        .args(["push", "--quiet", "origin", "main"])
        .env("STALE_LOCK_READY", stage.ready.as_os_str());
    let child: Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command).expect("start git push");
    let mut held: Held = Held {
        child: Some(child),
        _input: None,
        hook: None,
    };
    let ready: PathBuf = stage.ready.clone();
    wait_for("the push to take its locks", || {
        return ready.exists();
    });
    held.hook = std::fs::read_to_string(stage.ready.as_path())
        .expect("hook pid")
        .trim()
        .parse::<i32>()
        .ok();
    return held;
}

/// The command that runs real Git in the stage the way the wrapper's own runners start it:
/// no system or global configuration,
/// the stage as the working directory.
pub fn plain_git(
    stage: &Stage,
    arguments: &[&str],
) -> Command {
    let mut command: Command = git_command(stage);
    command.args(arguments);
    return command;
}
