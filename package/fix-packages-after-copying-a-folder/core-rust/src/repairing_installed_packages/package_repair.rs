//! What:
//!  The repair of a new worktree's package-manager state:
//! after a rung filled the worktree and the ignored files were
//!  copied,
//! run each tool's own offline repair so the state it keeps for the old location works at the new one.
//! Why:
//!  A copy keeps links and build state exactly as they were.
//! pnpm's links climb out of the tree by a fixed number of
//!  levels,
//! Cargo's build state bakes in the source's paths,
//! and the toolchain launchers name the source's lock.
//! Each tool
//!  knows how to rebuild its own layout,
//! so the wrapper starts it (the owner's exemption,
//! 2026-11-03) and never edits
//!  its files itself.
//! A repair never fails the add:
//! it ends in a line that names the command to run,
//! and a tool the
//!  environment does not provide is a verdict,
//! not an error.
//! The three repairs are tasks of the process's runtime,
//! one lane each,
//! so the add waits for the
//!  slowest of them and a runtime worker is never blocked by one
//! (`doc/planning/git-policy-cli-full-tokio.md`,
//! "The order of the move").
//! Another process changing the files while they are copied or
//!  repaired is the person's risk and is not defended against.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! repairWorktree({ git, source, destination, switch: { quiet, noCheckout }, environment }, process.stderr);
//! ```
//!
//! Files in this module,
//! each using only the files listed before it:
//!
//! - `package_repair_relink_hand_over.rs`:
//!   the hand-over of a worktree's relink to the commit service,
//!   and the relink the add does when no service takes it.

/// Import the call that turns a panicked task into a value.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::call_catching_panics_awaiting::call_catching_panics_awaiting;
/// Import the process's runtime,
/// which the synchronous face enters.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
/// Import the Cargo repair,
/// both faces of it.
use crate::repairing_installed_packages::package_repair_cargo::{
    repair_cargo,
    repair_cargo_awaiting,
};
/// Import the type of the one exclusive,
/// synced write the program handed the repair,
/// and the type of its encoder of a path into a directory's name.
use crate::repairing_installed_packages::package_repair_cargo_lock_keeping_the_bytes::ExclusiveWrite;
use crate::repairing_installed_packages::package_repair_cargo_lock_names::EncodedNameOfAPath;
/// Import the pnpm repair,
/// both faces of it.
use crate::repairing_installed_packages::package_repair_pnpm::repair_pnpm;
/// Import the relink of the other two tools,
/// what it came to,
/// and the tag every line of this repair's diagnostic log carries.
use crate::repairing_installed_packages::package_repair_relink_here::{
    LinksHandedOver,
    TAG,
    hand_the_links_over,
};
/// Import what a repair reports and the words it prints,
/// and the report value it answers its caller with.
use crate::repairing_installed_packages::package_repair_report::{
    Finding,
    WhatTheRepairDid,
    render,
};
use crate::repairing_installed_packages::package_repair_request::CommonDirectoryAskedAtMostOnce;
use crate::repairing_installed_packages::package_repair_request::RepairEnvironment;
use crate::repairing_installed_packages::package_repair_request::RepairRequest;
use crate::repairing_installed_packages::package_repair_request::RepairSwitch;
/// Import the steps one repair measures,
/// which travel back in the report the repair answers with.
use crate::repairing_installed_packages::package_repair_step_times::StepTimesMeasured;
/// Import the program's own part of the repair,
/// which its caller hands it:
/// the commit service's hand-over,
/// and the notice a given-up relink leaves.
use crate::repairing_installed_packages::package_repair_the_programs_own_part::TheProgramsOwnPartOfARepair;
/// Import the toolchain repair,
/// both faces of it.
use crate::repairing_installed_packages::package_repair_toolchain::install::repair_toolchain;
/// Import the stream the repair's lines are written to.
use std::io::Write;
/// Import the borrowed and owned filesystem paths the repair serves and names.
use std::path::{
    Path,
    PathBuf,
};
/// Import the shared environment the repairs read from.
use std::sync::Arc;
/// Import the clock that times the whole repair.
use std::time::Instant;
/// What:
///  What one repair reads,
/// owned,
/// so that the waits of the repairs may outlive the caller's borrows.
/// Why:
///   The repairs are futures the runtime drives,
/// and one of them holds its facts across the waits of a task;
/// the facts are the caller's Git answers,
/// the Git program its hand-over names,
/// and two paths,
/// which are cheap to hold.
///  The common directory stays the caller's own value,
/// lent rather than copied:
/// its answer is asked once for the whole repair,
/// and a copy would let a second ask through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwnedRequest = { manifestDirectories: Result<string[], string> | undefined; commonDirectory: CommonDirectoryAskedAtMostOnce; gitProgram: string; source: string; destination: string; switch: RepairSwitch; environment: RepairEnvironment; exclusiveWrite: ExclusiveWrite; encodedNameOfAPath: EncodedNameOfAPath };
/// ```
struct OwnedRequest<'a> {
    /// The directories of the tracked manifests,
    /// why Git could not list them,
    /// or `None` where the caller asked Git for nothing because the repair returns before it reads them.
    manifest_directories: Option<Result<Vec<PathBuf>, String>>,
    /// The repository's common Git directory,
    /// as the caller's ask the repair reads for itself.
    common_directory: &'a CommonDirectoryAskedAtMostOnce,
    /// The real Git program the hand-over names to the route it wakes.
    git_program: PathBuf,
    /// The checkout the ignored files came from.
    source: PathBuf,
    /// The new worktree.
    destination: PathBuf,
    /// The person's switches.
    switch: RepairSwitch,
    /// What the repairs read from the process.
    environment: Arc<RepairEnvironment>,
    /// The one exclusive,
    /// synced write of a private file the program handed the repairs.
    exclusive_write: ExclusiveWrite,
    /// The program's own encoder of a path into the name a directory is made from.
    encoded_name_of_a_path: EncodedNameOfAPath,
}

