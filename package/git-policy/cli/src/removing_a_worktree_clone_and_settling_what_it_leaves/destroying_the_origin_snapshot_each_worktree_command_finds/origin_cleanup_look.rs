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
    attempt_the_cleanup,
    doctor_advice,
    blocked,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_lines::{
    line_of_a_block,
    line_of_a_destruction,
    line_of_a_refusal,
    the_reason_changed,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_publication::CleanupFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_reading::{
    CleanupListing,
    list_the_origin_cleanups,
    origin_cleanups_folder,
    read_the_cleanup_record,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_record::OriginCleanupRecord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_refusal::CleanupRefusal;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::{
    LiveRemovalReads,
    RemovalPoolReads,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_refusal::CleanupRefusalCause;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::spelling_the_numbers_and_the_start_time_a_removal_plan_writes::started_moment::now_with_offset;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_words::BlockReason;
use std::cell::OnceCell;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_send::SnapshotDestroyDevice;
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
    common_dir: PathBuf,
    /// What was pending when the command started.
    listing: Result<CleanupListing, CleanupRefusal>,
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
    fn after_opening_with(
        &self,
        open: fn() -> Result<LiveRemovalReads, String>,
    ) -> LookAnswer {
        let live: OnceCell<Result<LiveRemovalReads, String>> = OnceCell::new();
        // Cleanup records require seconds and a numeric offset, like the removal that wrote them.
        let now: String = now_with_offset();
        let attempt: AnAttemptWithOneLivePool<'_> = AnAttemptWithOneLivePool {
            live: &live,
            open,
            now: now.as_str(),
        };
        return self.attempt_records(&attempt);
    }

    /// Check only the names this command saw and keep one unreadable entry from hiding its siblings.
    fn attempt_records(
        &self,
        attempt: &dyn AnAttemptForOneRecord,
    ) -> LookAnswer {
        let mut answer = LookAnswer::default();
        let listing: &CleanupListing = match &self.listing {
            Ok(entries) => entries,
            Err(refusal) => {
                answer.refused += 1;
                answer.lines.push(line_of_a_refusal(
                    "<the folder>",
                    refusal,
                    origin_cleanups_folder(self.common_dir.as_path()).as_path(),
                ));
                return answer;
            }
        };
        for name in &listing.foreign {
            answer.refused += 1;
            let refusal: CleanupRefusal = CleanupRefusal::at(
                CleanupRefusalCause::NotCanonical,
                "name",
                String::from(name),
            );
            let path: PathBuf = origin_cleanups_folder(self.common_dir.as_path()).join(name);
            answer
                .lines
                .push(line_of_a_refusal(name, &refusal, path.as_path()));
        }
        for name in &listing.staging {
            answer.refused += 1;
            let path: PathBuf = origin_cleanups_folder(self.common_dir.as_path()).join(name);
            answer.lines.push(format!(
                "the origin cleanup folder holds a staging file at {}. A writer may still be using it. This check left it in place.",
                path.display()
            ));
        }
        for name in &listing.records {
            attempt_one(self.common_dir.as_path(), name, attempt, &mut answer);
        }
        return answer;
    }
}

/// One way a look attempts a record,
/// as a value a named function or method can read without a closure.
trait AnAttemptForOneRecord {
    /// Attempt the cleanup `record` names.
    fn outcome(
        &self,
        record: &OriginCleanupRecord,
    ) -> CleanupOutcome;
}

impl<F> AnAttemptForOneRecord for F
where
    F: Fn(&OriginCleanupRecord) -> CleanupOutcome,
{
    fn outcome(
        &self,
        record: &OriginCleanupRecord,
    ) -> CleanupOutcome {
        return self(record);
    }
}

/// An attempt that opens the pool lazily for the first record and keeps the gate's refusal.
struct AnAttemptWithOneLivePool<'a> {
    /// The pool shared by every record of this look.
    live: &'a OnceCell<Result<LiveRemovalReads, String>>,
    /// How the pool opens when a record first needs it.
    open: fn() -> Result<LiveRemovalReads, String>,
    /// The moment every blocked attempt records.
    now: &'a str,
}

impl AnAttemptForOneRecord for AnAttemptWithOneLivePool<'_> {
    /// Attempt the cleanup of one record with the lazily opened pool.
    fn outcome(
        &self,
        record: &OriginCleanupRecord,
    ) -> CleanupOutcome {
        let reads: &LiveRemovalReads = match self.live.get_or_init(self.open) {
            Ok(opened) => opened,
            Err(error) => {
                return blocked(record, self.now, BlockReason::Unproved, error.clone());
            }
        };
        return attempt_the_cleanup(&CleanupAttempt {
            record,
            reads,
            device: reads.checked_device(),
            attempted_at: self.now,
        });
    }
}

/// An attempt that uses the pool and clock the caller handed to the look.
struct AnAttemptFromTheLook<'look, 'data> {
    /// The look whose pool, device and moment every record uses.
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

/// One record's attempt and the lines it prints.
fn attempt_one(
    common_dir: &Path,
    name: &str,
    attempt: &dyn AnAttemptForOneRecord,
    answer: &mut LookAnswer,
) {
    let path: PathBuf = origin_cleanups_folder(common_dir).join(name);
    let record: OriginCleanupRecord = match read_the_cleanup_record(common_dir, name) {
        Ok(read) => read,
        Err(refusal) => {
            answer.refused += 1;
            answer
                .lines
                .push(line_of_a_refusal(name, &refusal, path.as_path()));
            return;
        }
    };
    let folder: CleanupFolder = match CleanupFolder::open_or_create(common_dir) {
        Ok(opened) => opened,
        Err(refusal) => {
            answer.refused += 1;
            answer
                .lines
                .push(line_of_a_refusal(name, &refusal, path.as_path()));
            return;
        }
    };
    let outcome: CleanupOutcome = attempt.outcome(&record);
    match outcome {
        CleanupOutcome::Finished {
            destroyed,
        } => {
            if let Err(refusal) = folder.remove(name) {
                answer.refused += 1;
                answer
                    .lines
                    .push(line_of_a_refusal(name, &refusal, path.as_path()));
                return;
            }
            answer.finished += 1;
            if let Some(snapshot) = destroyed {
                answer.lines.push(line_of_a_destruction(snapshot.as_str()));
            }
        }
        CleanupOutcome::Blocked {
            record: next,
            detail,
        } => {
            if let Err(refusal) = folder.publish(next.as_ref()) {
                answer.refused += 1;
                answer
                    .lines
                    .push(line_of_a_refusal(name, &refusal, path.as_path()));
                return;
            }
            answer.blocked += 1;
            if the_reason_changed(Some(&record), next.as_ref()) {
                answer
                    .lines
                    .push(line_of_a_block(&next, path.as_path(), detail.as_str()));
            }
        }
    }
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
