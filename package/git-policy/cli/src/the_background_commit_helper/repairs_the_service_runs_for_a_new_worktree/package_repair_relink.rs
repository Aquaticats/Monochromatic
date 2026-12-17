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
    hand_over_to_the_service_awaiting as hand_over_on_the_runtime,
    hand_over_with as hand_over_with_a_reach,
};
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::RelinkEntry;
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
///  Write the relink's record and wake the service that runs it,
/// or take the record back when no service holds it.
/// Why:
///   The record is written first,
/// so a wake that cannot reach the service leaves the work named rather than lost,
/// and the add never waits for the relinking.
/// A record nobody took owes nothing,
/// because the add relinks the worktree itself,
/// and it must go:
/// a record names a path and the tools for it,
/// and a service that drained it later would run those tools in whatever directory holds that path by then,
/// which need not be the worktree the add relinked.
/// Taking the pending record back is one unlink,
/// which the queue's claim answers by finding nothing to take,
/// so the two never both do the work.
///
/// Ok:
///  A service holds the record,
/// so the relinking is its work,
/// and the answer is the record the queue holds,
/// named so the add's line can say where its progress shows.
/// Err:
///  No service holds the record and none can be given it,
/// so the add relinks the worktree itself;
/// the answer says why,
/// and the record it leaves is taken back after that run finishes.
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
    return match run_on_runtime(hand_over_to_the_service_awaiting(
        real_git,
        common_dir,
        destination,
        entry,
        start,
    )) {
        Ok(told) => told,
        Err(refusal) => Err(NotTaken {
            reason: format!("{refusal}"),
            queued: None,
        }),
    };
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
    let answer: Answer =
        hand_over_on_the_runtime(real_git, common_dir, destination, entry, start).await;
    return answered(answer);
}

/// What:
///  `hand_over_to_the_service` with the route finder and the starter injected,
/// so a control reaches no service and no session bus.
/// Why:
///   The same reach a prewarm is handed over with,
/// so a relink is queued and woken exactly as that work is,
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
    ));
}

/// Turn the runtime hand-over's answer into the add's record or its own run.
fn answered(answer: Answer) -> Result<WrittenRecord, NotTaken> {
    return match answer {
        Answer::Held(work_dir, id) => Ok(WrittenRecord {
            work_dir,
            id,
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
