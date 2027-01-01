//! What:
//!  Running a wrapped command with a time bound and reading what it did:
//! its exit status,
//! its output without the wait notices and hints,
//! and the settling of the service work it started.
//! Why:
//!  The reading of a run needs no fixture beyond its directory,
//! so it lives in a file of its own that the helpers that start commands import.
//!  The bound is this wait's own promise and this wait keeps it:
//! `binary_support_observation_bound.rs` reads the bound the command's own line states,
//! ends the whole process group at it,
//! reaps the command,
//! reads the two pipes under one stated grace,
//! and says who ended the command;
//! this file is the faces a control calls.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const observed = observeRaw(command); // { code, stdout, stderr, signal }
//! ```

/// What:
///  `crate::supervisor` is the hang guard:
///  the limits it judges a command by (`Limits`),
///  and the call that puts a command the control started itself under a control's own limits
///  (`watch_while_running`).
/// Why:
///   A command is judged under limits somebody states,
///  and a control whose own work needs more processor time than the shared figure allows states its own here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Limits, watchWhileRunning } from './binary_supervisor.ts';
/// ```
use crate::supervisor_limits::Limits;
use crate::supervisor_monitor::watch_while_running;
use crate::support_observation_bound::{
    line_bound_of,
    spelled_command,
    wait_under_bound,
};
use crate::support_observation_bound_what_the_wait_answers_with::{
    Answer,
    LineBound,
};
use crate::support_program_names_and_time_bound::{
    REAL_GIT,
    TIME_BOUND_SECONDS,
};
/// What:
///  `spawn_owned` starts this file's command in a process group of its own,
///  and hands that group to the test thread's fixtures,
///  so a failing assertion cannot leave the command or what it starts running.
/// Why:
///   The group this file states on the command already makes what it starts die with it;
///  the thread's fixtures are what end both however the control ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnOwned } from './binary_support_fixture_directories.ts';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use std::ffi::{
    OsStr,
    OsString,
};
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
use std::time::Duration;

/// The signal `timeout --signal=KILL` re-raises on itself when the bound it was given was hit:
///  it kills the command,
///  then re-raises the same signal on itself.
/// Why it is here:
///  the helpers that run a command under `/usr/bin/timeout` and read its status back need the mark
///  (`native_git_output`,
///  and `binary_resolution_tests` for a forwarding loop);
///  the shared wait never decides an ending from it alone,
///  because a command that kills itself with `SIGKILL` shows the same signal,
///  so the wait reads the status beside the bound the command's own line states,
///  and only a death at or after that bound is the bound's (`observe_with`).
pub const TIMED_OUT_SIGNAL: i32 = 9;

/// What one finished process showed its caller.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Observed {
    /// Exit code,
    ///  absent when a signal ended the process.
    pub code: Option<i32>,
    /// Exact standard output bytes.
    pub stdout: Vec<u8>,
    /// Exact standard error bytes.
    pub stderr: Vec<u8>,
}

/// The bytes without their additive `"hint"` fields.
///  Most binary tests pin the incumbent's event shape,
/// which has no hint;
///  the hint text is checked by tests that use `observe_raw`.
pub fn without_hint_fields(bytes: &[u8]) -> Vec<u8> {
    let marker: &[u8] = b",\"hint\":\"";
    let mut kept: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut index: usize = 0;
    while index < bytes.len() {
        if bytes[index..].starts_with(marker) {
            index += marker.len();
            while index < bytes.len() && bytes[index] != b'"' {
                index += if bytes[index] == b'\\' { 2 } else { 1 };
            }
            index += 1;
        } else {
            kept.push(bytes[index]);
            index += 1;
        }
    }
    return kept;
}

/// How every wait notice of the wrapper begins (`wait_progress.rs`,
/// `service_index_lock.rs`).
pub const WAIT_NOTICE_PREFIX: &[u8] = b"monochromatic-git-policy-cli: still waiting for ";

