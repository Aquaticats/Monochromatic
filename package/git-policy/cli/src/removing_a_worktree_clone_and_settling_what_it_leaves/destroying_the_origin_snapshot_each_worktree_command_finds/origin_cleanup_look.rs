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

use super::origin_cleanup_look_attempts::{
    AnAttemptForOneRecord,
    AnswerParts,
    after_opening_with as attempt_after_opening_with,
    attempt_records as attempt_the_records,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::origin_cleanup_attempt::{
    CleanupAttempt,
    CleanupOutcome,
    attempt_the_cleanup,
    doctor_advice,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::{
    LiveRemovalReads,
    RemovalPoolReads,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_acquisition::{
    ListedRecordRead,
    acquire_the_current_cleanup_record,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_reading::{
    CleanupListing,
    list_the_origin_cleanups,
    origin_cleanups_folder,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_record::OriginCleanupRecord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_refusal::CleanupRefusal;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_send::SnapshotDestroyDevice;
use std::cell::OnceCell;
use std::path::{
    Path,
    PathBuf,
};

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

/// What:
///  One look's answer:
///  the lines to print on standard error,
///  and what the look did,
///  so a control asserts the attempt and not only the words.
/// Why:
///  A look that printed nothing still has work to report:
///  a record that finished prints nothing when its snapshot was already gone,
///  and a control that could only read lines would call that a missing attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Answer = { lines: string[]; finished: number; blocked: number; refused: number };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LookAnswer {
    /// The lines the command prints on standard error,
    /// in the order it met them.
    pub lines: Vec<String>,
    /// How many records the look finished.
    pub finished: usize,
    /// How many attempts recorded a block.
    pub blocked: usize,
    /// How many records or entries this reader refused.
    pub refused: usize,
}

/// What:
///  The public answer the look reports from the parts an attempt produced.
/// Why:
///  The attempt helpers count and print without depending on the public answer type,
///  so the public module stays the one file that names the public types.
fn look_answer_from(parts: AnswerParts) -> LookAnswer {
    return LookAnswer {
        lines: parts.lines,
        finished: parts.finished,
        blocked: parts.blocked,
        refused: parts.refused,
    };
}

/// What:
///  The cleanup names found before a worktree command,
///  or the reason the folder could not be read.
/// Why:
///  A removal tries the origin it creates itself.
///  Never schedule that new record twice.
///  The names are candidates only.
///  Each attempt reads and proves the live record after Git runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PendingOrigins = { commonDir: string; listing: CleanupListing | CleanupRefusal };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct PendingOrigins {
    /// The repository whose validated records authorize the attempts.
    pub(super) common_dir: PathBuf,
    /// What was pending when the command started.
    pub(super) listing: Result<CleanupListing, CleanupRefusal>,
}

impl PendingOrigins {
    /// What:
    ///  The repository whose origin folder warrants keeping the wrapper alive.
    /// Why:
    ///  Returning just the common directory keeps private record contents out of a public action.
    ///  A missing directory costs one check.
    ///  Any other error needs a diagnostic from the reader.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const repository = PendingOrigins.repositoryWithRecords(commonDir);
    /// ```
    pub(crate) fn repository_with_records(common_dir: &Path) -> Option<PathBuf> {
        match origin_cleanups_folder(common_dir).symlink_metadata() {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return None,
            Ok(_) | Err(_) => return Some(common_dir.to_path_buf()),
        }
    }

    /// What:
    ///  Keep work for one command only when its repository has a record or a refusal to report.
    /// Why:
    ///  Without a pending entry the wrapper can still become Git directly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const pending = PendingOrigins.beforeCommand(commonDir);
    /// ```
    pub(crate) fn before_command(common_dir: &Path) -> Option<PendingOrigins> {
        let listing: Result<CleanupListing, CleanupRefusal> =
            match list_the_origin_cleanups(common_dir) {
                Ok(None) => return None,
                Ok(Some(entries)) => {
                    if entries.records.is_empty()
                        && entries.staging.is_empty()
                        && entries.foreign.is_empty()
                    {
                        return None;
                    }
                    Ok(entries)
                }
                Err(error) => Err(error),
            };
        return Some(PendingOrigins {
            common_dir: common_dir.to_path_buf(),
            listing,
        });
    }

    /// What:
    ///  Open the device through the compatibility gate at the first valid record.
    /// Why:
    ///  A malformed record needs a path and a refusal even on a machine without ZFS.
    ///  A command with several records needs only one checked device.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const report = pending.afterSuccess();
    /// ```
    pub(crate) fn after_success(&self) -> LookAnswer {
        return self.after_opening_with(LiveRemovalReads::open);
    }

    /// Use the command's real clock and publication code even when a test supplies the gate refusal.
    pub(super) fn after_opening_with(
        &self,
        open: fn() -> Result<LiveRemovalReads, String>,
    ) -> LookAnswer {
        let parts: AnswerParts =
            attempt_after_opening_with(self.common_dir.as_path(), &self.listing, open);
        return look_answer_from(parts);
    }

    /// Check only the names this command saw and keep one unreadable entry from hiding its siblings.
    pub(super) fn attempt_records(
        &self,
        attempt: &dyn AnAttemptForOneRecord,
    ) -> LookAnswer {
        let parts: AnswerParts =
            attempt_the_records(self.common_dir.as_path(), &self.listing, attempt);
        return look_answer_from(parts);
    }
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
    let live: OnceCell<Result<LiveRemovalReads, String>> = OnceCell::new();
    return report_listed_origins(&pending, |record| {
        return match live.get_or_init(LiveRemovalReads::open) {
            Ok(reads) => doctor_advice(record, reads),
            Err(reason) => format!(
                "The pool could not be checked ({reason}). Doctor left the record in place."
            ),
        };
    });
}

/// Only a record the reader validated can reach the pool advice.
/// Keep that read separate so a test can publish a replacement between enumeration and reporting.
fn report_listed_origins(
    pending: &PendingOrigins,
    advice_for: impl Fn(&OriginCleanupRecord) -> String,
) -> String {
    let common_dir = pending.common_dir.as_path();
    let folder = origin_cleanups_folder(common_dir);
    let listing = match &pending.listing {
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
    for (name, listed_identity) in &listing.identities {
        let path = folder.join(name);
        // A writer is authorized for the listed identity only. Doctor has no write to make
        // and reports the latest record it can validate at this name.
        let current = match listed_identity {
            Ok(_) => acquire_the_current_cleanup_record(common_dir, name),
            Err(failure) => Err(failure.clone()),
        };
        let record = match current {
            Ok(ListedRecordRead::Record {
                record,
                ..
            }) => *record,
            Ok(ListedRecordRead::Retired | ListedRecordRead::Replaced) => continue,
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
        let advice = advice_for(&record);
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
