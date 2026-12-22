//! What:
//!  The report one finished removal prints:
//!  what it destroyed,
//!  what the checkout kept,
//!  what the origin cleanup did,
//!  what the settle removed,
//!  and what could not be finished.
//! Why:
//!  The design requires the removal to print what disappeared and what remains and to keep per-name results,
//!  because the printed report is the only trace of a destruction that outlives the removal beyond its records
//!  (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
//!  "Which resume path a removal takes";
//!  `doc/decision/cli-git-zfs-clone-worktree-records-seven-answers.md`,
//!  "What trace of a destruction outlives the removal").
//!  The report is built from the plan's own lines and the cleanup's own record,
//!  so it cannot claim a snapshot the plan does not record,
//!  and it names the losses a person cannot undo.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! console.log(done.lines().join('\n'));
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_lines::{
    line_of_a_block_whose_record_could_not_be_written,
    line_of_a_destruction,
    line_of_a_record_left_after_absence,
    line_of_a_record_left_after_destruction,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_words::BlockReason;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::{
    HeadWord,
    SnapshotOutcome,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_records_end::RecordsGone;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_settle::SettleAnswer;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_slot_claim::ClaimEnd;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_outcome::BatchOutcome;
use std::path::PathBuf;

/// What:
///  What the removal's own origin attempt did:
///  finished the cleanup,
///  left it blocked,
///  or found the record in a state it must report rather than act on.
/// Why:
///  The settle never waits for the origin,
///  so a person has to read what was left and where the record stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OriginCleanupDone = { kind: 'finished'; snapshot?; line? } | { kind: 'blocked'; ... } | ...;
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OriginCleanupDone {
    /// The record was gone before this run reached it.
    NoRecord {
        /// Why no record was found,
        /// in the run's own words.
        said: String,
    },
    /// The record could not be read,
    /// so nothing was destroyed on its word.
    Unreadable {
        /// The record's file.
        path: PathBuf,
        /// What the read answered.
        said: String,
    },
    /// The recorded snapshot is gone,
    /// and the record went or its removal was refused after that outcome.
    Finished {
        /// The snapshot this run destroyed,
        /// or nothing when it was already gone.
        snapshot: Option<String>,
        /// The line the project decided prints when a snapshot is destroyed.
        line: Option<String>,
        /// The record's path and the refusal words when removing it failed,
        /// or nothing when the record went.
        record_failure: Option<Box<(PathBuf, String)>>,
    },
    /// The record stands blocked with its reason,
    /// or its updated record could not be written after that attempt.
    Blocked {
        /// The snapshot the record names.
        snapshot: String,
        /// Why it is blocked.
        reason: BlockReason,
        /// The detail a person acts on.
        detail: String,
        /// The line the record printed,
        /// or nothing while its reason did not change.
        line: Option<String>,
        /// The record's path and the failure words when writing the updated record failed,
        /// or nothing when the record was updated.
        record_failure: Option<Box<(PathBuf, String)>>,
    },
    /// The forced removal of a clone the pool did not prove:
    /// the one snapshot that clone's `origin` property named,
    /// and what this run did with it.
    ///
    /// Why:
    ///  This run has no record to carry a cleanup past the clone,
    ///  because the record is the add's own word about a snapshot it made,
    ///  so the snapshot's fate is the line a person reads and nothing is tried again.
    UnprovedClonesOrigin {
        /// The snapshot the destroyed clone was made from.
        snapshot: String,
        /// Why it is still on the checkout,
        /// or nothing when this run left none behind.
        stood: Option<BlockReason>,
        /// The line a person reads about it.
        line: String,
    },
}

/// What:
///  The lines for an origin cleanup outcome whose record update failed,
///  in the order a person reads them.
/// Why:
///  A finished destruction and a blocked attempt keep their true outcome
///  while the record failure is reported separately,
///  and every other outcome has no such lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = theRecordFailureLines(origin);
/// ```
pub(crate) fn the_record_failure_lines(origin: &OriginCleanupDone) -> Vec<String> {
    return match origin {
        OriginCleanupDone::Finished {
            snapshot: Some(snapshot),
            line,
            record_failure: Some(failure),
        } => {
            let destruction: String = match line {
                Some(stored) => stored.clone(),
                None => line_of_a_destruction(snapshot.as_str()),
            };
            vec![
                destruction,
                line_of_a_record_left_after_destruction(
                    snapshot.as_str(),
                    failure.0.as_path(),
                    failure.1.as_str(),
                ),
            ]
        }
        OriginCleanupDone::Finished {
            snapshot: None,
            record_failure: Some(failure),
            ..
        } => vec![line_of_a_record_left_after_absence(
            failure.0.as_path(),
            failure.1.as_str(),
        )],
        OriginCleanupDone::Blocked {
            snapshot,
            reason,
            detail,
            record_failure: Some(failure),
            ..
        } => vec![line_of_a_block_whose_record_could_not_be_written(
            snapshot.as_str(),
            *reason,
            detail.as_str(),
            failure.0.as_path(),
            failure.1.as_str(),
        )],
        _ => Vec::new(),
    };
}

/// What:
///  One finished removal,
///  as the value its report is built from.
/// Why:
///  The names destroyed and the names remaining travel together with the plan's own path,
///  so a report cannot be printed without saying where the witness stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Done = { slot; dataset; destroyed; bookmarks; remaining; head; holderReadsUnfinished; origin; settle; records; planPath; requests };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TheRemovalDone {
    /// The slot the removal removed.
    pub slot: String,
    /// The clone dataset that is gone.
    pub dataset: String,
    /// Every snapshot the plan records as destroyed,
    /// in the plan's order.
    pub destroyed: Vec<String>,
    /// Every bookmark that went with the head.
    pub bookmarks: Vec<String>,
    /// Every name the plan does not record as destroyed,
    /// which is empty on a finished removal.
    pub remaining: Vec<String>,
    /// The head's final word.
    pub head: HeadWord,
    /// Largest incomplete read count in any one of the caller's scans before deletion.
    pub holder_reads_unfinished: usize,
    /// What the origin attempt did.
    pub origin: OriginCleanupDone,
    /// What the settle did.
    pub settle: SettleAnswer,
    /// What the removal's own records were.
    pub records: RecordsGone,
    /// What the slot's per-slot claim did at the order's last step.
    pub claim: ClaimEnd,
    /// The plan's file,
    /// which a finished removal removed.
    pub plan_path: PathBuf,
    /// What this run did only because of a force,
    /// with the line a person reads about each act.
    pub forced: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_forced_acts::ForcedActs,
    /// Every snapshot request this run sent,
    /// with the kernel's per-name answers.
    pub requests: Vec<BatchOutcome>,
}

impl TheRemovalDone {
    /// What:
    ///  The lines a person reads.
    /// Why:
    ///  The first line says what is gone for good,
    ///  the middle lines say what the clone's history was,
    ///  and the last lines name what a person still has to act on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const lines = done.lines();
    /// ```
    pub fn lines(&self) -> Vec<String> {
        let mut lines: Vec<String> = Vec::new();
        lines.push(if self.head == HeadWord::Owed {
            format!(
                "the ZFS worktree clone at `{}` (dataset `{}`) is removed from its slot and its Git entry, and its destruction is owed.",
                self.slot,
                self.dataset
            )
        } else {
            format!(
                "the ZFS worktree clone at `{}` (dataset `{}`) is destroyed, with {} of the snapshot(s) this removal recorded.",
                self.slot,
                self.dataset,
                self.destroyed.len()
            )
        });
        for name in &self.destroyed {
            lines.push(format!("  destroyed snapshot {name}"));
        }
        for name in &self.remaining {
            lines.push(format!("  NOT destroyed snapshot {name}"));
        }
        if !self.bookmarks.is_empty() {
            lines.push(format!(
                "  {} bookmark(s) went with the clone's head and cannot be restored: {}",
                self.bookmarks.len(),
                self.bookmarks.join(", ")
            ));
        }
        lines.push(match self.head {
            HeadWord::Gone => {
                String::from("  the clone's head destroy answered and its absence is proved.")
            }
            HeadWord::Refused => {
                String::from("  the clone's head destroy was refused, so the clone still stands.")
            }
            HeadWord::Unknown => {
                String::from("  the clone's head destroy's outcome cannot be attributed.")
            }
            HeadWord::Requested | HeadWord::Present => {
                String::from("  no head destroy was proved for this clone.")
            }
            HeadWord::Owed => String::from(
                "  the clone's destruction is owed until no process holds a copy of its mount.",
            ),
        });
        if self.holder_reads_unfinished > 0 {
            lines.push(format!(
                "  The highest number of incomplete namespace reads in a single scan by the Git command was {}. \
                 The root service checked for mounts separately before unmounting. \
                 An incomplete read alone does not stop removal, but a scan can miss a mount.",
                self.holder_reads_unfinished
            ));
        }
        for line in &self.settle.lines {
            lines.push(format!("  {line}"));
        }
        lines.push(format!(
            "  the Git registration and the slot's pointer {} removed, the leftover underlay folder {} removed, and the managed lock {} released.",
            if self.settle.removed_the_registration { "were" } else { "were not" },
            if self.settle.removed_the_underlay { "was" } else { "was not" },
            if self.settle.released_the_lock { "was" } else { "was not" }
        ));
        let origin_failure_lines: Vec<String> = the_record_failure_lines(&self.origin);
        if origin_failure_lines.is_empty() {
            lines.push(match &self.origin {
                OriginCleanupDone::Finished { line: Some(line), .. } => format!("  {line}"),
                OriginCleanupDone::Finished { line: None, .. } => String::from("  the origin cleanup's record is gone, and the snapshot it named was already absent."),
                OriginCleanupDone::Blocked { snapshot, reason, detail, line, .. } => match line {
                    Some(text) => format!("  {text}"),
                    None => format!("  the origin cleanup of `{snapshot}` is {} ({detail}) and its reason did not change this run.", reason.clause()),
                },
                OriginCleanupDone::UnprovedClonesOrigin { line, .. } => format!("  {line}"),
                OriginCleanupDone::NoRecord { said } if self.head == HeadWord::Owed => format!("  {said}."),
                OriginCleanupDone::NoRecord { said } => format!("  no origin cleanup record was attempted ({said})."),
                OriginCleanupDone::Unreadable { path, said } => format!("  the origin cleanup record at {} could not be read ({said}), so nothing was destroyed on its word.", path.display()),
            });
        } else {
            for line in origin_failure_lines {
                lines.push(format!("  {line}"));
            }
        }
        for line in &self.forced.lines {
            lines.push(format!("  {line}"));
        }
        if self.records.plan_removed {
            lines.push(String::from("  The removal's plan, binding and inventories are gone. The worktree name can be used again for a ZFS clone after an unmount root served ends its slot record when the live folder was the recorded one. A record whose folder is gone without such an unmount, including one an earlier release left, or one kept because the live folder was not the recorded one, keeps the slot off the clone route: choose a new name for a ZFS clone or use ordinary Git. A removal killed between the unmount and the end of the record leaves that one name on an ordinary checkout until a later removal that root serves ends the record; a removal run again after such a kill answers from the finished staged unmount, destroys the clone and ends no record."));
        } else if self.head == HeadWord::Owed {
            lines.push(format!(
                "  the removal's plan stays at {} as the record of the destruction that is owed, and a later command or the commit service destroys the clone once its last mount copy is gone; the worktree name is free at once.",
                self.plan_path.display()
            ));
        } else {
            lines.push(format!(
                "  the removal's plan still stands at {}; nothing was destroyed twice.",
                self.plan_path.display()
            ));
        }
        lines.push(match &self.claim {
            ClaimEnd::Released => format!("  the slot's per-slot claim is released, so nothing of this removal keeps another command off `{}`.", self.slot),
            ClaimEnd::RefusedToRelease { said } => format!(
                "  {said}, so another command on `{}` is refused until this process ends, when the claim stops counting as alive and the next command takes the next generation.",
                self.slot
            ),
            ClaimEnd::Held => format!("  the removal still holds the slot's per-slot claim: `{}` is not free until its last step runs.", self.slot),
        });
        let mut refused: usize = 0;
        for outcome in self.requests.iter() {
            for submitted in outcome.names() {
                if submitted.outcome
                    != crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_name_outcome::NameOutcome::Destroyed
                {
                    refused += 1;
                }
            }
        }
        if refused > 0 {
            lines.push(format!("  {refused} snapshot name(s) of this run's requests were not destroyed; the plan records each answer."));
        }
        return lines;
    }

    /// The lines as one block a caller prints as it stands.
    pub fn text(&self) -> String {
        return self.lines().join("\n");
    }

    /// Whether every name the plan recorded is proved destroyed.
    pub fn is_finished(&self) -> bool {
        return self.head == HeadWord::Gone
            && self.remaining.is_empty()
            && self
                .destroyed
                .iter()
                .map(String::as_str)
                .all(the_destroyed_name_is_not_empty);
    }

    /// What:
    ///  Whether this report names something a person still has to do.
    /// Why:
    ///  A removal that finished with something left says so in the lines above,
    ///  and a removal handed on to a new program prints none of them,
    ///  so this answer is what the record of that hand-over carries to the commands a
    ///  person runs later (`the_record_of_a_handed_on_removal.rs`).
    ///  The answer is read from the report's own fields and changes no printed line,
    ///  and every field below has a line above that a person acts on.
    ///
    ///  What counts,
    ///  each with the line above that says why:
    ///
    ///  - `remaining` holds a snapshot the plan recorded that this run left standing,
    ///    and a person must destroy it or knowingly keep it.
    ///  - `head` is not `Gone` because the clone's own head destroy was refused or
    ///    cannot be attributed or was never proved,
    ///    so the clone may still stand.
    ///  - `settle.removed_the_registration` is false while Git still holds the
    ///    registration of a worktree that is gone,
    ///    which a person prunes.
    ///  - `settle.removed_the_underlay` is false.
    ///    The leftover underlay folder is there.
    ///  - `settle.released_the_lock` is false while the managed lock is still held,
    ///    so a commit of the main checkout waits on it.
    ///  - `origin` is `Blocked`,
    ///    so the origin cleanup's record stands blocked with its reason.
    ///  - `origin` is `Finished` with a record failure,
    ///    so its cleanup record remains for a later command.
    ///  - `origin` is `Unreadable`,
    ///    so the record could not be read,
    ///    nothing was destroyed on its word,
    ///    and the snapshot's fate is unproved.
    ///  - `origin` is `UnprovedClonesOrigin` whose snapshot `stood`,
    ///    so a clone the pool did not prove left the one snapshot it named behind on the checkout.
    ///  - `records.plan_removed` is false while the plan still stands,
    ///    so the slot is not free and a removal resumes it.
    ///  - `claim` is not `Released`,
    ///    so the slot's per-slot claim was not released.
    ///  - one request name's outcome is not `Destroyed`,
    ///    so a snapshot name this run asked for still stands.
    ///
    ///  What does not count,
    ///  each with the reason:
    ///
    ///  - `bookmarks` went with the clone's head and cannot be restored,
    ///    which is a loss a person reads rather than a task.
    ///  - `holder_reads_unfinished` is the destroy-anyway residual.
    ///    The owner's answer of 2026-12-01 accepts it,
    ///    and the report's own line says so.
    ///  - `forced.lines` is a record of what force did.
    ///  - `settle.lines` says what the three flags above decide a person must do.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const left = done.namesSomethingAPersonHasToDo();
    /// ```
    pub fn names_something_a_person_has_to_do(&self) -> bool {
        if self.head == HeadWord::Owed {
            return false;
        }
        if !self.remaining.is_empty() || self.head != HeadWord::Gone {
            return true;
        }
        if !self.settle.removed_the_registration
            || !self.settle.removed_the_underlay
            || !self.settle.released_the_lock
        {
            return true;
        }
        let the_origin_left_something: bool = match &self.origin {
            OriginCleanupDone::NoRecord {
                ..
            } => false,
            OriginCleanupDone::Finished {
                record_failure,
                ..
            } => record_failure.is_some(),
            OriginCleanupDone::Unreadable {
                ..
            }
            | OriginCleanupDone::Blocked {
                ..
            } => true,
            OriginCleanupDone::UnprovedClonesOrigin {
                stood,
                ..
            } => stood.is_some(),
        };
        if the_origin_left_something || !self.records.plan_removed {
            return true;
        }
        if self.claim != ClaimEnd::Released {
            return true;
        }
        for outcome in self.requests.iter() {
            for submitted in outcome.names() {
                if submitted.outcome
                    != crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_name_outcome::NameOutcome::Destroyed
                {
                    return true;
                }
            }
        }
        return false;
    }
}

fn the_destroyed_name_is_not_empty(name: &str) -> bool {
    return !name.is_empty();
}

/// The word one snapshot outcome prints,
/// which the report reuses rather than inventing a second vocabulary.
pub fn the_outcome_word(outcome: SnapshotOutcome) -> &'static str {
    return outcome.word();
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "removal_report_tests.rs"]
mod tests;
