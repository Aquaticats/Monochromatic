//! What:
//!  The arm this build answers a two-force removal with:
//!  the kind it names each holder the arm is handed by,
//!  the ending the table gives that kind,
//!  and the sentence it answers while it makes no ending.
//! Why:
//!  The design's second round is to hand the force count to the forced arm,
//!  and the removal's own folder may not use this one:
//!  this one already uses the removal's folder for its plan's shapes,
//!  so the crate's `rust/folder-uses-links` rule holds the two in one loop it
//!  tolerates and allows a round to remove a use and never add one.
//!  The seam's shapes therefore live in `foundation`,
//!  which every frame between the crate root and the removal's completion already names
//!  (`foundation/the_holders_a_forced_removal_hands_over.rs`),
//!  and the value is threaded down from the crate root that builds this arm.
//!  What is built here is the arm such a removal is answered by:
//!  it is asked once per scan that saw a holder,
//!  it asks `ending_of` for every kind it can name,
//!  and it says what that answer is.
//!  No command reaches it yet,
//!  and the round that threads the seam down is the one that makes one reach it.
//!  It ends nothing:
//!  the mechanism that ends a holder of each kind is what the rounds after this one build,
//!  and the sentence says so rather than promising an end this build does not make.
//!  A holder whose kind this build cannot name refuses,
//!  because the design keeps a read the act could not make among its refusals
//!  (`ForcedRefusal::Blind`).
//!  The kind is named by the account the holder's task runs as,
//!  which is the one fact a scan of this account may read about a task it did not start:
//!  a task of this account is the table's same-account kind,
//!  and a task of another account is that kind.
//!  This build cannot yet tell a unit's task from a plain one,
//!  which the round that reads a task's own control group builds,
//!  and all three kinds take the one ending the table gives them,
//!  so the naming moves the sentence's owed arm and never the act.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const made = arm.endTheHolders({ slot, dataset, holders });   // throws a refusal this build makes no ending under
//! ```

use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHolderItCannotEnd,
    TheBoundsOnTheDestroysReAsk,
    TheEndingsItMade,
    TheHoldersAForceAsksAbout,
    TheHoldersAForceEnds,
};
use crate::worktree_clone_forced_removal::forced_arm_numbers::{
    RELEASE_ASK_PAUSE,
    the_release_wait,
};
use crate::worktree_clone_forced_removal::holder_endings::{
    HolderKind,
    KindEvidence,
    ending_of,
};
use crate::worktree_clone_forced_removal::process_session_record::{
    ReadOutcome,
    read_process_record,
};
use crate::worktree_clone_forced_removal::the_refusal_sentences::the_holders_no_ending_was_made_for;
use std::os::unix::fs::MetadataExt as _;
use std::path::Path;

/// The root the record and the account of one holder's task are read under.
/// Why:
///  A person's machine answers a control's question from the same place a removal reads it,
///  and the constant names that one place rather than repeating the literal.
const THE_PROC_ROOT: &str = "/proc";

/// What:
///  The arm this build has:
///  it asks the table for each holder's kind and makes no ending.
/// Why:
///  The count's path is what this round builds and the endings are the rounds
///  after it,
///  so the arm answers with the table's own word for each kind and with the arm
///  that kind still owes,
///  and it must end nothing:
///  no signal,
///  no unmount and no unit is touched here.
///  A run with no holder answers nothing and the removal goes on as it did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheForcedArmThisBuildHas implements TheHoldersAForceEnds {
///   endTheHolders(request) { ... throw new AHolderItCannotEnd(sentence); }
/// }
/// ```
pub struct TheForcedArmThisBuildHas;

