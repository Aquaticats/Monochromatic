//! What:
//!  The words for a commit whose service said nothing,
//! stopped reading its request,
//! or stopped answering it.
//! Why:
//!   These are the failures of the exchange with the commit service itself,
//! and each says the three things a person needs:
//!  whether the commit was made,
//! that their staged changes and working files are as they were,
//! and the steps that end a service that has stopped,
//! which are the same for all of them
//! (`service_messages.rs` keeps the failures about the repository itself).
//! They live in a file of their own because the rendering of every failure is at its file's line bound,
//! as the two ends of an interrupted commit are (`service_messages_of_an_interrupted_commit.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! render({ kind: 'service-not-reading', tookNothing: true })
//! ```

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::WhatTheBranchShows;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_messages_what_a_failure_gives_a_person::{
    CHECK_COMMANDS,
    NOTHING_CHANGED,
    NOTHING_CHANGED_AND_THE_STAGED_WORK,
    STATUS_COMMAND,
    STOP_THE_SERVICE_COMMAND,
};
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::HEARTBEAT_SILENCE;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::{
    REQUEST_WRITE_CEILING,
    REQUEST_WRITE_SILENCE,
};
use std::time::Duration;

/// What a person reads about a commit whose service stopped reading its request,
/// which is the one case where the request never reached the service as one line.
pub(crate) fn not_reading(took_nothing: bool) -> String {
    let what_happened: String = if took_nothing {
        format!(
            "For {} seconds the commit service of this worktree took no part of this commit's request, though a service that is \
             working takes it at once.",
            whole_seconds(REQUEST_WRITE_SILENCE)
        )
    } else {
        format!(
            "The commit service of this worktree did not take the whole of this commit's request within {} seconds, though it was \
             reading it.",
            whole_seconds(REQUEST_WRITE_CEILING)
        )
    };
    return format!(
        "The commit service of this worktree stopped reading, so this commit was not made. {what_happened} The request never \
         reached the service as one line, so nothing of it can land later by itself. {NOTHING_CHANGED_AND_THE_STAGED_WORK} \
         {NOTHING_CHANGED}\n{}",
        steps_for_a_commit_that_was_not_made()
    );
}

/// What a person reads about a commit whose service answered nothing at its address,
/// which is the case where the request was never sent at all.
pub(crate) fn nothing_answered(
    address: &str,
    waited: Duration,
) -> String {
    return format!(
        "Nothing has answered at the commit service's address for this worktree ({address}) for {} seconds, so this commit \
         was not made: the request was never sent, and nothing of it can land later by itself. \
         {NOTHING_CHANGED_AND_THE_STAGED_WORK} {NOTHING_CHANGED}\n{}",
        whole_seconds(waited),
        steps_for_a_commit_that_was_not_made()
    );
}

/// What a person reads about a commit whose service answered nothing after the request was sent,
/// where `shows` is what the branch showed when the command looked afterwards.
/// It is what tells a commit that was made from one that was not.
pub(crate) fn silent_after_preparing(shows: WhatTheBranchShows) -> String {
    // A silence, a connection that closed and a service that ended all come here, so the words name none of them: the
    //  lines printed before this one say what was found.
    let what_it_said: &str =
        "The commit service of this worktree stopped answering before it confirmed this commit.";
    return match shows {
        WhatTheBranchShows::Made => format!(
            "{what_it_said} The commit was made: the branch is at the commit this command prepared, and your staged changes are \
             the ones it took. There is nothing to run."
        ),
        WhatTheBranchShows::NotMade => format!(
            "{what_it_said} This command read the branch afterwards and did not find the commit there, so this commit was not \
             made by this command. The service may have the whole request, so a service that runs again may still land it, once. \
             {NOTHING_CHANGED_AND_THE_STAGED_WORK}\n{}",
            steps_for_a_commit_the_branch_does_not_hold()
        ),
        WhatTheBranchShows::Unread => format!(
            "{what_it_said} The branch could not be read afterwards, so whether the commit was made is not known: run \
             `{}` to see, and `{}` to see what is still staged. {NOTHING_CHANGED_AND_THE_STAGED_WORK}\n{}",
            CHECK_COMMANDS[0],
            CHECK_COMMANDS[1],
            steps_for_a_result_that_is_not_known()
        ),
    };
}