/// How the commit service's shorter notice begins,
/// the one a client whose own commit may be on the branch already reads (`service_busy.rs`).
/// The notice goes on with the command the service is inside,
/// after a comma,
/// so the prefix ends where the fixed words do.
pub const SERVICE_INSIDE_WRITE_NOTICE_PREFIX: &[u8] =
    b"monochromatic-git-policy-cli: this commit is inside a write of the commit service";

/// How the commit service's longer warning begins,
/// the one a client queued behind that write reads after minutes (`service_busy.rs`).
pub const SERVICE_STUCK_WRITE_NOTICE_PREFIX: &[u8] =
    b"monochromatic-git-policy-cli: the commit service has been inside a write ";

/// How the line starts that `git worktree add` prints when it is still running after a few seconds
/// (`add_standing_notice.rs` writes it).
pub const ADD_STANDING_NOTICE_PREFIX: &[u8] =
    b"monochromatic-git-policy-cli: `git worktree add` is still running after ";

/// What:
///  Whether a line is one of the notices a wait of the wrapper prints.
/// Why:
///   A control that means the wrapper's words and not the host's speed drops the same lines these
///  notices are written with.
pub fn is_a_wait_notice(line: &[u8]) -> bool {
    for prefix in [
        WAIT_NOTICE_PREFIX,
        SERVICE_INSIDE_WRITE_NOTICE_PREFIX,
        SERVICE_STUCK_WRITE_NOTICE_PREFIX,
        ADD_STANDING_NOTICE_PREFIX,
    ] {
        if line.starts_with(prefix) {
            return true;
        }
    }
    return false;
}

/// What:
///  The bytes without the lines that are notices about a wait.
/// Why:
///  A step that outlasts its notice grace (5 seconds for a query,
/// 10 for a bulk step) prints a notice on standard error however healthy it is,
/// and a loaded host stretches any step past that.
/// The commit service tells a client whose own commit is in its branch write that it is inside it,
/// which the owner asked for (2026-11-04,
/// "Short extra wait":
/// the commit may be on the branch already,
/// so the client is told when the write starts),
/// and a beat falls inside a write a loaded host stretched past a second even when the commit lands,
/// so a control that means the words drops that notice;
/// it is a sign of the host's speed and not of the command's.
/// The longer warning of the same write,
/// which a client queued behind it reads after minutes,
/// goes too.
/// A control that compares the wrapper's diagnostics with native Git's words means the words,
/// not that the host was fast,
/// so it compares what is left.
/// Only a line that is a wait notice goes;
/// every other line stays,
/// and a control that asserts a notice reads the raw bytes.
pub fn without_wait_notices(bytes: &[u8]) -> Vec<u8> {
    return bytes
        .split_inclusive(|byte| {
            return *byte == b'\n';
        })
        .filter(|line| {
            return !is_a_wait_notice(line);
        })
        .flatten()
        .copied()
        .collect();
}

/// What:
///  Run a command to completion under the bound its own line states and observe it without its hint fields,
///  feeding `input` to its standard input.
/// Why:
///  The bound,
///  the ending and the pipes are kept by `observe_with`,
///  once for this face and the two below it.
///
/// # Panics
///  As `observe_raw`.
pub fn observe(
    command: &mut Command,
    input: &[u8],
) -> Observed {
    let raw: Observed = observe_raw(command, input);
    return Observed {
        code: raw.code,
        stdout: without_hint_fields(raw.stdout.as_slice()),
        stderr: without_hint_fields(raw.stderr.as_slice()),
    };
}

/// What a command run under the shared test hang guard (`TIME_BOUND_SECONDS`) asks the wrapper to do,
/// read the way the wrapper reads it.
pub enum SharedBoundMisuse {
    /// A commit the wrapper lands through its transaction.
    CommitTransaction,
    /// A `--help` that makes Git render a manual page through `man` and the groff programs.
    ManualPage,
}

