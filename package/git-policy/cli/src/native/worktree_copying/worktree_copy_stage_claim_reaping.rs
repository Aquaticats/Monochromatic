//! What:
//!  The judging of stage claims and their temporaries,
//! and the removal of the stages that interrupted copies left behind.
//! Why:
//!  A claim is the record that a stage may exist.
//! A claim whose owner is dead and whose stage no journal adopted is reaped,
//! and a stage some other command of this wrapper is filling is never reaped at all,
//! whoever the claim's owner line names:
//! the marker of the one command copying into that destination says so,
//! and a marker whose command died holds nothing.
//! A
//!  stage a copy left is a private directory this wrapper made,
//! while a stage an add left is removed only when the record of
//!  the object its creation made proves that object still stands there and holds nothing the record cannot account for
//!  (`worktree_copy_stage_made_object.rs`,
//! `worktree_copy_stage_entries_the_record_accounts_for.rs`),
//! or,
//! when that record is absent because a plain copy fills the stage,
//! when the record of the process that made the stage proves that process gone
//! (`worktree_copy_stage_maker_standing.rs`).
//! Every arm that removes looks at what stands at the name first:
//! a link,
//! a folder of another account and a path that is not its own canonical path are kept and named.
//! A stage a record does
//!  not prove is reported and never removed,
//! and the claim stays so that the next command reports it again;
//! a stage that cannot be removed is kept and named too,
//! and the pass goes on.
//! What an interrupted `git worktree add` settles to lives beside this file,
//! and is named here so one import path reaches both.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const verdicts = await judgeStageOwners(commonDir);
//! const notices = await reapJudgedStages(commonDir, verdicts);
//! ```

use crate::worktree_copy_error::{
    WorktreeCopyError,
    raw_failure,
    raw_failure_of,
};
use crate::worktree_copy_journal::{
    Role,
    assert_private_path,
    journal_root,
    read_pending_journals,
    temporary_writer_token,
};
use crate::worktree_copy_journal_encoding_and_validation::TEMPORARY_SUFFIX;
use crate::worktree_copy_journal_removal::{
    remove_file_if_present,
    remove_stage,
};
use crate::worktree_copy_owed_taking::{
    Filling,
    the_command_filling_the_stage,
};
use crate::worktree_copy_owner::token_owner_is_dead;
use crate::worktree_copy_recovery_destinations::RecoveryDestinations;
use crate::worktree_copy_selection::js_order;
use crate::worktree_copy_stage_claim::{
    COMPLETE_SUFFIX,
    DESTINATION_SUFFIX,
    claim_names,
};
use crate::worktree_copy_stage_claim_owed_copy_elsewhere::copy_owed_to_another_worktree;
use crate::worktree_copy_stage_made_object::remove_made;
use crate::worktree_copy_stage_maker_record::remove_maker;
use crate::worktree_copy_stage_maker_standing::{
    MakerStanding,
    maker_standing,
};
use crate::worktree_copy_stage_reaping_proof_and_words::{
    Provenance,
    kept_stage_a_live_command_is_filling_words,
    kept_stage_of_a_live_maker_words,
    kept_stage_of_an_unjudged_filling_command_words,
    kept_stage_of_an_unjudged_maker_words,
    kept_stage_that_could_not_be_removed_words,
    kept_stage_whose_name_is_not_its_own_words,
    kept_stage_words,
    provenance_of,
    removed_copy_stage_words,
    removed_stage_of_a_gone_maker_words,
    removed_stage_words,
    still_there,
};
// The sweeps that remove files rather than stages live beside this file, so this one stays under the line limit.
pub use crate::worktree_copy_stage_claim_swept_files::remove_dead_temporaries;
pub(crate) use crate::worktree_copy_stage_claim_swept_files::remove_records_nothing_claims;
use std::path::{
    Path,
    PathBuf,
};

