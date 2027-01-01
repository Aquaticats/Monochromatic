//! Wait,
//! bounded,
//! for a gate log's verdict and print it with the checks beside it.
//!
//! This is the Rust port of `native:gate:verdict`:
//! the log's last line is the exit status the gate unit wrote,
//! nextest prints its summary and failed tests last,
//! and the printed exit-status line carries the gate's own status.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import `env` to read the process arguments.
///
/// What:
///     `std::env::args` yields the program name and arguments as strings.
/// Why:
///     the command line names the log,
///     the deadline and optional overrides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv.slice(2)
/// ```
use std::env;
/// Import `ExitCode` for the process exit status.
///
/// What:
///     `ExitCode` is Rust's typed process exit status;
///     `std::process::exit` sibling skips destructors and output flushing.
/// Why:
///     returning it lets standard output flush before the process ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = status;
/// ```
use std::process::ExitCode;
/// Import the thread sleep and duration for the polling interval.
///
/// What:
///     `thread::sleep` blocks the current thread for a `Duration`.
/// Why:
///     the verdict command polls a log in its own process with no async runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await wait(milliseconds);
/// ```
use std::thread;
/// Import the sleep duration and wall clock for the polling loop.
///
/// What:
///     `Duration` is a time span,
///     `SystemTime::now()` the operating system clock and `UNIX_EPOCH` its zero point;
///     its `Instant` sibling is monotonic
///     and has no absolute start to compare a deadline computed from a fixed origin.
/// Why:
///     the poll loop sleeps between looks and tracks elapsed time with the same
///     clock the TypeScript's `Date.now` reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Date.now(); await wait(milliseconds);
/// ```
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

/// Import the command-line splitting and number readers.
///
/// What:
///     `number_option`,
///     `parse_gate_options`,
///     `text_option`,
///     `whole_number` and `GateOptions` split the command line and read whole numbers.
/// Why:
///     the command refuses repeats,
///     unknown options and non-whole deadlines the same way the TypeScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateOptions, numberOption, textOption, wholeNumber } from './native-gate-arguments.ts';
/// ```
use git_policy_cli_container_tests::gate_verdict_arguments::{
    number_option,
    parse_gate_options,
    text_option,
    whole_number,
};
/// Import the status-line renderer and still-running check for the checks beside the gate.
///
/// What:
///     `check_verdict_lines_of` renders the checks' lines and pass flag and
///     `user_unit_still_running` asks systemd about one unit.
/// Why:
///     the command prints those lines beside the gate's own verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkVerdictLinesOf } from './native-gate-check-lines.ts';
/// import { userUnitStillRunning } from './systemd-user-unit-running.ts';
/// ```
use git_policy_cli_container_tests::gate_verdict_check_lines::check_verdict_lines_of;
/// Import the shared constants the command prints and returns.
///
/// What:
///     the marker,
///     poll default,
///     tail default,
///     refusal and check-failed exit codes,
///     and milliseconds per second.
/// Why:
///     the fixture fixes these values beside the reader bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { defaultVerdictPollMilliseconds, noVerdictTailLines } from './native-gate-verdict-reader.ts';
/// import { gateExitStatusMarker } from './native-gate-unit.ts';
/// import { gateRefusalExitCode } from './native-gate-main.ts';
/// import { checkFailedExitCode } from './native-capped-scope-command.ts';
/// import { millisecondsPerSecond } from './native-release-host-control-requirements.ts';
/// ```
use git_policy_cli_container_tests::gate_verdict_constants::{
    CHECK_FAILED_EXIT_CODE,
    DEFAULT_VERDICT_POLL_MILLISECONDS,
    GATE_EXIT_STATUS_MARKER,
    GATE_REFUSAL_EXIT_CODE,
    MILLISECONDS_PER_SECOND,
    NO_VERDICT_TAIL_LINES,
};
/// Import the refusal type the command reports to standard error.
///
/// What:
///     `NativeGateError` is this crate's refusal error.
/// Why:
///     only a refusal is printed as a sentence with exit status one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use git_policy_cli_container_tests::gate_verdict_error::NativeGateError;
/// Import the gate log reader.
///
/// What:
///     `read_gate_log` returns the log text or empty text when absent.
/// Why:
///     the wait reads the log through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readGateLog } from './native-gate-verdict-reader.ts';
/// ```
use git_policy_cli_container_tests::gate_verdict_log::read_gate_log;
/// Import the unit-state query.
///
/// What:
///     `user_unit_still_running` asks systemd about one unit.
/// Why:
///     `--unit` ends the wait early when the unit stops,
///     and a missing answer is "still running" only while the checks unit works.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { userUnitStillRunning } from './systemd-user-unit-running.ts';
/// ```
use git_policy_cli_container_tests::gate_verdict_unit_running::{
    UnitStillRunning,
    user_unit_still_running,
};
/// Import the bounded wait and its result types.
///
/// What:
///     `wait_for_gate_verdict`,
///     `WaitParameters`,
///     `VerdictOutcome`,
///     `VerdictNoneReason` and `StillRunningCheck` drive the poll and report what ended it.
/// Why:
///     the command prints the verdict or the reason no verdict came.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitForGateVerdict } from './native-gate-verdict-reader.ts';
/// ```
use git_policy_cli_container_tests::gate_verdict_wait::{
    StillRunningCheck,
    VerdictNoneReason,
    VerdictOutcome,
    WaitParameters,
    wait_for_gate_verdict,
};

