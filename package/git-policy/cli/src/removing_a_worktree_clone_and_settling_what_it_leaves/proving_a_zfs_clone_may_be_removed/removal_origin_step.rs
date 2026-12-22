//! What:
//!  The origin cleanup step of one removal:
//!  the record published before the first destroy,
//!  and the attempt that destroys the checkout's origin snapshot or records why it cannot.
//! Why:
//!  The project decided the cleanup runs under the account's descendants-only `mount,destroy` on the checkout,
//!  with a separate durable record,
//!  and that the registration is settled whatever the origin does
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Project decisions",
//!  "Origin cleanup authority" and "Git registration when origin cleanup is blocked").
//!  A removal whose record cannot be written destroys nothing,
//!  because that record is what carries the cleanup past the clone
//!  (`doc/planning/cli-git-zfs-origin-cleanup-record-design.md`,
//!  "The removal's one order of writes and removals",
//!  step 6).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const folder = publishTheOriginRecord(input, plan);
//! const done = attemptTheOriginCleanup(input, plan);
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::origin_cleanup_attempt::{
    CleanupAttempt,
    CleanupOutcome,
    attempt_the_cleanup,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_lines::{
    line_of_a_block,
    line_of_a_destruction,
    line_of_an_absent_snapshot_attempt,
    the_reason_changed,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_publication::CleanupFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_acquisition::{
    ListedRecordRead,
    acquire_the_current_cleanup_record,
    claim_a_cleanup_record,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_reading::{
    FileIdentity,
    an_existing_cleanup_record,
    origin_cleanups_folder,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_record::OriginCleanupRecord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_words::BlockReason;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use super::removal_reads::the_second_of_a_pair;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_inputs::RemovalCompletion;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::OriginCleanupDone;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use std::path::PathBuf;

/// What:
///  The origin cleanup record,
///  published once before the removal's first destroy,
///  and kept when a record for the same snapshot already stands with the same identity.
/// Why:
///  The record is what carries the cleanup past the clone,
///  so a removal whose write fails destroys nothing,
///  and a rerun that finds the record keeps it when the identities agree and refuses when they differ.
///
/// # Throws
/// A record that refuses the write,
/// or one that names another identity for the same snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = publishTheOriginRecord(input, plan);
/// ```
pub(crate) fn publish_the_origin_record(
    input: &RemovalCompletion<'_>,
    plan: &DestructionPlan,
) -> Result<CleanupFolder, RemovalStop> {
    let Some(own_name) = plan
        .facts
        .origin_snapshot
        .rsplit_once('@')
        .map(the_second_of_a_pair)
    else {
        return Err(a_refused_record(
            origin_cleanups_folder(input.entry.common_dir)
                .join(plan.facts.origin_snapshot.as_str()),
            format!(
                "the plan's origin snapshot `{}` names no own name, so no file of that record can be named",
                plan.facts.origin_snapshot
            ),
        ));
    };
    let folder: CleanupFolder = match CleanupFolder::open_or_create(input.entry.common_dir) {
        Ok(folder) => folder,
        Err(refusal) => {
            return Err(a_refused_record(
                origin_cleanups_folder(input.entry.common_dir),
                refusal.words(),
            ));
        }
    };
    let wanted: OriginCleanupRecord = OriginCleanupRecord::owed(
        plan.facts.origin_dataset.as_str(),
        plan.facts.origin_dataset_guid,
        own_name,
        plan.facts.origin_snapshot_guid,
        plan.facts.origin_snapshot_createtxg,
        plan.facts.clone_dataset.as_str(),
        plan.facts.clone_guid,
        plan.facts.target.as_path(),
        input.now,
    );
    if the_record_already_stands(input, &folder, own_name, &wanted)? {
        return Ok(folder);
    }
    // Another removal can win the name while we stage our file. Only the
    // same snapshot and clone can carry this removal's debt past its head.
    match folder.publish_when_absent(&wanted) {
        Ok(true) => return Ok(folder),
        Ok(false) => {}
        Err(refusal) => {
            return Err(a_refused_record(
                folder.path().join(own_name),
                refusal.words(),
            ));
        }
    }
    if the_record_already_stands(input, &folder, own_name, &wanted)? {
        return Ok(folder);
    }
    return Err(a_refused_record(
        folder.path().join(own_name),
        String::from(
            "another command published the record and it disappeared before verification. Retry removal",
        ),
    ));
}

/// Reuse a concurrent publication only after checking its full identity.
/// A damaged record or a name taken by a different clone stops this removal before any destroy.
fn the_record_already_stands(
    input: &RemovalCompletion<'_>,
    folder: &CleanupFolder,
    own_name: &str,
    wanted: &OriginCleanupRecord,
) -> Result<bool, RemovalStop> {
    return match an_existing_cleanup_record(input.entry.common_dir, own_name) {
        Ok(Some(standing)) if same_identity(&standing, wanted) => Ok(true),
        Ok(Some(standing)) => Err(a_refused_record(
            folder.path().join(own_name),
            format!(
                "a record already names `{}` with another identity",
                standing.full_snapshot_name()
            ),
        )),
        Ok(None) => Ok(false),
        Err(refusal) => Err(a_refused_record(
            folder.path().join(own_name),
            refusal.words(),
        )),
    };
}

/// What:
///  The stop one record's refused write leaves:
///  the file the record would stand at and the field the reader refused.
/// Why:
///  The stop's sentence promises a path and a person needs the field too,
///  so the path is the record's own file and the field travels in the record's own words,
///  which is how the reader's message already spells a refusal
///  (cause,
///  field and the value it held).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new RemovalStop(`the record at ${path} could not be written (${cause} on \`${field}\`: ${said})`);
/// ```
fn a_refused_record(
    path: PathBuf,
    said: String,
) -> RemovalStop {
    return RemovalStop::TheOriginCleanupCouldNotBeRecorded {
        path,
        said,
    };
}

/// What:
///  The stop one record's refused write leaves where the write is the removal's own attempt,
///  which runs after the clone's own history and its head are destroyed.
/// Why:
///  The attempt runs straight after the head goes,
///  so its sentence may not say what the write before the first destroy says:
///  nothing was destroyed
///  (the alpha.55 read's L1).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new RemovalStop(`the record at ${path} could not be written after the clone went (${said})`);
/// ```
fn a_refused_record_after_the_destroy(
    path: PathBuf,
    said: String,
    lines: Vec<String>,
) -> RemovalStop {
    let stop: RemovalStop = RemovalStop::TheOriginCleanupsRecordCouldNotGoAfterTheDestroy {
        path,
        said,
    };
    if lines.is_empty() {
        return stop;
    }
    return super::a_stops_first_act::the_stop_carrying_the_lines(stop, lines.as_slice());
}

/// The record's own words about what refused,
/// which name the field the reader refused and the value it held there.
/// Whether a standing record names the same objects as the one this run wants.
pub(crate) fn same_identity(
    standing: &OriginCleanupRecord,
    wanted: &OriginCleanupRecord,
) -> bool {
    return standing.origin_dataset == wanted.origin_dataset
        && standing.origin_dataset_guid == wanted.origin_dataset_guid
        && standing.origin_snapshot == wanted.origin_snapshot
        && standing.origin_snapshot_guid == wanted.origin_snapshot_guid
        && standing.origin_snapshot_createtxg == wanted.origin_snapshot_createtxg
        && standing.clone_dataset == wanted.clone_dataset
        && standing.clone_guid == wanted.clone_guid;
}

/// What:
///  The removal's own origin attempt:
///  the record read,
///  the seven steps run,
///  and the record removed on completion or rewritten on a block.
/// Why:
///  The removal attempts its cleanup straight after the head goes,
///  so the ordinary case removes the record before the settle and the registration is settled whatever the origin did.
///
/// # Throws
/// A record that cannot be read or rewritten.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const origin = attemptTheOriginCleanup(input, folder, plan);
/// ```
pub(crate) fn attempt_the_origin_cleanup(
    input: &RemovalCompletion<'_>,
    plan: &DestructionPlan,
) -> Result<OriginCleanupDone, RemovalStop> {
    let Some(own_name) = plan
        .facts
        .origin_snapshot
        .rsplit_once('@')
        .map(the_second_of_a_pair)
    else {
        return Ok(OriginCleanupDone::NoRecord {
            said: String::from("the plan's origin snapshot names no own name"),
        });
    };
    let path: PathBuf = origin_cleanups_folder(input.entry.common_dir).join(own_name);
    let (record, identity, reservation): (OriginCleanupRecord, FileIdentity, std::fs::File) =
        match acquire_the_current_cleanup_record(input.entry.common_dir, own_name) {
            Ok(ListedRecordRead::Record {
                record,
                identity,
                file,
            }) => (*record, identity, file),
            Ok(ListedRecordRead::Retired) => {
                return Ok(OriginCleanupDone::NoRecord {
                    said: String::from(
                        "no record stands, so a finished cleanup is the state the pool is read for",
                    ),
                });
            }
            Ok(ListedRecordRead::Replaced) => {
                return Ok(OriginCleanupDone::NoRecord {
                    said: String::from(
                        "the origin cleanup record changed while this removal reached it, so this removal left it for the next command",
                    ),
                });
            }
            Err(refusal) => {
                return Ok(OriginCleanupDone::Unreadable {
                    path: path.clone(),
                    said: refusal.said,
                });
            }
        };
    match claim_a_cleanup_record(path.as_path(), &reservation, identity) {
        Ok(true) => {}
        Ok(false) => {
            return Ok(OriginCleanupDone::NoRecord {
                said: String::from(
                    "another cleanup holds or changed the origin cleanup record, so this removal left it for the next command",
                ),
            });
        }
        Err(refusal) => {
            return Ok(OriginCleanupDone::Unreadable {
                path,
                said: refusal.said,
            });
        }
    }
    let folder: CleanupFolder = match CleanupFolder::open_or_create(input.entry.common_dir) {
        Ok(folder) => folder,
        Err(refusal) => {
            return Err(a_refused_record_after_the_destroy(
                origin_cleanups_folder(input.entry.common_dir),
                refusal.words(),
                Vec::new(),
            ));
        }
    };
    let outcome: CleanupOutcome = attempt_the_cleanup(&CleanupAttempt {
        record: &record,
        reads: input.reads,
        device: input.snapshots,
        attempted_at: input.now,
    });
    return match outcome {
        CleanupOutcome::Finished {
            destroyed,
        } => {
            match folder.remove_only(own_name, identity) {
                Ok(_left_as_stood) => {}
                Err(refusal) => {
                    let lines: Vec<String> = match destroyed.as_deref() {
                        Some(snapshot) => vec![line_of_a_destruction(snapshot)],
                        None => vec![line_of_an_absent_snapshot_attempt()],
                    };
                    return Err(a_refused_record_after_the_destroy(
                        folder.path().join(own_name),
                        refusal.words(),
                        lines,
                    ));
                }
            }
            let line: Option<String> = destroyed
                .as_ref()
                .map(String::as_str)
                .map(line_of_a_destruction);
            Ok(OriginCleanupDone::Finished {
                snapshot: destroyed,
                line,
                record_failure: None,
            })
        }
        CleanupOutcome::Blocked {
            record: next,
            detail,
        } => {
            let published: bool = match folder.publish_keeping_another(next.as_ref(), identity) {
                Ok(published) => published,
                Err(refusal) => {
                    let blocked_line: String = line_of_a_block(
                        next.as_ref(),
                        folder.path().join(own_name).as_path(),
                        detail.as_str(),
                    );
                    return Err(a_refused_record_after_the_destroy(
                        folder.path().join(own_name),
                        refusal.words(),
                        vec![blocked_line],
                    ));
                }
            };
            let reason: BlockReason = match next.block {
                Some(held) => held.reason,
                None => BlockReason::Unproved,
            };
            let line: Option<String> = if published && the_reason_changed(Some(&record), &next) {
                Some(line_of_a_block(
                    &next,
                    folder.path().join(own_name).as_path(),
                    detail.as_str(),
                ))
            } else {
                None
            };
            Ok(OriginCleanupDone::Blocked {
                snapshot: next.full_snapshot_name(),
                reason,
                detail,
                line,
                record_failure: None,
            })
        }
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "removal_origin_step_tests.rs"]
mod tests;