/// What an interrupted `git worktree add` settles to,
/// the proof its checkout is whole or gone,
/// and the names of the files that proof reads:
/// re-exported so a reader of the claims and a control of them reach them here.
/// The settlement lives in a file of its own (`worktree_copy_interrupted_add_settlement.rs`),
/// which is where this
///  branch's proof of the destination's pointer now is too.
pub use crate::worktree_copy_interrupted_add_settlement::*;

/// Which claim owners were found dead,
/// decided before anything is removed:
/// the type lives in a file of its own (`worktree_copy_stage_claim_owner_verdicts.rs`),
/// and this file names it from there.
use crate::worktree_copy_stage_claim_owner_verdicts::StageVerdicts;

/// The readers of one claim file,
/// which live beside the words a claim holds (`worktree_copy_stage_claim_record.rs`),
/// re-exported so a caller of the sweeps reaches them here.
pub use crate::worktree_copy_stage_claim_record::{
    claim_file_reading,
    read_claim,
};

/// The suffix of the file one write is made in before its own temporary takes its name:
/// a write cut off inside it leaves this rather than a temporary the sweep already knows.
pub(crate) const SCRATCH_SUFFIX: &str = ".partial";

/// What:
///  The writer's owner token in the name of the file one write was making,
/// or nothing for a name of another shape.
/// Why:
///   A write makes `<temporary>.<random>.partial` first,
/// so the temporary's own name,
/// with the writer in it,
/// is what the sweep judges before removing it;
/// a name of another shape names no writer and counts as a dead one's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const token = scratchWriterToken(name); // stem before the last dot, parsed as a temporary name
/// ```
fn scratch_writer_token(name: &str) -> Option<String> {
    let stem: &str = name.strip_suffix(SCRATCH_SUFFIX)?;
    let (temporary, _unique) = stem.rsplit_once('.')?;
    return temporary_writer_token(temporary).map(str::to_string);
}

/// What:
///  Order two listed temporaries by name the way JavaScript's default sort does.
/// Why:
///   Which temporary is judged first,
/// and so which refusal is reported first,
/// must not depend on the directory's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// temporaries.sort(([left], [right]) => compareJs(left, right))
/// ```
fn by_temporary_name(
    left: &(String, PathBuf),
    right: &(String, PathBuf),
) -> std::cmp::Ordering {
    return js_order(&left.0, &right.0);
}

/// What:
///  Judges the owner of every stage claim and every temporary in the journal root,
/// and changes nothing.
/// Why:
///   A command that refuses an item of another namespace older than the patience must refuse before it changes anything,
/// so every
///  owner is judged first,
/// once (sol-1 round 3,
/// P1 C),
/// and the sweep acts on the verdicts without judging again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const verdicts = await judgeStageOwners(commonDir); // throws on an expired foreign item, before any removal
/// ```
pub fn judge_stage_owners(common_dir: &Path) -> Result<StageVerdicts, WorktreeCopyError> {
    let root: PathBuf = journal_root(common_dir);
    let mut verdicts: StageVerdicts = StageVerdicts::default();
    for name in claim_names(root.as_path())? {
        let claim: PathBuf = root.join(name.as_str());
        let Some((_container, owner)) = read_claim(claim.as_path())? else {
            continue;
        };
        // A live owner's claim is its running add or copy; a claim whose owner cannot be judged is kept, too.
        if token_owner_is_dead(owner.as_deref(), claim.as_path())? {
            verdicts.record_dead_claim(name.as_str());
        }
    }
    // `match` treats an absent root as having nothing to remove.
    let listing = match std::fs::read_dir(root.as_path()) {
        Ok(listing) => listing,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(verdicts),
        Err(error) => return Err(raw_failure(&error)),
    };
    // In name order, so which temporary is judged first (and which refusal is reported first) does not depend on the directory's order.
    let mut temporaries: Vec<(String, PathBuf)> = Vec::new();
    for listed in listing {
        let entry: std::fs::DirEntry = listed.map_err(raw_failure_of)?;
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(TEMPORARY_SUFFIX) || name.ends_with(SCRATCH_SUFFIX) {
            temporaries.push((name, entry.path()));
        }
    }
    temporaries.sort_by(by_temporary_name);
    for (name, path) in temporaries {
        // The name is `<item>.<writer>.<unique>.tmp`; a name of another shape has no writer and counts as a dead one's.
        let writer: Option<String> = match scratch_writer_token(name.as_str()) {
            Some(token) => Some(token),
            None => temporary_writer_token(name.as_str()).map(str::to_string),
        };
        if token_owner_is_dead(writer.as_deref(), path.as_path())? {
            verdicts.record_dead_temporary(name.as_str());
        }
    }
    return Ok(verdicts);
}

