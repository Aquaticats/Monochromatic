//! What:
//!  The repair of a new worktree's package-manager state:
//! after a rung filled the worktree and the ignored files were copied,
//! run each tool's own offline repair so the state it keeps for the old location works at the new one.
//! Why:
//!  A copy keeps links exactly as they were.
//! pnpm's links climb out of the tree by a fixed number of levels,
//! and the toolchain launchers name the source's lock.
//! Each tool knows how to rebuild its own layout,
//! so the wrapper starts it (the owner's exemption,
//! 2026-11-03) and never edits its files itself.
//! A repair never fails the add:
//! it ends in a line that names the command to run,
//! and a tool the environment does not provide is a verdict,
//! not an error.
//! The two repairs are tasks of the process's runtime,
//! one lane each,
//! so the add waits for the slowest of them and a runtime worker is never blocked by one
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

/// Import the process's runtime,
/// which the synchronous face enters.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
/// Import the pnpm repair,
/// its synchronous face.
use crate::repairing_installed_packages::package_repair_pnpm::repair_pnpm;
/// Import the relink of the two tools,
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
use crate::repairing_installed_packages::package_repair_request::RepairRequest;
/// Import the steps one repair measures,
/// which travel back in the report the repair answers with.
use crate::repairing_installed_packages::package_repair_step_times::StepTimesMeasured;
/// Import the program's own part of the repair,
/// which its caller hands it:
/// the commit service's hand-over,
/// and the notice a given-up relink leaves.
use crate::repairing_installed_packages::package_repair_the_programs_own_part::TheProgramsOwnPartOfARepair;
/// Import the toolchain repair,
/// its synchronous face.
use crate::repairing_installed_packages::package_repair_toolchain::install::repair_toolchain;
/// Import the stream the repair's lines are written to.
use std::io::Write;
/// Import the borrowed filesystem path the repair serves and names.
use std::path::Path;
/// Import the shared environment the repairs read from.
use std::sync::Arc;
/// Import the clock that times the whole repair.
use std::time::Instant;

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
///   The worktree's relink is the commit service's work when a service answers,
/// and the add's own when none does.
/// The service's hand-over and the notice a given-up relink leaves are the program's work,
/// so the repair takes the program's own part as the value its caller hands it.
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
    let links: LinksHandedOver =
        hand_the_links_over(request, &steps, the_program, notices).await;
    // The report's order has always been pnpm's findings, then the toolchain's.
    let findings: Vec<Finding> = links
        .pnpm
        .into_iter()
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
///  The two repairs one after another on the calling thread,
/// for the state where no runtime can be built.
/// Why:
///   The owner's rule is "Commits should never fail.",
/// so an add still reports each tool's answer where the process cannot build the runtime its waits need;
/// each tool then reports that in its own words,
/// and the report and the findings are the ones the two waits give.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repairWithoutTheRuntime(request, stderr) { return report(pnpm(request), toolchain(request)); }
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
    let findings: Vec<Finding> = pnpm.into_iter().chain(toolchain).collect();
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
/// This face enters the process's runtime once and waits there,
/// and where no runtime can be built the two repairs run in turn,
/// so the add reports every tool and changes nothing.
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
