//! Whole-second conversion and typed refusal mappings shared by the production rented gate machine binding.

/// Import the create failure type this module maps onto the gate refusal.
use crate::remote_machine_create::RemoteMachineCreateFailure;
/// Import the rented machine failure type the step and snapshot mappings read.
use crate::remote_machine_error::RemoteMachineFailure;
/// Import the snapshot push error type this module maps onto the gate refusal.
use crate::remote_prepare_snapshot_host::SnapshotPushError;
/// Import the gate's refusal type that the mappings build.
use crate::remote_verdict_error::RemoteVerdictError;
/// Import the JavaScript-compatible number printer for the sentence a non-whole deadline answers with.
use git_policy_rented_try::rented_options_javascript_text::javascript_number_to_string;

/// Convert a gate's deadline into the whole seconds the shared script builder takes.
pub(crate) fn whole_seconds_of(checks_deadline_seconds: f64) -> Result<u64, RemoteVerdictError> {
    if checks_deadline_seconds.is_finite()
        && checks_deadline_seconds >= 0.0
        && checks_deadline_seconds.fract() == 0.0
        && checks_deadline_seconds < (u64::MAX as f64)
    {
        return Ok(checks_deadline_seconds as u64);
    }
    return Err(RemoteVerdictError::plain(format!(
        "the shared gate script builder takes whole seconds that fit an unsigned 64-bit integer, and this call gave {}",
        javascript_number_to_string(checks_deadline_seconds)
    )));
}

/// Map one machine step failure into the gate refusal type.
pub(crate) fn machine_failure_to_verdict(failure: RemoteMachineFailure) -> RemoteVerdictError {
    return match failure {
        RemoteMachineFailure::Refusal(error) => RemoteVerdictError::rented_machine(error.message()),
        RemoteMachineFailure::GuestDriver(error) => RemoteVerdictError::plain(error.message()),
        RemoteMachineFailure::BackendChoice(error) => RemoteVerdictError::plain(error.message()),
        RemoteMachineFailure::Plain(message) => RemoteVerdictError::plain(message),
    };
}

/// Map one machine create failure into the gate refusal type.
pub(crate) fn create_failure_to_verdict(failure: RemoteMachineCreateFailure) -> RemoteVerdictError {
    return match failure {
        RemoteMachineCreateFailure::Refusal(error) => {
            RemoteVerdictError::rented_machine(error.message())
        }
        RemoteMachineCreateFailure::Recipe(error) => RemoteVerdictError::plain(error.message()),
    };
}

/// Map one snapshot push failure into the gate refusal type.
pub(crate) fn snapshot_failure_to_verdict(failure: SnapshotPushError) -> RemoteVerdictError {
    return match failure {
        SnapshotPushError::RentedMachine {
            error,
        } => RemoteVerdictError::rented_machine(error.message()),
        SnapshotPushError::NativeGate {
            error,
        } => RemoteVerdictError::plain(error.message()),
        SnapshotPushError::GuestScript {
            refusal,
        } => RemoteVerdictError::plain(refusal.message()),
        SnapshotPushError::Io {
            message,
        } => RemoteVerdictError::plain(message),
    };
}