/// What:
///  Whether a pending journal names the stage `container` now.
/// Why:
///   A journal written after this pass began adopts the stage,
/// and a set read once before the loop would leave that stage to the removal this pass had already planned;
/// so the answer is read at the claim it decides,
/// and a stage a journal names is never removed here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const journaled = (await readPendingJournals(commonDir)).some((pending) => pending.journal.stageContainer === container);
/// ```
fn a_journal_names(
    common_dir: &Path,
    container: &Path,
) -> Result<bool, WorktreeCopyError> {
    for pending in read_pending_journals(common_dir)? {
        if pending.journal.stage_container == container {
            return Ok(true);
        }
    }
    return Ok(false);
}

/// What:
///  Accepts a finished action,
/// or one that found its directory absent,
/// and reports every other failure.
/// Why:
///   A root that was never created holds nothing to make durable,
/// while any other refusal means the durable state is
///  unknown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { await action(); } catch (e) { if (e.code !== 'ENOENT') throw e; }
/// ```
pub fn absent_is_fine(outcome: std::io::Result<()>) -> Result<(), WorktreeCopyError> {
    // `match` on the failure kind: only absence is accepted.
    match outcome {
        Ok(()) => return Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(raw_failure(&error)),
    }
}

/// What:
///  Removes every stage container that a dead owner's claim names and no journal does,
/// then those claims,
/// and says what it
///  removed.
/// Why:
///   A claim whose owner still runs belongs to an add or a copy between claiming and journaling,
/// so it is left whole;
///  a claimed container no journal names,
/// whose owner is dead,
/// was abandoned by a process that died.
/// A stage a copy left is removed whenever it is a private directory;
/// a stage an add left is removed only when the
///  record of the object its creation made proves that object stands there and holds nothing the record cannot account
///  for (`worktree_copy_stage_made_object.rs`),
/// and is otherwise reported and kept,
/// so nothing a person added there
///  after the kill is lost and the claim goes on naming the folder.
/// The removals are published and not flushed:
/// what they settle is the wrapper's own bookkeeping of a command that died,
/// its absence costs a repeated notice and never a byte of a person's,
/// and native Git flushes nothing for the worktree add they serve,
/// while a flush of the journal root is a commit of the whole btrfs filesystem on the
///  path of every command of the repository
/// (`SPEC.md`,
/// "Local durability follows what the remote already holds").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notices = await reapAbandonedStages(commonDir);
/// ```
pub fn reap_abandoned_stages(common_dir: &Path) -> Result<Vec<String>, WorktreeCopyError> {
    return reap_judged_stages(
        common_dir,
        &judge_stage_owners(common_dir)?,
        &RecoveryDestinations::EveryDestination,
    );
}