impl<'a> OwnedRequest<'a> {
    /// Take what the caller lent for the length of the repairs.
    fn of_the_caller(request: &RepairRequest<'a>) -> OwnedRequest<'a> {
        return OwnedRequest {
            // What: the answer travels as an owned value, or as nothing where the caller asked Git for none.
            // Why:  the repairs' waits outlive the caller's borrows, and an unasked fact has no answer to own.
            manifest_directories: request.manifest_directories.map(|answer| {
                return answer.map(<[PathBuf]>::to_vec).map_err(str::to_owned);
            }),
            // What: the value itself is lent on, because the one ask it makes answers both lanes.
            // Why:  a copy would hold a cell of its own, and the second lane's read would start a second Git.
            common_directory: request.common_directory,
            git_program: request.git_program.to_path_buf(),
            source: request.source.to_path_buf(),
            destination: request.destination.to_path_buf(),
            switch: request.switch,
            environment: Arc::new(request.environment.clone()),
            exclusive_write: request.exclusive_write,
            encoded_name_of_a_path: request.encoded_name_of_a_path,
        };
    }

    /// What one repair reads,
    /// lent for the length of its own work.
    fn lent(&self) -> RepairRequest<'_> {
        return RepairRequest {
            manifest_directories: crate::repairing_installed_packages::package_repair_request::lent_manifest_directories(
                &self.manifest_directories,
            ),
            common_directory: self.common_directory,
            git_program: self.git_program.as_path(),
            source: self.source.as_path(),
            destination: self.destination.as_path(),
            switch: self.switch,
            environment: self.environment.as_ref(),
            exclusive_write: self.exclusive_write,
            encoded_name_of_a_path: self.encoded_name_of_a_path,
        };
    }
}

