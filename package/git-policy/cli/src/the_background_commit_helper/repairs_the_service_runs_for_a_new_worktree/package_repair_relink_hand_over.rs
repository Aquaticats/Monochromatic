//! What:
//!  The program's own part of a worktree's repair:
//!  the record and the wake that ask the commit service for the relink's tools,
//!  the line the add answers when the service holds them,
//!  the notice a record a killed pass kept aside leaves for the person,
//!  and the hand-over of the filling of the worktree's Cargo build directories to that same service.
//! Why:
//!  Both tools rewrite link layouts in place,
//!  and a traced add spent 49.6 s in pnpm's relink and 11.8 s in the toolchain install,
//!  so they are the service's work exactly as the Cargo build-state clone is.
//!  The record,
//!  its wake and the queue the line points at wait under the repository's common Git directory and speak to a service
//!  this program starts,
//!  so all three questions are this file's,
//!  and the library asks them through the value its caller hands it
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  section "Round 5's rest:
//!  five questions of the round that wrote its briefs,
//!  decided,
//!  and the rows measured").
//!  Which tools a worktree needs,
//!  and the run of each of them here,
//!  stand in the library the split gives the repair
//!  (`package_repair_relink_here.rs`);
//!  this file is what only the program can do.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class TheRepairServedByThisProgram { async carryTheRelinkRecord(...) {...} recordANotice(...) {...} handTheCargoFillingOver(...) {...} }
//! ```

/// Import the relink request,
/// its tools,
/// the record a service is given,
/// and how the record is written and woken.
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink::{
    NotTaken,
    WrittenRecord,
    hand_over_to_the_service_awaiting,
};
/// Import the tool a relink asks for,
/// the value the library asks the program through,
/// and the two shapes its answer takes.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_relink_here::RelinkTool;
/// Import the directory a notice waits in,
/// the one its writer names it by,
/// and the words of a notice.
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_notice::{
    git_dir_of_a_worktree,
    record_notice,
};
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::{
    RelinkEntry,
    RelinkProof,
    SearchPathOfTheAdd,
};
/// Import what the commit service is asked to fill,
/// which the Cargo repair decided and the service writes into a record.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_entry::PrewarmEntry;
/// Import what a repair reports and the tool each line is about.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::{
    Finding,
    Outcome,
    Tool,
};
/// Import what a repair reads and is asked.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairRequest;
/// Import the steps one repair measures,
/// which its caller records in the add's timing record.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_step_times::StepTimesMeasured;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_the_programs_own_part::{
    TakingBackTheRecord,
    TheProgramsOwnPartOfARepair,
    WhatTheCargoLookCameTo,
    WhatTheCommitServiceAnswered,
};
/// Import the type a wait has before it is polled,
/// the pointer that keeps it where it was put,
/// and the shared pointer the program's part travels as.
use std::future::Future;
/// Import the borrowed and owned filesystem paths a record,
/// a line and a notice name.
use std::path::{
    Path,
    PathBuf,
};
use std::pin::Pin;
use std::sync::Arc;
/// Import the clock that times each hand-over.
use std::time::Instant;

/// Tag used for diagnostics from this file's own lines,
/// which is the tag every line of this repair has always carried.
/// Why:
///   A line of the hand-over and a line of the library's relink are one repair's lines,
///   and a reader greps one tag for them,
///   so the library's file and this one each keep the word.
const TAG: &str = "packageRepair";

