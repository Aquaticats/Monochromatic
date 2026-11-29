//! What:
//!  The caller this arm's table has never had:
//!  the holders a removal's scan names,
//!  the kind this build names each of them by,
//!  the ending the table gives that kind,
//!  and the sentence this build answers while it makes no ending.
//! Why:
//!  The design's second round is to hand the force count to the forced arm,
//!  and that round is blocked here:
//!  the removal's own folder may not use this one,
//!  because this one already uses the removal's folder for its plan's shapes,
//!  so the crate's `rust/folder-uses-links` rule holds the two in one loop it
//!  tolerates and allows a round to remove a use and never add one.
//!  What is built here is the door such a removal would reach:
//!  it is asked once per scan that saw a holder,
//!  it asks `ending_of` for every kind it can name,
//!  and it says what that answer is.
//!  No command reaches it,
//!  and the round's report names the two ways the wiring can land:
//!  untangle that loop first,
//!  or thread the arm through the frames above the removal's folder.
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
use std::path::{
    Path,
    PathBuf,
};

/// The root the record and the account of one holder's task are read under.
/// Why:
///  A person's machine answers a control's question from the same place a removal reads it,
///  and the constant names that one place rather than repeating the literal.
const THE_PROC_ROOT: &str = "/proc";

/// What:
///  One holder the removal's own scan named,
///  as the scan wrote it and as the kernel names its task.
/// Why:
///  The removal has the scan's lines and the task's number,
///  and the arm has the reads that tell a kind,
///  so the two facts travel together and neither side re-reads the other's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AHolderTheScanNamed = { at: string; task: PathBuf };
/// ```
pub struct AHolderTheScanNamed {
    /// The scan's own line about it:
    /// the namespace,
    /// and where that namespace holds the clone.
    pub at: String,
    /// The live task whose mount table of the namespace the scan read.
    pub task: PathBuf,
}

/// What:
///  Everything one two-force removal tells the arm about the holders it met.
/// Why:
///  The slot and the dataset are what the sentence names,
///  and the holders are what the table is asked about,
///  so one value carries the whole question and a caller cannot hand a sentence one clone and the table another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheHoldersAForceAsksAbout = { slot; dataset; holders };
/// ```
pub struct TheHoldersAForceAsksAbout<'a> {
    /// The slot the removal is about.
    pub slot: &'a str,
    /// The clone's dataset name,
    /// as the plan holds it.
    pub dataset: &'a str,
    /// One entry per holder namespace the scan found.
    pub holders: &'a [AHolderTheScanNamed],
}

/// What:
///  What the arm did,
///  in the lines the report prints.
/// Why:
///  A removal that ended something says so in its report,
///  and a removal that ended nothing answers with no line,
///  so the two are told apart by the value rather than by a caller's guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheEndingsItMade = { lines: string[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TheEndingsItMade {
    /// One line per act the arm made,
    /// in the order it made them.
    pub lines: Vec<String>,
}

impl TheEndingsItMade {
    /// Nothing was ended,
    /// which is every holder the arm met and no longer found.
    ///
    /// Why:
    ///  A holder's task can go between the scan and this read,
    ///  and a table asked about a task that has gone would name an ending that ends nothing.
    pub(crate) fn nothing() -> TheEndingsItMade {
        return TheEndingsItMade::default();
    }
}

/// What:
///  Why the arm made no ending,
///  in the sentence the person reads.
/// Why:
///  A removal stops on this and prints it,
///  and the sentence is built here because it names the table's own answer,
///  which only this folder reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AHolderItCannotEnd { constructor(readonly said: string) {} }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AHolderItCannotEnd {
    /// The whole sentence,
    /// naming every holder,
    /// the kind each was named by,
    /// the ending the table gives it and what this build did.
    pub said: String,
}

/// What:
///  What the removal asks when two forces reach the forced arm.
/// Why:
///  The removal's order and the arm's own act are one seam,
///  so a control answers it with a spy and a host control proves the count arrives without ending anything,
///  while a real run answers with this build's arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TheHoldersAForceEnds { endTheHolders(request): TheEndingsItMade; }
/// ```
pub trait TheHoldersAForceEnds {
    /// End the holders a two-force removal met,
    /// or say why this build made no ending.
    ///
    /// # Throws
    /// A holder whose kind this build cannot name,
    /// or a table with no ending for the kind it named,
    /// each carried as the sentence a person reads.
    fn end_the_holders(
        &self,
        request: &TheHoldersAForceAsksAbout<'_>,
    ) -> Result<TheEndingsItMade, AHolderItCannotEnd>;
}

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
