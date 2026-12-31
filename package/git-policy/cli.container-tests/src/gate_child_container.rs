//! What:
//!  One gate container run under its own name,
//!  label and ID file,
//!  with removal always armed,
//!  its client in its own process group and every deadline and capture bound kept.
//! Why:
//!  `podman run` keeps a container alive when its client is stopped,
//!  so the runner prints identity lines before output,
//!  waits for the ID file,
//!  reports a memory kill beside the client's answer,
//!  and removes the container however the run ends.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await using removal = containerRemoval({ cidFile, environment });
//! const outcome = await runGateContainer({ cidFile, identity, limits, args, deadlineMilliseconds });
//! ```

/// Import the bounded program error.
use crate::gate_child_bounded_process::GateChildBoundedError;
/// Import the bounded program request.
use crate::gate_child_bounded_process::GateChildBoundedRequest;
/// Import the bounded program runner.
use crate::gate_child_bounded_process::run_bounded_program;
/// Import the real ID poll wait.
use crate::gate_child_container_id_file::GateChildRealWait;
/// Import the bounded ID announcement.
use crate::gate_child_container_id_file::announce_container_id;
/// Import the verification refusal type.
use crate::gate_child_error::NativeVerificationError;
/// Import the memory measurement hook.
use crate::gate_child_memory_hook::GateChildMemoryMeter;
/// Import the memory watch trait.
use crate::gate_child_memory_hook::GateChildMemoryWatch;
/// Import the naming hook.
use crate::gate_child_naming_hook::GateChildContainerNaming;
/// Import the container identity record.
use crate::gate_child_types::GateChildContainerIdentity;
/// Import the process outcome record.
use crate::gate_child_types::GateChildProcessOutcome;
/// Import the shared signal name table.
/// What:
///     `signal_name` turns a terminating signal number into Node's `SIGTERM`-style name.
/// Why:
///     The container failure sentence names the signal as `SIGKILL` rather than its number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { signalName } from '@monochromatic-dev/starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::naming_a_signal_from_its_number::signal_name::signal_name;
/// Import the ordered environment map.
use std::collections::BTreeMap;
/// Import the client-settlement watch channel and its sender.
use tokio::sync::watch;

/// Milliseconds removing one gate container may take before it is stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const containerRemovalDeadlineMilliseconds = 120_000;
/// ```
pub const CONTAINER_REMOVAL_DEADLINE_MILLISECONDS: u64 = 120_000;

/// Largest output one container client stream may produce before it is cut off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const captureLimitBytes = 67_108_864;
/// ```
const CONTAINER_CAPTURE_LIMIT_BYTES: usize = 67_108_864;

/// Everything one gate container run needs from its caller and hooks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface RunGateContainer { cidFile: string; identity: GateContainerIdentity; limits: string[]; args: string[]; capture?: boolean; allowFailure?: boolean; deadlineMilliseconds: number; environment?: NodeJS.ProcessEnv; onStarted?: (id: string) => Promise<void>; watchMemory?: (o: { containerId: string }) => ContainerMemoryWatch }
/// ```
pub struct GateChildRunContainerRequest<'a> {
    /// File the client writes the container's ID to.
    pub cid_file: &'a str,
    /// The container's role,
    /// name and label.
    pub identity: &'a GateChildContainerIdentity,
    /// Complete limit arguments the caller hands the container.
    pub limits: &'a [String],
    /// Complete `podman run` arguments after identity and limits.
    pub args: &'a [String],
    /// Whether to capture output instead of streaming it.
    pub capture: bool,
    /// Whether a nonzero exit is evidence the caller inspects.
    pub allow_failure: bool,
    /// How long the client may run before it and its group are stopped.
    pub deadline_milliseconds: u64,
    /// Environment both clients run in,
    /// or the inherited environment when absent.
    pub environment: Option<&'a BTreeMap<String, String>>,
    /// Receives the container's ID once the client writes it.
    pub on_started: Option<&'a mut dyn FnMut(&str)>,
    /// Naming provider for identity arguments and printed lines.
    pub naming: &'a dyn GateChildContainerNaming,
    /// Measurement provider for the container memory watch.
    pub memory: &'a dyn GateChildMemoryMeter,
    /// Receives each exact line the run prints.
    pub lines: &'a mut dyn FnMut(&str),
}

