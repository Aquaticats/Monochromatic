//! What:
//!  The relink of a new worktree's copied package state as the add itself runs it:
//!  which tools the worktree needs,
//!  the run of each of them here,
//!  and the lines the add answers for them.
//! Why:
//!  Both tools rewrite link layouts in place,
//!  and a traced add spent 49.6 s in pnpm's relink and 11.8 s in the toolchain install,
//!  so the work is the commit service's whenever a service takes the record.
//!  A worktree that needs neither leaves no record,
//!  one whose tool is missing gets the line that names the command,
//!  and one whose record no service took is relinked here,
//!  so the person's next command in the worktree never reads links that name the source.
//!  The hand-over of the record and the line a record the service took leaves are the program's work,
//!  which this file asks of the value its caller hands it and never of a file of the program
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  section "Round 5's rest:
//!  five questions of the round that wrote its briefs,
//!  decided,
//!  and the rows measured").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const links = await handTheLinksOver(request, steps, theProgram); // { pnpm: Finding[]; toolchain: Finding[] }
//! ```

/// What:
///  The pnpm repair,
///  whether the worktree needs it and the repair itself.
/// Why:
///  One tool's need is decided by the same module that runs it,
///  so a worktree whose links are already right pays for no run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PnpmNeed, repairPnpmAwaiting } from './package_repair_pnpm';
/// ```
use crate::repairing_installed_packages::package_repair_pnpm::{
    PnpmNeed,
    repair_pnpm_awaiting,
};
/// What:
///  What a repair reports,
///  and the tool each line is about.
/// Why:
///  Both tools' lines travel back in the report the add prints,
///  and the report orders its lines by tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Finding, Outcome, Tool } from './package_repair_report';
/// ```
use crate::repairing_installed_packages::package_repair_report::{
    Finding,
    Outcome,
    Tool,
};
/// What:
///  What a repair reads and is asked,
///  lent by its caller.
/// Why:
///  The worktree,
///  the search path and the environment are the request's own fields,
///  so the record and each tool's run read them from there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RepairRequest } from './package_repair_request';
/// ```
use crate::repairing_installed_packages::package_repair_request::RepairRequest;
/// What:
///  The steps one repair measures,
///  which its caller records in the add's timing record.
/// Why:
///  Each tool's run is one step of the add,
///  and its duration is noted under the name the record always held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StepTimesMeasured } from './package_repair_step_times';
/// ```
use crate::repairing_installed_packages::package_repair_step_times::StepTimesMeasured;
/// What:
///  The work the commit service holds for a record,
///  and the value that records one notice,
///  which the program's own part of the repair answers with and builds.
/// Why:
///  The library decides which tools a worktree needs,
///  and the program hands the record to the service and words the line for it;
///  the two answers travel between them as this one type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TheProgramsOwnPartOfARepair, WhatTheCommitServiceAnswered } from './package_repair_the_programs_own_part';
/// ```
use crate::repairing_installed_packages::package_repair_the_programs_own_part::{
    TheProgramsOwnPartOfARepair,
    WhatTheCommitServiceAnswered,
};
/// What:
///  Whether the worktree needs its toolchain links rebuilt,
///  the repair itself,
///  and the command a person runs instead.
/// Why:
///  The second tool's need and run are decided by the same module that reports them,
///  and the manual command is the one its own task runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ToolchainNeed, repairToolchainAwaiting } from './package_repair_toolchain/install';
/// import { manualCommand as toolchainManualCommand } from './the_commands_a_repair_prints';
/// ```
use crate::repairing_installed_packages::package_repair_toolchain::install::ToolchainNeed;
use crate::repairing_installed_packages::package_repair_toolchain::install::repair_toolchain_awaiting;
use crate::repairing_installed_packages::the_commands_a_repair_prints::MANUAL_COMMAND;
/// What:
///  `Write` is the call that hands one line to the person's standard error.
/// Why:
///  The add says in one line what it is doing before it relinks a worktree itself.
use std::io::Write;
/// What:
///  `Arc` is a value two threads share and the last of them frees,
///  whose siblings are `Rc`,
///  which no thread may share,
///  and `Box`,
///  which one owner holds.
/// Why:
///  The program's own part of the repair is handed to this file and then to jobs of the blocking pool,
///  which must outlive the frame that started them,
///  so it travels as a shared pointer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: every object there is shared and collected.
/// ```
use std::sync::Arc;
/// What:
///  `Instant` is a clock reading taken from the machine's monotonic clock.
/// Why:
///  Each tool's run is timed from the moment it is started,
///  and the difference of two readings is the step's duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// performance.now()
/// ```
use std::time::Instant;

