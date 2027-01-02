//! What:
//!  Runs the checks call of the second machine as a child process of the gate,
//!  and ends it when the gate ends.
//! Why:
//!  The child is the gate's own command with the `checks` step,
//!  so the second machine is made,
//!  given its end and destroyed by the same code as every machine of the gate.
//!  It writes to a file and not to a pipe:
//!  a gate that is killed leaves it able to finish printing and to destroy its machine.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { spawn } from 'node:child_process';
//! ```

/// Import the host log folder's file handling.
/// What:
///  `fs` is the standard library's file module;
///  `File` is one open file.
/// Why:
///  the child's output,
///  marker and answer are files in the call's log folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { promises as fs } from 'node:fs';
/// ```
use std::fs::{
    self,
    File,
};
/// Import the Unix setting that starts the child in a process group of its own.
/// What:
///  `CommandExt` adds `process_group` to `Command`;
///  it is a trait,
///  so its method exists only once imported.
/// Why:
///  a terminal's interrupt then reaches the child once,
///  from the gate,
///  and not a second time that would cut its destroy short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn(program, args, { detached: true });
/// ```
use std::os::unix::process::CommandExt;
/// Import the owned and borrowed path types.
/// What:
///  `PathBuf` owns a path as `String` owns text;
///  `Path` is its borrowed view.
/// Why:
///  file names are built from the log folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the process starter.
/// What:
///  `Command` describes a program to start,
///  `Child` is the started one and `Stdio` says where its streams go.
/// Why:
///  the second machine's call is a process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn, ChildProcess } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    Stdio,
};
/// Import the sleep between two looks and the clock that bounds them.
/// What:
///  `Duration` is a length of time and `Instant` a monotonic clock reading;
///  both are standard library.
/// Why:
///  every wait here has a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startedAt = performance.now();
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import the process group signal.
/// What:
///  `rustix` is a safe layer over Linux system calls;
///  `kill_process_group` signals every process of one group,
///  `Pid` is its number and `Signal` the signal.
/// Why:
///  ending the call has to reach the programs it started too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(-pid, 'SIGTERM');
/// ```
use rustix::process::{
    Pid,
    Signal,
    kill_process_group,
};

/// Import the bounds of the steps a checks call runs.
/// What:
///  each is the bound its step is already given,
///  as a number of milliseconds.
/// Why:
///  the waits on the child are added up from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PREPARE_TIMEOUT_MS } from './remote_machine_steps';
/// ```
use crate::guest_options_bounds::{
    HOST_COMMAND_TIMEOUT_MS,
    RECIPE_STEP_TIMEOUT_MS,
};
/// Import the bounds of the machine's preparation and of following a script.
use crate::remote_machine_steps::{
    FOLLOW_FINISH_MARGIN_MS,
    PREPARE_TIMEOUT_MS,
};
/// Import the records and the interface this process implements.
/// What:
///  the types of the checks machine file.
/// Why:
///  this is the production side of `RunningChecks`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RunningChecks, ChecksCallEnd } from './remote_verdict_checks_machine';
/// ```
use crate::remote_verdict_checks_machine::{
    ChecksCallEnd,
    ChecksMachineHad,
    ChecksMachineRequest,
    RunningChecks,
};
/// Import the bounds of the gate's preparation and of the checks.
use crate::remote_verdict_script_constants::{
    CHECKS_ACTION_TIMEOUT_MS,
    GATE_PREPARE_TIMEOUT_MS,
};
/// Import the question whether an interrupt is ending this call.
use crate::remote_verification_machine_interrupt_watch::an_interrupt_is_ending_this_call;
/// Import the bound of a fetch.
use git_policy_rented_try::rented_commit_git_query::GIT_DEADLINE_MILLISECONDS;

/// How long between two looks at the child.
const LOOK_EVERY: Duration = Duration::from_millis(200);

