//! What:
//!  The verdict a finished latency benchmark reaches:
//!  failed samples first and broken bounds second.
//! Why:
//!  A sample the run could not measure makes every figure beside it unreliable,
//!  so its error class wins over a bound violation,
//!  and the thrown error message is the process status.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { assertPerfVerdict, PerfSamplesFailedError, PerfBoundsExceededError } from './native-perf-verdict.ts';
//! ```

/// What:
///  The bound violation shape a bounds error prints.
/// Why:
///  Each broken requirement is rendered through the shared violation line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BoundViolation } from './native-perf-judge.ts';
/// ```
use crate::latency_judging::BoundViolation;
/// What:
///  The shared violation line the bounds error puts after its heading.
/// Why:
///  The verdict and a printed report must spell one broken requirement the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { violationLine } from './native-perf-lines.ts';
/// ```
use crate::latency_report_lines::violation_line;
/// What:
///  The failed sample shape a samples-failed error describes.
/// Why:
///  Its arm,
///  round,
///  status and stderr make up one verdict line each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SampleFailure } from './native-perf-measure.ts';
/// ```
use crate::latency_scenario_report::SampleFailure;
/// What:
///  `Error` marks each verdict type as a standard typed failure with a source.
///  A trait is close to a TypeScript interface.
/// Why:
///  The wrapper's benchmark can return these errors through ordinary Rust error handling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PerfSamplesFailedError extends Error {}
/// ```
use std::error::Error;
/// What:
///  `fmt` supplies `Display` and `Formatter` for the exact verdict messages.
/// Why:
///  A thrown error's text names each failed sample or broken requirement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// override toString(): string { return this.message; }
/// ```
use std::fmt;

/// What:
///  Describe one failed sample the way the verdict's message names it:
///  which arm of which scenario,
///  which round and what Git said.
///       `&SampleFailure` borrows the record (sibling `SampleFailure` would move it).
/// Why:
///  Every failure line keeps the scenario,
///  arm and round so a reader knows which sample failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function describeFailure(failure: SampleFailure): string
/// ```
fn describe_failure(failure: &SampleFailure) -> String {
    // What: `arm` is "wrapped" or "direct" according to the failed side.
    // Why:  both arms run every scenario and a failure names which one broke.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arm = failure.wrapped ? 'wrapped' : 'direct';
    // ```
    let arm: &str = if failure.wrapped { "wrapped" } else { "direct" };
    // What: Match the optional exit code into the phrase the message prints.
    // Why:  a command that produced no status is described as exiting nonzero without a number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = failure.status === undefined ? 'exited nonzero' : `exited ${String(failure.status)}`;
    // ```
    let status: String = match failure.status {
        Some(code) => format!("exited {code}"),
        None => String::from("exited nonzero"),
    };
    return format!(
        "{} ({arm}) round {} {status}: {}",
        failure.scenario, failure.sample, failure.stderr
    );
}

/// What:
///  `PerfSamplesFailedError` names the samples a finished run could not measure.
///       Its `failures` field is an owned `Vec<SampleFailure>` (sibling `&[SampleFailure]`);
///  the error takes ownership so the verdict can outlive the measurement.
/// Why:
///  This classification tells an unmeasurable run apart from a wrapper that was too slow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export class PerfSamplesFailedError extends Error {}
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct PerfSamplesFailedError {
    /// Failed samples in the order the run produced them.
    failures: Vec<SampleFailure>,
}

/// What:
///  `impl PerfSamplesFailedError` constructs and inspects failures of unmeasured samples.
/// Why:
///  The verdict creates the error and callers classify it without parsing text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new PerfSamplesFailedError(failures);
/// ```
impl PerfSamplesFailedError {
    /// What:
    ///  Build the error from the failed samples the run collected.
    /// Why:
    ///  The message names every failure and the count decides singular or plural wording.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(failures: readonly SampleFailure[]) { super(...); }
    /// ```
    pub fn new(failures: Vec<SampleFailure>) -> PerfSamplesFailedError {
        return PerfSamplesFailedError {
            failures,
        };
    }

    /// What:
    ///  Borrow the failed samples stored in the error.
    /// Why:
    ///  A caller can report them without cloning the list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.failures;
    /// ```
    pub fn failures(&self) -> &[SampleFailure] {
        return self.failures.as_slice();
    }

    /// What:
    ///  Return the stable class name the TypeScript error carries.
    /// Why:
    ///  Logs and fixtures distinguish this classification from other verdict errors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name; // 'PerfSamplesFailedError'
    /// ```
    pub fn name(&self) -> &'static str {
        return "PerfSamplesFailedError";
    }
}