/// Map one bounded run failure to the container client's refusal sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// failureOf(error, step, deadlineMilliseconds);
/// ```
fn container_failure(
    error: GateChildBoundedError,
    step: &str,
    deadline_milliseconds: u64,
) -> NativeVerificationError {
    return match error {
        GateChildBoundedError::TimedOut {
            ..
        } => NativeVerificationError::stopped_at_deadline(format!(
            "{step} was still running after {deadline_milliseconds} ms, the bound it is given, so it and everything it started were stopped."
        )),
        GateChildBoundedError::Overflow {
            limit_bytes,
            ..
        } => NativeVerificationError::new(format!(
            "{step} produced more than {limit_bytes} bytes on one output stream."
        )),
        GateChildBoundedError::Refused {
            ..
        } => NativeVerificationError::new(format!(
            "{step} could not start or its output could not be read."
        )),
    };
}

/// Map one container client answer to its outcome or refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!allowFailure && outcome.status !== 0) throw new NativeVerificationError(`${step} failed (status ${status}, signal ${signal}). ${stderr}`);
/// ```
fn settle_client_outcome(
    answer: Result<GateChildProcessOutcome, GateChildBoundedError>,
    step: &str,
    deadline_milliseconds: u64,
    allow_failure: bool,
) -> Result<GateChildProcessOutcome, NativeVerificationError> {
    let outcome: GateChildProcessOutcome = match answer {
        Ok(outcome) => outcome,
        Err(error) => return Err(container_failure(error, step, deadline_milliseconds)),
    };
    if allow_failure {
        return Ok(outcome);
    }
    if outcome.status == Some(0) && outcome.signal.is_none() {
        return Ok(outcome);
    }
    let status: String = match outcome.status {
        Some(code) => code.to_string(),
        None => "none".to_owned(),
    };
    let signal: String = match outcome.signal {
        Some(number) => match signal_name(number) {
            Some(name) => String::from(name),
            None => format!("SIG{number}"),
        },
        None => "none".to_owned(),
    };
    return Err(NativeVerificationError::new(format!(
        "{step} failed (status {status}, signal {signal}). {}",
        outcome.stderr
    )));
}

/// Remove one gate container when the run that started it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runCommand({ command: 'podman', args: ['rm', '--force', '--ignore', '--time', '0', '--cidfile', cidFile], capture: true, allowFailure: true, deadlineMilliseconds: containerRemovalDeadlineMilliseconds });
/// ```
pub async fn remove_gate_container(
    cid_file: &str,
    environment: Option<&BTreeMap<String, String>>,
) -> Result<(), NativeVerificationError> {
    return remove_gate_container_with_deadline(
        cid_file,
        environment,
        CONTAINER_REMOVAL_DEADLINE_MILLISECONDS,
    )
    .await;
}

/// Remove one gate container with the given removal deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// containerRemoval({ cidFile, environment })[Symbol.asyncDispose]();
/// ```
pub async fn remove_gate_container_with_deadline(
    cid_file: &str,
    environment: Option<&BTreeMap<String, String>>,
    deadline_milliseconds: u64,
) -> Result<(), NativeVerificationError> {
    let args: Vec<String> = vec![
        "rm".to_owned(),
        "--force".to_owned(),
        "--ignore".to_owned(),
        "--time".to_owned(),
        "0".to_owned(),
        "--cidfile".to_owned(),
        cid_file.to_owned(),
    ];
    let request = GateChildBoundedRequest {
        program: "podman".to_owned(),
        args,
        environment: environment.cloned(),
        working_directory: None,
        capture: true,
        capture_limit_bytes: CONTAINER_CAPTURE_LIMIT_BYTES,
        deadline_milliseconds,
    };
    let answer = run_bounded_program(request).await;
    return match answer {
        Ok(_outcome) => Ok(()),
        Err(error) => Err(container_failure(error, "podman rm", deadline_milliseconds)),
    };
}

/// Combine a primary failure with a cleanup failure so neither is lost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw cleanupError ?? primaryError;
/// ```
fn combine_failures(
    primary: Option<NativeVerificationError>,
    cleanup: Option<NativeVerificationError>,
) -> Option<NativeVerificationError> {
    return match (primary, cleanup) {
        (Some(first), Some(second)) => Some(NativeVerificationError::new(format!(
            "{first}; cleanup failed: {second}"
        ))),
        (Some(first), None) => Some(first),
        (None, Some(second)) => Some(second),
        (None, None) => None,
    };
}

