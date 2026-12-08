//! What:
//!  The native Git command every control starts,
//! its bound,
//! the read that keeps its two streams in files,
//! and the words a failure prints.
//! Why:
//!  A native Git waiting on something a control cannot see
//! (a lock another program holds,
//! a hook that never answers,
//! a mount that stopped answering)
//! held the conclusion control until the runner's five-minute stop ended the run,
//! naming nothing (2026-11-11).
//!  A bound alone is not enough:
//! `Command::output` returns only when the captured pipes reach end of file,
//! and `timeout` ends Git alone,
//! so a program that a hook of Git started keeps the pipe open past the bound
//!  and the wait outlives it.
//! Both are decided here,
//! so every read of native Git in this harness is bounded and says what it waited for.

use super::support::hermetic;
use crate::supervisor_kills::take_kill;
/// The mark a thread of this process holds on a command while it waits for it,
/// and the message of a kill the supervisor made.
use crate::supervisor_registry::{
    Occupied,
    waiting_for,
};
use crate::support_fixture_service::Fixture;
/// What the answer of a wait that did not hand back a status promises this read of native Git.
use crate::support_native_git_command_failure_words::WhatTheAnswerPromises;
use crate::support_native_git_command_failure_words::what_the_answer_promises;
use crate::support_observation::TIMED_OUT_SIGNAL;
use crate::support_program_names_and_time_bound::{
    NATIVE_GIT_BOUND_SECONDS,
    REAL_GIT,
};
use git_policy_cli::process::child_waited_for_within_a_ceiling::wait_within;
use std::ffi::OsStr;
use std::io::{
    Read,
    Seek,
};
use std::os::unix::process::ExitStatusExt as _;
use std::path::Path;
use std::process::{
    Child,
    Command,
    ExitStatus,
    Output,
    Stdio,
};

/// What:
///  The same invocation sent straight to real Git,
/// as the comparison oracle,
/// with a bound of its own.
/// Why a bound:
///  A native Git waiting on something a control cannot see
/// (a lock another program holds,
/// a hook that never answers,
/// a mount that stopped answering)
/// held the control until the runner's five-minute stop ended the run,
/// naming nothing (2026-11-11,
/// the conclusion control of the landing states).
/// A control that must hold the child itself,
/// or read how Git itself ended,
/// starts `direct_held` instead:
/// `timeout` stands between that control and Git
/// and reports its own ending.
pub fn direct(fixture: &Fixture) -> Command {
    return native_git_bound(fixture, NATIVE_GIT_BOUND_SECONDS);
}

/// Real Git with the fixture's hermetic environment,
/// and no `timeout` in front of it,
/// for a control that holds the child (a foreign holder's commit)
/// or reads the signal Git itself ended of (a `SIGPIPE`,
/// a `SIGKILL` of its own).
/// Every other command of this harness carries a bound:
/// see `direct`.
pub fn direct_held(fixture: &Fixture) -> Command {
    let mut command: Command = Command::new(REAL_GIT);
    hermetic(&mut command, fixture, OsStr::new("/usr/bin:/bin"));
    return command;
}

/// A `timeout` that ends the real Git it starts at `seconds`,
/// under the fixture's hermetic environment.
pub fn native_git_bound(
    fixture: &Fixture,
    seconds: &str,
) -> Command {
    if seconds == NATIVE_GIT_BOUND_SECONDS {
        // The shared bound is the supervisor's; its thread finds the command among the test's children once it runs.
        crate::supervisor_monitor::ensure_monitor();
    }
    let mut command: Command = Command::new("/usr/bin/timeout");
    command.arg("--signal=KILL").arg(seconds).arg(REAL_GIT);
    hermetic(&mut command, fixture, OsStr::new("/usr/bin:/bin"));
    return command;
}