/// The bounds of the three waits on a checks call.
#[derive(Debug, Clone, Copy)]
pub struct ChecksCallBounds {
    /// Until its machine is made.
    pub had: Duration,
    /// Until the whole call ends.
    pub ended: Duration,
    /// After it is asked to end,
    /// which is the time its destroy takes.
    pub stopping: Duration,
}

/// What:
///  `repository_checks_call_bounds` adds up the bounds of the steps a checks call runs:
///  the create,
///  both preparations,
///  the fetch,
///  the checks,
///  the margins of following them and the destroy.
/// Why:
///  no wait of the gate on its child is open-ended,
///  and none ends a call inside its own bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repositoryChecksCallBounds(): ChecksCallBounds
/// ```
pub fn repository_checks_call_bounds() -> ChecksCallBounds {
    // The bounds are signed numbers of milliseconds;
    // `unsigned_abs` gives the unsigned number `Duration` takes.
    let create: u64 = (RECIPE_STEP_TIMEOUT_MS + HOST_COMMAND_TIMEOUT_MS).unsigned_abs();
    let after_the_create: u64 = (PREPARE_TIMEOUT_MS
        + GATE_PREPARE_TIMEOUT_MS
        + CHECKS_ACTION_TIMEOUT_MS
        + 4 * FOLLOW_FINISH_MARGIN_MS)
        .unsigned_abs()
        + GIT_DEADLINE_MILLISECONDS;
    let destroy: u64 = (RECIPE_STEP_TIMEOUT_MS + 2 * HOST_COMMAND_TIMEOUT_MS).unsigned_abs();
    return ChecksCallBounds {
        // `from_millis` makes a `Duration`.
        had: Duration::from_millis(create),
        ended: Duration::from_millis(create + after_the_create + destroy),
        stopping: Duration::from_millis(destroy),
    };
}

/// What:
///  `checks_machine_file_of` names one of the three files of a checks call in the log folder.
/// Why:
///  the gate and its child find each other's files by the machine's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checksMachineFileOf = (logDir: string, name: string, kind: string) => path.join(logDir, `checks-machine-${name}.${kind}`);
/// ```
pub fn checks_machine_file_of(
    log_dir: &str,
    name: &str,
    kind: &str,
) -> PathBuf {
    return Path::new(log_dir).join(format!("checks-machine-{name}.{kind}"));
}

/// The file that says the machine is made.
pub const HAD_MARKER: &str = "had";
/// The whole checks log the call copied off its machine.
pub const ANSWER_LOG: &str = "answer.log";
/// Everything the call printed.
pub const CALL_LOG: &str = "log";

/// What:
///  `write_checks_machine_file` writes a file whole:
///  first beside itself,
///  then renamed into place.
///  `std::io::Result<()>` is success with no value,
///  or the reason it failed.
/// Why:
///  the gate never reads half a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(`${file}.partial`, text); renameSync(`${file}.partial`, file);
/// ```
pub fn write_checks_machine_file(
    log_dir: &str,
    name: &str,
    kind: &str,
    text: &str,
) -> std::io::Result<()> {
    // `&` lends the path to each call without giving it away.
    let file: PathBuf = checks_machine_file_of(log_dir, name, kind);
    let partial: PathBuf = checks_machine_file_of(log_dir, name, &format!("{kind}.partial"));
    // `?` returns the error at once,
    // as a rethrow would.
    fs::write(&partial, text)?;
    return fs::rename(&partial, &file);
}

/// What:
///  the path that starts this same program,
///  whatever stands at the place it was started from.
///  `cfg!` answers while the program is built.
/// Why:
///  a build that runs meanwhile replaces the program's file.
///  The path the system gives for the program then ends in `(deleted)` and starts nothing:
///  the gate `rg-r19` of 2026-12-24 lost its second machine that way.
///  On Linux `/proc/self/exe` is the running program itself,
///  also when its file is gone,
///  and in the child it is still this program until the child starts another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thisRunningProgram(): string // '/proc/self/exe' or process.execPath
/// ```
///
/// # Errors
///
///  Outside Linux,
///  when the system does not say where the program stands.
pub fn this_running_program() -> std::io::Result<PathBuf> {
    if cfg!(target_os = "linux") {
        return Ok(PathBuf::from("/proc/self/exe"));
    }
    return std::env::current_exe();
}

