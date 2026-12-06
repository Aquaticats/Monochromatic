//! What:
//! What becomes of one entry neither a known lock nor `cargo-shadow lean` answered for:
//! the keep an unreadable host tuple costs,
//! the record the manager's own absence only forgets,
//! the removal a listing at the recorded version proves,
//! and the sentence an entry stays with otherwise.
//! Why:
//! The rows and the known locks answer most entries without starting a program,
//! so this is the one step of the plan that asks a manager,
//! and each answer puts the entry in a different list;
//! a question that could not be answered proves nothing and keeps the entry where it is.
//! It stands in a file of its own because the plan's own file is at the crate's code-line limit,
//! which `rust/max-lines` holds at 300.
//! A caller imports from `the_plan` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function whatOneEntryNoLockAnsweredBecomes(
//!   plan: Plan,
//!   ctx: Context,
//!   whyNot: string | undefined,
//!   judged: Judged,
//! ): void;
//! ```

/// Imports `Context` from `super::super::super::context`,
/// whose runner is what a manager question runs on.
use super::super::super::context::Context;
/// Imports the manager question,
/// and the three answers it comes back with.
use super::super::the_manager_answer::{
    ManagerAnswer,
    ask_the_manager,
};
/// Imports the three sentences an answer files into the plan.
use super::super::the_sentences::{
    the_changed_sentence,
    the_forgotten_sentence,
    the_unasked_sentence,
};
/// Imports the entry a run judges,
/// which carries the record file,
/// the list,
/// and the reason a removal has to name.
use super::the_entries_it_judges::Judged;
/// Imports the line for a rustup entry whose channel no comparison could decide,
/// which is the keep that stands where the question would have been asked.
use super::the_notice_about_a_question_that_could_not_be_read::the_entry_no_comparison_can_decide;
/// Imports the comparison a listing is judged by,
/// which tells an install this tool made from one something else made since.
use super::the_row_that_still_asks::the_listing_is_the_recorded_one;
/// Imports the plan the answer is filed into,
/// and the removal it may name.
use super::what_the_plan_is_made_of::{
    Plan,
    PlannedRemoval,
};

/// What:
/// Files what becomes of one entry that no known lock answered for:
/// it stays when the host tuple could not be read and no comparison can decide about it,
/// the record only forgets it when the manager lists no such install at all,
/// the plan removes it when the manager lists the very version the record names,
/// and it stays with the sentence that says why otherwise.
/// Why:
/// Everything the rows and the locks could answer was answered before this step,
/// so the manager's own answer is the only proof left that an install is there and is this tool's to take,
/// and an answer that never came proves nothing:
/// the entry stays,
/// is asked about again next run,
/// and the sentence says what to repair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatOneEntryNoLockAnsweredBecomes(
///   plan: Plan,
///   ctx: Context,
///   whyNot: string | undefined,
///   judged: Judged,
/// ): void {
///   const held = theEntryNoComparisonCanDecide(judged.entry, whyNot);
///   if (held) {
///     plan.keep(judged.entry, judged.slot);
///     plan.left.push(held);
///     return;
///   }
///   const answer = askTheManager(ctx, judged.entry);
///   // `absent` forgets the record, `listed` removes it at the recorded version
///   // and leaves it at any other, `cannot-ask` keeps it and names the repair.
/// }
/// ```
pub(super) fn what_one_entry_no_lock_answered_becomes(
    plan: &mut Plan,
    ctx: &Context,
    why_not: Option<&str>,
    one: Judged,
) {
    // What: the line for a rustup entry no comparison could decide, or none when this entry is not one.
    // Why: keeping an install the tool cannot judge costs a leftover toolchain, and removing one a lock names costs
    //  what a checkout runs, so that decision is its own file's rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = theEntryNoComparisonCanDecide(one.entry, whyNot); if (held) { plan.keep(one.entry, one.slot); plan.left.push(held); return; }
    // ```
    if let Some(line) = the_entry_no_comparison_can_decide(&one.entry, why_not) {
        // What: `plan.keep(&one.entry, one.slot)` puts the entry back into the record of its own scope,
        //  in the list it came from, and `plan.left` collects the sentences for what stays.
        // Why: an entry that stays has to be written back where it was read from,
        //  or the write that follows the run would erase the only memory of that install.
        plan.keep(&one.entry, one.slot);
        plan.left.push(line);
        // What: `return` ends this entry's decision here, with no manager question asked about it.
        // Why: the entry keeps either way, so asking the manager would cost a program start for no answer.
        return;
    }
    // What: the manager's answer about this one install, in each of the three shapes it comes in.
    // Why: each shape fills a different entry of the plan, and only one of them names a removal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (askTheManager(ctx, one.entry).kind) {
    //   case 'absent': plan.forgotten.push(theForgottenSentence(one.entry)); break;
    //   case 'listed': /* recorded version -> plan.removals, any other -> plan.left */ break;
    //   case 'cannot-ask': /* plan.keep + plan.left */ break;
    // }
    // ```
    match ask_the_manager(ctx, &one.entry) {
        ManagerAnswer::Absent => {
            // What: `plan.forgotten` collects one sentence per entry the manager no longer lists at all.
            // Why: the record is the stale thing there and no removal follows, so the run only says so.
            plan.forgotten.push(the_forgotten_sentence(&one.entry));
        }
        ManagerAnswer::Listed {
            version,
        } => {
            if the_listing_is_the_recorded_one(one.entry.manager, &version, &one.entry.version) {
                // What: `PlannedRemoval { ... }` is a struct literal: it builds one removal out of the record file
                //  the entry lives in, the entry itself, and the reason this run judged it.
                // Why: what a manager installed is one install for the whole account,
                //  so the file has to travel with the entry for the write-back to find it.
                plan.removals.push(PlannedRemoval {
                    file: one.file,
                    entry: one.entry,
                    because: one.because,
                });
            } else {
                plan.left.push(the_changed_sentence(&one.entry, &version));
            }
        }
        ManagerAnswer::CannotAsk {
            why,
        } => {
            // What: the entry stays in the record when the manager could not be asked.
            // Why: a question that did not answer proves nothing about what is installed,
            //  so the install is not removed and the next run asks the same question again.
            plan.keep(&one.entry, one.slot);
            plan.left.push(the_unasked_sentence(&one.entry, &why));
        }
    }
}
