//! Whether a controls unit state is the invocation a campaign deferred to.
//!
//! What:
//!  Reuses the shared `UnitState` record and decides whether that exact invocation is still running.
//! Why:
//!  A later unit that reuses the name must not keep an older obligation pending.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-controls-unit.ts: isInvocationRunning
//! ```

/// Import the shared systemd unit state record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnitState = { state: string; invocation: string }
/// ```
use git_policy_cli_container_tests::gate_verdict_unit_running::UnitState;

/// Active states in which a unit can still do its work.
///
/// What:
///  A borrowed static slice of state names because the set never changes.
/// Why:
///  Only active,
///  activating and deactivating invocations can still leave a record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runningStates = new Set(['active', 'activating', 'deactivating']);
/// ```
const RUNNING_STATES: [&str; 3] = ["active", "activating", "deactivating"];

/// Tell whether a unit state is the invocation that can still leave the record.
///
/// What:
///  Requires a non-empty invocation,
///  a matching `unit_state.invocation` and a running active state.
/// Why:
///  A reused unit name under another invocation is not the deferred controls run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isInvocationRunning({ state, invocation })
/// ```
pub fn is_invocation_running(
    state: &UnitState,
    invocation: &str,
) -> bool {
    if invocation.is_empty() {
        return false;
    }
    if state.invocation != invocation {
        return false;
    }
    for running in RUNNING_STATES.iter() {
        if state.state == *running {
            return true;
        }
    }
    return false;
}
