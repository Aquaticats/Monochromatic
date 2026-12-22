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

/// Re-export the shared systemd unit state record and reader.
///
/// What:
///  `UnitState` owns `ActiveState` and `InvocationID` texts,
///  and `inspect_unit` asks `systemctl --user show` through the shared verdict reader.
/// Why:
///  The parallel launcher needs the same record and the same command systemd answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type UnitState = { readonly state: string; readonly invocation: string };
/// export async function inspectUnit(unit: string): Promise<UnitState>;
/// ```
pub use git_policy_cli_container_tests::gate_verdict_unit_running::{
    UnitState,
    inspect_unit,
};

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
