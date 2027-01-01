//! What:
//!  The attempts a look makes over the pending origin records,
//!  and the lines each attempt prints.
//! Why:
//!  Each record is attempted once through a named value,
//!  so a control can supply its own pool and clock without a closure.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = attemptRecords({ commonDir, listing, attempt });
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::origin_cleanup_attempt::{
    CleanupAttempt,
    CleanupOutcome,
    attempt_the_cleanup,
    blocked,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_lines::{
    line_of_a_block,
    line_of_a_block_whose_record_could_not_be_written,
    line_of_a_destruction,
    line_of_a_record_left_after_absence,
    line_of_a_record_left_after_destruction,
    line_of_a_refusal,
    the_reason_changed,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_publication::CleanupFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_acquisition::{
    ListedRecordRead,
    acquire_a_listed_cleanup_record,
    claim_a_cleanup_record,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_reading::{
    CleanupListing,
    FileIdentity,
    origin_cleanups_folder,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_record::OriginCleanupRecord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_refusal::{
    CleanupRefusal,
    CleanupRefusalCause,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_words::BlockReason;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::LiveRemovalReads;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::spelling_the_numbers_and_the_start_time_a_removal_plan_writes::started_moment::now_with_offset;
use std::cell::OnceCell;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  What the attempts recorded,
///  in the order the public answer's fields carry it.
/// Why:
///  The attempt helpers count and print without depending on the public answer type,
///  so the module that defines the public answer converts these parts once.
#[derive(Default)]
pub(super) struct AnswerParts {
    /// The lines the attempts print on standard error,
    /// in the order they met them.
    pub(super) lines: Vec<String>,
    /// How many records finished.
    pub(super) finished: usize,
    /// How many attempts recorded a block.
    pub(super) blocked: usize,
    /// How many records or entries were refused.
    pub(super) refused: usize,
}

/// What:
///  Attempt every pending record with the pool the caller opens and the command's own clock.
/// Why:
///  A command that opens the pool through the gate needs the same attempt loop without a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = attemptRecordsWithOpen(commonDir, listing, open);
/// ```
pub(super) fn after_opening_with(
    common_dir: &Path,
    listing: &Result<CleanupListing, CleanupRefusal>,
    open: fn() -> Result<LiveRemovalReads, String>,
) -> AnswerParts {
    let live: OnceCell<Result<LiveRemovalReads, String>> = OnceCell::new();
    // Cleanup records require seconds and a numeric offset, like the removal that wrote them.
    let now: String = now_with_offset();
    let attempt: AnAttemptWithOneLivePool<'_> = AnAttemptWithOneLivePool {
        live: &live,
        open,
        now: now.as_str(),
    };
    return attempt_records(common_dir, listing, &attempt);
}

/// What:
///  Attempt every pending record with the attempt value the caller supplies.
/// Why:
///  A control supplies its own pool and clock as a value,
///  and the loop keeps one unreadable entry from hiding its siblings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = attemptRecords(commonDir, listing, attempt);
/// ```
pub(super) fn attempt_records(
    common_dir: &Path,
    listing: &Result<CleanupListing, CleanupRefusal>,
    attempt: &dyn AnAttemptForOneRecord,
) -> AnswerParts {
    let mut answer = AnswerParts::default();
    let listed: &CleanupListing = match listing {
        Ok(entries) => entries,
        Err(refusal) => {
            answer.refused += 1;
            answer.lines.push(line_of_a_refusal(
                "<the folder>",
                refusal,
                origin_cleanups_folder(common_dir).as_path(),
            ));
            return answer;
        }
    };
    for name in &listed.foreign {
        answer.refused += 1;
        let refusal: CleanupRefusal = CleanupRefusal::at(
            CleanupRefusalCause::NotCanonical,
            "name",
            String::from(name),
        );
        let path: PathBuf = origin_cleanups_folder(common_dir).join(name);
        answer
            .lines
            .push(line_of_a_refusal(name, &refusal, path.as_path()));
    }
    for name in &listed.staging {
        answer.refused += 1;
        let path: PathBuf = origin_cleanups_folder(common_dir).join(name);
        answer.lines.push(format!(
                "the origin cleanup folder holds a staging file at {}. A writer may still be using it. This check left it in place.",
                path.display()
            ));
    }
    for (name, listed_identity) in &listed.identities {
        attempt_one(common_dir, name, listed_identity, attempt, &mut answer);
    }
    return answer;
}

/// One way a look attempts a record,
/// as a value a named function or method can read without a closure.
pub(super) trait AnAttemptForOneRecord {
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

/// One record's attempt and the lines it prints.
fn attempt_one(
    common_dir: &Path,
    name: &str,
    listed_identity: &Result<FileIdentity, CleanupRefusal>,
    attempt: &dyn AnAttemptForOneRecord,
    answer: &mut AnswerParts,
) {
    let path: PathBuf = origin_cleanups_folder(common_dir).join(name);
    let (record, identity, file) =
        match acquire_a_listed_cleanup_record(common_dir, name, listed_identity) {
            Ok(ListedRecordRead::Record {
                record,
                identity,
                file,
            }) => (*record, identity, file),
            Ok(ListedRecordRead::Retired | ListedRecordRead::Replaced) => return,
            Err(refusal) => {
                answer.refused += 1;
                answer
                    .lines
                    .push(line_of_a_refusal(name, &refusal, path.as_path()));
                return;
            }
        };
    // Only this origin may change between the pool check and its resulting unlink or rewrite.
    // Reserve the opened inode for that operation. A competing look continues to the next
    // name immediately. Doctor and the preceding Git command never hold this lock.
    match claim_a_cleanup_record(path.as_path(), &file, identity) {
        Ok(true) => {}
        Ok(false) => return,
        Err(refusal) => {
            answer.refused += 1;
            answer.lines.push(line_of_a_refusal(name, &refusal, &path));
            return;
        }
    }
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
            if let Err(refusal) = folder.remove_only(name, identity) {
                let said: String = refusal.words();
                match destroyed.as_deref() {
                    Some(snapshot) => {
                        answer.lines.push(line_of_a_destruction(snapshot));
                        answer.lines.push(line_of_a_record_left_after_destruction(
                            snapshot,
                            path.as_path(),
                            said.as_str(),
                        ));
                    }
                    None => {
                        answer.lines.push(line_of_a_record_left_after_absence(
                            path.as_path(),
                            said.as_str(),
                        ));
                    }
                }
                answer.refused += 1;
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
            let published: bool = match folder.publish_keeping_another(next.as_ref(), identity) {
                Ok(kept) => kept,
                Err(refusal) => {
                    let reason: BlockReason = match next.block {
                        Some(held) => held.reason,
                        None => BlockReason::Refused,
                    };
                    answer
                        .lines
                        .push(line_of_a_block_whose_record_could_not_be_written(
                            next.full_snapshot_name().as_str(),
                            reason,
                            detail.as_str(),
                            path.as_path(),
                            refusal.words().as_str(),
                        ));
                    answer.refused += 1;
                    return;
                }
            };
            if !published {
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