/// What:
///  The Cargo repair on the runtime,
/// with a panic of its work reported as no findings for it.
/// Why:
///   A workspace that stopped unexpectedly reports nothing and the other lanes still report,
/// as a scoped thread's panic did before
///  the move;
/// the panic is turned into a value so it cannot end the task that runs every repair.
/// The step is named as the add's timing record knew it,
/// and its time is measured here so no file of the repair keeps the record itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function repairCargoOne(request: RepairRequest, steps: StepTimesMeasured, theProgram: TheProgramsOwnPartOfARepair): Promise<Finding[]>;
/// ```
async fn repair_cargo_one(
    request: RepairRequest<'_>,
    steps: &StepTimesMeasured,
    the_program: &Arc<dyn TheProgramsOwnPartOfARepair>,
) -> Vec<Finding> {
    let began: Instant = Instant::now();
    let repaired: Result<Vec<Finding>, String> =
        call_catching_panics_awaiting(repair_cargo_awaiting(&request, steps, the_program)).await;
    steps.note("repairCargo", began.elapsed());
    return match repaired {
        Ok(findings) => findings,
        Err(_words) => {
            tracing::debug!(
                tag = TAG,
                message = "the cargo repair stopped unexpectedly and reports nothing",
            );
            Vec::new()
        }
    };
}

/// What:
///  Say what the repairs found and the lines that name what a person can run instead.
/// Why:
///   Both faces report the same findings the same way,
/// whatever waited for them,
/// and a repair never fails the add.
///  This write is the add's own line on the person's stream,
/// as every other line the add prints is,
/// and it is not bounded:
/// nothing the repair owns is still running when it is written,
/// so a reader that stopped draining waits for the command's own output,
/// and the Git this command forwarded writes that stream itself.
/// The one line of the repair that is bounded is the notice of a tool's wait,
/// which is written by the loop that ends the tool (`REPAIR_NOTICE_WRITE_CEILING`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function report(destination: string, findings: Finding[], quiet: boolean, notices: Write, started: Instant): Finding[];
/// ```
fn report(
    destination: &Path,
    findings: Vec<Finding>,
    quiet: bool,
    notices: &mut dyn Write,
    started: Instant,
) -> Vec<Finding> {
    tracing::debug!(
        tag = TAG,
        message = format!(
            "{}: {} findings in {} ms",
            destination.display(),
            findings.len(),
            started.elapsed().as_millis()
        )
        .as_str(),
    );
    let text: String = render(destination, findings.as_slice(), quiet);
    // A closed standard error leaves nowhere to say it; the worktree is whole either way.
    let _written = notices.write_all(text.as_bytes());
    return findings;
}

/// What:
///  Repair the package-manager state of one new worktree on the runtime and print what the person needs to know.
/// Why:
///   Cargo's repair and the hand-over of the other two tools are independent,
/// so the two waits run beside each other on one task of the runtime:
/// the add ends when the slowest does,
/// and no worker is held while either runs,
/// because every suspension is an await.
/// The worktree's relink is the commit service's work when a service answers,
/// and the add's own when none does.
/// The service's hand-over and the notice a given-up relink leaves are the program's work,
/// so the repair takes the program's own part as the value its caller hands it,
/// and both waits still overlap on this one task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await repairCopiedFolderAwaiting(request, stderr);
/// ```
pub(crate) async fn repair_copied_folder_awaiting(
    request: &RepairRequest<'_>,
    notices: &mut dyn Write,
    the_program: &Arc<dyn TheProgramsOwnPartOfARepair>,
) -> WhatTheRepairDid {
    if request.switch.no_checkout {
        tracing::debug!(
            tag = TAG,
            message = format!(
                "{}: --no-checkout, so there is nothing to repair",
                request.destination.display()
            )
            .as_str(),
        );
        return WhatTheRepairDid {
            findings: Vec::new(),
            steps: Vec::new(),
        };
    }
    let started: Instant = Instant::now();
    let steps: StepTimesMeasured = StepTimesMeasured::default();
    let owned: OwnedRequest<'_> = OwnedRequest::of_the_caller(request);
    // One wait for Cargo's repair and one for the relink, driven together on this task: both suspend rather than hold
    //  a thread, so they overlap without a task of their own.
    let links_request: RepairRequest<'_> = owned.lent();
    let cargo_request: RepairRequest<'_> = owned.lent();
    let (links, cargo): (LinksHandedOver, Vec<Finding>) = tokio::join!(
        hand_the_links_over(&links_request, &steps, the_program),
        repair_cargo_one(cargo_request, &steps, the_program)
    );
    // The report's order has always been pnpm's findings, then Cargo's, then the toolchain's.
    let findings: Vec<Finding> = links
        .pnpm
        .into_iter()
        .chain(cargo)
        .chain(links.toolchain)
        .collect();
    let reported: Vec<Finding> = report(
        request.destination,
        findings,
        request.switch.quiet,
        notices,
        started,
    );
    return WhatTheRepairDid {
        findings: reported,
        steps: steps.taken(),
    };
}