/// Option that names the interval between two looks at the log.
const POLL_OPTION: &str = "--poll-milliseconds";
/// Option that names the text the log has to carry before the wait ends.
const MARKER_OPTION: &str = "--marker";
/// Option that names the systemd unit whose stopping ends the wait.
const UNIT_OPTION: &str = "--unit";
/// Option that names how many of the log's last lines a wait without a verdict prints.
const TAIL_LINES_OPTION: &str = "--tail-lines";

/// How the command is called,
/// printed by every refusal that reads the command line.
const USAGE: &str = "usage: native:gate:verdict [--poll-milliseconds <count>] [--marker <text>] [--unit <name>] [--tail-lines <count>] <log path> <deadline seconds>";

/// Read the wall clock in milliseconds since the Unix epoch.
///
/// What:
///     returns `u64` milliseconds,
///     or zero for a clock before the epoch;
///     a signed `i64` sibling would not match the wait's unsigned bounds.
/// Why:
///     the poll loop's deadline is counted from a clock reading at its start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Date.now()
/// ```
fn now_milliseconds() -> u64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => {
            return u64::try_from(duration.as_millis()).unwrap_or(u64::MAX);
        }
        Err(_error) => {
            return 0;
        }
    }
}

/// Exit with one command status converted to a process exit code.
///
/// What:
///     maps zero,
///     one and two to their exit codes and anything else to one.
/// Why:
///     the command returns only the three statuses its contract names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = status;
/// ```
fn exit_code_of(status: i32) -> ExitCode {
    return match status {
        0 => ExitCode::SUCCESS,
        1 => ExitCode::from(1),
        2 => ExitCode::from(2),
        _other => ExitCode::from(1),
    };
}

/// Sleep one polling interval on the current thread.
///
/// What:
///     `sleep_milliseconds` blocks for the given `u64` millisecond count.
/// Why:
///     the verdict wait sleeps between two reads of the log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await new Promise((resolve) => setTimeout(resolve, milliseconds));
/// ```
fn sleep_milliseconds(milliseconds: u64) {
    thread::sleep(Duration::from_millis(milliseconds));
}

