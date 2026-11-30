//! What:
//!  What one command's reaping does with the stage of one dead claim:
//!  keeps it,
//!  removes it,
//!  says what stands there,
//!  and settles the records around it.
//! Why:
//!  The decisions a stage's removal rests on are many,
//!  and each of them reads one file or one folder of the claim,
//!  so they live beside the judging that found the claim dead
//!  (`worktree_copy_stage_claim_reaping.rs`,
//!  which calls this and re-exports nothing of it).
//!  Every answer that is not a proof keeps the folder and says why,
//!  and the claim stays so that the next command reports it again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await reapTheStageOfOneClaim({ commonDir, root, claim, destination, destinations, notices });
//! ```

use crate::worktree_copy_error::WorktreeCopyError;
use crate::worktree_copy_interrupted_add_settlement::{
    Settlement,
    settle_interrupted_add,
};
use crate::worktree_copy_journal::{
    Role,
    assert_private_path,
    read_pending_journals,
};
use crate::worktree_copy_journal_removal::{
    remove_file_if_present,
    remove_stage,
};
use crate::worktree_copy_owed_taking::{
    Filling,
    the_command_filling_the_stage,
};
use crate::worktree_copy_recovery_destinations::RecoveryDestinations;
use crate::worktree_copy_owed_copy_records::owed_add_of;
use crate::worktree_copy_owed_copy_making_it::settle_unfilled;
use crate::worktree_copy_stage_claim::{
    COMPLETE_SUFFIX,
    DESTINATION_SUFFIX,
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
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The reason the record of a worktree names when the stage its copy filled was removed while the copy's command was
///  gone.
/// Why:
///   The person reads what ended the copy in one plain sentence,
///  and no command stages the source again for it;
///  what the copy had staged is gone,
///  so resuming it is impossible and a second staging is the one thing the record forbids.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_COPY_ENDED_REASON = 'the command that was making the copy was gone, so what it had staged was removed';
/// ```
const THE_COPY_ENDED_REASON: &str = "the command that was making the copy was gone, so what it had staged was removed and nothing of that copy stands";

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
///  Everything one pass does with the stage of one dead claim,
///  and every notice it says.
/// Why:
///   A command finishing an interrupted add's owed copy stages under the dead add's own claim,
///  so the claim's owner says nothing about who is writing there;
///  its own marker does.
///  A stage a copy left is a private directory this wrapper made,
///  while a stage an add left is removed on the record of the object its creation made,
///  or the record of the process that made it when that record is absent.
///  Anything less keeps the folder,
///  and the reason is the words the person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await reapTheStageOfOneClaim({ commonDir, root, claim, destination, destinations, notices });
/// ```
pub(crate) fn reap_the_stage_of_one_claim(
    common_dir: &Path,
    root: &Path,
    claim: &Path,
    destination: &Path,
    destinations: &RecoveryDestinations<'_>,
    notices: &mut Vec<String>,
) -> Result<(), WorktreeCopyError> {
    let container: &Path = destination;
    let mut stage_stays: bool = false;
    // A command finishing an interrupted add's owed copy stages under the dead add's own claim, so the claim's
    // owner says nothing about who is writing there. Its own marker does, and a marker of a live command keeps the
    // stage whoever the claim names; the marker carries its holder, so one whose command died holds nothing.
    match the_command_filling_the_stage(root, claim)? {
        Some(Filling::Running {
            pid,
        }) => {
            notices.push(kept_stage_a_live_command_is_filling_words(container, pid));
            return Ok(());
        }
        Some(Filling::Unjudged {
            reason,
        }) => {
            notices.push(kept_stage_of_an_unjudged_filling_command_words(
                container,
                reason.as_str(),
            ));
            return Ok(());
        }
        None => {}
    }
    let present: bool = still_there(container)?;
    let record: PathBuf = claim.with_extension(&DESTINATION_SUFFIX[1..]);
    // A record that cannot be looked up counts as one: when in doubt the stage is kept.
    let of_an_add: bool = !matches!(std::fs::symlink_metadata(record.as_path()), Err(ref error) if error.kind() == std::io::ErrorKind::NotFound);
    // The exchange a kill interrupted left the directory Git made at the stage name, which the proof below
    // cannot account for; settling it is one empty folder and a few identity checks, never a copy, so every
    // command may do it wherever it runs. A stage name that is already clear is settled here too.
    if of_an_add
        && !a_journal_names(common_dir, container)?
        && crate::worktree_copy_swapped_add_settlement::settle_before_the_stage_proof(
            claim, container, notices,
        )?
    {
        return Ok(());
    }
    if present && !a_journal_names(common_dir, container)? {
        if of_an_add {
            // Both proofs, or nothing is removed: the record of the object the creation made names the object
            // standing there, and that object holds nothing the record cannot account for.
            match provenance_of(claim, container)? {
                Provenance::Proved => match remove_stage(container) {
                    Ok(()) => {
                        notices.push(removed_stage_words(container));
                    }
                    Err(error) => {
                        notices.push(kept_stage_that_could_not_be_removed_words(
                            container,
                            error.0.as_str(),
                        ));
                        stage_stays = true;
                    }
                },
                Provenance::Gone => {}
                Provenance::Unproved(reason) => {
                    notices.push(kept_stage_words(container, reason.as_str()));
                    stage_stays = true;
                }
                // A stage a plain copy fills has no record of the object its creation made at all, so what decides
                // that folder is the other record the claim carries: the process that made it. Only a stage whose
                // maker is proved gone is removed; a maker that runs, and one nothing can compare, keeps it.
                Provenance::Unrecorded => match maker_standing(claim)? {
                    MakerStanding::Gone {
                        pid,
                        why,
                    } => {
                        // The name is the wrapper's own private folder or nothing there is removed: a link, a
                        // folder of another account, or a path that is not its own canonical path is kept and the
                        // person reads what stands there.
                        match assert_private_path(container, Role::PrivateStage) {
                            Ok(()) => {}
                            // Another command removed it in between, so there is nothing to answer for.
                            Err(_gone) if !still_there(container)? => {}
                            Err(error) => {
                                notices.push(kept_stage_whose_name_is_not_its_own_words(
                                    container,
                                    error.0.as_str(),
                                ));
                                // The claim stays, because it is what names the folder the next command reports.
                                return Ok(());
                            }
                        }
                        // A folder the filesystem refuses to give up is kept and named, as the release before
                        // this one kept it, rather than ending the command at the first such stage.
                        match remove_stage(container) {
                            Ok(()) => {
                                notices.push(removed_stage_of_a_gone_maker_words(
                                    container,
                                    pid,
                                    why.as_str(),
                                ));
                            }
                            Err(error) => {
                                notices.push(kept_stage_that_could_not_be_removed_words(
                                    container,
                                    error.0.as_str(),
                                ));
                                stage_stays = true;
                            }
                        }
                    }
                    MakerStanding::Running {
                        pid,
                    } => {
                        notices.push(kept_stage_of_a_live_maker_words(container, pid));
                        stage_stays = true;
                    }
                    MakerStanding::Unjudged {
                        pid,
                        reason,
                    } => {
                        notices.push(kept_stage_of_an_unjudged_maker_words(
                            container,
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
            match assert_private_path(container, Role::PrivateStage) {
                Ok(()) => match remove_stage(container) {
                    Ok(()) => {
                        notices.push(removed_copy_stage_words(container));
                    }
                    Err(error) => {
                        notices.push(kept_stage_that_could_not_be_removed_words(
                            container,
                            error.0.as_str(),
                        ));
                        stage_stays = true;
                    }
                },
                Err(_) if !still_there(container)? => {}
                Err(error) => return Err(error),
            }
        }
    }
    // A stage that stood when this pass began and does not stand now was the copy's whole work on disk, and the command
    // that made it is gone: the copy is over. Its worktree is named with that ending and the obligation goes with the claim,
    // rather than a command in that worktree staging the same tree afresh for a reason that has not changed.
    let stage_went: bool = present && !still_there(container)?;
    if stage_went
        && of_an_add
        && copy_owed_to_another_worktree(common_dir, claim, record.as_path(), destinations)
        && let Some(add) = owed_add_of(claim, container)
    {
        if let Some(notice) = settle_unfilled(&add, THE_COPY_ENDED_REASON)? {
            notices.push(notice);
        }
        return Ok(());
    }
    // A claim that still owes a copy into another worktree is that worktree's own work: the first command run
    // there makes the copy, and the pending check has already named the worktree. Nothing here settles it, so the
    // obligation outlives this command. The stage above is a partial copy nothing may resume, so its removal stays
    // open to every command: a worktree that is gone has no command left to clean up its own stage.
    if copy_owed_to_another_worktree(common_dir, claim, record.as_path(), destinations) {
        return Ok(());
    }
    let settled: Settlement = settle_interrupted_add(record.as_path());
    if let Some(notice) = settled.notice {
        notices.push(notice);
    }
    // While the stage stands its claim is what names it, so the record, the marker and the claim stay and the next
    //  command reports them again; a settled worktree keeps its records for the same reason.
    if settled.keep || stage_stays {
        return Ok(());
    }
    remove_made(claim)?;
    remove_maker(claim)?;
    remove_file_if_present(record.as_path())?;
    remove_file_if_present(claim.with_extension(&COMPLETE_SUFFIX[1..]).as_path())?;
    remove_file_if_present(claim)?;
    return Ok(());
}