/// What a person reads about a commit whose service stopped answering before the branch was read,
/// which the commit path turns into one of the three above once it has looked at the branch.
pub(crate) fn silent() -> String {
    return format!(
        "The commit service of this worktree stopped answering: it said nothing for {} seconds or more, and nothing showed that it was \
         still working. Whether this commit was made is not known until the branch is read: `{}` shows it, and `{}` shows \
         what is still staged. {NOTHING_CHANGED_AND_THE_STAGED_WORK}\n{}",
        whole_seconds(HEARTBEAT_SILENCE),
        CHECK_COMMANDS[0],
        CHECK_COMMANDS[1],
        steps_for_a_result_that_is_not_known()
    );
}

/// What:
///  What to do about a service that stopped,
///  for a commit of which the branch shows that it was not made.
/// Why:
///  The steps are what ends it,
/// in the order that ends it,
/// and each is a command this wrapper and this machine have:
/// the status names the address this worktree's service answers at,
/// the stop ends that one service,
/// and the commit is safe to run again because the request of the failed one cannot land.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stepsForACommitThatWasNotMade() // the three steps, and why running again makes one commit
/// ```
fn steps_for_a_commit_that_was_not_made() -> String {
    return format!(
        "What to do: the commit service is the background program that lands the commits of this worktree. \
         1. `{STATUS_COMMAND}` says whether that service answers, and names the address it answers at. \
         2. A service that is running and answers nothing has stopped inside itself: it was frozen, a debugger holds it, or it \
         waits for a disk that never answers. This command ends such a service once and starts a fresh one of its own release, \
         and this failure is what a fresh one that answers nothing gives too. A service on an address that is a name writes no \
         record of its process, so neither this command nor `{STOP_THE_SERVICE_COMMAND}` can name that one to end it: find its \
         process with `ps` and end it, and the next command starts a fresh one. What it was doing is in its log: the file beside \
         the address the status printed, whose name ends `.log` where that address ends `.sock`. \
         3. Run the same commit again, which is safe: this command's request never reached the service as one whole line, \
         because a service reads a request only when its framing newline arrived, so the commit is made once and never \
         twice."
    );
}

/// What:
///  What to do about a service that stopped,
///  for a commit of which nobody knows yet whether it was made.
/// Why:
///  The steps are the same,
/// and the last one waits until `git log -1` has shown that the commit was not made,
/// because that is the one fact the command could not read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stepsForAResultThatIsNotKnown() // the three steps, and why a commit is never made twice
/// ```
fn steps_for_a_result_that_is_not_known() -> String {
    // What: `&format!(..)` builds the third step and lends it to the function that writes all three.
    // Why:  Only the third step differs between a result that was read and one that was not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return stepsWithTheThird(`Run the commit again once \`${check}\` has shown ...`);
    // ```
    return steps_with_the_third(&format!(
        "Run the commit again once `{}` has shown that it was not made. A commit is never made twice, so running it \
         again makes the one commit.",
        CHECK_COMMANDS[0]
    ));
}

/// What:
///  What to do about a service that stopped,
///  for a commit this command read the branch for and did not find.
///  `String` is an owned text.
/// Why:
///  The command has read the branch itself,
///  so no step asks the person to read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stepsForACommitTheBranchDoesNotHold() // the three steps, and why running again makes one commit
/// ```
fn steps_for_a_commit_the_branch_does_not_hold() -> String {
    return steps_with_the_third(
        "Run the same commit again. A commit is never made twice, so running it again makes the one commit.",
    );
}

/// What:
///  The steps for a service the request reached,
///  ending in `third`.
///  `&str` borrows the text of that step.
/// Why:
///  The first two steps are the same whatever the branch showed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stepsWithTheThird(third: string): string
/// ```
fn steps_with_the_third(third: &str) -> String {
    return format!(
        "What to do: the commit service is the background program that lands the commits of this worktree. \
         1. `{STATUS_COMMAND}` says whether that service answers, and names the address it answers at. \
         2. A service that is running and answers nothing has stopped inside itself: it was frozen, a debugger holds it, or it \
         waits for a disk that never answers. This command ends such a service once and starts a fresh one of its own release, \
         and this failure is what a fresh one that answers nothing gives too. A service on an address that is a name writes no \
         record of its process, so neither this command nor `{STOP_THE_SERVICE_COMMAND}` can name that one to end it: find its \
         process with `ps` and end it, and the next command starts a fresh one. What it was doing is in its log: the file beside \
         the address the status printed, whose name ends `.log` where that address ends `.sock`. \
         3. {third}"
    );
}

/// A span as the whole seconds a person counts in,
/// where a part of a second is one second waited.
fn whole_seconds(span: Duration) -> u64 {
    return span.as_secs().max(1);
}
