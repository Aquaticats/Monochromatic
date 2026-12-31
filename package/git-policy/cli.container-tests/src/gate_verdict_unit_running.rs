//! Asking systemd whether one user unit still runs,
//! and refusing when it cannot be asked.
//!
//! The states come from `systemctl show`,
//! which is the only answer systemd gives once a transient unit is unloaded:
//! a unit the manager does not know is one
//! that stopped.

/// Import the Node-shaped failed-start sentence helper.
///
/// What:
///     `spawn_problem_text` turns an `io::Error` into `spawn <program> <code>`.
/// Why:
///     a refused `systemctl` start names the program and its Node error code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${error.code ?? error.message}`;
/// ```
use crate::gate_child_bounded_process::spawn_problem_text;
/// Import the shared short-query bound.
///
/// What:
///     `PODMAN_QUERY_DEADLINE_MILLISECONDS` is the sixty-second ceiling one short host query takes.
/// Why:
///     `systemctl show` asks the local user manager and must not hold a gate command open forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadlineMilliseconds = 60_000;
/// ```
use crate::gate_profile_constants::PODMAN_QUERY_DEADLINE_MILLISECONDS;
/// Import the Linux signal name table.
///
/// What:
///     `signal_name` answers Node's word for a signal number,
///     such as `SIGTERM`.
/// Why:
///     a signaled inspection reports its ending in the same shape other gate refusals use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// signal === 15 ? 'SIGTERM' : `SIG${signal}`;
/// ```
use monochromatic_starting_and_watching_programs::naming_a_signal_from_its_number::signal_name::signal_name;
/// Import the gate verdict refusal type.
///
/// What:
///     `NativeGateError` is the one refusal type the gate verdict readers and command answer with.
/// Why:
///     an inspection failure reaches the gate command through its existing refusal boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;
/// Import the still-running trait the verdict wait asks through.
///
/// What:
///     `StillRunningCheck` is the one-method trait a wait calls between looks.
/// Why:
///     a unit-check value answers that question from a fixed unit name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StillRunningCheck } from './native-gate-verdict-reader.ts';
/// ```
use crate::gate_verdict_wait::StillRunningCheck;
/// Import the shared supervised one-shot child runner.
///
/// What:
///     `output_of_within_bound` starts one program,
///     keeps both streams in anonymous files and stops it at a ceiling.
///     Its sibling `Command::output` blocks with no ceiling and lets a refused start return a raw error.
/// Why:
///     one inspection query is started and waited without a shell,
///     under a deadline,
///     with both streams captured once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = await outputOfWithinBound(command, deadline);
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// Import standard formatting for the inspection refusal.
///
/// What:
///     `fmt` supplies `Display` so the refusal prints its sentence alone.
/// Why:
///     callers print the sentence without a debug wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message;
/// ```
use std::fmt;
/// Import the operating-system error type used to classify a refused start.
///
/// What:
///     `io::Error` and its `ErrorKind` separate a missing executable,
///     permission refusal and reached ceiling.
/// Why:
///     only a deadlined wait or a refused start becomes one of the inspection refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node reports a refused spawn in its Error `code` field.
/// ```
use std::io;
/// Import the Unix exit-status signal accessor.
///
/// What:
///     `ExitStatusExt::signal` reads the terminating signal number when no exit code exists.
/// Why:
///     a signaled `systemctl` is reported as failed,
///     never parsed as an absent unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// child.signalCode;
/// ```
use std::os::unix::process::ExitStatusExt;
/// Import the shell-free child command builder.
///
/// What:
///     `Command` holds the program and complete argument array before the supervisor starts it.
/// Why:
///     systemd's words are passed directly and never reread by a shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn('systemctl', args, { stdio: ['ignore', 'pipe', 'pipe'] });
/// ```
use std::process::Command;
/// Import the duration type of the query ceiling.
///
/// What:
///     `Duration` is the span the supervisor may wait;
///     its sibling `u64` milliseconds would need conversion at the call.
/// Why:
///     `output_of_within_bound` takes one duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadlineMilliseconds = 60_000;
/// ```
use std::time::Duration;

