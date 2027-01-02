//! What:
//!  Hand the relinking of a new worktree's copied package state to the commit service instead of
//!  waiting for it inside the add.
//! Why:
//!  pnpm and the toolchain program both rewrite state that a copy left naming another location:
//! pnpm's `node_modules` for the new depth,
//! and the toolchain launchers for the new checkout.
//! A traced `git worktree add` of the installed wrapper spent 49.6 s in `pnpm install` and 11.8 s in
//!  the toolchain install
//! (`doc/planning/cli-git-worktree-add-package-repair.md`),
//! and the second of them started `pnpm list --global` eleven times.
//! Neither run needs the worktree's files:
//! both rewrite link layouts in place,
//! so a person's first command in the worktree can come before or after them,
//! and the add does not have to wait while dozens of adds queue on one disk.
//! The record names the worktree and the tools it needs,
//! so the service runs each tool's own frozen,
//! offline install there,
//! and the add returns after one record and one wake.
//! A record that cannot reach a service stays,
//! and the line the add prints names the command that does the same work by hand.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! handOverRelink({ realGit, commonDir, destination, entry }); // enqueue one `relink` item, wake the service
//! ```
//!
//! Files in this module,
//! each using only the files listed before it:
//!
//! - `package_repair_relink_record.rs`:
//!   the record one worktree's relink is queued as,
//!   and the tools it may ask for.
//! - `package_repair_relink_work_item.rs`:
//!   the work item that record becomes,
//!   its object name,
//!   and the add's own directories a relative search path is read from.

/// Import the one diagnostic log this crate writes.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_claim::{
    Answer,
    QueuedBack,
    pending_record,
};
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_hand_over_on_the_runtime::{
    WhenTheServiceDoesNotClaim,
    hand_over_to_the_service_awaiting as hand_over_on_the_runtime,
    hand_over_with as hand_over_with_a_reach,
};
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_install_hand_over::queue_and_wake_install;
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::{
    RelinkEntry,
    RelinkProof,
    SearchPathOfTheAdd,
};
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_relink_here::RelinkTool;
use crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_hand_over::Reach;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_the_programs_own_part::TakingBackTheRecord;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
use std::path::{
    Path,
    PathBuf,
};

/// Tag used for diagnostics from this module.
const TAG: &str = "packageRepairRelink";

/// What:
///  Queue one new worktree for chromapm and wake the service that runs it.
/// Why:
///  The add no longer relinks anything itself;
///  it writes one record naming the folder and the source it may borrow from,
///  and returns.
///
pub(crate) fn hand_over_install_to_the_service(
    real_git: &Path,
    common_dir: &Path,
    destination: &Path,
    source: &Path,
    search_path: SearchPathOfTheAdd,
    start: &Result<PathBuf, String>,
) -> Result<WrittenRecord, String> {
    let entry: RelinkEntry = install_entry(destination, source, search_path);
    let (work_dir, id): (PathBuf, String) =
        queue_and_wake_install(real_git, common_dir, destination, &entry, start)?;
    return Ok(WrittenRecord {
        work_dir,
        id,
    });
}

/// What:
///  The record one new worktree's add queues.
/// Why:
///  This release's service hands the folder to chromapm and ignores the tool list;
///  the previous release's service reads the list and refuses a record of no tool,
///  so both tools stand there for it to run its own repair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entry = { root: destination, searchPath, tools: ['pnpm', 'toolchain'], proof: 'linked-worktree', sameAllowanceAs: source };
/// ```
fn install_entry(
    destination: &Path,
    source: &Path,
    search_path: SearchPathOfTheAdd,
) -> RelinkEntry {
    return RelinkEntry {
        root: destination.to_path_buf(),
        search_path,
        tools: vec![RelinkTool::Pnpm, RelinkTool::Toolchain],
        proof: RelinkProof::LinkedWorktree,
        same_allowance_as: Some(source.to_path_buf()),
    };
}

/// What:
///  The new worktree's hand-over with the reach a control injected,
///  so a control reads its record and start without a real session.
/// Why:
///  The reach is the one seam a hand-over has,
///  as the add's older hand-over has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = handOverInstallWith({ realGit, commonDir, destination, source, searchPath, reach, start });
/// ```
#[cfg(test)]
pub(crate) fn hand_over_install_with(
    real_git: &Path,
    common_dir: &Path,
    destination: &Path,
    source: &Path,
    search_path: SearchPathOfTheAdd,
    reach: &Reach<'_>,
    start: &Result<PathBuf, String>,
) -> Result<WrittenRecord, String> {
    let entry: RelinkEntry = install_entry(destination, source, search_path);
    let (work_dir, id): (PathBuf, String) =
        crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_install_hand_over::queue_and_wake_install_with(
            real_git,
            common_dir,
            destination,
            &entry,
            start,
            reach,
        )?;
    return Ok(WrittenRecord {
        work_dir,
        id,
    });
}