/// Wait for one gate's verdict,
/// print it with its checks,
/// and answer the status.
///
/// What:
///     parses the command line,
///     waits,
///     prints the verdict or the no-verdict sentence and tail,
///     prints the checks' lines,
///     and returns zero only when a verdict arrived and every check passed.
/// Why:
///     the status says whether the whole answer is green while the printed
///     exit-status line carries the gate's own status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function main(): Promise<number>
/// ```
fn run_verdict(arguments: &[String]) -> Result<i32, NativeGateError> {
    let known_options: [&str; 4] = [POLL_OPTION, MARKER_OPTION, UNIT_OPTION, TAIL_LINES_OPTION];
    let options = parse_gate_options(arguments, &known_options)?;
    let log_path: String = match options.positionals.first() {
        Some(value) => value.clone(),
        None => {
            return Err(NativeGateError::new(format!(
                "native:gate:verdict needs a log path and a deadline. {}",
                USAGE
            )));
        }
    };
    let deadline_text: String = match options.positionals.get(1) {
        Some(value) => value.clone(),
        None => {
            return Err(NativeGateError::new(format!(
                "native:gate:verdict needs a log path and a deadline. {}",
                USAGE
            )));
        }
    };
    if options.positionals.len() > 2 {
        let rest: String = options.positionals[2..].join(" ");
        return Err(NativeGateError::new(format!(
            "native:gate:verdict takes one log path and one deadline, and \"{}\" is neither. {}",
            rest, USAGE
        )));
    }
    let unit: Option<String> = options.values.get(UNIT_OPTION).cloned();
    let marker: String = text_option(&options, MARKER_OPTION, GATE_EXIT_STATUS_MARKER);
    let deadline_seconds: u64 = whole_number(&deadline_text, "the deadline in seconds")?;
    let deadline_milliseconds: u64 = deadline_seconds.saturating_mul(MILLISECONDS_PER_SECOND);
    let poll_milliseconds: u64 =
        number_option(&options, POLL_OPTION, DEFAULT_VERDICT_POLL_MILLISECONDS)?;
    let parameters = WaitParameters {
        marker: marker.as_str(),
        deadline_milliseconds,
        poll_milliseconds,
    };
    let mut read_log = read_gate_log;
    let mut wait = sleep_milliseconds;
    let mut now = now_milliseconds;
    let mut gate_unit_running = UnitStillRunning {
        unit: unit.as_deref().unwrap_or(""),
    };
    let still_running: Option<&mut dyn StillRunningCheck> = if unit.is_some() {
        Some(&mut gate_unit_running)
    } else {
        None
    };
    let outcome: VerdictOutcome = wait_for_gate_verdict(
        log_path.as_str(),
        parameters,
        &mut read_log,
        &mut wait,
        &mut now,
        still_running,
    )?;
    // What: `checks_running` wraps the shared unit check in the gate command's refusal type.
    // Why:  an unreadable checks unit state refuses the command instead of reading as stopped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const checks = await checkVerdictLinesOf({ logPath, unitStillRunning: runsChecksUnit });
    // ```
    let mut checks_running = |unit_name: &str| -> Result<bool, NativeGateError> {
        return user_unit_still_running(unit_name).map_err(NativeGateError::from);
    };
    let checks = check_verdict_lines_of(log_path.as_str(), &mut checks_running)?;
    match outcome {
        VerdictOutcome::Verdict {
            lines,
        } => {
            println!("{}", lines.join("\n"));
            for line in &checks.lines {
                println!("{}", line);
            }
            if checks.every_check_passed {
                return Ok(0);
            }
            return Ok(CHECK_FAILED_EXIT_CODE);
        }
        VerdictOutcome::NoVerdict {
            reason,
            tail,
        } => {
            match reason {
                VerdictNoneReason::UnitEnded => {
                    println!(
                        "unit {} stopped without a verdict in {}",
                        unit.as_deref().unwrap_or(""),
                        log_path
                    );
                }
                VerdictNoneReason::Deadline => {
                    println!("no verdict in {} within {} s", log_path, deadline_text);
                }
            }
            for line in &checks.lines {
                println!("{}", line);
            }
            let tail_lines: u64 =
                number_option(&options, TAIL_LINES_OPTION, NO_VERDICT_TAIL_LINES as u64)?;
            if tail_lines > 0 && !tail.is_empty() {
                let requested: usize = usize::try_from(tail_lines).unwrap_or(usize::MAX);
                let start: usize = tail.len().saturating_sub(requested);
                println!("{}", tail[start..].join("\n"));
            }
            return Ok(GATE_REFUSAL_EXIT_CODE);
        }
    }
}

/// Run the verdict command and print a refusal to standard error.
///
/// What:
///     reads the arguments after the program name,
///     runs `run_verdict`,
///     prints a `NativeGateError` sentence to standard error,
///     and converts the status to an `ExitCode`.
/// Why:
///     the process contract is printed stdout,
///     printed stderr and exit status,
///     which the fixture compares through a real process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = await runGateMain({ main });
/// ```
fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    match run_verdict(&arguments) {
        Ok(status) => {
            return exit_code_of(status);
        }
        Err(error) => {
            eprintln!("{}", error.message());
            return exit_code_of(GATE_REFUSAL_EXIT_CODE);
        }
    }
}