/// A unit as systemd reports it.
///
/// What:
///     `UnitState` owns the `ActiveState` and `InvocationID` texts;
///     its siblings two separate strings would let callers swap which is which.
/// Why:
///     the verdict reader only needs the active state,
///     while systemd prints both properties in one answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnitState = { state: string; invocation: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitState {
    /// `ActiveState`,
    /// or empty text for a unit systemd does not know.
    pub state: String,
    /// `InvocationID`,
    /// or empty text.
    pub invocation: String,
}

/// A failed attempt to ask systemd about one unit.
///
/// What:
///     `UnitInspectionError` owns the actionable sentence and the Node error code of a refused start.
///     Its sibling `NativeGateError` is the gate command's boundary type and carries no process code.
/// Why:
///     an inspection failure stays distinct from an absent unit through the shared reader,
///     and its process code reaches callers that report Node-shaped errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnitInspectionError = Error & { readonly code?: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitInspectionError {
    /// The refusal sentence naming the unit and failed command.
    message: String,
    /// Node's error code for a refused start,
    /// such as `ENOENT`.
    code: Option<&'static str>,
}

/// Constructors and readers of one inspection refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Error(message); error.code; error.message;
/// ```
impl UnitInspectionError {
    /// Build a refusal without a Node process code.
    ///
    /// What:
    ///     stores the owned sentence and no process code.
    /// Why:
    ///     a failed execution or reached ceiling is a plain refusal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Error(message);
    /// ```
    pub fn new(message: impl Into<String>) -> Self {
        return Self {
            message: message.into(),
            code: None,
        };
    }

    /// Build a refused start carrying its Node error code.
    ///
    /// What:
    ///     stores the sentence and one borrowed static code.
    /// Why:
    ///     a missing or unexecutable `systemctl` keeps Node's code beside its sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Object.assign(new Error(message), { code: 'ENOENT' });
    /// ```
    pub fn with_code(
        message: impl Into<String>,
        code: &'static str,
    ) -> Self {
        return Self {
            message: message.into(),
            code: Some(code),
        };
    }

    /// Lend the refusal sentence.
    ///
    /// What:
    ///     returns the stored `String` as borrowed `&str`.
    /// Why:
    ///     callers print or wrap the sentence without copying it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> &str {
        return self.message.as_str();
    }

    /// Answer the optional Node process code.
    ///
    /// What:
    ///     returns the borrowed static code when the start was refused.
    /// Why:
    ///     callers that report Node errors keep `ENOENT` and `EACCES` distinct from plain failures.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.code;
    /// ```
    pub fn code(&self) -> Option<&'static str> {
        return self.code;
    }

    /// Answer the JavaScript error class name.
    ///
    /// What:
    ///     returns `"Error"`,
    ///     the name Node gives a failed child start.
    /// Why:
    ///     mutation callers record the name beside the sentence and code.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return "Error";
    }
}

/// Print the inspection refusal as its sentence alone.
///
/// What:
///     implements `Display` by writing the stored message.
/// Why:
///     the gate command prints the sentence without a class prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message;
/// ```
impl fmt::Display for UnitInspectionError {
    /// Write the stored message into the formatter.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message.as_str());
    }
}

/// Mark the inspection refusal as a standard error value.
///
/// What:
///     implements `std::error::Error` so `?` accepts the value.
/// Why:
///     readers return this error through `Result`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Error is throwable by itself.
/// ```
impl std::error::Error for UnitInspectionError {}

/// Convert an inspection refusal into the gate command's refusal.
///
/// What:
///     keeps the same sentence in `NativeGateError`.
/// Why:
///     the gate verdict command prints every refusal through one error type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new NativeGateError(error.message);
/// ```
impl From<UnitInspectionError> for NativeGateError {
    /// Wrap the sentence for the gate command boundary.
    fn from(error: UnitInspectionError) -> Self {
        return NativeGateError::new(error.message);
    }
}

/// A still-running check that asks systemd about one fixed unit.
///
/// What:
///     `UnitStillRunning` holds a borrowed unit name (`&str` is the borrowed sibling of owned `String`,
///     which the caller already holds).
/// Why:
///     the verdict wait asks whether the named gate unit stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// () => userUnitStillRunning({ unit })
/// ```
pub struct UnitStillRunning<'a> {
    /// The unit name without its `.service` suffix.
    pub unit: &'a str,
}

