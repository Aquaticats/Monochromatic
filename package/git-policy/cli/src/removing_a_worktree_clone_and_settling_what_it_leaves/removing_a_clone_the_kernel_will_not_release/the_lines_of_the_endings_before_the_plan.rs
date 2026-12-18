//! What:
//!  The two lines one ending made before the plan leaves for the removal's report,
//!  the sentence a person reads,
//!  and the `blocker-ended` line the design makes the record of who a forced removal ended,
//!  with the one journal entry that records the same ending.
//! Why:
//!  A two-force removal ends the path holders of the command's own namespace before it asks for the clone's unmount,
//!  and those endings print exactly what an ending after the plan prints:
//!  the act's own sentence and the act's own `blocker-ended` line.
//!  The session took those words from the act,
//!  with the owner's veto open,
//!  and left no round to choose them (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "The four points the unmount answer left open:
//!  what the session takes,
//!  with the owner's veto open").
//!  So this file builds them by calling the act's own two builders (`the_line_of_one_ending`) and its `blocker-ended` line's `TheActsJournal::a_blocker_ended`,
//!  and copies neither:
//!  a second copy of a sentence is the drift the second point of that record exists to avoid.
//!  Nothing here ends anything:
//!  the value is text,
//!  and the act that ended the holder answers both lines from one read of that holder.
//!  The one act this file makes is the entry the account's journal keeps of that ending,
//!  which goes out with the line through the act's own journal-entry file,
//!  so an ending made before the plan is filed exactly as one made after it is.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines = theLinesOfTheEndingsBeforeThePlan({ holder, result: 'exited-after-the-ask', dataset, nonce });
//! // [ 'two forces were given, so this removal ended process 4242 (...) ...',
//! //   "forced-removal blocker-ended dataset='…' nonce='…' namespace='mnt:[…]' mount=47 pid=4242 …" ]
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::blocker_end::EndResult;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_acts_journal_lines::{
    ABlockersEnd,
    TheActsJournal,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_acts_shapes_and_endings::{
    the_line_of_one_ending,
    the_signals_of,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_journal_entry_of_one_ending::the_line_and_its_entry;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_weighing_the_act_makes::AHolderTheActWeighed;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;

/// What:
///  One ending the removal made before its plan,
///  as the two lines about it are built.
/// Why:
///  The sentence names the holder,
///  the read that found it and what became of it,
///  and the `blocker-ended` line repeats the request and the clone every line of one act carries,
///  so one value holds every field the two readers need and neither can be paired with another clone's request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnEndingBeforeThePlan = { holder; result; dataset; nonce };
/// ```
pub struct AnEndingBeforeThePlan<'a> {
    ///  The holder the act ended,
    ///  with the read that showed it held the clone and the pair that proves its number.
    pub(super) holder: &'a AHolderTheActWeighed,
    ///  What became of it after the ask,
    ///  the kill or its own end.
    pub(super) result: EndResult,
    ///  The clone's dataset name,
    ///  which the `blocker-ended` line repeats.
    pub(super) dataset: &'a str,
    ///  The request the act answers,
    ///  which the `blocker-ended` line repeats so a reader can tie it to what asked for it.
    pub(super) nonce: &'a RequestNonce,
}

/// What:
///  The two lines one ending made before the plan leaves:
///  the sentence a person reads first,
///  and the `blocker-ended` line after it.
/// Why:
///  The order is the act's own:
///  its report prints the sentence and then the line,
///  so a person reads what happened before the record of it,
///  and the same order here makes one removal's report read the same whichever side of the plan an ending fell on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [ theLineOfOneEnding(holder, result), journal.blockerEnded({ ...holder, foundBy: holder.how, result }) ]
/// ```
pub fn the_lines_of_the_endings_before_the_plan(one: &AnEndingBeforeThePlan<'_>) -> Vec<String> {
    // What: the request and the clone every line of one act repeats,
    //  which the record's line writes.
    // Why:
    //  a line without its request could not be tied to the removal that made it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const journal = { dataset: one.dataset, nonce: one.nonce };
    // ```
    let journal: TheActsJournal<'_> = TheActsJournal {
        dataset: one.dataset,
        nonce: one.nonce,
    };
    // What: the sentence a person reads,
    //  which is the act's own and not a copy of it.
    // Why:
    //  the words of an ending are the session's take from the act,
    //  so a second wording here would be a second sentence for one fact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sentence = theLineOfOneEnding(one.holder, one.result);
    // ```
    let sentence: String = the_line_of_one_ending(one.holder, one.result);
    // What: the `blocker-ended` line,
    //  with the same holder,
    //  the same read and the same ending the sentence names,
    //  and the one journal entry that records the same ending.
    // Why:
    //  the two lines are the record of one ending,
    //  so a reader that compared them must find one process in both,
    //  and a field this line took from another read would describe another holder;
    //  the entry goes out with the line, so an ending made before the plan is filed as well
    //  as one made after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = theLineAndItsEntry(journal, { namespace, mountId: holder.mounts[0]?.mountId, pid, started, session, foundBy: holder.how.word(), signals: theSignalsOf(result), result });
    // ```
    let record: String = the_line_and_its_entry(
        &journal,
        &ABlockersEnd {
            namespace: one.holder.namespace.as_str(),
            mount_id: match one.holder.mounts.first() {
                Some(mount) => Some(mount.mount_id),
                None => None,
            },
            pid: one.holder.proved.pid,
            started: one.holder.proved.started,
            session: one.holder.session,
            found_by: one.holder.how.word(),
            signals: the_signals_of(one.result),
            result: one.result,
        },
    );
    // What: the two lines in the act's own order,
    //  the sentence first and the record's line second.
    // Why:
    //  a person reads what happened before the record of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [sentence, record];
    // ```
    return vec![sentence, record];
}

///  Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_lines_of_the_endings_before_the_plan_tests.rs"]
mod tests;