/// What:
///  `impl fmt::Display for PerfSamplesFailedError` supplies the exact verdict message.
/// Why:
///  The message lists the count sentence followed by one line per failed sample.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return [countSentence, ...failures.map(describeFailure)].join('\n');
/// ```
impl fmt::Display for PerfSamplesFailedError {
    /// What:
    ///  Write the count sentence and then one line for each failed sample.
    /// Why:
    ///  `formatter` is borrowed only for this rendering.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.write_str(lines.join('\n'));
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What: `noun` chooses singular wording for exactly one failure.
        // Why:
        //  the fixture corpus pins `1 sample` and `2 samples`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const noun = failures.length === 1 ? 'sample' : 'samples';
        // ```
        let noun: &str = if self.failures.len() == 1 {
            "sample"
        } else {
            "samples"
        };
        // What: `lines` holds the heading followed by each described failure.
        // Why:  joining with newlines gives the exact multiline error message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lines = [`${length} ${noun} failed, so the run measured too little to judge:`];
        // ```
        let mut lines: Vec<String> = Vec::<String>::new();
        lines.push(format!(
            "{} {noun} failed, so the run measured too little to judge:",
            self.failures.len()
        ));
        for failure in &self.failures {
            lines.push(describe_failure(failure));
        }
        return formatter.write_str(lines.join("\n").as_str());
    }
}

/// What:
///  `impl Error for PerfSamplesFailedError` marks the type as a standard error.
/// Why:
///  Callers can propagate it through the ordinary error channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PerfSamplesFailedError extends Error {}
/// ```
impl Error for PerfSamplesFailedError {}

/// What:
///  `PerfBoundsExceededError` names the requirements a finished run's judged figures broke.
///       Its `violations` field is an owned `Vec<BoundViolation>` (sibling `&[BoundViolation]`);
///  ownership keeps the violations beside the message.
/// Why:
///  This classification means the wrapper was measured and found too slow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export class PerfBoundsExceededError extends Error {}
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct PerfBoundsExceededError {
    /// Broken requirements in report and round order.
    violations: Vec<BoundViolation>,
}

/// What:
///  `impl PerfBoundsExceededError` constructs and inspects broken-requirement failures.
/// Why:
///  The verdict creates the error and callers classify it without parsing text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new PerfBoundsExceededError(violations);
/// ```
impl PerfBoundsExceededError {
    /// What:
    ///  Build the error from the broken requirements the judge found.
    /// Why:
    ///  The message count decides singular or plural wording before each line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(violations: readonly BoundViolation[]) { super(...); }
    /// ```
    pub fn new(violations: Vec<BoundViolation>) -> PerfBoundsExceededError {
        return PerfBoundsExceededError {
            violations,
        };
    }

    /// What:
    ///  Borrow the broken requirements stored in the error.
    /// Why:
    ///  A caller can report them without cloning the list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.violations;
    /// ```
    pub fn violations(&self) -> &[BoundViolation] {
        return self.violations.as_slice();
    }

    /// What:
    ///  Return the stable class name the TypeScript error carries.
    /// Why:
    ///  Logs and fixtures distinguish this classification from unmeasured samples.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name; // 'PerfBoundsExceededError'
    /// ```
    pub fn name(&self) -> &'static str {
        return "PerfBoundsExceededError";
    }
}

/// What:
///  `impl fmt::Display for PerfBoundsExceededError` supplies the exact verdict message.
/// Why:
///  The message lists the count sentence followed by one violation line per broken requirement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return [countSentence, ...violations.map(violationLine)].join('\n');
/// ```
impl fmt::Display for PerfBoundsExceededError {
    /// What:
    ///  Write the count sentence and then one line for each broken requirement.
    /// Why:
    ///  `formatter` is borrowed only for this rendering.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.write_str(lines.join('\n'));
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What: `wording` chooses singular or plural for the requirement count.
        // Why:
        //  the fixture corpus pins `1 requirement was` and `2 requirements were`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const wording = violations.length === 1 ? 'requirement was' : 'requirements were';
        // ```
        let wording: &str = if self.violations.len() == 1 {
            "requirement was"
        } else {
            "requirements were"
        };
        // What: `lines` holds the heading followed by each printed violation line.
        // Why:  joining with newlines gives the exact multiline error message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lines = [`${length} ${wording} not met:`];
        // ```
        let mut lines: Vec<String> = Vec::<String>::new();
        lines.push(format!("{} {wording} not met:", self.violations.len()));
        for violation in &self.violations {
            lines.push(violation_line(violation));
        }
        return formatter.write_str(lines.join("\n").as_str());
    }
}

