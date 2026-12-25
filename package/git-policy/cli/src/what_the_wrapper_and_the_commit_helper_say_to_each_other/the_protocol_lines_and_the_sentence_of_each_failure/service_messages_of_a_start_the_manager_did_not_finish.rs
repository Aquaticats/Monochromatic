//! What:
//!  The words of a start the service manager did not finish:
//!  the two facts a wait keeps (what the manager last said about the unit and what this command asked it),
//!  the failure a start that never greeted answers with,
//!  the words of an exchange that ran out before it reached any unit,
//!  and the words of a work that was not handed over.
//! Why:
//!  These sentences stood in two files of their own beside the rendering of every failure,
//!  and the layer that asked a manager to start a unit is deleted
//!  (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`,
//!  `:134` to `:143`);
//!  the words stay because a start the wrapper asks a manager for still has to name what happened
//!  (`server_start_through_the_service_manager.rs` of the program library),
//!  and the rendering of every failure is at the line bound the repository linter enforces,
//!  so its words live in files beside it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // landing/serviceMessagesOfAStartTheManagerDidNotFinish.ts
//! export const didNotStart = (unit, answer, asked): string => `${whatTheManagerSaid(unit, answer)}, and ${whatThisCommandAsked(unit, asked)}.`;
//! ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ManagerLastWords;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::RequestedStart;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_messages_what_a_failure_gives_a_person::NOTHING_CHANGED;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_messages_what_a_failure_gives_a_person::STATUS_COMMAND;

/// What:
///  The clause for a wait that ended without a greeting.
/// Why:
///  Two clauses,
///  one per remembered fact,
///  so the sentence can be checked against the table cell it came from,
///  and no cell says something the wait did not learn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// didNotStart(unit, answer, asked) // 'the service manager says cli-git@3f9a.service is activating, so a start of it is under way, and this command asked it for nothing itself'
/// ```
pub(crate) fn did_not_start(
    unit: Option<&str>,
    answer: &ManagerLastWords,
    asked: RequestedStart,
) -> String {
    let Some(named) = unit else {
        return String::from(
            "no service manager could be asked about this worktree's commit service, so nothing started it",
        );
    };
    return format!(
        "{}, and {}",
        what_the_manager_said(named, answer),
        what_this_command_asked(named, asked)
    );
}

/// What:
///  What the manager last said,
///  in a clause.
/// Why:
///  A unit the manager reports as `activating` is one whose start is under way,
///  and saying so is the fact that keeps a stuck start from reading as a start nobody asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// whatTheManagerSaid(unit, answer) // 'the service manager says cli-git@3f9a.service is activating, so a start of it is under way'
/// ```
fn what_the_manager_said(
    unit: &str,
    answer: &ManagerLastWords,
) -> String {
    return match answer {
        ManagerLastWords::State(state) if state == "activating" => {
            format!("the service manager says {unit} is activating, so a start of it is under way")
        }
        ManagerLastWords::State(state) => format!("the service manager says {unit} is {state}"),
        ManagerLastWords::NotHeld => {
            format!("the service manager answered that it holds no such unit, {unit}")
        }
        ManagerLastWords::Silent => format!("the service manager gave no answer about {unit}"),
    };
}

/// What:
///  What this command asked the manager for,
///  in a clause.
/// Why:
///  "itself" carries the one thing the client knows and the reader needs:
///  what this command asked,
///  never what any other connection or person asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// whatThisCommandAsked(unit, asked) // 'this command asked it to start cli-git@3f9a.service'
/// ```
fn what_this_command_asked(
    unit: &str,
    asked: RequestedStart,
) -> String {
    return match asked {
        RequestedStart::Nothing => String::from("this command asked it for nothing itself"),
        RequestedStart::Start => format!("this command asked it to start {unit}"),
        RequestedStart::ResetAndStart => {
            format!("this command asked it to forget that {unit} failed and then to start it")
        }
        RequestedStart::Restart => format!("this command asked it to restart {unit}"),
    };
}

/// What:
///  The failure a hand-off reports for a wait that ended without a greeting,
///  or nothing when the failure is another one.
/// Why:
///  The reason is the two facts the wait remembered,
///  so it is worded here where they are,
///  and the hand-off keeps the one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// workNotHandedOver(failure) // { kind: 'work-not-handed-over', reason } | undefined
/// ```
pub(crate) fn work_not_handed_over(
    failure: &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure
) -> Option<crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure>{
    let crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure::DidNotStart {
        unit,
        answer,
        asked,
    } = failure
    else {
        return None;
    };
    return Some(
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure::WorkNotHandedOver(
            format!(
                "the commit service did not start: {}",
                did_not_start(unit.as_deref(), answer, *asked)
            ),
        ),
    );
}

/// What:
///  The words for a commit the user service manager never answered about.
/// Why:
///  The time the exchange was given is the fact the person can act on,
///  so the words name it,
///  say plainly that it says nothing about whether the manager is there,
///  and give the one step that ends it:
///  running the commit again,
///  which is safe because no request of this one was written.
///  The commit was not made and nothing lands later by itself.
///  A service of this worktree that was already running is the one thing the reader can look at,
///  so its state is asked about only for that reader:
///  the status command answers that question and names the address it answers at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `The user service manager did not answer within the ${seconds} seconds one exchange with it is given, so this commit was not made. ...`
/// ```
pub(crate) fn did_not_answer(waited: std::time::Duration) -> String {
    let seconds: u64 = waited.as_secs().max(1);
    return format!(
        "The user service manager did not answer within the {seconds} seconds one exchange with it is given, so this \
         commit was not made, and nothing of it was written: no request reached the commit service, so there is nothing \
         that could land later by itself. That silence says nothing about whether the manager is there: it may be busy, \
         stopped, or waiting on something else of its own. Run the commit again, which asks the manager again and sets \
         this worktree's service up then. If a service of this worktree was already running before this commit, \
         `{STATUS_COMMAND}` says whether it still answers and names the address it answers at. {NOTHING_CHANGED}"
    );
}

/// Controls for the words of a start the manager did not finish stay out of the release executable.
#[cfg(test)]
#[path = "service_messages_of_a_start_the_manager_did_not_finish_tests.rs"]
mod tests;
