//! What:
//!  The one line a command prints about a forced act that did not finish:
//!  the read of the receipt the act's child filed,
//!  the judgement of whether that receipt answers the act this plan names,
//!  and the sentence a person reads.
//! Why:
//!  The act's child is gone before its failure reaches anybody:
//!  the parent returned,
//!  the terminal the command was started from may be gone with it,
//!  and the receipt and the plan are the only trace
//!  (`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md`,
//!  "Whether a failure in the detached child is printed by the next command",
//!  way B).
//!  So the next command that reads the slot prints one line of that receipt,
//!  again on every command until the plan ends,
//!  which needs no state to know:
//!  the plan is the state.
//!  Nothing here writes:
//!  no marker records that a line was printed,
//!  no file is moved or rewritten,
//!  and the receipt stays the authority
//!  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
//!  "The two-forces design's five open states").
//!  The sentence's words are `the_failed_acts_receipt_sentence.rs`'s,
//!  which sits beside `removal_stop_sentences.rs`,
//!  where this crate keeps the sentences a person acts on for a removal,
//!  so the round that writes the act's vocabulary changes them in one place.
//!  A receipt is matched by the plan's own two identities and never guessed:
//!  its file is the clone's GUID,
//!  and its nonce is the unmount request's,
//!  which is the request the act runs under.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const line = theFailedActsLine(plan, traces);              // undefined when nothing is printed
//! const line = theFailedActsLineBesideAPlanFile(planPath, traces);
//! ```

use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    plans_folder,
    slot_of,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::{
    CloneMountReceipt,
    ReceiptOutcome,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::forced_act_traces::ForcedActTraces;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_reading::read_the_plan_at;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_identities::{
    RecordedBinding,
    read_the_recorded_binding,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_failed_acts_receipt_sentence::{
    AReceiptNobodyCouldRead,
    TheActsLines,
    TheActsReceiptAsAPersonReadsIt,
    the_failed_acts_receipt_sentence,
    the_receipt_that_could_not_be_read,
};
use std::path::Path;

/// What:
///  The line one command prints about the forced act of the plan it just read,
///  or nothing when there is nothing to print.
/// Why:
///  Every caller reads the slot's plan before it does anything else,
///  so the receipt is one more read of a folder that command already opened,
///  and the answer is one line rather than a state each caller must branch on.
///  Nothing to print is the ordinary answer of every machine that ran no forced act:
///  no answer filed,
///  no receipt under this clone's GUID,
///  a receipt of an act that finished,
///  or one that answers another request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = theFailedActsLine(plan, ForcedActTraces.home(commonDir)); // string | undefined
/// ```
pub(crate) fn the_failed_acts_line(
    plan: &DestructionPlan,
    traces: &ForcedActTraces,
) -> Option<String> {
    // What: the answer filed under this clone's GUID, which is the only name an answer is filed under.
    // Why:  a slot's answer is its clone's, so another slot's answer is never read as this one's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = traces.readReceipt(plan.facts.cloneGuid); // CloneMountReceipt | undefined, or a reason
    // ```
    let read: Result<Option<CloneMountReceipt>, String> =
        traces.read_receipt(plan.facts.clone_guid);
    return match read {
        // What: nothing is filed under this GUID, which is every slot no act touched.
        // Why:  a command that printed a line here would say something about nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case undefined: return undefined;
        // ```
        Ok(None) => None,
        // What: a file this reader cannot read is said to be so, and stops nothing.
        // Why:  a file under a clone's GUID that is no answer is a person's mistake or a damaged file, and a command that
        //       refused on it would refuse the slot for a trace rather than for the slot's own records; the sentence names the
        //       file and what the read answered.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case (refusal): return theReceiptThatCouldNotBeRead(plan, refusal);
        // ```
        Err(refusal) => Some(the_receipt_that_could_not_be_read(
            &AReceiptNobodyCouldRead {
                slot: the_slots_name(plan).as_str(),
                refusal: &refusal,
            },
        )),
        // What: the answer this clone's own act would have filed, judged by what it says the act came to.
        // Why:  an act that finished is no news, and an answer to another request is another run's and no answer to this plan.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case (receipt): return answersThisPlan(plan, receipt) ? theFailedActsReceiptSentence(plan, receipt, lines) : undefined;
        // ```
        Ok(Some(receipt)) => answers_this_plan(plan, &receipt).then(|| {
            // What: the lines the act filed beside its answer,
            // the file they stand in,
            // and the read that found the file there and could not read it.
            // Why: the sentence names that file,
            // and a person who opens it reads which holders were ended and which step stopped the rest (the alpha.58 read's finding 5).
            // A file that stands and cannot be read is said to be so rather than said to hold no lines,
            // because the reader's own reason and the file's name are what a person acts on (`the_failed_acts_receipt_sentence.rs`).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const read = traces.
            // readLines(plan.facts.cloneGuid);
            // // lines | undefined | a refusal const lines = read.
            // kind === 'undefined' ?
            // { kind:
            // 'none' } :
            // read.
            // kind === 'lines' ?
            // { kind:
            // 'lines',
            // lines:
            // read.
            // lines } :
            // { kind:
            // 'unreadable',
            // refusal:
            // read.
            // refusal };
            // ```
            let read_lines: Result<Option<Vec<String>>, String> =
                traces.read_lines(plan.facts.clone_guid);
            let the_lines: TheActsLines<'_> = match &read_lines {
                Ok(None) => TheActsLines::None,
                Ok(Some(held)) => TheActsLines::Lines(held.as_slice()),
                Err(refusal) => TheActsLines::Unreadable(refusal.as_str()),
            };
            return the_failed_acts_receipt_sentence(&TheActsReceiptAsAPersonReadsIt {
                slot: the_slots_name(plan).as_str(),
                receipt: &receipt,
                lines: the_lines,
                lines_path: traces.lines_path(plan.facts.clone_guid),
            });
        }),
    };
}

/// What:
///  The same line over the folder a caller names,
///  which is how a control hands in a repository of its own.
/// Why:
///  The release reads the account's own record home of the repository it is asked about,
///  and a control's fixture repository is one,
///  so the folder travels as a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = theFailedActsLineBesideAPlanFile(planPath, traces);
/// ```
pub(crate) fn the_failed_acts_line_beside_a_plan_file(
    plan_path: &Path,
    traces: &ForcedActTraces,
) -> Option<String> {
    // What: the plan's file name, which is the clone's GUID and the key its receipt is filed under.
    // Why:  the plan's reader proves the name is the canonical GUID it says it is, so the plan is read under its own name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = planPath.name;
    // ```
    let name: &str = plan_path.file_name()?.to_str()?;
    // What: the plan the file holds, or the refusal its own reader answers.
    // Why:  a plan that does not read is a state the command's own reading names, and no receipt line is built on a record
    //       another reader refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plan = readThePlanAt(planPath, name); // throws on a record the grammar refuses
    // ```
    let plan: DestructionPlan = read_the_plan_at(plan_path, Some(name)).ok()?;
    return the_failed_acts_line(&plan, traces);
}

/// What:
///  The line one command prints about the slot its own words name,
///  found from the slot's binding record.
/// Why:
///  A management word's words name a slot and its repository,
///  and the plan's file is the clone's GUID the binding records,
///  so one read of the record and one of the plan answer the whole question
///  and no caller spells either path.
///  A slot whose record or plan does not read prints nothing:
///  the command's own reading of that record says what stopped it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = theFailedActsLineOfASlot({ commonDir, slot }); // string | undefined
/// ```
pub(crate) fn the_failed_acts_line_of_a_slot(ask: &TheSlotsReceiptLine<'_>) -> Option<String> {
    // What: the record that names this slot's clone, or the refusal its own reader answers.
    // Why:  the plan is filed under the clone's GUID, and the GUID is in the record alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recorded = readTheRecordedBinding(commonDir, slot); // throws when the slot has no record
    // ```
    let recorded: RecordedBinding = read_the_recorded_binding(ask.common_dir, ask.slot).ok()?;
    // What: the plan's file, which is that GUID's name in the repository's plans folder.
    // Why:  one rule names the file for the writer and for every reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = plansFolder(commonDir).join(recorded.cloneGuid.fileName());
    // ```
    let plan_path: std::path::PathBuf =
        plans_folder(ask.common_dir).join(recorded.clone_guid.file_name());
    // What: the folder this clone's forced act filed its answer and its lines in.
    // Why:  the answer lives in the account's own record home,
    //  which the caller's common directory names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const traces = ForcedActTraces.home(ask.commonDir);
    // ```
    let traces: ForcedActTraces = ForcedActTraces::home(ask.common_dir);
    return the_failed_acts_line_beside_a_plan_file(plan_path.as_path(), &traces);
}

/// What:
///  The slot one command asks about and its repository.
/// Why:
///  The two are the whole question,
///  and they travel as one value,
///  so no caller can pair a slot with another repository's plan folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheSlotsReceiptLine = { commonDir: string; slot: string };
/// ```
pub(crate) struct TheSlotsReceiptLine<'a> {
    /// The repository's common Git directory,
    /// whose plans folder holds the record and whose record home holds the answer.
    pub(crate) common_dir: &'a Path,
    /// The slot the command's own words name.
    pub(crate) slot: &'a str,
}