/// What:
///  Write a merged worktree's relink record and wake the service that runs it,
///  keeping the record queued while a service can still drain it.
/// Why:
///  A merge does not run pnpm itself:
///  while a service holds the record or read the wake and left the record queued,
///  the merge tells the person the service will bring the packages up to the lock;
///  only a record no service can take is withdrawn and reported with the manual command.
///
/// Ok:
///  A service holds the record,
///  or read the wake and left the record queued for its own later drain,
///  and the answer names the record and where its progress shows.
/// Err:
///  No service can take the record,
///  the answer says why,
///  and any record this command held is withdrawn so no later service runs it beside the person's install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// handOverToTheService({ realGit, commonDir, destination, entry });
/// ```
pub fn hand_over_to_the_service(
    real_git: &Path,
    common_dir: &Path,
    destination: &Path,
    entry: &RelinkEntry,
    start: &Result<PathBuf, String>,
) -> Result<WrittenRecord, NotTaken> {
    let told = run_on_runtime(hand_over_to_the_service_awaiting_for_a_merge(
        real_git,
        common_dir,
        destination,
        entry,
        start,
    ));
    return match told {
        Ok(answer) => answered_for_merge(answer),
        Err(refusal) => Err(NotTaken {
            reason: format!("{refusal}"),
            queued: None,
        }),
    };
}

/// What:
///  A merged worktree's hand-over as a wait of the runtime.
/// Why:
///  The record and wake are storage and socket work,
///  and a service that read the wake but did not claim the record within the wait leaves it queued for itself.
///
async fn hand_over_to_the_service_awaiting_for_a_merge(
    real_git: &Path,
    common_dir: &Path,
    destination: &Path,
    entry: &RelinkEntry,
    start: &Result<PathBuf, String>,
) -> Answer {
    return hand_over_on_the_runtime(
        real_git,
        common_dir,
        destination,
        entry,
        start,
        WhenTheServiceDoesNotClaim::TheServiceRelinksLater,
    )
    .await;
}

/// What:
///  `hand_over_to_the_service` as a wait of the runtime,
///  for the add,
///  whose task must never hold a worker while the wait runs.
/// Why:
///   The record,
///  the wake and the wait for the service to claim the record are storage and socket work,
///  so they run as jobs of the blocking pool,
///  and only the wait between those jobs sleeps on the runtime's timer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function handOverToTheServiceAwaiting(realGit, commonDir, destination, entry, start) { ... }
/// ```
pub(super) async fn hand_over_to_the_service_awaiting(
    real_git: &Path,
    common_dir: &Path,
    destination: &Path,
    entry: &RelinkEntry,
    start: &Result<PathBuf, String>,
) -> Result<WrittenRecord, NotTaken> {
    let answer: Answer = hand_over_on_the_runtime(
        real_git,
        common_dir,
        destination,
        entry,
        start,
        WhenTheServiceDoesNotClaim::ThisCommandRelinks,
    )
    .await;
    return answered(answer);
}

/// What:
///  `hand_over_to_the_service` with the route finder and the starter injected,
/// so a control reaches no service and no session bus.
/// Why:
///   The same reach a relink is handed over with,
/// so a relink is queued and woken through one implementation,
/// and a hand-over that reaches nothing answers as `hand_over_to_the_service` documents.
///  This synchronous face waits inside the runtime,
///  so the wait for the claim is the runtime's timer and can be ended,
///  and every storage or socket wait around it is a job of the blocking pool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// handOverWith({ realGit, commonDir, destination, entry, reach });
/// ```
pub fn hand_over_with(
    real_git: &Path,
    common_dir: &Path,
    destination: &Path,
    entry: &RelinkEntry,
    reach: &Reach<'_>,
    start: &Result<PathBuf, String>,
) -> Result<WrittenRecord, NotTaken> {
    return answered(hand_over_with_a_reach(
        real_git,
        common_dir,
        destination,
        entry,
        reach,
        start,
        WhenTheServiceDoesNotClaim::ThisCommandRelinks,
    ));
}

/// What:
///  A merged worktree's hand-over with the route finder and starter injected,
///  so a control reaches no service and no session bus.
/// Why:
///  The merge keeps a record queued for a service that read the wake and was busy,
///  and reports the manual command only when no service can take it;
///  this face lets a library control exercise both answers without a real session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// handOverForAMergeWith({ realGit, commonDir, destination, entry, reach, start });
/// ```
#[cfg(test)]
pub(crate) fn hand_over_for_a_merge_with(
    real_git: &Path,
    common_dir: &Path,
    destination: &Path,
    entry: &RelinkEntry,
    reach: &Reach<'_>,
    start: &Result<PathBuf, String>,
) -> Result<WrittenRecord, NotTaken> {
    return answered_for_merge(hand_over_with_a_reach(
        real_git,
        common_dir,
        destination,
        entry,
        reach,
        start,
        WhenTheServiceDoesNotClaim::TheServiceRelinksLater,
    ));
}

