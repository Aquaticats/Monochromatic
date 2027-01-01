//! What:
//!  The release gate's two checks,
//!  Clippy and the whole suite,
//!  started together and judged together.
//! Why:
//!  The two checks read and write nothing of each other,
//!  so starting both beside each other lets the shorter finish inside the longer one,
//!  while the gate still fails on either alone and never waits forever.
//!  Captured from `package/git-policy/cli/bin/native-gate-checks.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { clippyPassedLine, gateCheckDeadlineMilliseconds, gateStopGraceMilliseconds, runGateChecks } from './native-gate-checks.ts';
//! ```

/// Import `fmt` for the caught value's text.
use std::fmt;
/// Import `Future` for each check layer's answer.
use std::future::Future;
/// Import `Pin` and `Box` for the boxed check futures of the trait.
use std::pin::Pin;
/// Import the duration used by the bound wait.
use std::time::Duration;

/// Import the verification refusal type this runner throws.
use crate::gate_checks_error::NativeVerificationError;
/// Import the shared JavaScript trimming rule for Clippy output.
use monochromatic_javascript_text::trim_javascript as javascript_trimmed;

/// Milliseconds one check of the gate may take before the gate stops waiting for it.
///
/// What:
///  `u64` holds the one-hour bound;
///  `u32` would be narrower than the millisecond arithmetic later adds.
/// Why:
///  three times the slowest measured phase is the bound each check is told.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gateCheckDeadlineMilliseconds = 3_600_000;
/// ```
pub const GATE_CHECK_DEADLINE_MILLISECONDS: u64 = 3_600_000;

/// Milliseconds removing one gate container may take before that removal is stopped.
///
/// What:
///  `u64` holds the two-minute removal bound;
///  `u32` would still hold it but the grace sum uses `u64`.
/// Why:
///  the stop grace adds minutes to this bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const containerRemovalDeadlineMilliseconds = 120_000;
/// ```
const CONTAINER_REMOVAL_DEADLINE_MILLISECONDS: u64 = 120_000;

/// Milliseconds the grace adds to a removal's bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gateStopSlackMilliseconds = 60_000;
/// ```
const GATE_STOP_SLACK_MILLISECONDS: u64 = 60_000;

/// Milliseconds the gate waits past a check's bound before it answers itself.
///
/// What:
///  `u64` is the removal bound plus the stop slack.
/// Why:
///  a check that ignores its bound is still answered for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gateStopGraceMilliseconds = containerRemovalDeadlineMilliseconds + gateStopSlackMilliseconds;
/// ```
pub const GATE_STOP_GRACE_MILLISECONDS: u64 =
    CONTAINER_REMOVAL_DEADLINE_MILLISECONDS + GATE_STOP_SLACK_MILLISECONDS;

/// The line a gate prints when Clippy passed beside the suite.
///
/// What:
///  `&str` borrows the static sentence;
///  `String` would allocate one constant every run.
/// Why:
///  a green run's log holds evidence that Clippy ran at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const clippyPassedLine = 'Clippy passed beside the test run.';
/// ```
pub const CLIPPY_PASSED_LINE: &str = "Clippy passed beside the test run.";

/// What one Clippy run reported.
///
/// What:
///  `CommandOutcome` holds the optional exit status,
///  both output texts and nothing else;
///  its sibling no status would hide a signal-ended run.
/// Why:
///  the pair runner quotes status and trimmed diagnostics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandOutcome = { status?: number; stdout: string; stderr: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandOutcome {
    /// Exit status when the program exited by itself.
    pub status: Option<i32>,
    /// Standard output text.
    pub stdout: String,
    /// Standard error text.
    pub stderr: String,
}

/// One value a check threw.
///
/// What:
///  `CaughtCheckValue` keeps an Error's message apart from a raw thrown value;
///  its sibling a single string would lose which shape was caught.
/// Why:
///  both render through `caughtValueText` and the type records the branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CaughtCheckValue = { kind: 'error'; message: string } | { kind: 'value'; text: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaughtCheckValue {
    /// A caught Error value,
    /// whose text is its message.
    Error {
        /// The error's message.
        message: String,
    },
    /// Any other caught value,
    /// whose text is its string conversion.
    Value {
        /// The caught value's text.
        text: String,
    },
}

/// Render one caught value as the sentence a refusal quotes.
impl CaughtCheckValue {
    /// Build the caught value for an Error.
    pub fn error(message: impl Into<String>) -> Self {
        return Self::Error {
            message: message.into(),
        };
    }