/// What:
///  Whether `command` runs under the shared bound (`timeout --signal=KILL 5 <program> <arguments>`) with
///  arguments that need a longer bound or a stub instead;
/// absent for any other command.
/// Why:
///  The shared hang guard is for single Git commands,
/// and is not a limit on how long the wrapper may take.
///  A landed commit starts 40 Git processes and makes 36 sync calls (`binary_budget_tests.rs`),
/// against one process for direct Git,
/// and a manual page starts 9 more
///  (`man`,
/// `preconv`,
/// `tbl`,
/// `nroff`,
/// `col`,
/// `groff`,
/// `troff`,
/// `grotty`),
/// so under host load either one can pass the bound while the policy it is there to test works.
/// This check does not depend on timing,
/// so a misuse fails on every host,
/// loaded or quiet,
/// instead of once a day on a busy one.
/// The check judges a line that runs the wrapper:
/// a line whose program is real Git runs one command whose whole work is its own process tree,
/// so the guard judges it correctly and the commit it makes is no transaction of a service.
/// Every read of native Git in this harness names real Git as its program
/// (`native_git_bound` and `direct_held`,
///  `binary_support_native_git_command.rs`),
/// while a wrapped command names the fixture's link to the wrapper.
pub fn shared_bound_misuse(command: &Command) -> Option<SharedBoundMisuse> {
    let bound: Duration = line_bound_of(command).kept;
    if bound
        != Duration::from_secs(
            TIME_BOUND_SECONDS
                .parse::<u64>()
                .expect("the shared bound is whole seconds"),
        )
    {
        return None;
    }
    let program: &OsStr = command.get_program();
    let arguments: Vec<OsString> = command.get_args().map(OsStr::to_os_string).collect();
    let wrapped: &[OsString] = arguments.as_slice();
    if program == REAL_GIT {
        // What: a line that starts real Git itself, and never the wrapper.
        // Why: its work is its own tree, which is what the guard reads, so no commit of it is a
        //      landed transaction running outside the command.
        return None;
    }
    let stripped = git_policy_cli::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::wrapper_invocation::strip_wrapper_controls(wrapped);
    if stripped.layout.outcome
        != git_policy_cli::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments::GlobalOutcome::Command
    {
        return None;
    }
    let region: &[OsString] =
        git_policy_cli::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::wrapper_invocation::command_region(&stripped);
    let word: &[u8] = git_policy_cli::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::wrapper_invocation::command_word(&stripped);
    if word == b"commit"
        && git_policy_cli::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_commit::parse_commit_region(region, &[]).is_ok_and(
            |facts| {
                return !facts.dry_run;
            },
        )
    {
        return Some(SharedBoundMisuse::CommitTransaction);
    }
    let has_manual_stub: bool = Path::new(program).parent().is_some_and(|directory| {
        return directory.join("man").exists();
    });
    let asks_for_help: bool = region
        .iter()
        .take_while(|token| {
            return *token != "--";
        })
        .any(|token| {
            return token == "--help";
        });
    if word != b"monochromatic-git-policy-cli"
        && word != b"cli-git"
        && asks_for_help
        && !has_manual_stub
    {
        return Some(SharedBoundMisuse::ManualPage);
    }
    return None;
}

