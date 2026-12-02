//! What:
//!  Every sentence the act that ends the holders in place files when it stops before the plan:
//!  the removal's own line for a task it could not weigh,
//!  the sentence that names the holders it could not end and what it ended before that,
//!  the sentence about a request the signal stage refused whole,
//!  and the one value that puts the lines of the tasks it could not weigh before any of them.
//! Why:
//!  A refused act answers one sentence where an act that goes on answers its lines,
//!  and a task the act could not weigh is no part of that refusal:
//!  it may be the process that still holds the clone,
//!  so its line travels in front of every sentence this act files when it stops,
//!  which is the shape the child's own act keeps for the same loss,
//!  `the_childs_act.rs:545-556`,
//!  and issue 6821.
//!  The words of the two refusing sentences are already the act's own:
//!  they are `the_refusal_sentences.rs`'s builders,
//!  so this file chooses no wording of its own:
//!  it decides where the lines of what was passed over stand,
//!  and nothing else.
//!  The sentences live beside the act rather than in it:
//!  the act's own file stands at the crate's code-line limit,
//!  and the next line it grows would push it over.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const stop = theStop(unweighed, theSentenceOfAnEndingThatDidNotFinish(...));   // AHolderItCannotEnd
//! ```

use crate::foundation::the_holders_a_forced_removal_hands_over::AHolderItCannotEnd;
use crate::worktree_clone_forced_removal::the_path_holders_the_commands_namespace_has::APathHolderTheCommandsNamespaceHas;
use crate::worktree_clone_forced_removal::the_refusal_sentences::{
    WhatTheRemovalHasChanged,
    a_holder_that_would_not_end,
    what_the_removal_has_changed,
};
use crate::worktree_clone_forced_removal::the_tasks_the_act_weighs::ATaskTheActCouldNotWeigh;
use std::path::PathBuf;

/// What:
///  The act's stop,
///  with the lines of the tasks it could not weigh in front of the sentence that says why it stopped.
/// Why:
///  A task the act could not weigh may be the one that still holds the clone,
///  and nothing proves it holds nothing,
///  so its line is owed whichever way the act ends:
///  before the sentence of a holder it could not end,
///  before a request the stage refused whole,
///  and before the sentence about a holder the set spares.
///  The sentence is the act's own and this file only puts the lines in front of it,
///  which is why the two lists are joined here rather than worded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return { said: [...unweighed, said].join('\n') };
/// ```
pub(super) fn the_stop(
    unweighed: &[String],
    said: String,
) -> AHolderItCannotEnd {
    // What: the earlier line or nothing, so a stop with no task passed over answers the sentence alone.
    // Why:  a leading empty line would belong to no sentence and a person would read a gap they cannot explain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = unweighed.length === 0 ? '' : `${unweighed.join('\n')}\n`;
    // ```
    let before: String = if unweighed.is_empty() {
        String::new()
    } else {
        format!("{}\n", unweighed.join("\n"))
    };
    return AHolderItCannotEnd {
        said: format!("{before}{said}"),
    };
}

/// What:
///  The removal's own answer for one holder whose own files it could not read:
///  the process,
///  the namespace it was listed in,
///  the file the kernel refused and what the kernel answered.
/// Why:
///  A holder the path holder read showed to hold the clone,
///  whose record or control-group line this account may not read now,
///  is no holder the removal may end and no holder that ended either:
///  the act signals nothing to it and goes on,
///  and this value carries the facts its line needs,
///  in the shape the weighing of issue 6821 already answers for a task it could not weigh,
///  so one line serves both places instead of a second wording for one state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return { pid: holder.proved.pid, namespace, at: at.display().toString(), answer };
/// ```
pub(super) fn the_task_the_act_could_not_weigh(
    namespace: &str,
    holder: &APathHolderTheCommandsNamespaceHas,
    at: PathBuf,
    answer: String,
) -> ATaskTheActCouldNotWeigh {
    return ATaskTheActCouldNotWeigh {
        pid: holder.proved.pid,
        namespace: String::from(namespace),
        at: at.display().to_string(),
        answer,
    };
}

/// What:
///  The sentence about an ending the act could not finish,
///  with the state the removal is still in.
/// Why:
///  A holder that outlasted the kill,
///  one whose pin could not be proved,
///  and a requester that went mid-act are three causes a person meets with two different next acts,
///  and the lines of what the act already ended are the part no later command restores.
///  The reason line is the removal's own sentence for an ending it could not finish,
///  and the state is the pre-plan one:
///  the clone is still mounted at its slot and no plan was written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${aHolderThatWouldNotEnd(slot, reason, whatWasLeft)}\n${whatTheRemovalHasChanged(slot, 'nothing-yet')}`
/// ```
pub(super) fn the_sentence_of_an_ending_that_did_not_finish(
    slot: &str,
    left: &[String],
    made: &[String],
    the_requester_went: bool,
) -> String {
    // What: why no further signal was sent, in this act's own cause.
    // Why:  a requester that went and a holder that would not end send a person to two different next acts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reason = theRequesterWent ? '…' : `…${left.join('\n')}`;
    // ```
    let reason: String = if the_requester_went {
        String::from(
            "the process that asked for this removal went before the act had ended every holder, so no further signal was sent, and this line cannot say which of the holders it had already asked did end",
        )
    } else {
        format!(
            "{}: the act stops at a holder it could not end, and no further signal is sent",
            left.join("\n")
        )
    };
    // What: what this act ended before it stopped, as the lines that would have gone into the report.
    // Why:  a person who reads that the act stopped has to know what it already did, because no later command
    //       restores a process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const itEnded = made.length === 0 ? 'It ended no holder.' : `It ended:\n${made.join('\n')}`;
    // ```
    let it_ended: String = if made.is_empty() {
        String::from("It ended no holder.")
    } else {
        format!("It ended:\n{}", made.join("\n"))
    };
    return format!(
        "{}\n{}",
        a_holder_that_would_not_end(slot, reason.as_str(), it_ended.as_str()),
        what_the_removal_has_changed(slot, WhatTheRemovalHasChanged::NothingYet)
    );
}

/// What:
///  The sentence about one refusal the signal stage made,
///  with the state the removal is still in.
/// Why:
///  The stage refuses a request whole,
///  so nothing was sent and the sentence says why,
///  and a person's next act depends on the clone still standing at its slot with no plan written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${said}\n${whatTheRemovalHasChanged(slot, 'nothing-yet')}`
/// ```
pub(super) fn the_sentence_before_the_plan(
    slot: &str,
    said: String,
) -> String {
    return format!(
        "{}\n{}",
        said,
        what_the_removal_has_changed(slot, WhatTheRemovalHasChanged::NothingYet)
    );
}