    /// Build the caught value for a non-Error value.
    pub fn value(text: impl Into<String>) -> Self {
        return Self::Value {
            text: text.into(),
        };
    }

    /// Lend the caught value's text.
    pub fn text(&self) -> &str {
        return match self {
            Self::Error {
                message,
            } => message.as_str(),
            Self::Value {
                text,
            } => text.as_str(),
        };
    }
}

/// Render one caught value as its sentence.
impl fmt::Display for CaughtCheckValue {
    /// Write the caught value's text.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.text());
    }
}

/// The two run layers the gate starts together.
///
/// What:
///  `GateCheckRunLayers` answers boxed futures for the suite and Clippy,
///  taking the bound each check is told;
///  its sibling free functions would stop a control injecting inert layers.
/// Why:
///  the actual container runners are written separately and bind to this seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateChecks = {
///   testRun: (deadlineMilliseconds: number) => Promise<unknown>;
///   clippyRun: (deadlineMilliseconds: number) => Promise<CommandOutcome>;
/// };
/// ```
pub trait GateCheckRunLayers {
    /// Start the whole suite under the gate's bound.
    fn test_run<'a>(
        &'a self,
        deadline_milliseconds: u64,
    ) -> Pin<Box<dyn Future<Output = Result<(), CaughtCheckValue>> + 'a>>;

    /// Start Clippy under the gate's bound.
    fn clippy_run<'a>(
        &'a self,
        deadline_milliseconds: u64,
    ) -> Pin<Box<dyn Future<Output = Result<CommandOutcome, CaughtCheckValue>> + 'a>>;
}

/// The bounds one `run_gate_checks` call waits under.
///
/// What:
///  `GateChecksOptions` holds the per-check deadline and the stop grace;
///  its sibling two bare arguments would let callers swap them.
/// Why:
///  tests shorten both while production uses the recorded defaults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateChecksOptions = { deadlineMilliseconds?: number; stopGraceMilliseconds?: number };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GateChecksOptions {
    /// How long each check is told it may take.
    pub deadline_milliseconds: u64,
    /// How long past that bound the gate waits for a check that ignores it.
    pub stop_grace_milliseconds: u64,
}

/// The defaults `runGateChecks` uses when a caller names no bounds.
impl Default for GateChecksOptions {
    /// Answer the recorded one-hour deadline and three-minute grace.
    fn default() -> Self {
        return Self {
            deadline_milliseconds: GATE_CHECK_DEADLINE_MILLISECONDS,
            stop_grace_milliseconds: GATE_STOP_GRACE_MILLISECONDS,
        };
    }
}

/// One check as it settled,
/// whichever way it ended.
///
/// What:
///  `Settled<T>` is either the check's value or the caught reason;
///  its sibling a `Result` would count the gate's own bound refusal as the check's error.
/// Why:
///  failures of both checks are collected before refusing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Settled<T> = PromiseSettledResult<T>;
/// ```
enum Settled<T> {
    /// The check answered its value.
    Fulfilled(
        /// What the check answered:
        /// no value for a suite run,
        /// the outcome for Clippy.
        T,
    ),
    /// The check or the bound threw this reason.
    Rejected(
        /// The caught reason:
        /// an error with its message,
        /// or a plain value with its text.
        CaughtCheckValue,
    ),
}

/// The sentence for a check that never answered inside its bound and grace.
///
/// What:
///  names the check,
///  the grace in milliseconds and the deadline in milliseconds the gate gave it.
/// Why:
///  a check that ignores its own bound still earns a person-readable refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${name} had still not answered ${stopGraceMilliseconds} ms after the ${deadlineMilliseconds} ms bound every gate check is given, so ...`
/// ```
fn boundary_refusal(
    name: &str,
    deadline_milliseconds: u64,
    stop_grace_milliseconds: u64,
) -> CaughtCheckValue {
    return CaughtCheckValue::error(format!(
        "{name} had still not answered {stop_grace_milliseconds} ms after the {deadline_milliseconds} ms bound every gate check is given, so the gate stopped waiting for it: a check that never ends must not hold a release open, and a check that stops at its own bound removes the container it started."
    ));
}