/// Ask systemd about the fixed unit on each check.
///
/// What:
///     implements `StillRunningCheck` by calling `user_unit_still_running`.
/// Why:
///     the wait needs a mutable check object without a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { isStillRunning: () => userUnitStillRunning({ unit }) }
/// ```
impl StillRunningCheck for UnitStillRunning<'_> {
    /// Return true while the fixed unit reports a running state.
    ///
    /// What:
    ///     delegates to `user_unit_still_running` and converts a refusal for the wait boundary.
    /// Why:
    ///     the verdict wait asks it between log reads and stops on a refusal instead of reading it as stopped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await userUnitStillRunning({ unit });
    /// ```
    fn is_still_running(&mut self) -> Result<bool, NativeGateError> {
        // What: `?` propagates the inspection refusal through the `From` conversion.
        // Why:  an unreadable unit state must end the wait with its error, never as an ended unit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return await userUnitStillRunning({ unit });
        // ```
        let running: bool = user_unit_still_running(self.unit)?;
        return Ok(running);
    }
}

/// Read one property value from `systemctl show` stdout.
///
/// What:
///     finds the first line beginning with `name=`,
///     trims its value,
///     and returns empty text when absent.
/// Why:
///     `systemctl show` prints one `Name=value` line per requested property.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// shown.stdout.split('\n').filter((line) => line.startsWith(`${name}=`))
///   .map((line) => line.slice(name.length + 1).trim()).at(0) ?? ''
/// ```
fn property_value_of(
    stdout: &str,
    name: &str,
) -> String {
    let prefix: String = format!("{}=", name);
    for line in stdout.split('\n') {
        if let Some(value) = line.strip_prefix(prefix.as_str()) {
            return value.trim().to_string();
        }
    }
    return String::new();
}

/// Build the complete `systemctl show` command for one unit.
///
/// What:
///     creates a shell-free command with `--user`,
///     `--no-ask-password`,
///     `show` and both property names.
/// Why:
///     the unit inspection reads only the two properties the verdict and campaign decisions need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const command = new Command('systemctl');
/// command.args(['--user', '--no-ask-password', 'show', '--property=ActiveState', '--property=InvocationID', unit]);
/// ```
fn systemctl_command_for(unit: &str) -> Command {
    let mut command: Command = Command::new("systemctl");
    command.args([
        "--user",
        "--no-ask-password",
        "show",
        "--property=ActiveState",
        "--property=InvocationID",
        unit,
    ]);
    return command;
}

/// Map a refused start's operating-system error to Node's code word.
///
/// What:
///     returns `ENOENT`,
///     `EACCES` or `EAGAIN` for the three raw error numbers Node names.
/// Why:
///     a missing,
///     unexecutable or temporarily refused program keeps its Node code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.code; // 'ENOENT' | 'EACCES' | 'EAGAIN'
/// ```
fn spawn_code_of(error: &io::Error) -> Option<&'static str> {
    return match error.raw_os_error() {
        Some(2) => Some("ENOENT"),
        Some(13) => Some("EACCES"),
        Some(11) => Some("EAGAIN"),
        _other => None,
    };
}

/// Combine both captured streams of a failed inspection without repeating one diagnostic.
///
/// What:
///     trims each stream,
///     keeps one copy when both carry the same text and joins distinct streams with one newline.
/// Why:
///     a child that writes its refusal to both streams is quoted once,
///     while a diagnostic printed only to stdout is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stderr = output.stderr.trim();
/// const stdout = output.stdout.trim();
/// const detail = stderr === '' ? stdout : stdout === '' || stdout === stderr ? stderr : `${stderr}\n${stdout}`;
/// ```
fn inspection_detail(
    stderr_text: &str,
    stdout_text: &str,
) -> String {
    let stderr: &str = stderr_text.trim();
    let stdout: &str = stdout_text.trim();
    if stderr.is_empty() {
        return String::from(stdout);
    }
    if stdout.is_empty() || stdout == stderr {
        return String::from(stderr);
    }
    return format!("{stderr}\n{stdout}");
}

