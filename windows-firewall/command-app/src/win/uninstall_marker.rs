//! What:
//!     The mark and counts of a removal that stopped before finishing,
//!     kept in the administrator-only registry key.
//! Why:
//!     Every other command and doctor stop saying wfwc is whole until removal finishes,
//!     and running `wfwc uninstall` again finds the same mark and finishes with the same numbers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function isRemovalPending(): boolean
//! export function markRemovalStarted(): Result<void, string>
//! export function writeRemovalSnapshot(snapshot: RemovalSnapshot): void
//! export function readRemovalSnapshot(): RemovalSnapshot | undefined
//! export function clearRemovalMarker(): Result<void, string>
//! ```

/// What:
///     `wfwc_rule_core::screen::DecisionKinds` counts answers by the consequence removing each kind has.
/// Why:
///     A retry after a kill shows the same kind counts and warnings as the first run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DecisionKinds } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::DecisionKinds;

/// What:
///     `MARKER_TEXT` is the content written to the unfinished-removal value.
/// Why:
///     The value is present while removal is unfinished and its text keeps the value human readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MARKER_TEXT = 'wfwc removal did not finish; run wfwc uninstall again';
/// ```
const MARKER_TEXT: &str = "wfwc removal did not finish; run wfwc uninstall again";

/// What:
///     `RemovalSnapshot` is the plain decision count written at the start of removal.
/// Why:
///     A retry shows the same count and warning after a kill.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RemovalSnapshot = { decisions: number; ending: number; outboundBlocked: boolean; kinds: DecisionKinds; endingKinds: DecisionKinds };
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RemovalSnapshot {
    /// How many decisions existed when removal started.
    pub decisions: usize,
    /// How many of them ended by themselves.
    pub ending: usize,
    /// Whether Windows blocks outgoing traffic by default.
    pub outbound_blocked: bool,
    /// How many decisions of each kind existed when removal started.
    #[serde(default)]
    pub kinds: DecisionKinds,
    /// How many ending decisions of each kind existed when removal started.
    #[serde(default)]
    pub ending_kinds: DecisionKinds,
}

/// What:
///     `write_removal_snapshot` saves the decision counts in the protected registry key.
/// Why:
///     A kill after the service stops still lets a retry show the real count without any file ordinary users can write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeRemovalSnapshot(snapshot: RemovalSnapshot): void
/// ```
pub fn write_removal_snapshot(snapshot: RemovalSnapshot) {
    let Ok(text) = serde_json::to_string(&snapshot) else {
        return;
    };
    let _ = crate::win::admin_store::write_string_value(
        crate::win::admin_store::UNINSTALL_SNAPSHOT_VALUE,
        text.as_str(),
    );
}

/// What:
///     `read_removal_snapshot` reads the saved counts of an unfinished removal from the protected key.
/// Why:
///     Inventory uses them when the service and firewall cannot be read and ignores files ordinary users wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRemovalSnapshot(): RemovalSnapshot | undefined
/// ```
pub fn read_removal_snapshot() -> Option<RemovalSnapshot> {
    let text: String = crate::win::admin_store::read_string_value(
        crate::win::admin_store::UNINSTALL_SNAPSHOT_VALUE,
    )?;
    return serde_json::from_str(text.as_str()).ok();
}

/// What:
///     `is_removal_pending` says whether the unfinished-removal value is present.
/// Why:
///     Setup and every other command refuse to claim wfwc is whole while removal is marked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isRemovalPending(): boolean
/// ```
pub fn is_removal_pending() -> bool {
    return crate::win::admin_store::value_exists(
        crate::win::admin_store::UNINSTALL_IN_PROGRESS_VALUE,
    );
}

/// What:
///     `mark_removal_started` writes the unfinished-removal value before the first change of removal.
/// Why:
///     A kill after this point leaves a sign only administrators can place and everyone can read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markRemovalStarted(): Result<void, string>
/// ```
pub fn mark_removal_started() -> Result<(), String> {
    if is_removal_pending() {
        return Ok(());
    }
    return crate::win::admin_store::write_string_value(
        crate::win::admin_store::UNINSTALL_IN_PROGRESS_VALUE,
        MARKER_TEXT,
    );
}

/// What:
///     `clear_removal_marker` deletes the unfinished-removal value and its counts.
/// Why:
///     A failed removal keeps the mark so the next run still sees it,
///     and a finished one leaves no value or empty key behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearRemovalMarker(): Result<void, string>
/// ```
pub fn clear_removal_marker() -> Result<(), String> {
    crate::win::admin_store::delete_value(crate::win::admin_store::UNINSTALL_IN_PROGRESS_VALUE)?;
    crate::win::admin_store::delete_value(crate::win::admin_store::UNINSTALL_SNAPSHOT_VALUE)?;
    return crate::win::admin_store::delete_key_when_empty();
}