/// One check started now and awaited until its value,
/// failure or the bound's grace.
///
/// What:
///  converts the check's result into `Settled` and races it with the deadline plus grace timer.
/// Why:
///  the check itself reports first when it stops at its own bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function settledWithinBound({ start, name, deadlineMilliseconds, stopGraceMilliseconds }): Promise<Settled<T>>
/// ```
async fn settled_within_bound<F, T>(
    started: F,
    name: &str,
    deadline_milliseconds: u64,
    stop_grace_milliseconds: u64,
) -> Settled<T>
where
    F: Future<Output = Result<T, CaughtCheckValue>>,
{
    let bound_milliseconds: u64 = deadline_milliseconds.saturating_add(stop_grace_milliseconds);
    match tokio::time::timeout(Duration::from_millis(bound_milliseconds), started).await {
        Ok(Ok(value)) => {
            return Settled::Fulfilled(value);
        }
        Ok(Err(reason)) => {
            return Settled::Rejected(reason);
        }
        Err(_elapsed) => {
            return Settled::Rejected(boundary_refusal(
                name,
                deadline_milliseconds,
                stop_grace_milliseconds,
            ));
        }
    }
}

/// What one Clippy run printed,
/// trimmed,
/// preferring standard error when it wrote any.
///
/// What:
///  returns trimmed stderr when non-empty and trimmed stdout otherwise.
/// Why:
///  compiler diagnostics go to standard error while some failures write stdout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clippyOutputOf(outcome) {
///   const stderr = outcome.stderr.trim();
///   return stderr !== '' ? stderr : outcome.stdout.trim();
/// }
/// ```
fn clippy_output_of(outcome: &CommandOutcome) -> String {
    let stderr_text = javascript_trimmed(outcome.stderr.as_str());
    if !stderr_text.is_empty() {
        return String::from(stderr_text);
    }
    return String::from(javascript_trimmed(outcome.stdout.as_str()));
}

/// The refusal lines this pair of checks earned,
/// in the order a person reads them.
///
/// What:
///  appends one line for a failed suite and one for a rejected or nonzero Clippy.
/// Why:
///  both failures are named when both failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function failuresOf(outcome): readonly string[] { ... }
/// ```
fn failures_of(
    tests: &Settled<()>,
    clippy: &Settled<CommandOutcome>,
) -> Vec<String> {
    let mut failures: Vec<String> = Vec::new();
    if let Settled::Rejected(reason) = tests {
        failures.push(format!("the test run failed: {}", reason.text()));
    }
    match clippy {
        Settled::Rejected(reason) => {
            failures.push(format!("Clippy failed: {}", reason.text()));
        }
        Settled::Fulfilled(outcome) => {
            if outcome.status != Some(0) {
                let status_text: String = match outcome.status {
                    Some(code) => code.to_string(),
                    None => String::from("none"),
                };
                failures.push(format!(
                    "Clippy failed with status {}: {}",
                    status_text,
                    clippy_output_of(outcome)
                ));
            }
        }
    }
    return failures;
}

/// Start the gate's two checks,
/// wait for both,
/// and fail the gate on either.
///
/// What:
///  starts both layers before awaiting either,
///  waits for both even when one failed,
///  prints the pass line when both passed and refuses with every failure line otherwise.
/// Why:
///  a container left behind a failure would hold the image and host CPUs the next gate needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runGateChecks({ testRun, clippyRun, deadlineMilliseconds, stopGraceMilliseconds })
/// ```
pub async fn run_gate_checks<L: GateCheckRunLayers + ?Sized>(
    layers: &L,
    options: GateChecksOptions,
    print: &mut dyn FnMut(&str),
) -> Result<(), NativeVerificationError> {
    // Both check futures are created before either is awaited.
    let test_future = layers.test_run(options.deadline_milliseconds);
    let clippy_future = layers.clippy_run(options.deadline_milliseconds);
    // Both checks settle together in start order.
    let (tests, clippy) = tokio::join!(
        settled_within_bound(
            test_future,
            "the test run",
            options.deadline_milliseconds,
            options.stop_grace_milliseconds,
        ),
        settled_within_bound(
            clippy_future,
            "Clippy",
            options.deadline_milliseconds,
            options.stop_grace_milliseconds,
        ),
    );
    // The lines that say why the gate refused.
    let failures: Vec<String> = failures_of(&tests, &clippy);
    if !failures.is_empty() {
        return Err(NativeVerificationError::new(failures.join("\n")));
    }
    print(CLIPPY_PASSED_LINE);
    return Ok(());
}

/// Shared scripted layers for the captured pair controls.
#[cfg(test)]
#[path = "gate_checks_pair_test_support.rs"]
mod test_support;

/// Sidecar controls for the captured pair cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // native-gate-checks.unit.test.ts.
/// ```
#[cfg(test)]
#[path = "gate_checks_pair_tests.rs"]
mod tests;

/// Sidecar controls for the remaining captured pair branches.
#[cfg(test)]
#[path = "gate_checks_pair_more_tests.rs"]
mod more_tests;