/// What:
///  The name a person types for the slot one plan is about,
///  or the plan's own target where that name cannot be read.
/// Why:
///  A sentence that named no slot would send a person to a path they derive,
///  and the plan records the slot as its target path,
///  which is a name only while its last component is a plain slot name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const slot = slotOf(plan.facts.target) ?? plan.facts.target;
/// ```
fn the_slots_name(plan: &DestructionPlan) -> String {
    // What: the slot the plan's target path ends in, or the path itself where its last component is no slot name.
    // Why:  the sentence names the word a person types, and a target that is no slot leaves the path as the only true name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const slot = slotOf(plan.facts.target); if (slot === undefined) return String(plan.facts.target);
    // ```
    return match slot_of(plan.facts.target.as_path()) {
        Ok(slot) => slot,
        Err(_said) => plan.facts.target.display().to_string(),
    };
}

/// What:
///  Whether one receipt is the answer of the act this plan names.
/// Why:
///  A receipt is filed under a GUID that outlives its act,
///  and a slot's clone can be destroyed and made again under the same name,
///  so the nonce is what tells this plan's act from an earlier one's,
///  and the receipt's own word says whether the act came to a failure at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answers = receipt.nonce === plan.facts.unmountNonce && receipt.outcome !== 'done';
/// ```
fn answers_this_plan(
    plan: &DestructionPlan,
    receipt: &CloneMountReceipt,
) -> bool {
    // What: whether the receipt answers the unmount request this plan records, which the act runs under.
    // Why:  the act's child records the request's nonce in its receipt, so a receipt of another nonce is a run that ended
    //       before this plan's own began.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sameRequest = receipt.nonce === plan.facts.unmountNonce;
    // ```
    let same_request: bool = receipt.nonce == plan.facts.unmount_nonce;
    // What: whether the act this receipt answers failed to finish, which only `done` is not.
    // Why:  a finished act is no news for the next command, and every other word says the act stopped short.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stoppedShort = receipt.outcome !== 'done';
    // ```
    let stopped_short: bool = receipt.outcome != ReceiptOutcome::Done;
    return same_request && stopped_short;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_failed_acts_receipt_line_tests.rs"]
mod tests;