/// Build the refusal for a `systemctl` that ran and did not succeed.
///
/// What:
///     names the unit,
///     the exit status and signal,
///     and the captured diagnostic streams once each.
/// Why:
///     a failed execution is never parsed as an absent unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Error(`could not inspect user unit ${unit}: systemctl show failed (status ${status}, signal ${signal}). ${detail}`);
/// ```
fn failed_inspection_error(
    unit: &str,
    output: &std::process::Output,
) -> UnitInspectionError {
    let status_text: String = match output.status.code() {
        Some(code) => code.to_string(),
        None => String::from("none"),
    };
    let signal_text: String = match output.status.signal() {
        Some(number) => match signal_name(number) {
            Some(name) => String::from(name),
            None => format!("SIG{number}"),
        },
        None => String::from("none"),
    };
    let stderr_text: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    let stdout_text: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let detail: String = inspection_detail(stderr_text.as_str(), stdout_text.as_str());
    if detail.is_empty() {
        return UnitInspectionError::new(format!(
            "could not inspect user unit {unit}: systemctl show failed (status {status_text}, signal {signal_text})."
        ));
    }
    return UnitInspectionError::new(format!(
        "could not inspect user unit {unit}: systemctl show failed (status {status_text}, signal {signal_text}). {detail}"
    ));
}

/// Ask systemd about one transient unit.
///
/// What:
///     runs `systemctl --user --no-ask-password show --property=ActiveState
///     --property=InvocationID <unit>` through the shared supervised child runner,
///     and parses the two property lines on a successful exit.
/// Why:
///     a unit started with `--collect` loads its log and reports no state once it ends,
///     so its absence is how the verdict knows it stopped,
///     while a refused start or failed execution is returned as an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shown = await runCaptured({ program: 'systemctl', args: ['--user', '--no-ask-password', 'show', '--property=ActiveState', '--property=InvocationID', unit], capture: true });
/// return { state: valueOf('ActiveState'), invocation: valueOf('InvocationID') };
/// ```
pub fn inspect_unit(unit: &str) -> Result<UnitState, UnitInspectionError> {
    let mut command: Command = systemctl_command_for(unit);
    let deadline: Duration = Duration::from_millis(PODMAN_QUERY_DEADLINE_MILLISECONDS);
    // What: `output` is the finished child's status and captured streams, or the supervisor refusal.
    // Why:  the supervisor bounds the wait and keeps both streams in anonymous files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = await outputOfWithinBound(command, deadline);
    // ```
    let output = match output_of_within_bound(&mut command, deadline) {
        Ok(finished) => finished,
        Err(error) => {
            if error.kind() == io::ErrorKind::TimedOut {
                return Err(UnitInspectionError::new(format!(
                    "could not inspect user unit {unit}: systemctl show was still running after {PODMAN_QUERY_DEADLINE_MILLISECONDS} ms, the bound it is given, so it and everything it started were stopped."
                )));
            }
            let problem: String = spawn_problem_text("systemctl", &error);
            let message: String = format!(
                "could not inspect user unit {unit}: systemctl show could not start ({problem}). Check that systemctl is installed and on PATH."
            );
            return match spawn_code_of(&error) {
                Some(code) => Err(UnitInspectionError::with_code(message, code)),
                None => Err(UnitInspectionError::new(message)),
            };
        }
    };
    if !output.status.success() {
        return Err(failed_inspection_error(unit, &output));
    }
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    return Ok(UnitState {
        state: property_value_of(stdout.as_str(), "ActiveState"),
        invocation: property_value_of(stdout.as_str(), "InvocationID"),
    });
}

/// Tells whether one gate unit still runs.
///
/// What:
///     asks `inspect_unit` and returns true for `active`,
///     `activating` or `deactivating`;
///     every other answer is stopped,
///     and an unreadable answer is an error.
/// Why:
///     a check with no answer yet is told from one the run never answered for by
///     whether its unit still works.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function userUnitStillRunning({ unit }) {
///   const state = await inspectUnit(unit);
///   return new Set(['active', 'activating', 'deactivating']).has(state.state);
/// }
/// ```
pub fn user_unit_still_running(unit: &str) -> Result<bool, UnitInspectionError> {
    // What: `?` propagates an unreadable unit state instead of treating it as stopped.
    // Why:  only a successful answer can say the unit is no longer running.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = await inspectUnit(unit);
    // ```
    let state: String = inspect_unit(unit)?.state;
    return Ok(state == "active" || state == "activating" || state == "deactivating");
}
