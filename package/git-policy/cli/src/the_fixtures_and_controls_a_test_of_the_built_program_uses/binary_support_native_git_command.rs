//! What:
//!  The native Git command every control starts,
//! its bound,
//! the read that keeps its two streams in files,
//! and the words a failure prints.
//! Why:
//!  A native Git waiting on something a control cannot see
//! (a lock another program holds,
//! a hook that never answers,
//! a mount that stopped answering) held the conclusion control until the runner's five-minute stop ended the run,
//! naming nothing (2026-11-11).
//!  A bound alone is not enough:
//! `Command::output` returns only when the captured pipes reach end of file,
//! and `timeout` ends Git alone,
//! so a program that a hook of Git started keeps the pipe open past the bound
//!  and the wait outlives it.
//! Both are decided here,
//! so every read of native Git in this harness is bounded and says what it waited for.

use super::support::{
    hermetic,
    put_bound,
};
use crate::support_fixture_service::Fixture;
use crate::support_observation::TIMED_OUT_SIGNAL;
use crate::support_observation_bound::{
    line_bound_of,
    wait_under_bound,
};
use crate::support_observation_bound_what_the_wait_answers_with::{
    Ending,
    LineBound,
};
use crate::support_program_names_and_time_bound::{
    COMMAND_BOUND_VARIABLE,
    NATIVE_GIT_BOUND_SECONDS,
    REAL_GIT,
};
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
/// a mount that stopped answering) held the control until the runner's five-minute stop ended the run,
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
    let mut command: Command = Command::new(REAL_GIT);
    hermetic(&mut command, fixture, OsStr::new("/usr/bin:/bin"));
    put_bound(&mut command, seconds);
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
    let bound_seconds: u64 = bound.parse().expect("a bound is whole seconds");
    let line_bound: LineBound = line_bound_of(command);
    assert_eq!(
        command.get_program(),
        REAL_GIT,
        "this control asks for the failure of a command bounded at {bound} s and starts {line} instead: every read of native Git here is real Git"
    );
    assert_eq!(
        line_bound.kept,
        std::time::Duration::from_secs(bound_seconds),
        "this control asks for the failure of a command bounded at {bound} s and starts {line} instead: every read of native Git here keeps its stream in a file, so it must carry the bound the wait reads"
    );
    assert_eq!(
        line_bound.stated, None,
        "the harness's own wait keeps this bound, so no program in the line states one"
    );
    command.env_remove(COMMAND_BOUND_VARIABLE);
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
    let child: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(command).expect("native Git starts");
    let id: u32 = child.id();
    let group: libc::pid_t =
        libc::pid_t::try_from(id).expect("a process ID fits the pid type");
    // What: the harness's own wait keeps the bound this command carries, ending the whole group at it.
    // Why:  a `timeout` in front would pass no bytes that are not text on uutils coreutils
    //       and would exit 124 where this wait ends the command with `SIGKILL`.
    let answer = wait_under_bound(child, Some(group), line_bound, &[]);
    // The supervisor ended it: a loop or a tree that showed nothing, with the reason and the tasks of the tree.
    if let Some(message) = answer.supervisor_message {
        panic!("{message}");
    }
    if answer.ending == Ending::AtTheBound || answer.status.signal() == Some(TIMED_OUT_SIGNAL) {
        panic!(
            "native Git {line} in {} was ended at its {bound} s bound: the control was waiting for Git to answer, so no field of what it would have answered can be compared, and the run fails here naming it instead of holding the run",
            directory.display()
        );
    }
    return Output {
        status: answer.status,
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