/// What:
///  Waits for a spawned child with its input and its output moving from the first moment,
/// claims the supervisor's kill of it
///  if there is one,
/// and only then runs `cleanup`.
/// Why:
///   The input is written by a thread of its own,
/// so a child that fills its output before it reads all its input is not deadlocked by the test,
/// and both pipes are drained on threads:
/// a command that writes much is not idle.
///  The kill is claimed before the cleanup because the cleanup can take longer than the grace in which an unclaimed kill
///  aborts the process.
///  This child is not one this module started and leads no process group of its own,
///  so `LineBound::UNSTATED` ends the child alone;
///  the supervisor's controls use this wait for a child they spawn themselves.
///
/// # Panics
///  With the supervisor's message when it ended the command.
///  When a process that outlived the child still holds one of its pipes after `PIPE_GRACE`.
pub fn supervised_wait(
    child: Child,
    input: &[u8],
    cleanup: impl FnOnce(),
) -> Output {
    let answer: Answer = wait_under_bound(child, None, LineBound::UNSTATED, input);
    // The supervisor ended it:
    // a loop or a deadlock,
    // with the reason and the tasks of the tree in the message.
    if let Some(message) = answer.supervisor_message {
        panic!("{message}");
    }
    cleanup();
    answer.refuse_a_second_ending("the command this control started", None);
    return Output {
        status: answer.status,
        stdout: answer.stdout,
        stderr: answer.stderr,
    };
}

/// Run a command to completion with every byte of its output kept,
///  feeding `input` to its standard input.
/// # Panics
///  When the command is a commit transaction or a manual page under the shared bound;
///  see `shared_bound_misuse`.
///  When the supervisor ended the command,
///  with the supervisor's message.
///  When this wait ended the command at the bound,
///  or a process that outlived the command still holds one of its pipes;
///  see `Answer::refuse_a_second_ending`.
pub fn observe_raw(
    command: &mut Command,
    input: &[u8],
) -> Observed {
    return observe_with(command, input, true, None);
}

/// What:
///  Run a command to completion under limits the control states for it,
///  and observe it without its hint fields.
/// Why:
///  Every other command runs under the limits the tests share (`supervisor::SHARED`),
///  whose processor budget is sized for the work of one Git command.
///  A control whose own command must read many times its own executable to answer makes more work
///  than that figure allows,
///  and a loaded host makes the same reads cost more processor time still:
///  the self-exclusion control of `binary_resolution_tests.rs` makes one start read
///  1,293,394,560 bytes of its own image on 2026-11-27,
///  and issue 6547 records such a start ended at 10.0 s of processor time (a slow start read as a loop).
///  A control that states its own limits says how much its command may use,
///  so the shared figure never decides it,
///  and the monitor still ends a command that really loops (`Limits`,
///  `binary_supervisor_limits.rs`).
///
/// # Panics
///  As `observe_raw`.
pub fn observe_under(
    command: &mut Command,
    input: &[u8],
    limits: Limits,
) -> Observed {
    return observe_with(command, input, true, Some(limits));
}

/// What:
///  Run a command to completion and observe it without waiting for the after-commit work the commit service runs.
/// Why:
///  Every observed command waits for that work (`settle_service_work`),
/// because most controls read what the push or the upkeep did after the command returned.
/// A control about what the command itself said,
/// or about the service's first attempt at a step whose record the service tries again at the end of a claim's lease,
/// would wait minutes for tries it does not mean to read,
/// and a lease is 120 seconds (`CLAIM_LEASE`).
///
/// # Panics
///  As `observe_raw`.
pub fn observe_without_waiting_for_the_after_commit_work(
    command: &mut Command,
    input: &[u8],
) -> Observed {
    return observe_with(command, input, false, None);
}