/// What:
///  One tool whose copied state the service relinks in the worktree,
///  or that the add relinks here when no service takes the record.
/// Why:
///   The record says which tools the worktree needs,
/// so a worktree with only a pnpm layout pays for no toolchain run,
/// and the name is what a record carries,
/// so a record another release wrote cannot ask for a tool this one does not know.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RelinkTool = 'pnpm' | 'toolchain';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RelinkTool {
    /// pnpm relinks the copied `node_modules` for the new depth.
    Pnpm,
    /// The toolchain program rebuilds the toolchain links and launchers for the new checkout.
    Toolchain,
}

impl RelinkTool {
    /// What:
    ///  The name a record carries for this tool.
    /// Why:
    ///  The record and the program's hand-over both spell a tool by this name,
    ///  so a reader of a queue file and a reader of this enum agree.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const name = (tool) => tool === 'pnpm' ? 'pnpm' : 'toolchain';
    /// ```
    pub fn name(self) -> &'static str {
        return match self {
            RelinkTool::Pnpm => "pnpm",
            RelinkTool::Toolchain => "toolchain",
        };
    }

    /// What:
    ///  The tool a name spells,
    ///  or nothing for a name this release does not know.
    /// Why:
    ///  A record another release wrote may name a tool this one cannot run,
    ///  and a payload is refused rather than guessed at.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const fromName = (name) => name === 'pnpm' ? 'pnpm' : name === 'toolchain' ? 'toolchain' : undefined;
    /// ```
    pub fn from_name(name: &str) -> Option<RelinkTool> {
        return match name {
            "pnpm" => Some(RelinkTool::Pnpm),
            "toolchain" => Some(RelinkTool::Toolchain),
            _ => None,
        };
    }
}

/// What:
///  What the add's hand-over of the copied package state came to for each tool.
/// Why:
///   The report has always named pnpm's findings first,
/// then Cargo's,
/// then the toolchain's,
/// and the two tools of the hand-over are read separately from the Cargo repair,
/// so each keeps its own list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LinksHandedOver = { pnpm: Finding[]; toolchain: Finding[]; note?: string };
/// ```
pub(super) struct LinksHandedOver {
    /// pnpm's findings.
    pub(super) pnpm: Vec<Finding>,
    /// The toolchain program's findings.
    pub(super) toolchain: Vec<Finding>,
    /// The note a successful pnpm run leaves for the work record,
    /// naming the package whose metadata the network fetched.
    pub(super) note: Option<String>,
}

/// What:
///  Relink the worktree here,
///  for a hand-over no service took,
///  and report each tool's own line.
/// Why:
///   The copied links must work at the new location before the person's next command there,
/// so a session that cannot reach a service does what the add always did,
/// and the record that hand-over wrote is taken back by then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function relinkHere(request, tools, steps, theProgram): Promise<LinksHandedOver>
/// ```
async fn relink_here(
    request: &RepairRequest<'_>,
    tools: &[RelinkTool],
    steps: &StepTimesMeasured,
    the_program: &Arc<dyn TheProgramsOwnPartOfARepair>,
) -> LinksHandedOver {
    let wants_pnpm: bool = tools.iter().any(|tool| return *tool == RelinkTool::Pnpm);
    let wants_toolchain: bool = tools
        .iter()
        .any(|tool| return *tool == RelinkTool::Toolchain);
    // One tool rewrites the worktree's `node_modules`, the other its launcher directory and records, so neither
    // waits for the other's program. Both still end before this function answers, and the report keeps pnpm first.
    let pnpm_future = async {
        if !wants_pnpm {
            return None;
        }
        let began: Instant = Instant::now();
        let found: Option<Finding> =
            repair_pnpm_awaiting(request.destination, request.environment).await;
        steps.note("repairPnpm", began.elapsed());
        return found;
    };
    let toolchain_future = async {
        if !wants_toolchain {
            return None;
        }
        let began: Instant = Instant::now();
        let found: Option<Finding> =
            repair_toolchain_awaiting(request.destination, request.environment, the_program).await;
        steps.note("repairToolchain", began.elapsed());
        return found;
    };
    let (pnpm_found, toolchain_found): (Option<Finding>, Option<Finding>) =
        tokio::join!(pnpm_future, toolchain_future);
    let note: Option<String> = pnpm_found
        .as_ref()
        .and_then(|finding| return finding.note.clone());
    let mut pnpm: Vec<Finding> = Vec::new();
    let mut toolchain: Vec<Finding> = Vec::new();
    pnpm.extend(pnpm_found);
    toolchain.extend(toolchain_found);
    return LinksHandedOver {
        pnpm,
        toolchain,
        note,
    };
}