/// What:
///  What the add tells the person about one tool it handed over:
/// the tool's line when the record reached the service,
/// naming the record and the queue whose states say what became of it.
/// Why:
///   The record is the service's work,
/// so the line says the relinking happens after this command returns,
/// and it names the record and where that record's progress shows,
/// so one look answers whether the relink has finished;
/// a hand-over no service took is the add's own run,
/// and each tool reports it as it always did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handedOver = (tool, millis, destination, record) => Finding
/// ```
pub(crate) fn handed_over(
    tool: RelinkTool,
    millis: u128,
    destination: &Path,
    record: &WrittenRecord,
) -> Finding {
    let (as_report, detail): (Tool, &str) = match tool {
        RelinkTool::Pnpm => (
            Tool::Pnpm,
            "pnpm will try to relink the copied node_modules here",
        ),
        RelinkTool::Toolchain => (
            Tool::Toolchain,
            "the toolchain install will try to rebuild the toolchain links here",
        ),
    };
    tracing::debug!(
        tag = TAG,
        message = format!(
            "{}: {} is the service's work",
            destination.display(),
            tool.name()
        )
        .as_str(),
    );
    // What: the id the hand-over wrote, borrowed from the record so the line names that record and no other.
    // Why: a line naming an id the queue never held sends a person looking for a record that is not there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const id = record.id;
    // ```
    let id: &str = record.id.as_str();
    // What: where the record's progress shows: the queue's own states under the common directory, and the service's
    //  journal. The braces are doubled so the text carries the four state names as written rather than a value.
    // Why: the add does not wait for the relinking, so this place is what a person reads to tell whether it finished.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const progress = `the queue's states, \`${join(record.workDir, '{pending,claimed,done,failed}')}\`, and the service's journal`;
    // ```
    let progress: String = format!(
        "the queue's states, `{}/{{pending,claimed,done,failed}}`, and the service's journal",
        record.work_dir.display()
    );
    return Finding {
        tool: as_report,
        outcome: Outcome::Queued {
            detail: format!(
                "{detail}, because the commit service runs it after this command returns; its record {id} shows its progress in {progress}"
            ),
            millis,
        },
        note: None,
    };
}

/// What:
///  How far the hand-over of a worktree's relink got.
/// Why:
///   The three answers differ in what the add does next:
/// a service that took the record means the tools run there,
/// and any other answer means the add runs them here,
/// because a worktree whose copied links were never relinked is wrong for the person's next command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Told = { kind: 'taken'; millis: number; record: WrittenRecord } | { kind: 'stays'; reason: string; queued?: TakingBackTheRecord };
/// ```
enum Told {
    /// The record reached the service,
    /// so the tools are its work;
    /// the time is what the record and the wake cost,
    /// and the record is the one the queue holds,
    /// which the line names.
    Taken { millis: u128, record: WrittenRecord },
    /// No service took the record,
    /// so the add relinks the worktree here;
    /// the text says why the hand-over failed,
    /// and the record still queued is taken back after this run has finished.
    Stays {
        reason: String,
        queued: Option<Box<dyn TakingBackTheRecord>>,
    },
}

/// What:
///  Write the relink's record and wake the service that runs it,
/// timed as the step `relinkHandOver`,
/// and say whether the tools are the service's work or the add's.
/// Why:
///   The record and the wake are storage and socket waits,
/// so they run as a job of the blocking pool and never on the task that also runs the Cargo repair;
/// a hand-over no service took takes its record back,
/// and the add relinks the worktree itself,
/// so no record waits for a directory that may hold other work later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function handOverTheRecord(request, entry): Promise<Told>
/// ```
async fn hand_over_the_record(
    request: &RepairRequest<'_>,
    entry: &RelinkEntry,
    steps: &StepTimesMeasured,
) -> Told {
    let began: Instant = Instant::now();
    // The common Git directory, which this repair asks its caller's value for here, once a tool is needed: a record is
    //  written beside it. It is the same value the Cargo lane asks, so a repair that reads it in both places pays one Git.
    let common_dir: Result<PathBuf, String> = request.common_directory.named().await;
    let told: Result<WrittenRecord, NotTaken> = match common_dir {
        Ok(common) => {
            hand_over_to_the_service_awaiting(
                request.git_program,
                common.as_path(),
                request.destination,
                entry,
                &request.environment.start_directory,
            )
            .await
        }
        Err(reason) => Err(NotTaken {
            reason,
            queued: None,
        }),
    };
    steps.note("relinkHandOver", began.elapsed());
    let millis: u128 = began.elapsed().as_millis();
    return match told {
        Ok(record) => Told::Taken {
            millis,
            record,
        },
        Err(not_taken) => Told::Stays {
            reason: not_taken.reason,
            queued: not_taken.queued,
        },
    };
}