/// What:
///  Runs one prepared native Git command in `directory` to its end,
/// bounded at `bound` seconds,
/// with its two streams kept in files under the fixture.
/// Why files and not `Command::output`:
///  A captured pipe reaches end of file only when every process holding its write end is gone,
/// and `timeout` ends Git alone:
/// a hook's descendant that inherited the pipe outlives it,
/// so the wait for the output outlives the bound and the diagnostic naming the command never arrives.
/// A regular file has no such reader.
/// Why the wait is on the child's own exit:
///  a command's end is the event this harness waits for,
///  and the bound the command's line states is the supervisor's when it is the shared one:
///  the progress guard ends a command that shows nothing,
///  and it says why in a message this wait claims before it judges the status (`take_kill`).
///  So the seconds in the line stop a hang and are never the finding.
/// # Panics
///  With the supervisor's message when it ended the command;
///  a tree that showed nothing for its window,
///  or one that burned its processor budget.
///  When `timeout` ended the command at `bound`:
///  the failure names the arguments,
///  the directory and the bound,
///  so a control that met a Git waiting on something it cannot see says which one it was.
pub fn native_git_output(
    fixture: &Fixture,
    command: &mut Command,
    directory: &Path,
    bound: &str,
) -> Output {
    let line: String = spelled(command);
    let bounded: String = format!("/usr/bin/timeout --signal=KILL {bound} {REAL_GIT}");
    assert!(
        line == bounded || line.starts_with(format!("{bounded} ").as_str()),
        "this control asks for the failure of a command bounded at {bound} s and starts {line} instead: every read of native Git here keeps its stream in a file, so it must carry the bound in its own command line"
    );
    let mut stdout: std::fs::File =
        tempfile::tempfile_in(&fixture.root).expect("a file for standard output");
    let mut stderr: std::fs::File =
        tempfile::tempfile_in(&fixture.root).expect("a file for standard error");
    // What: the child itself, rather than `status()`, which reaps it with no number to claim its kill by.
    // Why:  a kill the supervisor made must be reported by the thread that ran the command, so this wait
    //       keeps the number and claims the message before it reads any field of the answer.
    //       `spawn_owned` owns the child for this test thread, so a control that fails still ends it.
    command
        .current_dir(directory)
        .stdin(Stdio::null())
        .stdout(Stdio::from(
            stdout.try_clone().expect("standard output file"),
        ))
        .stderr(Stdio::from(
            stderr.try_clone().expect("standard error file"),
        ));
    let child: Child = crate::test_process_owner::spawn_owned(command).expect("native Git starts");
    let id: u32 = child.id();
    // What: the mark saying this thread is waiting for that command, held until its ending is read.
    // Why:  the monitor aborts the process over a kill nobody claims, and this thread is the one that
    //       claims it, however long this host takes to schedule the thread.
    let _waiting: Occupied = waiting_for(id);
    // What: `wait_within` waits for this read of native Git, with a ceiling of the bound its own command line states
    //       (which `line_bound_of` reads from the `/usr/bin/timeout --signal=KILL <seconds>` the assert above requires)
    //       plus `REAPING`, the window this harness gives a command it ended.
    // Why:  the line's `timeout` and this wait would otherwise come due at the same instant, and the status the assertion
    //       below reads, which names the command and the bound, would be lost to this wait's own `TimedOut`.
    let line_bound: std::time::Duration =
        crate::support_observation_bound::line_bound_of(command).kept;
    let grace: std::time::Duration = crate::support_observation_bound::REAPING;
    let status: ExitStatus = match wait_within(child, line_bound + grace) {
        Ok(status) => status,
        // What: the ending of a read whose own status this wait never read, said by what the answer promises.
        // Why:  the wait answers the same `TimedOut` for a command the kernel had already ended and for one it could not
        //       end, and the sentence a control reads must say which one it was.
        Err(error) => match what_the_answer_promises(&error) {
            WhatTheAnswerPromises::ItsOwnWords
            | WhatTheAnswerPromises::OnlyTheHarnessesWords
            | WhatTheAnswerPromises::AWaitThatFailed => panic!(
                "native Git {line} in {} was not reaped within its {bound} s bound and {} s more: {error}",
                directory.display(),
                grace.as_secs()
            ),
        },
    };
    // The supervisor ended it: a loop or a tree that showed nothing, with the reason and the tasks of the tree.
    if let Some(message) = take_kill(id) {
        panic!("{message}");
    }
    assert_ne!(
        status.signal(),
        Some(TIMED_OUT_SIGNAL),
        "native Git {line} in {} was ended at its {bound} s bound: the control was waiting for Git to answer, so no field of what it would have answered can be compared, and the run fails here naming it instead of holding the run",
        directory.display()
    );
    return Output {
        status,
        stdout: read_from_start(&mut stdout),
        stderr: read_from_start(&mut stderr),
    };
}

/// Real Git run in `directory` under the bound of one fixture command,
/// with its two streams kept in files.
pub fn native_git<S: AsRef<OsStr>>(
    fixture: &Fixture,
    directory: &Path,
    arguments: &[S],
) -> Output {
    return native_git_within(fixture, directory, arguments, NATIVE_GIT_BOUND_SECONDS);
}

/// Real Git run in `directory` under `bound` seconds,
/// with its two streams kept in files.
/// A control that means to meet a bound it reaches in a moment states its own.
pub fn native_git_within<S: AsRef<OsStr>>(
    fixture: &Fixture,
    directory: &Path,
    arguments: &[S],
    bound: &str,
) -> Output {
    let mut command: Command = native_git_bound(fixture, bound);
    command.args(arguments);
    return native_git_output(fixture, &mut command, directory, bound);
}

/// Everything a file holds,
/// read from its start.
pub fn read_from_start(file: &mut std::fs::File) -> Vec<u8> {
    let mut bytes: Vec<u8> = Vec::new();
    if file.seek(std::io::SeekFrom::Start(0)).is_ok() {
        let _read = file.read_to_end(&mut bytes);
    }
    return bytes;
}

/// A command line as a person reads it:
///  the program and then each argument,
///  separated by spaces.
pub fn spelled(command: &Command) -> String {
    let mut words: Vec<String> = vec![command.get_program().to_string_lossy().into_owned()];
    words.extend(command.get_args().map(|argument| {
        return argument.to_string_lossy().into_owned();
    }));
    return words.join(" ");
}