/// `reap_abandoned_stages` on verdicts that were made before the command changed anything;
/// a claim or a temporary that the verdicts
///  do not name as dead is left whole.
pub fn reap_judged_stages(
    common_dir: &Path,
    verdicts: &StageVerdicts,
    destinations: &RecoveryDestinations<'_>,
) -> Result<Vec<String>, WorktreeCopyError> {
    let root: PathBuf = journal_root(common_dir);
    let names: Vec<String> = claim_names(root.as_path())?;
    let mut notices: Vec<String> = Vec::new();
    if !names.is_empty() {
        for name in names {
            let claim: PathBuf = root.join(name.as_str());
            let Some((container, _owner)) = read_claim(claim.as_path())? else {
                continue;
            };
            // A live owner's claim is its running add or copy; a claim whose owner cannot be judged is kept, too.
            if !verdicts.names_dead_claim(name.as_str()) {
                continue;
            }
            // A command finishing an interrupted add's owed copy stages under the dead add's own claim, so the claim's
            // owner says nothing about who is writing there. Its own marker does, and a marker of a live command keeps the
            // stage whoever the claim names; the marker carries its holder, so one whose command died holds nothing.
            match the_command_filling_the_stage(root.as_path(), claim.as_path())? {
                Some(Filling::Running {
                    pid,
                }) => {
                    notices.push(kept_stage_a_live_command_is_filling_words(
                        container.as_path(),
                        pid,
                    ));
                    continue;
                }
                Some(Filling::Unjudged {
                    reason,
                }) => {
                    notices.push(kept_stage_of_an_unjudged_filling_command_words(
                        container.as_path(),
                        reason.as_str(),
                    ));
                    continue;
                }
                None => {}
            }
            let present: bool = still_there(container.as_path())?;
            let record: PathBuf = claim.with_extension(&DESTINATION_SUFFIX[1..]);
            // A record that cannot be looked up counts as one: when in doubt the stage is kept.
            let of_an_add: bool = !matches!(std::fs::symlink_metadata(record.as_path()), Err(ref error) if error.kind() == std::io::ErrorKind::NotFound);
            let mut stage_stays: bool = false;
            // The exchange a kill interrupted left the directory Git made at the stage name, which the proof below
            // cannot account for; settling it is one empty folder and a few identity checks, never a copy, so every
            // command may do it wherever it runs. A stage name that is already clear is settled here too.
            if of_an_add
                && !a_journal_names(common_dir, container.as_path())?
                && crate::worktree_copy_swapped_add_settlement::settle_before_the_stage_proof(
                    claim.as_path(),
                    container.as_path(),
                    &mut notices,
                )?
            {
                continue;
            }
            if present && !a_journal_names(common_dir, container.as_path())? {
                if of_an_add {
                    // Both proofs, or nothing is removed: the record of the object the creation made names the object
                    // standing there, and that object holds nothing the record cannot account for.
                    match provenance_of(claim.as_path(), container.as_path())? {
                        Provenance::Proved => match remove_stage(container.as_path()) {
                            Ok(()) => {
                                notices.push(removed_stage_words(container.as_path()));
                            }
                            Err(error) => {
                                notices.push(kept_stage_that_could_not_be_removed_words(
                                    container.as_path(),
                                    error.0.as_str(),
                                ));
                                stage_stays = true;
                            }
                        },
                        Provenance::Gone => {}
                        Provenance::Unproved(reason) => {
                            notices.push(kept_stage_words(container.as_path(), reason.as_str()));
                            stage_stays = true;
                        }
                        // A stage a plain copy fills has no record of the object its creation made at all, so what decides
                        // that folder is the other record the claim carries: the process that made it. Only a stage whose
                        // maker is proved gone is removed; a maker that runs, and one nothing can compare, keeps it.
                        Provenance::Unrecorded => match maker_standing(claim.as_path())? {
                            MakerStanding::Gone {
                                pid,
                                why,
                            } => {
                                // The name is the wrapper's own private folder or nothing there is removed: a link, a
                                // folder of another account, or a path that is not its own canonical path is kept and the
                                // person reads what stands there.
                                match assert_private_path(container.as_path(), Role::PrivateStage) {
                                    Ok(()) => {}
                                    // Another command removed it in between, so there is nothing to answer for.
                                    Err(_gone) if !still_there(container.as_path())? => {}
                                    Err(error) => {
                                        notices.push(kept_stage_whose_name_is_not_its_own_words(
                                            container.as_path(),
                                            error.0.as_str(),
                                        ));
                                        // The claim stays, because it is what names the folder the next command reports.
                                        continue;
                                    }
                                }
                                // A folder the filesystem refuses to give up is kept and named, as the release before
                                // this one kept it, rather than ending the command at the first such stage.
                                match remove_stage(container.as_path()) {
                                    Ok(()) => {
                                        notices.push(removed_stage_of_a_gone_maker_words(
                                            container.as_path(),
                                            pid,
                                            why.as_str(),
                                        ));
                                    }
                                    Err(error) => {
                                        notices.push(kept_stage_that_could_not_be_removed_words(
                                            container.as_path(),
                                            error.0.as_str(),
                                        ));
                                        stage_stays = true;
                                    }
                                }
                            }
                            MakerStanding::Running {
                                pid,
                            } => {
                                notices.push(kept_stage_of_a_live_maker_words(
                                    container.as_path(),
                                    pid,
                                ));
                                stage_stays = true;
                            }
                            MakerStanding::Unjudged {
                                pid,
                                reason,
                            } => {
                                notices.push(kept_stage_of_an_unjudged_maker_words(
                                    container.as_path(),
                                    pid,
                                    reason.as_str(),
                                ));
                                stage_stays = true;
                            }
                        },
                    }
                } else {
                    // A copy's stage is a private directory this wrapper made; one another command removed in between is
                    // nobody's failure.
                    match assert_private_path(container.as_path(), Role::PrivateStage) {
                        Ok(()) => match remove_stage(container.as_path()) {
                            Ok(()) => {
                                notices.push(removed_copy_stage_words(container.as_path()));
                            }
                            Err(error) => {
                                notices.push(kept_stage_that_could_not_be_removed_words(
                                    container.as_path(),
                                    error.0.as_str(),
                                ));
                                stage_stays = true;
                            }
                        },
                        Err(_) if !still_there(container.as_path())? => {}
                        Err(error) => return Err(error),
                    }
                }
            }
            // A claim that still owes a copy into another worktree is that worktree's own work: the first command run
            // there makes the copy, and the pending check has already named the worktree. Nothing here settles it, so the
            // obligation outlives this command. The stage above is a partial copy nothing may resume, so its removal stays
            // open to every command: a worktree that is gone has no command left to clean up its own stage.
            if copy_owed_to_another_worktree(
                common_dir,
                claim.as_path(),
                record.as_path(),
                destinations,
            ) {
                continue;
            }
            let settled: Settlement = settle_interrupted_add(record.as_path());
            if let Some(notice) = settled.notice {
                notices.push(notice);
            }
            // While the stage stands its claim is what names it, so the record, the marker and the claim stay and the next
            //  command reports them again; a settled worktree keeps its records for the same reason.
            if settled.keep || stage_stays {
                continue;
            }
            remove_made(claim.as_path())?;
            remove_maker(claim.as_path())?;
            remove_file_if_present(record.as_path())?;
            remove_file_if_present(claim.with_extension(&COMPLETE_SUFFIX[1..]).as_path())?;
            remove_file_if_present(claim.as_path())?;
        }
    }
    remove_dead_temporaries(root.as_path(), verdicts)?;
    remove_records_nothing_claims(root.as_path())?;
    // A claim this command moved aside leaves the record of its destination unread by every sweep, because a record of
    // an add is read through the claim beside it; settling that record is what still names the worktree.
    notices.extend(
        crate::worktree_copy_unreadable_records::settle_records_without_a_claim(root.as_path())?,
    );
    return Ok(notices);
}

/// Controls of the reaping against a command still filling a stage,
/// against what stands at a stage's name,
/// and against a record whose claim cannot be looked up.
#[cfg(test)]
#[path = "worktree_copy_stage_reaping_of_a_filled_stage_tests.rs"]
mod tests;