/// What:
///  The program's own part of one repair,
///  as the value the library takes from its caller:
///  the record and its wake,
///  and the notice a record a killed pass kept aside leaves.
///  A unit value,
///  because the two asks read the request and the environment their caller hands them,
///  so nothing of one repair outlives it here.
/// Why:
///  The library may name no file of the program,
///  so what only the program can do travels as one shared value,
///  and this file is where the program's answer is written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheRepairServedByThisProgram implements TheProgramsOwnPartOfARepair {}
/// ```
pub(crate) struct TheRepairServedByThisProgram;

impl TheProgramsOwnPartOfARepair for TheRepairServedByThisProgram {
    /// What:
    ///  Hand the relinking of one worktree's copied package state to the commit service,
    ///  and answer with the lines of a record the service holds or with what stopped the hand-over.
    /// Why:
    ///  The record is written before the service is reached,
    ///  so a wake that cannot reach it leaves the work named rather than lost,
    ///  and the library then relinks the worktree itself.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async carryTheRelinkRecord(request, tools, steps) { const told = await handOverTheRecord(request, entryFor(request, tools), steps); return told.kind === 'taken' ? { kind: 'held', ...linesPerTool(told) } : { kind: 'not-held', reason: told.reason, queued: told.queued }; }
    /// ```
    fn carry_the_relink_record<'a>(
        &'a self,
        request: &'a RepairRequest<'_>,
        tools: &'a [&'a str],
        steps: &'a StepTimesMeasured,
    ) -> Pin<Box<dyn Future<Output = WhatTheCommitServiceAnswered> + Send + 'a>> {
        return Box::pin(async move {
            // The add's environment travels as the three answers it can be: a path it held, no path at all, or (for a
            //  record this release reads and writes again) none recorded.
            let search_path: SearchPathOfTheAdd = match request.environment.search_path.as_ref() {
                None => SearchPathOfTheAdd::Unset,
                Some(path) => SearchPathOfTheAdd::Set(path.clone()),
            };
            let mut named: Vec<RelinkTool> = Vec::new();
            for name in tools.iter() {
                if let Some(tool) = RelinkTool::from_name(name) {
                    named.push(tool);
                }
            }
            let entry: RelinkEntry = RelinkEntry {
                root: request.destination.to_path_buf(),
                search_path,
                tools: named,
                // Every worktree an add creates is a linked worktree, proved by its pointer and registration.
                proof: RelinkProof::LinkedWorktree,
            };
            return match hand_over_the_record(request, &entry, steps).await {
                Told::Taken {
                    millis,
                    record,
                } => {
                    let mut pnpm: Vec<Finding> = Vec::new();
                    let mut toolchain: Vec<Finding> = Vec::new();
                    for tool in &entry.tools {
                        let finding: Finding =
                            handed_over(*tool, millis, request.destination, &record);
                        match tool {
                            RelinkTool::Pnpm => pnpm.push(finding),
                            RelinkTool::Toolchain => toolchain.push(finding),
                        }
                    }
                    WhatTheCommitServiceAnswered::Held {
                        pnpm,
                        toolchain,
                    }
                }
                Told::Stays {
                    reason,
                    queued,
                } => WhatTheCommitServiceAnswered::NotHeld {
                    reason,
                    queued,
                },
            };
        });
    }

    /// What:
    ///  Write the words about one record a killed pass kept aside in the worktree's own Git directory,
    ///  or say that the worktree holds none this release can read.
    /// Why:
    ///   A notice written into a directory made again is one no command in that checkout can read,
    ///   so the place is found and proved here,
    ///   and the words are the library's.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordANotice(worktree, id, text) { const gitDir = gitDirOfAWorktree(worktree); return gitDir === undefined ? { written: false } : recordNotice(gitDir, id, text); }
    /// ```
    fn record_a_notice(
        &self,
        worktree: &Path,
        id: &str,
        text: &str,
    ) -> Result<bool, String> {
        let Some(git_dir) = git_dir_of_a_worktree(worktree) else {
            return Ok(false);
        };
        record_notice(git_dir.as_path(), id, text)?;
        return Ok(true);
    }

    /// What:
    ///  Hand the filling of a new worktree's Cargo build directories to the commit service,
    ///  and answer the one line the person reads about it.
    /// Why:
    ///  The record that names the entries,
    ///  the wake that reaches the service and the queue the line points at are the program's work,
    ///  so the program's own part does exactly what the add has always done,
    ///  and the library's Cargo repair names no file of the program for it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// handTheCargoFillingOver(request, entries, commonDir, steps) { return handTheFillingOver(request, entries, commonDir, steps); }
    /// ```
    fn hand_the_cargo_filling_over<'a>(
        &'a self,
        request: &'a RepairRequest<'_>,
        entries: &'a [PrewarmEntry],
        common_dir: Option<&'a Path>,
        steps: &'a StepTimesMeasured,
    ) -> Pin<Box<dyn Future<Output = Finding> + Send + 'a>> {
        return Box::pin(async move {
            return crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_cargo_hand_over::hand_the_filling_over(
                request, entries, common_dir, steps,
            )
            .await;
        });
    }

    /// What:
    ///  Hand the look at the workspaces whose build directories lie outside the new worktree to the commit service.
    /// Why:
    ///  The record and its wake are the program's work,
    ///  while whether the add must look itself is the library's answer to act on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// handTheCargoLookOver(request, manifestDirectories, steps) { return handTheLookOver(request, manifestDirectories, steps); }
    /// ```
    fn hand_the_cargo_look_over<'a>(
        &'a self,
        request: &'a RepairRequest<'_>,
        manifest_directories: &'a [PathBuf],
        steps: &'a StepTimesMeasured,
    ) -> Pin<Box<dyn Future<Output = WhatTheCargoLookCameTo> + Send + 'a>> {
        return Box::pin(async move {
            return crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_cargo_look_hand_over::hand_the_look_over(
                request,
                manifest_directories,
                steps,
            )
            .await;
        });
    }
}

