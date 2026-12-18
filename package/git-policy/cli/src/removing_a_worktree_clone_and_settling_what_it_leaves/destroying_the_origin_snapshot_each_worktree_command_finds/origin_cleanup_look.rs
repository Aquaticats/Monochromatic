//! What:
//!  The look every worktree command makes at the origin cleanup folder:
//!  one listing,
//!  one read per record,
//!  one attempt per record,
//!  and the lines the project decided it may print.
//! Why:
//!  Only `git worktree add`,
//!  `remove`,
//!  `list`,
//!  `prune` and `repairs_the_service_runs_for_a_new_worktree` destroy a leftover origin snapshot,
//!  printing one line,
//!  and `doctor` stays read-only
//!  (`doc/decision/cli-git-zfs-clone-worktree-records-seven-answers.md`,
//!  "Which commands may destroy a leftover origin snapshot").
//!  The look takes no claim,
//!  reads no Git,
//!  waits for no person and changes no command's exit status,
//!  so two commands may attempt one record at once and the second removal of a record is the same completion.
//!  A record this reader refuses is named and left,
//!  a foreign entry is reported and never read,
//!  and a staging name is reported and left for `doctor`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines = theOriginCleanupLook({ commonDir, reads, device, now });
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::origin_cleanup_attempt::{
    CleanupAttempt,
    CleanupOutcome,
    doctor_advice,
    attempt_the_cleanup,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_record::OriginCleanupRecord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_reading::{
    origin_cleanups_folder,
    read_the_cleanup_record,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::{
    LiveRemovalReads,
    RemovalPoolReads,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_send::SnapshotDestroyDevice;
use std::cell::OnceCell;
use std::path::Path;
use super::origin_cleanup_look_pending_origins::AnAttemptForOneRecord;
pub(crate) use super::origin_cleanup_look_pending_origins::PendingOrigins;
pub use super::origin_cleanup_look_pending_origins::LookAnswer;

/// What:
///  One look's inputs:
///  the repository,
///  the pool reads,
///  the device one destroy is sent to,
///  and the moment the attempt records.
/// Why:
///  Every command that runs the look answers these four from what it already has,
///  and a control answers them without opening this machine's device.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Look = { commonDir; reads; device; now };
/// ```
pub struct OriginCleanupLook<'a> {
    /// The repository's common Git directory.
    pub common_dir: &'a Path,
    /// The pool reads the identity proofs make.
    pub reads: &'a dyn RemovalPoolReads,
    /// The device one destroy request is sent to.
    pub device: &'a dyn SnapshotDestroyDevice,
    /// When this attempt ran,
    /// as ISO 8601 with offset.
    pub now: &'a str,
}

/// An attempt that uses the pool and clock the caller handed to the look.
struct AnAttemptFromTheLook<'look, 'data> {
    /// The look whose pool,
    /// device and moment every record uses.
    look: &'look OriginCleanupLook<'data>,
}

impl AnAttemptForOneRecord for AnAttemptFromTheLook<'_, '_> {
    /// Attempt the cleanup of one record with the look's own inputs.
    fn outcome(
        &self,
        record: &OriginCleanupRecord,
    ) -> CleanupOutcome {
        return attempt_the_cleanup(&CleanupAttempt {
            record,
            reads: self.look.reads,
            device: self.look.device,
            attempted_at: self.look.now,
        });
    }
}

/// What:
///  Apply the same command path to an injected pool and clock.
/// Why:
///  A caller with an open device must not reopen the host device or mix reads from different pools.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = theOriginCleanupLook({ commonDir, reads, device, now });
/// ```
pub fn the_origin_cleanup_look(look: &OriginCleanupLook<'_>) -> LookAnswer {
    let Some(pending) = PendingOrigins::before_command(look.common_dir) else {
        return LookAnswer::default();
    };
    let attempt: AnAttemptFromTheLook<'_, '_> = AnAttemptFromTheLook {
        look,
    };
    return pending.attempt_records(&attempt);
}

/// What:
///  Explain the repository's outstanding origins on doctor's diagnostic stream.
/// Why:
///  Reading a name does not authorize a change.
///  Doctor takes no publication handle,
///  and a damaged record must be visible even if this machine has no ZFS device.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = doctorOriginReport(commonDir);
/// ```
pub(crate) fn doctor_origin_report(common_dir: &Path) -> String {
    let Some(pending) = PendingOrigins::before_command(common_dir) else {
        return String::new();
    };
    let folder = origin_cleanups_folder(common_dir);
    let listing = match pending.listing {
        Ok(heard) => heard,
        Err(error) => {
            return format!("zfs: origin cleanup: {}\n", error.message(folder.as_path()));
        }
    };
    let mut report = String::new();
    for name in listing.staging.iter().chain(&listing.foreign) {
        report.push_str(format!(
            "zfs: origin cleanup: {} is outside the published records. Check for an active writer before examining this file. Doctor left it in place.\n",
            folder.join(name).display()
        ).as_str());
    }
    let live: OnceCell<Result<LiveRemovalReads, String>> = OnceCell::new();
    for name in &listing.records {
        let path = folder.join(name);
        let record = match read_the_cleanup_record(common_dir, name) {
            Ok(read) => read,
            Err(error) => {
                report.push_str(
                    format!("zfs: origin cleanup: {}\n", error.message(path.as_path())).as_str(),
                );
                continue;
            }
        };
        let previous = match (&record.attempted_at, &record.block) {
            (Some(when), Some(block)) => format!(
                "Last attempt {when} recorded {} ({}).",
                block.reason.word(),
                block.detail()
            ),
            _ => format!("Cleanup was recorded at {}.", record.started_at),
        };
        let advice = match live.get_or_init(LiveRemovalReads::open) {
            Ok(reads) => doctor_advice(&record, reads),
            Err(reason) => format!(
                "The pool could not be checked ({reason}). Doctor left the record in place."
            ),
        };
        report.push_str(format!(
            "zfs: origin cleanup: {} at {}. {previous} {advice} Worktree add, remove, list, prune and repair retry pending records after success.\n",
            record.full_snapshot_name(),
            path.display(),
        ).as_str());
    }
    return report;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "origin_cleanup_look_tests.rs"]
mod tests;
