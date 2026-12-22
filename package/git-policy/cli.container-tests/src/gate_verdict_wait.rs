//! Bounded polling for a gate log's verdict.
//!
//! The wait reads the log before the first interval passes,
//! never sleeps past its deadline,
//! and ends early when a named unit stops without writing a verdict.

/// Import the fixed tail length a wait without a verdict prints.
///
/// What:
///     `NO_VERDICT_TAIL_LINES` is how many last log lines a person sees.
/// Why:
///     the wait returns the same tail the command prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { noVerdictTailLines } from './native-gate-verdict-reader.ts';
/// ```
use crate::gate_verdict_constants::NO_VERDICT_TAIL_LINES;
/// Import the refusal type a failed read returns.
///
/// What:
///     `NativeGateError` is the gate command's refusal error.
/// Why:
///     a log that cannot be read must end the wait at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;
/// Import the verdict-line and tail-line readers.
///
/// What:
///     `verdict_lines_of` reduces a log to its interesting lines and `tail_lines_of` keeps its last lines.
/// Why:
///     the wait returns these lines directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tailLinesOf, verdictLinesOf } from './native-gate-verdict-reader.ts';
/// ```
use crate::gate_verdict_lines::tail_lines_of;
/// Import the verdict-line reducer.
///
/// What:
///     `verdict_lines_of` keeps a log's interesting lines once in order.
/// Why:
///     the wait returns those lines when the marker appears.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { verdictLinesOf } from './native-gate-verdict-reader.ts';
/// ```
use crate::gate_verdict_lines::verdict_lines_of;

/// What ended a wait that saw no verdict.
///
/// What:
///     `VerdictNoneReason` has two variants:
///     the deadline passed or the named unit stopped.
///     Its sibling a string would allow spellings no reader accepts.
/// Why:
///     the command prints a different sentence for each reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reason = 'deadline' | 'unit-ended';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerdictNoneReason {
    /// The deadline passed before the marker appeared.
    Deadline,
    /// The named unit stopped without writing the marker.
    UnitEnded,
}

/// What one wait for a verdict found.
///
/// What:
///     `VerdictOutcome` is either the verdict lines or the reason and log tail
///     for a wait that ended without one.
///     Its sibling an enum with payloads on structs is larger for no gain.
/// Why:
///     the caller decides its exit status and printed lines from this outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type VerdictOutcome =
///   | { kind: 'verdict'; lines: string[] }
///   | { kind: 'none'; reason: Reason; tail: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerdictOutcome {
    /// The log held the marker and these are its interesting lines.
    Verdict {
        /// The interesting lines of the log,
        /// whose last one is the status line.
        lines: Vec<String>,
    },
    /// No verdict arrived before the wait ended.
    NoVerdict {
        /// What ended the wait.
        reason: VerdictNoneReason,
        /// The log's last lines,
        /// saying how far the run got.
        tail: Vec<String>,
    },
}

/// A check the wait asks whether the gate unit still runs.
///
/// What:
///     `StillRunningCheck` is a trait with one method,
///     so a command can pass a systemd query and a test can pass a recorded answer.
///     Its sibling a function pointer could not carry that recorded state.
/// Why:
///     a unit that stopped ends the wait before its deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StillRunning = () => Promise<boolean>;
/// ```
pub trait StillRunningCheck {
    /// Tell whether the unit still runs.
    ///
    /// What:
    ///     returns true while the unit can still write its log and refuses when the state cannot be read.
    /// Why:
    ///     the wait asks between looks,
    ///     stops on false and propagates a refusal instead of reading it as stopped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await stillRunning();
    /// ```
    fn is_still_running(&mut self) -> Result<bool, NativeGateError>;
}

/// The bounds and marker one wait reads.
///
/// What:
///     `WaitParameters` holds the marker text and the deadline and poll intervals in milliseconds.
///     Its sibling three function parameters would separate the bounds from each other.
/// Why:
///     a test constructs one value and the command builds one from its options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { marker: string; deadlineMilliseconds: number; pollMilliseconds: number }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaitParameters<'a> {
    /// The text the log has to carry before the wait ends.
    pub marker: &'a str,
    /// How long this wait may run,
    /// counted from its own start.
    pub deadline_milliseconds: u64,
    /// Milliseconds between two looks,
    /// shortened by what the deadline leaves.
    pub poll_milliseconds: u64,
}

/// Wait,
/// bounded,
/// for a gate log to hold a verdict.
///
/// What:
///     reads the log through `read_log`,
///     checks the marker,
///     asks `still_running` between looks when the caller named a unit,
///     and sleeps through `wait`
///     until `now` passes the deadline.
///     `wait` and `now` are stand-ins in tests
///     and the real clock and sleep in the command.
/// Why:
///     a verdict already present answers at once,
///     and a dead unit is reported
///     as soon as systemd sees it stop rather than at the deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await waitForGateVerdict({ logPath, marker, deadlineMilliseconds, pollMilliseconds, stillRunning, readLog, wait, now });
/// ```
pub fn wait_for_gate_verdict(
    log_path: &str,
    parameters: WaitParameters<'_>,
    read_log: &mut dyn FnMut(&str) -> Result<String, NativeGateError>,
    wait: &mut dyn FnMut(u64),
    now: &mut dyn FnMut() -> u64,
    mut still_running: Option<&mut dyn StillRunningCheck>,
) -> Result<VerdictOutcome, NativeGateError> {
    let deadline: u64 = now().saturating_add(parameters.deadline_milliseconds);
    loop {
        let text: String = read_log(log_path)?;
        if text.contains(parameters.marker) {
            return Ok(VerdictOutcome::Verdict {
                lines: verdict_lines_of(&text),
            });
        }
        let current: u64 = now();
        let left: i128 = i128::from(deadline) - i128::from(current);
        if left <= 0 {
            return Ok(VerdictOutcome::NoVerdict {
                reason: VerdictNoneReason::Deadline,
                tail: tail_lines_of(&text, NO_VERDICT_TAIL_LINES),
            });
        }
        // What: `?` propagates an inspection refusal to the command boundary.
        // Why:  an unreadable unit state must not end the wait as a unit that stopped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const running = stillRunning === undefined ? true : await stillRunning();
        // ```
        let running: bool = match still_running.as_mut() {
            Some(check) => check.is_still_running()?,
            None => true,
        };
        if !running {
            return Ok(VerdictOutcome::NoVerdict {
                reason: VerdictNoneReason::UnitEnded,
                tail: tail_lines_of(&text, NO_VERDICT_TAIL_LINES),
            });
        }
        let left_milliseconds: u64 = u64::try_from(left).unwrap_or(u64::MAX);
        let delay: u64 = parameters.poll_milliseconds.min(left_milliseconds);
        wait(delay);
    }
}
