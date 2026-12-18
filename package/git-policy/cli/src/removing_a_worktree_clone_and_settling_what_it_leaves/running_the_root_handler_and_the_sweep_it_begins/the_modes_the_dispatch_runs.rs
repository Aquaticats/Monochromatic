//! What:
//!  The modes one dispatch runs behind the compatibility gate,
//!  and the gate's line around each answer.
//! Why:
//!  Each mode carries its own places or request,
//!  and a named value hands that state to the gate's one check without a closure.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = behindTheGateWith(gate, new BootReconcileRun(places.reconcile, places.readiness));
//! ```

use super::attaching_sweep_mode::{
    self,
    SweepPlaces,
};
use super::boot_reconcile_mode::{
    self,
    ReconcilePlaces,
};
use super::which_history_events_reach_the_sweep::AHistoryEventRun;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::{
    ReadinessFile,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::{
    EventIdentity,
    ShutdownUnmountPlaces,
    holder_scan_mode,
    mount_path_descendant_mode,
    record_checkout_mode,
    shutdown_unmount_mode,
    write_boot_units_mode,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_mode_arguments_requests::{
    HolderScanInvocation,
    MountPathDescendantRequest,
    RecordCheckoutRequest,
    WriteBootUnitsRequest,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::{
    BeforeRequests,
    Verdict,
    verdict_line,
};

/// What:
///  The mode run behind the compatibility gate.
/// Why:
///  A mode carries its places or request,
///  and a named value hands that state to the gate's shared check without a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface AnOutcomeBehindTheGate { run(): string; }
/// ```
pub(super) trait AnOutcomeBehindTheGate {
    /// Run the mode after the gate passed.
    fn run(&self) -> Result<String, String>;
}

/// What:
///  Read the gate's verdict and either answer its refusal line or its acceptance line.
/// Why:
///  Every gated mode prints the gate's line first,
///  and the one refusal sentence is built in one place for all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openGateLines(gate): string { ... } // throws the refusal line
/// ```
///
/// # Errors
/// The gate refused this invocation's kernel.
pub(super) fn open_gate_lines(gate: &dyn BeforeRequests) -> Result<String, String> {
    let verdict: Verdict = gate.verdict();
    let line: String = verdict_line(&verdict);
    if let Verdict::Refused(_) = verdict {
        // The gate's own sentence names the compatibility check and nothing ties it to the modes, so every mode's gate
        // refusal opens with the words a person or root's journal reads first.
        let named: String = crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_install_paths::root_modes_name();
        return Err(format!(
            "{named}: {line}\nno mode was entered and no raw request was made, so this invocation mounted nothing, unmounted nothing and recorded nothing"
        ));
    }
    return Ok(line);
}

/// What:
///  Put the gate's acceptance line before the outcome of one run.
/// Why:
///  The gate accepts or refuses once,
///  and the accepted line and the mode's own answer have one format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withTheGateLine(line, outcome) { ... }
/// ```
pub(super) fn with_the_gate_line(
    line: String,
    outcome: Result<String, String>,
) -> Result<String, String> {
    return match outcome {
        Ok(done) => Ok(format!("{line}\n{done}")),
        Err(refusal) => Err(format!("{line}\n{refusal}")),
    };
}

/// What:
///  Run a named mode behind the compatibility gate.
/// Why:
///  The release modes carry their state in a named value,
///  so this writes no closure and holds no state past the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = behindTheGateWith(gate, mode);
/// ```
pub(super) fn behind_the_gate_with(
    gate: &dyn BeforeRequests,
    outcome: &impl AnOutcomeBehindTheGate,
) -> Result<String, String> {
    let line: String = match open_gate_lines(gate) {
        Ok(line) => line,
        Err(refusal) => return Err(refusal),
    };
    return with_the_gate_line(line, outcome.run());
}

/// What:
///  The boot reconciliation run with its reconcile and readiness places.
/// Why:
///  The mode reads those two places,
///  and the gate's outcome carries them by reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class BootReconcileRun { constructor(reconcile, readiness) { ... } run() { return bootReconcileMode.runAt(this.reconcile, this.readiness); } }
/// ```
pub(super) struct BootReconcileRun<'a> {
    /// The reconciliation places.
    pub(super) reconcile: &'a ReconcilePlaces,
    /// The readiness file.
    pub(super) readiness: &'a ReadinessFile,
}

impl AnOutcomeBehindTheGate for BootReconcileRun<'_> {
    fn run(&self) -> Result<String, String> {
        return boot_reconcile_mode::run_at(self.reconcile, self.readiness);
    }
}

/// What:
///  The shutdown unmount run with its shutdown places.
/// Why:
///  The mode reads the shutdown places,
///  and the gate's outcome carries them by reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ShutdownUnmountRun { constructor(places) { this.places = places } run() { return shutdownUnmountMode.runAt(this.places); } }
/// ```
pub(super) struct ShutdownUnmountRun<'a> {
    /// The shutdown places.
    pub(super) places: &'a ShutdownUnmountPlaces,
}