/// What:
///  `start_this_program_as_the_checks_call` starts this same program with the request's words.
///  `Box<dyn RunningChecks>` owns some value that implements the interface.
/// Why:
///  the second machine is then made and destroyed by the code that does so for the first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startThisProgramAsTheChecksCall(request: ChecksMachineRequest): RunningChecks
/// ```
pub fn start_this_program_as_the_checks_call(
    request: &ChecksMachineRequest
) -> Result<Box<dyn RunningChecks>, String> {
    // A call that is being ended starts nothing more.
    if an_interrupt_is_ending_this_call() {
        return Err(String::from("an interrupt is ending this call"));
    }
    // `?` returns the error at once.
    let program: PathBuf = this_running_program()
        .map_err(|error| return format!("this program's own path could not be read: {error}"))?;
    let process: ChecksProcess =
        ChecksProcess::start(program.as_path(), request, repository_checks_call_bounds())?;
    // `Box::new` puts the record behind the interface type.
    return Ok(Box::new(process));
}

/// The running child of one checks call.
pub struct ChecksProcess {
    /// The started process.
    child: Child,
    /// The host log folder,
    /// for the three files.
    log_dir: String,
    /// The second machine's name.
    name: String,
    /// The bounds of the waits.
    bounds: ChecksCallBounds,
}

/// The started call's own steps.
impl ChecksProcess {
    /// What:
    ///  `start` removes what an earlier call of this name left,
    ///  then starts the program with its streams in one file.
    ///  `Result<Self, String>` is the new record,
    ///  or the sentence saying why none started.
    /// Why:
    ///  a marker or answer left by an earlier call must never answer for this one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static start(program: string, request: ChecksMachineRequest, bounds: Bounds): ChecksProcess
    /// ```
    pub fn start(
        program: &Path,
        request: &ChecksMachineRequest,
        bounds: ChecksCallBounds,
    ) -> Result<Self, String> {
        for kind in [HAD_MARKER, ANSWER_LOG, CALL_LOG] {
            let left: PathBuf = checks_machine_file_of(&request.log_dir, &request.name, kind);
            // `match` on the result:
            // a file that was not there is fine.
            match fs::remove_file(&left) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(format!("{} could not be removed: {error}", left.display()));
                }
            }
        }
        let log: PathBuf = checks_machine_file_of(&request.log_dir, &request.name, CALL_LOG);
        // `map_err` rewrites the error into this function's sentence before `?` returns it.
        let output: File = File::create(&log)
            .map_err(|error| return format!("{} could not be made: {error}", log.display()))?;
        // A second handle on the same open file,
        // for the error stream.
        let errors: File = output.try_clone().map_err(|error| {
            return format!("{} could not be lent twice: {error}", log.display());
        })?;
        // `0` asks for a new group whose number is the child's own.
        let child: Child = Command::new(program)
            .args(&request.words)
            .stdin(Stdio::null())
            .stdout(Stdio::from(output))
            .stderr(Stdio::from(errors))
            .process_group(0)
            .spawn()
            .map_err(|error| return format!("the checks call could not start: {error}"))?;
        // `Ok(...)` is the success value;
        // `clone` copies the borrowed texts into the record.
        return Ok(Self {
            child,
            log_dir: request.log_dir.clone(),
            name: request.name.clone(),
            bounds,
        });
    }

    /// Whether the marker file stands.
    fn made(&self) -> bool {
        return checks_machine_file_of(&self.log_dir, &self.name, HAD_MARKER).exists();
    }

    /// What:
    ///  `ended_within` looks at the child until it ends or the bound runs out.
    ///  The outer `Option` is absent when the bound ran out;
    ///  the inner one when a signal ended the child.
    /// Why:
    ///  no wait on a child is open-ended.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function endedWithin(bound: number): { status?: number } | undefined
    /// ```
    fn ended_within(
        &mut self,
        bound: Duration,
    ) -> Option<Option<i32>> {
        let started: Instant = Instant::now();
        // `loop` is `while (true)`.
        loop {
            // `try_wait` looks without waiting:
            // `Ok(Some)` once it ended.
            if let Ok(Some(status)) = self.child.try_wait() {
                return Some(status.code());
            }
            if started.elapsed() >= bound {
                return None;
            }
            std::thread::sleep(LOOK_EVERY);
        }
    }

    /// The call's whole output,
    /// read with invalid bytes replaced.
    fn output(&self) -> String {
        let log: PathBuf = checks_machine_file_of(&self.log_dir, &self.name, CALL_LOG);
        return match fs::read(&log) {
            Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
            Err(error) => format!("{} could not be read: {error}", log.display()),
        };
    }
}