/// Run one gate container under its own name,
/// label and ID file,
/// print its lines and remove it however the run ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runGateContainer(request): Promise<CommandOutcome>
/// ```
pub async fn run_gate_container(
    request: GateChildRunContainerRequest<'_>
) -> Result<GateChildProcessOutcome, NativeVerificationError> {
    let GateChildRunContainerRequest {
        cid_file,
        identity,
        limits,
        args,
        capture,
        allow_failure,
        deadline_milliseconds,
        environment,
        mut on_started,
        naming,
        memory,
        lines,
    } = request;
    let container_line: String = naming.container_line(identity, cid_file);
    lines(container_line.as_str());
    let mut run_args: Vec<String> = vec![
        "run".to_owned(),
        "--cidfile".to_owned(),
        cid_file.to_owned(),
    ];
    run_args.extend(naming.container_arguments(identity));
    run_args.extend(limits.iter().cloned());
    run_args.extend(args.iter().cloned());
    let bounded = GateChildBoundedRequest {
        program: "podman".to_owned(),
        args: run_args,
        environment: environment.cloned(),
        working_directory: None,
        capture,
        capture_limit_bytes: CONTAINER_CAPTURE_LIMIT_BYTES,
        deadline_milliseconds,
    };
    let (ended_sender, mut ended_receiver) = watch::channel(false);
    let task = tokio::spawn(async move {
        let answer = run_bounded_program(bounded).await;
        let _sent: Result<(), watch::error::SendError<bool>> = ended_sender.send(true);
        return answer;
    });
    let mut watched: Option<Box<dyn GateChildMemoryWatch>> = None;
    let mut poll_wait: GateChildRealWait = GateChildRealWait;
    let announce_result = announce_container_id(
        identity,
        cid_file,
        &mut ended_receiver,
        crate::gate_child_container_id_file::CONTAINER_ID_DEADLINE_MILLISECONDS,
        &mut poll_wait,
        naming,
        lines,
        Some(&mut |id: &str| {
            watched = Some(memory.watch(id));
            if let Some(caller) = on_started.as_mut() {
                caller(id);
            }
        }),
    )
    .await;
    if let Err(error) = announce_result {
        let removal = remove_gate_container(cid_file, environment).await;
        let _client: Result<
            Result<GateChildProcessOutcome, GateChildBoundedError>,
            tokio::task::JoinError,
        > = task.await;
        if let Some(watch) = watched {
            let _stopped: std::io::Result<()> = watch.stop();
        }
        let failure: Option<NativeVerificationError> = combine_failures(Some(error), removal.err());
        return match failure {
            Some(found) => Err(found),
            None => Err(NativeVerificationError::new("announcement failed")),
        };
    }
    let client_answer: Result<GateChildProcessOutcome, GateChildBoundedError> = match task.await {
        Ok(answer) => answer,
        Err(error) => Err(GateChildBoundedError::Refused {
            message: error.to_string(),
        }),
    };
    let client_result: Result<GateChildProcessOutcome, NativeVerificationError> =
        settle_client_outcome(
            client_answer,
            "podman run",
            deadline_milliseconds,
            allow_failure,
        );
    let mut memory_error: Option<NativeVerificationError> = None;
    if let Some(watch) = watched {
        if let Err(error) = watch.stop() {
            memory_error = Some(NativeVerificationError::new(error.to_string()));
        }
        if let Some(line) = watch.killed_line(identity.role) {
            lines(line.as_str());
        }
    }
    let removal_result = remove_gate_container(cid_file, environment).await;
    let (primary, outcome): (
        Option<NativeVerificationError>,
        Option<GateChildProcessOutcome>,
    ) = match (client_result, memory_error) {
        (Ok(found), None) => (None, Some(found)),
        (Ok(_found), Some(error)) => (Some(error), None),
        (Err(error), None) => (Some(error), None),
        (Err(first), Some(second)) => (
            Some(NativeVerificationError::new(format!(
                "{first}; memory watch failed: {second}"
            ))),
            None,
        ),
    };
    let combined: Option<NativeVerificationError> = combine_failures(primary, removal_result.err());
    if let Some(error) = combined {
        return Err(error);
    }
    return match outcome {
        Some(found) => Ok(found),
        None => Err(NativeVerificationError::new(
            "container outcome was consumed",
        )),
    };
}
