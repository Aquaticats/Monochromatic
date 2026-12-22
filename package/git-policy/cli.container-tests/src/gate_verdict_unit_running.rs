//! Asking systemd whether one user unit still runs.
//!
//! The states come from `systemctl show`,
//! which is the only answer systemd gives once a transient unit is unloaded:
//! a unit the manager does not know is one
//! that stopped.

/// Import the still-running trait the verdict wait asks through.
///
/// What:
///     `StillRunningCheck` is the one-method trait a wait calls between looks.
/// Why:
///     a unit-check value answers that question from a fixed unit name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StillRunningCheck } from './native-gate-verdict-reader.ts';
/// ```
use crate::gate_verdict_wait::StillRunningCheck;

/// A unit as systemd reports it.
///
/// What:
///     `UnitState` owns the `ActiveState` and `InvocationID` texts;
///     its siblings two separate strings would let callers swap which is which.
/// Why:
///     the verdict reader only needs the active state,
///     while systemd prints both properties in one answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnitState = { state: string; invocation: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitState {
    /// `ActiveState`,
    /// or empty text for a unit systemd does not know.
    pub state: String,
    /// `InvocationID`,
    /// or empty text.
    pub invocation: String,
}

/// A still-running check that asks systemd about one fixed unit.
///
/// What:
///     `UnitStillRunning` holds a borrowed unit name (`&str` is the borrowed sibling of owned `String`,
///     which the caller already holds).
/// Why:
///     the verdict wait asks whether the named gate unit stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// () => userUnitStillRunning({ unit })
/// ```
pub struct UnitStillRunning<'a> {
    /// The unit name without its `.service` suffix.
    pub unit: &'a str,
}

/// Ask systemd about the fixed unit on each check.
///
/// What:
///     implements `StillRunningCheck` by calling `user_unit_still_running`.
/// Why:
///     the wait needs a mutable check object without a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { isStillRunning: () => userUnitStillRunning({ unit }) }
/// ```
impl StillRunningCheck for UnitStillRunning<'_> {
    /// Return true while the fixed unit reports a running state.
    ///
    /// What:
    ///     delegates to `user_unit_still_running` with the stored unit name.
    /// Why:
    ///     the verdict wait asks it between log reads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await userUnitStillRunning({ unit });
    /// ```
    fn is_still_running(&mut self) -> bool {
        return user_unit_still_running(self.unit);
    }
}

/// Read one property value from `systemctl show` stdout.
///
/// What:
///     finds the first line beginning with `name=`,
///     trims its value,
///     and returns empty text when absent.
/// Why:
///     `systemctl show` prints one `Name=value` line per requested property.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// shown.stdout.split('\n').filter((line) => line.startsWith(`${name}=`))
///   .map((line) => line.slice(name.length + 1).trim()).at(0) ?? ''
/// ```
fn property_value_of(
    stdout: &str,
    name: &str,
) -> String {
    let prefix: String = format!("{}=", name);
    for line in stdout.split('\n') {
        if let Some(value) = line.strip_prefix(prefix.as_str()) {
            return value.trim().to_string();
        }
    }
    return String::new();
}

/// Ask systemd about one transient unit.
///
/// What:
///     runs `systemctl --user --no-ask-password show --property=ActiveState
///     --property=InvocationID <unit>` with captured standard error,
///     and parses the two property lines.
/// Why:
///     a unit started with `--collect` loads its log and reports no state once it ends,
///     so its absence is how the verdict knows it stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shown = await runCaptured({ program: 'systemctl', args: ['--user', 'show', '--property=ActiveState', '--property=InvocationID', unit], capture: true });
/// return { state: valueOf('ActiveState'), invocation: valueOf('InvocationID') };
/// ```
pub fn inspect_unit(unit: &str) -> UnitState {
    let output = std::process::Command::new("systemctl")
        .args([
            "--user",
            "--no-ask-password",
            "show",
            "--property=ActiveState",
            "--property=InvocationID",
            unit,
        ])
        .output()
        .expect("systemctl show runs");
    let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
    return UnitState {
        state: property_value_of(stdout.as_str(), "ActiveState"),
        invocation: property_value_of(stdout.as_str(), "InvocationID"),
    };
}

/// Tells whether one gate unit still runs.
///
/// What:
///     asks `inspect_unit` and returns true for `active`,
///     `activating` or `deactivating`;
///     every other answer is stopped.
/// Why:
///     a check with no answer yet is told from one the run never answered for by
///     whether its unit still works.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function userUnitStillRunning({ unit }) {
///   const state = await inspectUnit(unit);
///   return new Set(['active', 'activating', 'deactivating']).has(state.state);
/// }
/// ```
pub fn user_unit_still_running(unit: &str) -> bool {
    let state: String = inspect_unit(unit).state;
    return state == "active" || state == "activating" || state == "deactivating";
}