impl AnOutcomeBehindTheGate for ShutdownUnmountRun<'_> {
    fn run(&self) -> Result<String, String> {
        return shutdown_unmount_mode::run_at(self.places);
    }
}

/// What:
///  The holder scan run with one invocation.
/// Why:
///  The mode reads the invocation's dataset,
///  and the gate's outcome carries it by reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HolderScanRun { constructor(invocation) { this.invocation = invocation } run() { return holderScanMode.run(this.invocation); } }
/// ```
pub(super) struct HolderScanRun<'a> {
    /// The holder scan invocation.
    pub(super) invocation: &'a HolderScanInvocation,
}

impl AnOutcomeBehindTheGate for HolderScanRun<'_> {
    fn run(&self) -> Result<String, String> {
        return holder_scan_mode::run(self.invocation);
    }
}

/// What:
///  The checkout record run with one request.
/// Why:
///  The mode reads the request's checkout and dataset,
///  and the gate's outcome carries it by reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RecordCheckoutRun { constructor(request) { this.request = request } run() { return recordCheckoutMode.run(this.request); } }
/// ```
pub(super) struct RecordCheckoutRun<'a> {
    /// The checkout record request.
    pub(super) request: &'a RecordCheckoutRequest,
}

impl AnOutcomeBehindTheGate for RecordCheckoutRun<'_> {
    fn run(&self) -> Result<String, String> {
        return match record_checkout_mode::run(self.request) {
            Ok(done) => Ok(done),
            Err(failure) => Err(failure.message()),
        };
    }
}

/// What:
///  The mount path descendant run with one request.
/// Why:
///  The mode reads the request's dataset and mount point,
///  and the gate's outcome carries it by reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class MountPathDescendantRun { constructor(request) { this.request = request } run() { return mountPathDescendantMode.run(this.request); } }
/// ```
pub(super) struct MountPathDescendantRun<'a> {
    /// The mount path descendant request.
    pub(super) request: &'a MountPathDescendantRequest,
}

impl AnOutcomeBehindTheGate for MountPathDescendantRun<'_> {
    fn run(&self) -> Result<String, String> {
        return match mount_path_descendant_mode::run(self.request) {
            Ok(done) => Ok(done),
            Err(failure) => Err(failure.message()),
        };
    }
}

/// What:
///  The boot units writer run with one request.
/// Why:
///  The mode reads the request's unit paths and bodies,
///  and the gate's outcome carries it by reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WriteBootUnitsRun { constructor(request) { this.request = request } run() { return writeBootUnitsMode.run(this.request); } }
/// ```
pub(super) struct WriteBootUnitsRun<'a> {
    /// The boot units request.
    pub(super) request: &'a WriteBootUnitsRequest,
}

impl AnOutcomeBehindTheGate for WriteBootUnitsRun<'_> {
    fn run(&self) -> Result<String, String> {
        return match write_boot_units_mode::run(self.request) {
            Ok(done) => Ok(done),
            Err(failure) => Err(failure.message()),
        };
    }
}

/// What:
///  The attaching sweep behind the gate.
/// Why:
///  The sweep reads its places and event,
///  and the delivery's run carries both by reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheAttachingSweep { constructor(places, event) { ... } run() { return attachingSweepMode.runForHistoryEvent(this.places, this.event); } }
/// ```
pub(super) struct TheAttachingSweep<'a> {
    /// The sweep places.
    pub(super) places: &'a SweepPlaces,
    /// The history event.
    pub(super) event: &'a EventIdentity,
}

impl AnOutcomeBehindTheGate for TheAttachingSweep<'_> {
    fn run(&self) -> Result<String, String> {
        return attaching_sweep_mode::run_for_history_event(self.places, self.event);
    }
}

/// What:
///  The gate and the attaching sweep run for one history event.
/// Why:
///  The filter journals the sweep's answer,
///  and the delivery carries the gate and the sweep by reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheDelivery { constructor(gate, places, event) { ... } run() { return behindGateWith(this.gate, new TheAttachingSweep(this.places, this.event)); } }
/// ```
pub(super) struct TheDelivery<'a> {
    /// The compatibility gate.
    pub(super) gate: &'a dyn BeforeRequests,
    /// The attaching sweep behind it.
    pub(super) sweep: TheAttachingSweep<'a>,
}

impl AHistoryEventRun for TheDelivery<'_> {
    fn run(&self) -> Result<String, String> {
        return behind_the_gate_with(self.gate, &self.sweep);
    }
}
