//! What:
//!  The shutdown unit's verified unmount:
//!  the mode the gate's `ExecStopPost` runs,
//!  which withdraws this boot's readiness,
//!  closes admission to new attaches,
//!  and unmounts only the mounts this boot verified,
//!  without changing durable intent.
//! Why:
//!  The export command unmounts datasets before it issues the export,
//!  and the export event is posted too late to order those unmounts,
//!  so the shutdown pass is a systemd unit and not a ZED event
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Boot and shutdown unit").
//!  The pass is built beside this mode in `crate::worktree_clone_shutdown_unmount_pass`,
//!  where one function holds the design's order,
//!  so no caller can unmount while readiness still admits an attach,
//!  and this mode is the one command that reaches it:
//!  plan step 19's wiring,
//!  which the pass waited for
//! (`doc/decision/zfs-route-later-pieces-built-ahead-unwired-and-up-to-64-rounds-at-once.md`:
//!  "A piece built ahead merges as code no person's command reaches.
//!  Its own step wires it in,
//!  in the plan's order,
//!  and that wiring is where the step's "Depends on" still holds").
//!  A refusal here costs the pass and never the shutdown,
//!  because the gate's stop line carries the dash systemd reads as ignoring a command's failure
//!  (`the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_gate_unit_text`,
//!  `FAILURE_IGNORED_PREFIX`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines = run(); // the pass's summary line, then one line per mount it reached
//! ```

use super::shutdown_unmount_live_calls::{
    DeviceOpenedWhenAsked,
    StoreOpenedWhenRead,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::shutdown_unmount_sources::LiveSlotUnmounts;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::{
    LiveHolderScans,
    LiveSlotLookups,
    PassOutcome,
    ShutdownUnmountPlaces,
    ShutdownUnmountRequest,
    run_the_pass,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::slot_walk_calls::LiveSlotWalk;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_calls::LiveStagingCalls;
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::LiveMountedDatasets;

/// What:
///  The one call this mode makes:
///  the pass,
///  over the places this mode hands it.
/// Why:
///  The mode's whole work is the pass and its lines,
///  and a control cannot run the pass over this machine's `/run`,
///  its mounts or its `/dev/zfs`,
///  so the pass travels as one call,
///  which a control scripts and the release path fills with the live one
///  (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
///  "Nothing a test changes may be process-wide").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface ThePassThatUnmounts { run(places: ShutdownUnmountPlaces): string[] }
/// ```
pub(crate) trait ThePassThatUnmounts {
    /// The pass's lines,
    /// or the refusal that stopped it before it unmounted anything.
    fn run(
        &self,
        places: &ShutdownUnmountPlaces,
    ) -> Result<Vec<String>, String>;
}

/// What:
///  The pass over this machine:
///  this process's mount table and mount namespace,
///  the route's own store,
///  the pool,
///  and the clock the pass's lines carry.
/// Why:
///  Every other seam the pass takes is this machine's own,
///  and the two that cost something open when the pass first asks for them,
///  so a shutdown with nothing to unmount opens neither
///  (`super::shutdown_unmount_live_calls`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new TheLivePass().run(ShutdownUnmountPlaces.live());
/// ```
pub(crate) struct TheLivePass;

impl ThePassThatUnmounts for TheLivePass {
    fn run(
        &self,
        places: &ShutdownUnmountPlaces,
    ) -> Result<Vec<String>, String> {
        let mounts: LiveMountedDatasets = LiveMountedDatasets;
        let calls: LiveStagingCalls = LiveStagingCalls;
        let walk: LiveSlotWalk = LiveSlotWalk;
        let unmounts: LiveSlotUnmounts = LiveSlotUnmounts;
        let lookups: LiveSlotLookups = LiveSlotLookups;
        let worktrees: StoreOpenedWhenRead = StoreOpenedWhenRead::at(places.store.as_path());
        let guids: DeviceOpenedWhenAsked = DeviceOpenedWhenAsked::not_yet_opened();
        let holders: LiveHolderScans = LiveHolderScans {
            proc_root: places.proc_root.clone(),
            self_task: places.self_task.clone(),
        };
        let request: ShutdownUnmountRequest<'_> = ShutdownUnmountRequest {
            places,
            mounts: &mounts,
            calls: &calls,
            walk: &walk,
            unmounts: &unmounts,
            lookups: &lookups,
            worktrees: &worktrees,
            guids: &guids,
            holders: &holders,
        };
        let outcome: PassOutcome = run_the_pass(&request)?;
        return Ok(outcome.lines());
    }
}

/// What:
///  Run the shutdown unit's verified unmount from the installed places.
/// Why:
///  The gate's `ExecStopPost` runs exactly this,
///  so the pass's order and this mode's answer are one implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = run(); // the pass's lines, joined by newlines
/// ```
///
/// # Errors
/// Everything the pass refuses,
/// in its own words.
pub fn run() -> Result<String, String> {
    return run_at(&ShutdownUnmountPlaces::live());
}

/// What:
///  Run the pass over the given places,
///  which is the release path's own body.
/// Why:
///  The release path takes the installed places,
///  and a control hands in fixtures,
///  so the order the pass runs in and this mode's answer are the same for both
///  (`crate::removing_a_worktree_clone_and_settling_what_it_leaves::running_the_root_handler_and_the_sweep_it_begins::handler_mode_dispatch`,
///  `DispatchPlaces`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = runAt(fixturePlaces);
/// ```
///
/// # Errors
/// Everything the pass refuses,
/// in its own words.
pub(crate) fn run_at(places: &ShutdownUnmountPlaces) -> Result<String, String> {
    return run_over(places, &TheLivePass);
}

/// What:
///  Run the pass over the given places and answer what it said.
/// Why:
///  The release path takes the installed places and the live pass,
///  and a control hands in fixture places and a pass it states,
///  so no control reads this machine's `/run`,
///  its configuration or its mounts,
///  and the mode's own answer stays one join of the pass's lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = runOver(fixturePlaces, statedPass);
/// ```
///
/// # Errors
/// Whatever the pass answers instead of its lines.
pub(crate) fn run_over(
    places: &ShutdownUnmountPlaces,
    pass: &dyn ThePassThatUnmounts,
) -> Result<String, String> {
    let lines: Vec<String> = pass.run(places)?;
    return Ok(lines.join("\n"));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "shutdown_unmount_mode_tests.rs"]
mod tests;