/// What:
///  The three repairs one after another on the calling thread,
/// for the state where no runtime can be built.
/// Why:
///   The owner's rule is "Commits should never fail.",
/// so an add still reports each tool's answer where the process cannot build the
///  runtime its waits need;
/// each tool then reports that in its own words,
/// and the report and the findings are the ones the three waits give.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repairWithoutTheRuntime(request, stderr) { return report(pnpm(request), toolchain(request), cargo(request)); }
/// ```
fn repair_without_the_runtime(
    request: &RepairRequest<'_>,
    notices: &mut dyn Write,
    the_program: &Arc<dyn TheProgramsOwnPartOfARepair>,
) -> WhatTheRepairDid {
    let started: Instant = Instant::now();
    let steps: StepTimesMeasured = StepTimesMeasured::default();
    let pnpm: Option<Finding> = repair_pnpm(request.destination, request.environment);
    let toolchain: Option<Finding> =
        repair_toolchain(request.destination, request.environment, the_program);
    let cargo: Vec<Finding> = repair_cargo(request, &steps, the_program);
    let findings: Vec<Finding> = pnpm.into_iter().chain(cargo).chain(toolchain).collect();
    let reported: Vec<Finding> = report(
        request.destination,
        findings,
        request.switch.quiet,
        notices,
        started,
    );
    return WhatTheRepairDid {
        findings: reported,
        steps: steps.taken(),
    };
}

/// What:
///  Repair the package-manager state of one new worktree and print what the person needs to know.
/// Why:
///   The tools are independent,
/// so they run side by side;
/// the add ends when the slowest does.
/// This face enters the
///  process's runtime once and waits there,
/// and where no runtime can be built the three repairs run in turn,
/// so the add
///  reports every tool and changes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = repairCopiedFolder(request, stderr);
/// ```
pub fn repair_copied_folder(
    request: &RepairRequest<'_>,
    notices: &mut dyn Write,
    the_program: &Arc<dyn TheProgramsOwnPartOfARepair>,
) -> WhatTheRepairDid {
    if request.switch.no_checkout {
        tracing::debug!(
            tag = TAG,
            message = format!(
                "{}: --no-checkout, so there is nothing to repair",
                request.destination.display()
            )
            .as_str(),
        );
        return WhatTheRepairDid {
            findings: Vec::new(),
            steps: Vec::new(),
        };
    }
    return match run_on_runtime(repair_copied_folder_awaiting(request, notices, the_program)) {
        Ok(did) => did,
        // No runtime could be built, so the tools run in turn and each says in its own words that it could not run.
        Err(refusal) => {
            tracing::debug!(
                tag = TAG,
                message = format!(
                    "{}: the repairs run in turn ({refusal})",
                    request.destination.display()
                )
                .as_str(),
            );
            repair_without_the_runtime(request, notices, the_program)
        }
    };
}
