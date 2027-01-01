//! What:
//!  The Cargo repair:
//!  reads a new worktree's tracked manifest directories with `cargo metadata`
//!  and cleans the worktree's own crates out of the build state the copy carried.
//! Why:
//!  Cargo bakes absolute paths into what it builds (`CARGO_MANIFEST_DIR`,
//! build script output),
//! so build state copied from another location is wrong for the worktree's own crates,
//! but registry and git dependencies hold nothing path-specific
//!  and can be reused.
//! The owner chose this on 2026-11-03:
//! "Reuse deps,
//! rebuild own",
//! done with "Run cargo clean -p".
//!  The Git program copies no Cargo build folder for a new worktree:
//!  `cargo-shadow` fills a package's build folder from the main checkout at the package's first build,
//!  as the decision [a build folder is copied at the first build of its package](../../../../../doc/decision/a-build-folder-is-copied-at-the-first-build-of-its-package.md) states.
//!  Under Cargo's default layout the build state is inside `target/`,
//!  which the copy carries,
//!  so the clean removes the worktree's own crates from that state and Cargo rebuilds them.
//!  A worktree whose build directory the copy did not carry holds no state a build could reuse,
//!  so it is not cleaned.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const findings = await repairCargo(request); // one per workspace that failed, one for the rest that worked
//! ```
//!
//! Files in this folder that this file uses:
//!
//! - `package_repair_cargo_directories.rs`:
//!   repairs or plans the workspaces in one list of manifest directories.
//! - `package_repair_cargo_build_state_plan.rs`:
//!   what one workspace's build state needs in the new worktree,
//!   decided from what the disk holds.
//! - `package_repair_cargo_clean_arguments.rs`:
//!   the arguments of the clean,
//!   and the command a person can run instead.
//! - `package_repair_cargo_one_workspace.rs`:
//!   the repair of one workspace:
//!   plan it,
//!   then clean what is already here.

/// Import the process's runtime,
/// which the synchronous face enters.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
/// Import the repair over one list of manifest directories.
use crate::repairing_installed_packages::package_repair_cargo_directories::repair_cargo_directories_awaiting;
/// Import the tag every line of this repair's diagnostic log carries.
use crate::repairing_installed_packages::package_repair_cargo_one_workspace::TAG;
/// Import what a repair reports.
use crate::repairing_installed_packages::package_repair_report::Finding;
/// Import what a repair reads and is asked.
use crate::repairing_installed_packages::package_repair_request::RepairRequest;
/// Import the steps one repair measures,
/// which its caller records in the add's timing record.
use crate::repairing_installed_packages::package_repair_step_times::StepTimesMeasured;
/// Import the part of a repair that only the program can do.
use crate::repairing_installed_packages::package_repair_the_programs_own_part::TheProgramsOwnPartOfARepair;
/// Import an owned filesystem path and the shared pointer the program's part travels as.
use std::path::PathBuf;
use std::sync::Arc;

/// What:
///  Repair every Cargo workspace of the new worktree on the runtime.
/// Why:
///   The synchronous face below enters the runtime once and awaits this,
/// and every workspace of the worktree is read and repaired here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function repairCargoAwaiting(request: RepairRequest, steps: StepTimesMeasured, theProgram: TheProgramsOwnPartOfARepair): Promise<Finding[]>;
/// ```
pub async fn repair_cargo_awaiting(
    request: &RepairRequest<'_>,
    steps: &StepTimesMeasured,
    _the_program: &Arc<dyn TheProgramsOwnPartOfARepair>,
) -> Vec<Finding> {
    let directories: &[PathBuf] = match request.manifest_directories {
        Some(Ok(found)) => found,
        Some(Err(reason)) => {
            tracing::debug!(
                tag = TAG,
                message = format!("{}: {reason}", request.destination.display()).as_str(),
            );
            return Vec::new();
        }
        // What: the repair was given no fact to read.
        // Why:  a caller asks Git for the manifests only where this repair reads them,
        //       so an add whose repair returns first reports nothing here and starts nothing.
        None => return Vec::new(),
    };
    if directories.is_empty() {
        return Vec::new();
    }
    return repair_cargo_directories_awaiting(request, directories, Vec::new(), steps).await;
}

/// What:
///  Repair every Cargo workspace of the new worktree.
/// Why:
///   Workspaces are independent (each has its own build directory),
/// so they are repaired side by side.
/// The callers of this face are synchronous (the repair the add runs),
/// so it enters the process's runtime once and waits there;
/// from inside the runtime it refuses,
/// and the lanes of the worktree repair await `repair_cargo_awaiting`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repairCargo(request: RepairRequest, steps: StepTimesMeasured, theProgram: TheProgramsOwnPartOfARepair): Finding[];
/// ```
pub fn repair_cargo(
    request: &RepairRequest<'_>,
    steps: &StepTimesMeasured,
    the_program: &Arc<dyn TheProgramsOwnPartOfARepair>,
) -> Vec<Finding> {
    return match run_on_runtime(repair_cargo_awaiting(request, steps, the_program)) {
        Ok(findings) => findings,
        // The tracked manifests cannot be listed without the runtime,
        // and the repair says so in the log alone, as it did.
        Err(refusal) => {
            tracing::debug!(
                tag = TAG,
                message = format!(
                    "{}: git could not list the tracked manifests ({refusal})",
                    request.destination.display()
                )
                .as_str(),
            );
            Vec::new()
        }
    };
}