/// What:
///  `impl Error for PerfBoundsExceededError` marks the type as a standard error.
/// Why:
///  Callers can propagate it through the ordinary error channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PerfBoundsExceededError extends Error {}
/// ```
impl Error for PerfBoundsExceededError {}

/// What:
///  `PerfVerdictError` is the single result error of a finished run's verdict:
///  failed samples or broken requirements.
/// Why:
///  One enum lets the caller classify both outcomes while each message keeps its TypeScript class name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PerfVerdictError = PerfSamplesFailedError | PerfBoundsExceededError;
/// ```
#[derive(Clone, Debug, PartialEq)]
pub enum PerfVerdictError {
    /// What:
    ///  Samples the run could not measure;
    ///  reported before any broken requirement.
    /// Why:
    ///  A figure beside a failed sample is not evidence of anything.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new PerfSamplesFailedError(failures)
    /// ```
    SamplesFailed(
        /// What:
        ///  The inner samples-failed error this variant carries.
        /// Why:
        ///  Callers can inspect its failure list and exact message.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// error instanceof PerfSamplesFailedError
        /// ```
        PerfSamplesFailedError,
    ),
    /// What:
    ///  Requirements whose judged figures reached their bounds.
    /// Why:
    ///  The run measured and found the wrapper too slow.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new PerfBoundsExceededError(violations)
    /// ```
    BoundsExceeded(
        /// What:
        ///  The inner bounds-exceeded error this variant carries.
        /// Why:
        ///  Callers can inspect its violations and exact message.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// error instanceof PerfBoundsExceededError
        /// ```
        PerfBoundsExceededError,
    ),
}

/// What:
///  `impl PerfVerdictError` exposes the stable class name of the selected variant.
/// Why:
///  Tests and logs classify the verdict without parsing its message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name;
/// ```
impl PerfVerdictError {
    /// What:
    ///  Return the name of the error class this variant represents.
    /// Why:
    ///  A failed-sample verdict must stay distinct from a slow-wrapper verdict.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        match self {
            PerfVerdictError::SamplesFailed(error) => return error.name(),
            PerfVerdictError::BoundsExceeded(error) => return error.name(),
        }
    }
}

/// What:
///  `impl fmt::Display for PerfVerdictError` forwards to the selected variant's message.
/// Why:
///  A caller printing the verdict sees the exact message the TypeScript throws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message;
/// ```
impl fmt::Display for PerfVerdictError {
    /// What:
    ///  Write whichever inner error message applies.
    /// Why:
    ///  The enum adds classification without changing the printed sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error.toString();
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            PerfVerdictError::SamplesFailed(error) => {
                return fmt::Display::fmt(error, formatter);
            }
            PerfVerdictError::BoundsExceeded(error) => {
                return fmt::Display::fmt(error, formatter);
            }
        }
    }
}

/// What:
///  `impl Error for PerfVerdictError` makes the selected inner error available as its source.
/// Why:
///  Standard error chaining preserves the exact classification a caller may inspect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.cause;
/// ```
impl Error for PerfVerdictError {
    /// What:
    ///  Return the wrapped samples-failed or bounds-exceeded error.
    /// Why:
    ///  A caller can recover the typed variant through the standard error chain.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return this as Error;
    /// ```
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            PerfVerdictError::SamplesFailed(error) => return Some(error),
            PerfVerdictError::BoundsExceeded(error) => return Some(error),
        }
    }
}

/// What:
///  Decide a finished run's status by returning an error over what it found.
/// Why:
///  A sample the run could not measure is reported before a broken requirement,
///  because figures computed beside a failed sample are not evidence of anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function assertPerfVerdict({ failures, violations }): void {
///   if (failures.length > 0) throw new PerfSamplesFailedError(failures);
///   if (violations.length > 0) throw new PerfBoundsExceededError(violations);
/// }
/// ```
pub fn assert_perf_verdict(
    failures: &[SampleFailure],
    violations: &[BoundViolation],
) -> Result<(), PerfVerdictError> {
    if !failures.is_empty() {
        return Err(PerfVerdictError::SamplesFailed(
            PerfSamplesFailedError::new(failures.to_vec()),
        ));
    }
    if !violations.is_empty() {
        return Err(PerfVerdictError::BoundsExceeded(
            PerfBoundsExceededError::new(violations.to_vec()),
        ));
    }
    return Ok(());
}

/// Controls for the benchmark verdict stay out of release builds.
#[cfg(test)]
#[path = "latency_verdict_tests.rs"]
mod tests;