impl TheHoldersAForceEnds for TheForcedArmThisBuildHas {
    fn end_the_holders(
        &self,
        request: &TheHoldersAForceAsksAbout<'_>,
    ) -> Result<TheEndingsItMade, AHolderItCannotEnd> {
        let mut named: Vec<(String, KindEvidence)> = Vec::new();
        for holder in request.holders {
            let kind: HolderKind = match the_kind_the_scan_proves(holder.task.as_path()) {
                // What: a task that has gone holds nothing, so no ending is owed for it.
                // Why: the scan named it a moment ago, and the kernel's own answer about a task that
                //  ended is not a blind read.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (kind === undefined) continue;
                // ```
                Ok(None) => continue,
                Ok(Some(kind)) => kind,
                Err(said) => {
                    return Err(AHolderItCannotEnd {
                        said,
                    });
                }
            };
            let row: KindEvidence = match ending_of(kind) {
                Ok(row) => row,
                Err(missing) => {
                    return Err(AHolderItCannotEnd {
                        said: missing.to_string(),
                    });
                }
            };
            named.push((holder.at.clone(), row));
        }
        if named.is_empty() {
            return Ok(TheEndingsItMade::nothing());
        }
        return Err(AHolderItCannotEnd {
            said: the_holders_no_ending_was_made_for(
                request.slot,
                request.dataset,
                named.as_slice(),
            ),
        });
    }

    /// What:
    ///  The bound on the destroy's re-ask and the pause between two asks,
    ///  as this build's own constants set them.
    /// Why:
    ///  The removal's order asks the pool's destroy and may not name this folder,
    ///  so the two numbers travel through the arm it is already handed;
    ///  a build that leaves the bound unset answers the refusal that names the
    ///  constant rather than a default.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return { wait: T_RELEASE, pause: RELEASE_ASK_PAUSE };   // throws while T_release is unset
    /// ```
    fn the_bounds_on_the_destroys_re_ask(&self) -> Result<TheBoundsOnTheDestroysReAsk, String> {
        let wait: std::time::Duration =
            the_release_wait().map_err(|refusal| return refusal.to_string())?;
        return Ok(TheBoundsOnTheDestroysReAsk {
            wait,
            pause: RELEASE_ASK_PAUSE,
        });
    }
}

/// What:
///  The kind this build names one scanned holder's task by,
///  nothing for a task that has gone,
///  or the sentence a read it could not make answers.
/// Why:
///  The account a task runs as is the one fact that tells this account's task from another account's,
///  and both take the table's one ending for a task that holds a copy,
///  so the naming is enough for the table and never for a signal:
///  this build sends none.
///  A record the kernel refused is the design's blind read and refuses the removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kind = theKindTheScanProves(task);   // 'session-task' | 'other-account-task' | undefined
/// ```
fn the_kind_the_scan_proves(task: &Path) -> Result<Option<HolderKind>, String> {
    let Some(number) = task
        .file_name()
        .and_then(|name| return name.to_str())
        .and_then(|text| return text.parse::<i32>().ok())
    else {
        return Err(format!(
            "the scan named a holder whose task this build cannot read a number from ({}), so no kind is proved for it and nothing was ended",
            task.display()
        ));
    };
    match read_process_record(Path::new(THE_PROC_ROOT), number) {
        ReadOutcome::Found(_record) => {}
        ReadOutcome::Gone => return Ok(None),
        ReadOutcome::Blind {
            errno,
            word,
        } => {
            return Err(format!(
                "the record of the holder's task {number} could not be read ({}: errno {errno}), so no kind is proved for it and nothing was ended",
                word.word()
            ));
        }
    }
    let ours: std::fs::Metadata = match std::fs::metadata(Path::new(THE_PROC_ROOT).join("self")) {
        Ok(facts) => facts,
        Err(error) => {
            return Err(format!(
                "this process's own account could not be read ({}), so no kind is proved for the holder's task {number} and nothing was ended",
                error
            ));
        }
    };
    let theirs: std::fs::Metadata = match std::fs::metadata(task) {
        Ok(facts) => facts,
        Err(error) => {
            return Err(format!(
                "the account the holder's task {number} runs as could not be read ({}), so no kind is proved for it and nothing was ended",
                error
            ));
        }
    };
    return Ok(Some(if ours.uid() == theirs.uid() {
        HolderKind::SessionTask
    } else {
        HolderKind::OtherAccountTask
    }));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_holders_a_force_ends_tests.rs"]
mod tests;
