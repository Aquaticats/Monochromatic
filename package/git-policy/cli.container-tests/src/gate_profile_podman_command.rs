//! What:
//!  Running one bounded `podman info` security query through the shared program supervisor.
//! Why:
//!  The gate asks podman which seccomp profile it applies,
//!  and a hanging podman or a broken output stream must end with the TypeScript's
//!  own refusal names and sentences.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runCommand({ command: 'podman', args: ['info', '--format', '{{json .Host.Security}}'], capture: true, deadlineMilliseconds: 60_000, env: environment })
//! ```

/// Import ordered maps for the explicit child environment.
use std::collections::BTreeMap;
/// Import the wait duration type.
///
/// What:
///     `Duration` holds the query's ceiling span;
///     its sibling `Instant` holds a clock reading.
/// Why:
///     the bounded runner takes a span,
///     not a timestamp.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const deadline = Duration.fromMillis(podmanQueryDeadlineMilliseconds);
/// ```
use std::time::Duration;
/// Import the bounded captured runner with an optional deadline.
///
/// What:
///     `BoundedProgramOptions` carries the child command and byte limit,
///     `GateChildBoundedError` names its refusal branches,
///     and `run_bounded_program_options` stops the process group at the limit.
/// Why:
///     the podman report query shares the gate's capped read and group stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // runCommand capture path: readCapturedStream kills on overflow, waitForStop releases at the bound
/// ```
use crate::gate_child_bounded_process::{
    BoundedProgramOptions,
    GateChildBoundedError,
    run_bounded_program_options,
};

/// Import the podman query constants.
///
/// What:
///     `PODMAN_SECURITY_ARGUMENTS` and `PODMAN_INFO_STEP` are the query's words and refusal step.
///     Its sibling duplicating them in each function would let them drift.
/// Why:
///     The production runner and its tests name one query shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const args = ['info', '--format', '{{json .Host.Security}}'];
/// ```
use crate::gate_profile_constants::{
    PODMAN_INFO_STEP,
    PODMAN_SECURITY_ARGUMENTS,
};
/// Import the refusal type with one variant per failure branch.
///
/// What:
///     `GateProfileError` carries the step name and captured streams each branch names.
///     Its sibling returning a message alone would lose the TypeScript class name.
/// Why:
///     A start refusal,
///     deadline,
///     overflow and nonzero exit print distinct sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw new NativeVerificationError(...)
/// ```
use crate::gate_profile_error::GateProfileError;

/// Run one bounded podman security query and return its standard output.
///
/// What:
///     starts the program directly with the complete argument array,
///     applies the caller's environment when given,
///     waits at the ceiling,
///     refuses an output stream past the capture limit,
///     and refuses a nonzero or signaled exit with the TypeScript sentence;
///     its sibling `output_of_within_bound` has no overflow flag and a different timeout sentence.
/// Why:
///     The gate reads podman's JSON report and every failure path keeps its TypeScript outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runPodmanSecurityCommand({ program, environment, ceiling, captureLimitBytes }) {
///   const outcome = await runCommand({ command: program, args: ['info', '--format', '{{json .Host.Security}}'], capture: true, deadlineMilliseconds: ceiling, env: environment });
///   return outcome.stdout;
/// }
/// ```
pub(crate) fn run_podman_security_command(
    program: &str,
    environment: Option<&[(String, String)]>,
    ceiling: Duration,
    capture_limit_bytes: usize,
) -> Result<String, GateProfileError> {
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(built) => built,
        Err(_error) => {
            return Err(GateProfileError::PodmanCommandCouldNotStartOrRead {
                step: PODMAN_INFO_STEP.to_string(),
            });
        }
    };
    return runtime.block_on(run_podman_security_query(
        program,
        environment,
        ceiling,
        capture_limit_bytes,
    ));
}

/// Run one bounded podman security query on the caller's runtime.
///
/// What:
///  builds the complete query options with the caller's environment,
///  ceiling and capture limit,
///  and maps each bounded-run refusal to its profile error branch.
/// Why:
///  a query that outlives its ceiling or passes the capture limit must stop
///  before it can keep writing.
///
async fn run_podman_security_query(
    program: &str,
    environment: Option<&[(String, String)]>,
    ceiling: Duration,
    capture_limit_bytes: usize,
) -> Result<String, GateProfileError> {
    let deadline_milliseconds: u64 = match u64::try_from(ceiling.as_millis()) {
        Ok(value) => value,
        Err(_error) => u64::MAX,
    };
    let environment_map: Option<BTreeMap<String, String>> = environment.map(|provided| {
        let mut map: BTreeMap<String, String> = BTreeMap::new();
        for (name, value) in provided {
            map.insert(name.clone(), value.clone());
        }
        return map;
    });
    let mut arguments: Vec<String> = Vec::new();
    for word in PODMAN_SECURITY_ARGUMENTS {
        arguments.push(word.to_string());
    }
    let options = BoundedProgramOptions {
        program: program.to_string(),
        args: arguments,
        environment: environment_map,
        working_directory: None,
        capture: true,
        capture_limit_bytes,
        deadline_milliseconds: Some(deadline_milliseconds),
    };
    let result: Result<String, GateProfileError> =
        match run_bounded_program_options(options).await {
            Ok(outcome) => {
                if outcome.status == Some(0) {
                    Ok(outcome.stdout)
                } else {
                    Err(GateProfileError::PodmanCommandFailed {
                        step: PODMAN_INFO_STEP.to_string(),
                        status_code: outcome.status,
                        signal_number: outcome.signal,
                        stderr: outcome.stderr,
                    })
                }
            }
            Err(GateChildBoundedError::TimedOut {
                ..
            }) => Err(GateProfileError::PodmanCommandStoppedAtDeadline {
                step: PODMAN_INFO_STEP.to_string(),
                deadline_milliseconds,
            }),
            Err(GateChildBoundedError::Overflow {
                ..
            }) => Err(GateProfileError::PodmanCommandProducedTooMuch {
                step: PODMAN_INFO_STEP.to_string(),
                capture_limit_bytes,
            }),
            Err(GateChildBoundedError::Refused {
                ..
            }) => Err(GateProfileError::PodmanCommandCouldNotStartOrRead {
                step: PODMAN_INFO_STEP.to_string(),
            }),
        };
    return result;
}