/// What:
///  The body the three faces above share:
///  one run of a command,
///  the limits it is judged by,
///  and the wait for the after-commit work given or refused.
/// Why:
///  The faces differ only in those two and in the descriptor they hand,
/// so the bound,
/// the misuse check and the reading live once.
///  `limits` are a control's own (`observe_under`),
///  entered for the command the moment it exists so no look of the monitor can judge it by another figure first,
///  or `None` to leave it to the monitor's own finding of the shared bound.
///  The command leads a process group of its own,
///  which is the group the bound ends;
///  `timeout` makes such a group for itself a moment after it starts (`setpgid` in its own process),
///  and this wait makes it before the command runs,
///  so the group it ends is one it made.
///  The line's own `timeout` and this wait keep one value and the same start
///  (`remaining_of`):
///  this wait's deadline is the earlier of the two,
///  and a command its own `timeout` ends at that bound is still the bound's doing (`Ending::AtTheBound`).
///  The bounds the line states and the wait keeps go to the wait as one value (`line_bound_of`),
///  so an exit this wait reads before that deadline names the same ending
///  (`ending_of_an_exit_read_first`).
///
/// # Panics
///  When the command is a commit transaction or a manual page under the shared bound;
///  see `shared_bound_misuse`.
///  When the supervisor ended the command,
///  with the supervisor's message.
///  When this wait ended the command at the bound,
///  or a pipe the command's output came through is still held;
///  see `Answer::refuse_a_second_ending`.
fn observe_with(
    command: &mut Command,
    input: &[u8],
    waiting_for_the_after_commit_work: bool,
    limits: Option<Limits>,
) -> Observed {
    let line: LineBound = line_bound_of(command);
    let misuse: Option<SharedBoundMisuse> = shared_bound_misuse(command);
    command.env_remove(crate::support_program_names_and_time_bound::COMMAND_BOUND_VARIABLE);
    match misuse {
        Some(SharedBoundMisuse::CommitTransaction) => panic!(
            "a commit under the shared bound: the work of a landed commit happens in the commit service, outside the command's \
             process tree, so the supervisor would see a tree that waits and end it; run it with `run_commit` (the {}-second \
             wall-clock bound of binary_commit_tests.rs)",
            super::commit::COMMIT_BOUND_SECONDS
        ),
        Some(SharedBoundMisuse::ManualPage) => panic!(
            "a `--help` under the shared bound renders a manual page through man and groff (9 process starts) that is Git's \
             work and the host's `man`; put an executable `man` stub in the fixture's bin directory first (`stub_manual_viewer`)"
        ),
        None => {}
    }
    let spelled: String = spelled_command(command);
    let directory: Option<PathBuf> = command.get_current_dir().map(Path::to_path_buf);
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let child: Child = spawn_owned(command).expect("process starts");
    let child_id: u32 = child.id();
    // What: the control's own limits, entered for this command before any look of the monitor judges it.
    // Why:  the monitor finds the commands the tests share by their own line and watches them under the shared
    //       limits; a command a control states limits for is registered here first, and the entry in the registry
    //       under those limits is the one every later look uses.
    //       A command that ended before these microseconds went by needs no watching whatever.
    if let Some(own_limits) = limits {
        let _watched: bool = watch_while_running(child_id, own_limits);
    }
    let group: libc::pid_t =
        libc::pid_t::try_from(child_id).expect("a process ID fits the pid type");
    if limits.is_none() && line.kept == crate::supervisor_limits::SHARED.backstop {
        let _watched: bool = watch_while_running(child_id, crate::supervisor_limits::SHARED);
    }
    let answer: Answer = wait_under_bound(child, Some(group), line, input);
    // The supervisor ended it: a loop or a deadlock, and its message names the reason and the tasks of the tree.
    //  The wait claimed that message before it reaped the command,
    //  and the cleanup runs after it here, because the cleanup can take longer than the grace in which an
    //  unclaimed kill aborts the process.
    if let Some(message) = answer.supervisor_message {
        panic!("{message}");
    }
    if waiting_for_the_after_commit_work && let Some(at) = directory.as_deref() {
        settle_service_work(at);
    }
    answer.refuse_a_second_ending(spelled.as_str(), directory.as_deref());
    return Observed {
        code: answer.status.code(),
        stdout: answer.stdout,
        stderr: answer.stderr,
    };
}
use crate::support_observation_waiting_for_the_after_commit_work::settle_service_work;

/// The controls of the wait above:
/// the endings a command can come back with,
/// a pipe a descendant holds,
/// and a command that writes more than a pipe holds.
#[cfg(test)]
#[path = "binary_support_observation_tests.rs"]
mod tests;