/// Turn the runtime hand-over's answer into the add's record or its own run.
fn answered(answer: Answer) -> Result<WrittenRecord, NotTaken> {
    return match answer {
        Answer::Held(work_dir, id) => Ok(WrittenRecord {
            work_dir,
            id,
        }),
        Answer::AlreadyWithAService {
            reason,
            ..
        }
        | Answer::QueuedForTheService {
            reason,
            ..
        } => Err(NotTaken {
            reason,
            queued: None,
        }),
        Answer::Stays(reason, queued) => Err(NotTaken {
            reason,
            queued: queued_back(queued),
        }),
        Answer::NotWritten(reason) => Err(NotTaken {
            reason,
            queued: None,
        }),
    };
}

/// What:
///  Turn a merged worktree's hand-over answer into the service's record or the manual path.
/// Why:
///  A record a service holds or left queued is the service's work,
///  while a record no service can take is withdrawn before the manual command is reported,
///  so a later service cannot run a second install beside the person's.
///
fn answered_for_merge(answer: Answer) -> Result<WrittenRecord, NotTaken> {
    return match answer {
        Answer::Held(work_dir, id)
        | Answer::AlreadyWithAService {
            work_dir,
            id,
            ..
        }
        | Answer::QueuedForTheService {
            work_dir,
            id,
            ..
        } => Ok(WrittenRecord {
            work_dir,
            id,
        }),
        Answer::Stays(reason, queued) => {
            if let Some(queued_record) = queued_back(queued)
                && let Err(refusal) = run_on_runtime(queued_record.take_back(None))
            {
                debug(
                    TAG,
                    format!(
                        "the relink record no service can take could not be withdrawn: {refusal}"
                    )
                    .as_str(),
                );
            }
            Err(NotTaken {
                reason,
                queued: None,
            })
        }
        Answer::NotWritten(reason) => Err(NotTaken {
            reason,
            queued: None,
        }),
    };
}

/// Wrap the hand-over's queued record as the add's record or claim.
fn queued_back(queued: Option<QueuedBack>) -> Option<Box<dyn TakingBackTheRecord>> {
    return match queued {
        Some(QueuedBack::Pending(work_dir, id)) => Some(Box::new(WrittenRecord {
            work_dir,
            id,
        })),
        Some(QueuedBack::Claim(claim)) => Some(Box::new(claim)),
        None => None,
    };
}

/// What:
///  What a hand-over that no service took leaves the add:
///  the words the person reads,
///  and the record still queued.
/// Why:
///   The add relinks the worktree itself,
/// but the record may only be taken back once that run has finished:
/// a record removed first leaves nothing for a service to recover the repair from after a kill,
/// and the worktree then keeps copied links that name the source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NotTaken = { reason: string; queued?: TakingBackTheRecord };
/// ```
pub struct NotTaken {
    /// Why no service took the record.
    pub reason: String,
    /// What this command takes or settles after its own run,
    /// when a record was written.
    pub queued: Option<Box<dyn TakingBackTheRecord>>,
}

impl std::fmt::Debug for NotTaken {
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return formatter
            .debug_struct("NotTaken")
            .field("reason", &self.reason)
            .field("queued", &self.queued.is_some())
            .finish();
    }
}

/// What:
///  The record one hand-over wrote,
///  as the queue holds it:
///  the id every state directory files it under,
///  and the work directory those states live in.
/// Why:
///   The add's line names the record a service was given,
/// so the id must be the one the hand-over wrote and never one spelled again where the line is built;
/// and a record no service took is taken back by the id the same answer carries,
/// so the add's own run and a service's claim are one decision:
/// one unlink against one rename,
/// whichever wins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WrittenRecord = { workDir: string; id: string };
/// ```
#[derive(Debug)]
pub struct WrittenRecord {
    /// The work directory the record's states live in.
    pub work_dir: PathBuf,
    /// The record's id,
    /// as every state directory of the queue names it.
    pub id: String,
}

impl WrittenRecord {
    /// What:
    ///  Take the record back,
    ///  now that the add's own run has finished.
    /// Why:
    ///   The record owes nothing from here on,
    /// and a record that cannot be removed stays while the service may relink this worktree again,
    /// which is said here rather than failing the add:
    /// a worktree whose copied links were relinked twice is right either way.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const takeBack = ({ workDir, id }) => { try { unlink(pending(workDir, id)) } catch (error) { log(`the record ${id} stays: ${error.message}`) } };
    /// ```
    pub fn take_back(&self) {
        match std::fs::remove_file(pending_record(self.work_dir.as_path(), self.id.as_str()).as_path()) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                debug(TAG, format!("the record {} was taken by a service, whose run this add's own run stood beside", self.id).as_str())
            }
            Err(error) => debug(TAG, format!("the record {} stays ({error}), so the commit service may relink this worktree again", self.id).as_str()),
        }
    }
}

/// Relink controls stay out of the release executable.
#[cfg(test)]
#[path = "package_repair_relink_tests.rs"]
mod tests;
