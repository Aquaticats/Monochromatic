//! What systemd reports about a transient controls unit and whether it still runs.
//!
//! What:
//!  Binds the shared unit state record and reader,
//!  and the planted evidence invocation check,
//!  to the names of the planted controls unit module.
//! Why:
//!  Unit inspection and exact-invocation comparison already live in the shared
//!  unit verdict and planted evidence ports,
//!  so this module exposes them without a second reader.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-controls-unit.ts
//! // inspectUnit, isInvocationRunning, UnitState
//! ```

/// Re-export the shared systemd unit state record.
///
/// What:
///  `UnitState` owns `ActiveState` and `InvocationID` texts.
/// Why:
///  The parallel launcher and obligation validator share the record the verdict reader returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type UnitState = { readonly state: string; readonly invocation: string };
/// ```
pub use git_policy_cli_container_tests::gate_verdict_unit_running::UnitState;

/// Import the planted evidence refusal type.
///
/// What:
///  `PlantedEvidenceError` keeps the JavaScript error name,
///  sentence and optional Node code.
/// Why:
///  Callers compare and print the refusal through this shared mutation error shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlantedEvidenceError = Error & { readonly code?: string };
/// ```
use crate::planted_evidence_error::PlantedEvidenceError;
/// Import the shared unit inspector with its process-code refusal.
///
/// What:
///  `inspect_shared_unit` asks `systemctl --user show` through the approved verdict module.
/// Why:
///  The mutation modules keep one shared inspector and map its refusal to their refusal shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { inspectUnit } from './native-planted-controls-unit.ts';
/// ```
use git_policy_cli_container_tests::gate_verdict_unit_running::{
    UnitInspectionError,
    inspect_unit as inspect_shared_unit,
};

/// Convert one shared inspection refusal into the planted evidence error shape.
///
/// What:
///  keeps a refused start's Node code under `Io` and uses a plain `Error` for failed executions.
/// Why:
///  The TypeScript inspector throws a plain `Error`,
///  with `code` only for a refused spawn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.code === undefined ? new Error(error.message) : Object.assign(new Error(error.message), { code: error.code });
/// ```
fn planted_error_from_inspection(error: &UnitInspectionError) -> PlantedEvidenceError {
    let message: String = error.message().to_string();
    return match error.code() {
        Some(code) => PlantedEvidenceError::Io {
            code: Some(code),
            message,
        },
        None => PlantedEvidenceError::run(message),
    };
}

/// Ask the shared reader about one transient unit and report its refusal in this crate's shape.
///
/// What:
///  delegates to `inspect_shared_unit` and converts a failed inspection to `PlantedEvidenceError`.
/// Why:
///  Missing `systemctl` and failed executions stay errors instead of becoming an absent unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function inspectUnit(unit: string): Promise<UnitState>;
/// ```
pub fn inspect_unit(unit: &str) -> Result<UnitState, PlantedEvidenceError> {
    // What: `match` converts the shared error without changing its sentence or code.
    // Why:  callers in this crate read the planted evidence refusal fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return await inspectUnit(unit); } catch (error) { throw error; }
    // ```
    return match inspect_shared_unit(unit) {
        Ok(state) => Ok(state),
        Err(error) => Err(planted_error_from_inspection(&error)),
    };
}

/// Re-export the exact invocation running check from the planted evidence port.
///
/// What:
///  `is_invocation_running` requires a non-empty invocation,
///  a matching unit invocation and a running active state.
/// Why:
///  A reused unit name under another invocation must not be taken for the deferred run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function isInvocationRunning({ state, invocation }): boolean;
/// ```
pub use crate::planted_evidence_unit_state::is_invocation_running;
