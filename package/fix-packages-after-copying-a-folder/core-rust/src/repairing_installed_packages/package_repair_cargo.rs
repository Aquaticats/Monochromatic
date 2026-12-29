//! What:
//!  The Cargo repair:
//!  reads every Cargo workspace of a new worktree,
//!  `cargo clean --package <member>` for every member whose build state the copy carried,
//!  and the hand-over of the filling of the worktree's build directory to the commit service.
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
//!  Where `build-dir` is outside the worktree (the person's `~/.cargo/config.toml` keys it by workspace path) a copy of
//!  ignored files does not carry it,
//! so it was cloned.
//! The clone is the heaviest step of the repair:
//! a traced add spent 111 s of its 160 s repair phase inside one workspace's clone,
//! so it is no longer the add's work.
//! The add writes what the clone needs (the source's build directory,
//! the worktree's,
//! and the members) and hands it to the commit service,
//! which clones into a staging directory,
//! cleans the copy,
//! and publishes it only where the worktree still has no build directory of its own
//! (`package_repair_prewarm.rs`).
//!  Under Cargo's default layout the build state is inside `target/`,
//! which is already copied,
//! so only the clean runs.
//! `cargo metadata` names both directories after the add has started the repair,
//! while the add reads Cargo's configuration files and environment to tell which workspaces have a
//! build directory inside the worktree and must be settled before it answers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const findings = await repairCargo(request); // one per workspace that failed, one for the rest that worked
//! ```
//!
//! Files in this folder that this file uses:
//!
//! - `package_repair_cargo_build_dir_placement.rs`:
//!   separates the manifest directories settled before the answer from those whose look may follow it.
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
//!   plan,
//!   hand the filling over,
//!   clean what is already here.

/// Import the process's runtime,
/// which the synchronous face enters.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
/// Import the reading that separates workspaces settled before the add answers
/// from those whose look may happen after it.
use crate::repairing_installed_packages::package_repair_cargo_build_dir_placement::split_manifest_directories_by_build_directory;
/// Import the repair over one list of manifest directories.
use crate::repairing_installed_packages::package_repair_cargo_directories::repair_cargo_directories_awaiting;
/// Import what a repair reports.
use crate::repairing_installed_packages::package_repair_report::Finding;
/// Import what a repair reads and is asked.
use crate::repairing_installed_packages::package_repair_request::RepairRequest;
/// Import the steps one repair measures,
/// which its caller records in the add's timing record.
use crate::repairing_installed_packages::package_repair_step_times::StepTimesMeasured;
/// Import the tag every line of this repair's diagnostic log carries.
use crate::repairing_installed_packages::package_repair_cargo_one_workspace::TAG;
/// Import the hand-over of the filling and the look through the value the program's own part is,
/// so this file names no file of the program.
use crate::repairing_installed_packages::package_repair_the_programs_own_part::TheProgramsOwnPartOfARepair;
use crate::repairing_installed_packages::package_repair_the_programs_own_part::WhatTheCargoLookCameTo;
/// Import the owned filesystem path of the worktree a repair is asked about.
use std::path::PathBuf;
/// Import the shared list the program's own part travels as.
use std::sync::Arc;

/// What:
///  Repair every Cargo workspace of the new worktree on the runtime.
/// Why:
///   Workspaces whose build directory lies inside the worktree,
///  or whose placement cannot be told cheaply,
///  are settled before the add answers.
///  The look at every other workspace goes into a record the commit service takes;
///  when no service takes that record,
///  the add makes the look itself before it answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function repairCargoAwaiting(request: RepairRequest, steps: StepTimesMeasured, theProgram: TheProgramsOwnPartOfARepair): Promise<Finding[]>;
/// ```
pub async fn repair_cargo_awaiting(
    request: &RepairRequest<'_>,
    steps: &StepTimesMeasured,
    the_program: &Arc<dyn TheProgramsOwnPartOfARepair>,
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
        // Why:  a caller asks Git for the manifests only where this repair reads them, so an add whose repair returns
        //       first reports nothing here and starts nothing.
        None => return Vec::new(),
    };
    if directories.is_empty() {
        return Vec::new();
    }
    let (settled_here, looked_later): (Vec<PathBuf>, Vec<PathBuf>) =
        split_manifest_directories_by_build_directory(
            request.destination,
            directories,
            request.environment,
        );
    let mut findings: Vec<Finding> = Vec::new();
    if !settled_here.is_empty() {
        findings.extend(
            repair_cargo_directories_awaiting(
                request,
                settled_here.as_slice(),
                steps,
                the_program,
            )
            .await,
        );
    }
    if !looked_later.is_empty() {
        match the_program
            .hand_the_cargo_look_over(request, looked_later.as_slice(), steps)
            .await
        {
            WhatTheCargoLookCameTo::Held(finding) => findings.push(finding),
            WhatTheCargoLookCameTo::NotHeld {
                reason,
                queued,
            } => {
                tracing::debug!(
                    tag = TAG,
                    message = format!(
                        "{}: no service took the Cargo look ({reason}), so the add makes it before it answers",
                        request.destination.display()
                    )
                    .as_str(),
                );
                findings.extend(
                    repair_cargo_directories_awaiting(
                        request,
                        looked_later.as_slice(),
                        steps,
                        the_program,
                    )
                    .await,
                );
                if let Some(record) = queued {
                    record.take_back(None).await;
                }
            }
        }
    }
    return findings;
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
        // The tracked manifests cannot be listed without the runtime, and the repair says so in the log alone, as it did.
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

/// Report controls stay out of the release executable.
#[cfg(test)]
#[path = "package_repair_cargo_tests.rs"]
mod tests;