/// What:
///  Take the relinking of the worktree's copied package state off the add's waiting path,
/// or do it here when no service can be told.
/// Why:
///   Both tools rewrite link layouts in place,
/// and a traced add spent 49.6 s in pnpm's relink and 11.8 s in the toolchain install
/// (`doc/planning/cli-git-worktree-add-package-repair.md`),
/// so they are the service's work exactly as the Cargo build-state clone is.
/// A worktree that needs neither leaves no record,
/// and one whose tool is missing gets the line that names the command.
///  The record and its wake are asked of the program's own part of the repair,
///  so this file names no file of the program
///  and the two waits overlap on the one task that polls the repair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function handTheLinksOver(request, steps, theProgram, notices): Promise<LinksHandedOver>
/// ```
pub(super) async fn hand_the_links_over(
    request: &RepairRequest<'_>,
    steps: &StepTimesMeasured,
    the_program: &Arc<dyn TheProgramsOwnPartOfARepair>,
    notices: &mut dyn Write,
) -> LinksHandedOver {
    let mut findings: LinksHandedOver = LinksHandedOver {
        pnpm: Vec::new(),
        toolchain: Vec::new(),
        note: None,
    };
    let mut tools: Vec<RelinkTool> = Vec::new();
    match crate::repairing_installed_packages::package_repair_pnpm::need_of(
        request.destination,
        request.environment,
    ) {
        PnpmNeed::Nothing => {}
        PnpmNeed::NoProgram(finding) => findings.pnpm.push(finding),
        PnpmNeed::Needed => tools.push(RelinkTool::Pnpm),
    }
    match crate::repairing_installed_packages::package_repair_toolchain::install::need_within_the_budget(
        request.destination,
        request.environment,
        the_program,
    )
    .await
    {
        Ok(ToolchainNeed::Nothing) => {}
        Ok(ToolchainNeed::NoProgram(finding)) => findings.toolchain.push(finding),
        Ok(ToolchainNeed::Needed) => tools.push(RelinkTool::Toolchain),
        Err(refusal) => findings.toolchain.push(Finding {
            tool: Tool::Toolchain,
            outcome: Outcome::Failed {
                reason: format!(
                    "the launcher records of the worktree could not be read ({refusal})"
                ),
                run_instead: String::from(MANUAL_COMMAND),
            },
            note: None,
        }),
    }
    if tools.is_empty() {
        return findings;
    }
    // The tools by the names a record carries, which is what the program's hand-over words its record with.
    let names: Vec<&str> = tools.iter().map(|tool| return tool.name()).collect();
    match the_program
        .carry_the_relink_record(request, names.as_slice(), steps)
        .await
    {
        WhatTheCommitServiceAnswered::Held {
            pnpm,
            toolchain,
        } => {
            findings.pnpm.extend(pnpm);
            findings.toolchain.extend(toolchain);
        }
        WhatTheCommitServiceAnswered::NotHeld {
            reason,
            queued,
        } => {
            tracing::debug!(
                tag = TAG,
                message = format!(
                    "{}: no service took the relink ({reason}), so it runs here",
                    request.destination.display()
                )
                .as_str(),
            );
            // What: One line before the tools run, unless `--quiet` was given, so a person whose add waits for a minute
            //  knows what it does and a quiet add says nothing unless something failed.
            // Why:  The relink of a worktree's copied links can take a minute, and a wait nobody can see is
            //       indistinguishable from a hang; `--quiet` promises Git prints nothing it can leave out.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!request.switch.quiet) notices.write(`monochromatic-git-policy-cli: no commit service took the relink of ${request.destination}, so this command relinks it here.\n`);
            // ```
            if !request.switch.quiet {
                let _announced = writeln!(
                    notices,
                    "monochromatic-git-policy-cli: no commit service took the relink of {}, so this command relinks it here.",
                    request.destination.display()
                );
            }
            let here: LinksHandedOver =
                relink_here(request, tools.as_slice(), steps, the_program).await;
            // The record goes only now: a kill before this run finished leaves it queued, and a service then relinks the
            //  worktree this record names rather than nothing at all.
            if let Some(still_queued) = queued {
                still_queued.take_back(here.note.clone()).await;
            }
            findings.note = here.note.clone();
            findings.pnpm.extend(here.pnpm);
            findings.toolchain.extend(here.toolchain);
        }
    }
    return findings;
}

/// Tag used for diagnostics from this module.
pub(super) const TAG: &str = "packageRepair";