/// The production side of the running checks call.
impl RunningChecks for ChecksProcess {
    /// Look for the marker until it stands,
    /// the child ends or the bound runs out.
    fn wait_until_the_machine_is_had(&mut self) -> ChecksMachineHad {
        let started: Instant = Instant::now();
        loop {
            if self.made() {
                return ChecksMachineHad::Had;
            }
            // `ended_within` with no time is one look.
            if let Some(status) = self.ended_within(Duration::ZERO) {
                // The marker may have been written just before the end.
                if self.made() {
                    return ChecksMachineHad::Had;
                }
                return ChecksMachineHad::NotHad {
                    reason: format!(
                        "its call ended with status {status:?} before a machine was made"
                    ),
                };
            }
            if started.elapsed() >= self.bounds.had {
                return ChecksMachineHad::NotHad {
                    reason: format!("no machine was made within {} s", self.bounds.had.as_secs()),
                };
            }
            std::thread::sleep(LOOK_EVERY);
        }
    }

    /// Wait for the child under its bound,
    /// then read its output and answer.
    fn wait_until_ended(&mut self) -> ChecksCallEnd {
        let status: Option<i32> = match self.ended_within(self.bounds.ended) {
            Some(found) => found,
            None => {
                self.stop();
                None
            }
        };
        let answer_file: PathBuf = checks_machine_file_of(&self.log_dir, &self.name, ANSWER_LOG);
        // `ok()` turns a failed read into an absent answer.
        let answer: Option<String> = fs::read_to_string(answer_file).ok();
        return ChecksCallEnd {
            status,
            output: self.output(),
            answer,
        };
    }

    /// Signal the child's group,
    /// give it the time its destroy takes,
    /// then kill it.
    fn stop(&mut self) {
        // A child that was reaped has no group left to signal,
        // and its number may name another process.
        if self.ended_within(Duration::ZERO).is_some() {
            return;
        }
        let Some(group) = self.process_group().and_then(Pid::from_raw) else {
            return;
        };
        // `let _sent =` drops the result:
        // a group that just ended is what was wanted.
        let _sent = kill_process_group(group, Signal::TERM);
        if self.ended_within(self.bounds.stopping).is_none() {
            let _killed = kill_process_group(group, Signal::KILL);
            let _reaped = self.child.wait();
        }
    }

    /// The child's group number,
    /// which is its process number.
    fn process_group(&self) -> Option<i32> {
        // `try_from` converts the unsigned process number,
        // `ok()` drops one that does not fit.
        return i32::try_from(self.child.id()).ok();
    }
}

/// What:
///  `impl Drop` is Rust's destructor:
///  it runs when the record goes out of scope,
///  on an early return and a panic too.
/// Why:
///  no way out of the gate leaves the call running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// using checks = ChecksProcess.start(program, request, bounds);
/// ```
impl Drop for ChecksProcess {
    /// Stop the call.
    fn drop(&mut self) {
        self.stop();
    }
}