/// What:
///  The record a hand-over wrote,
///  as the library's value that takes it back,
///  so the add can take the record back after its own run has finished.
/// Why:
///   The library names no type of the program,
///   so the record travels as the one call the add makes on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheRecordTheQueueHolds { takeBack() { WrittenRecord.takeBack(this.record) } }
/// ```
impl TakingBackTheRecord for WrittenRecord {
    /// Take the record back,
    /// which is the queue's own removal of the pending file;
    /// a pending record leaves no done record,
    /// so it carries no note.
    fn take_back(
        self: Box<Self>,
        _note: Option<String>,
    ) -> Pin<Box<dyn Future<Output = ()> + Send>> {
        WrittenRecord::take_back(self.as_ref());
        return Box::pin(async {});
    }
}

/// What:
///  The value the program hands one repair,
///  shared by the two callers of the repair and by the jobs of the blocking pool it starts.
/// Why:
///   One repair has one program's part,
///   and a fresh value at each call site would be the same unit value twice;
///   the shared pointer is what a job of the pool must own,
///  so it is built once here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theRepairServedByThisProgram = () => new TheRepairServedByThisProgram();
/// ```
pub(crate) fn the_repair_served_by_this_program() -> Arc<dyn TheProgramsOwnPartOfARepair> {
    return Arc::new(TheRepairServedByThisProgram);
}

/// The controls of the program's own part of a relink stay out of the release executable.
#[cfg(test)]
#[path = "package_repair_relink_hand_over_tests.rs"]
pub(crate) mod tests;
