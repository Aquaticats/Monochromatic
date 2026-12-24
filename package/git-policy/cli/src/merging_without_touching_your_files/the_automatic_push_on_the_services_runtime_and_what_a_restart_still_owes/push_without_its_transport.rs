//! What:
//!  The words a service push stops with when the transport settings of the command that asked for it are gone.
//! Why:
//!  A service holds those settings only in its memory:
//! `GIT_SSH`,
//! `GIT_SSH_COMMAND` and `GIT_PROXY_COMMAND` are whole command lines that can hold a password,
//! so nothing of them is written and a service that restarted has none of
//!  them (`push_record_waiting_for_its_programs`).
//! A push whose command chose its transport must then stop rather than run through the manager's environment:
//! that would speak a way its person did not ask for,
//! and may carry none of the credentials the chosen way needs.
//!  A value that is not text never reached the service for the same reason,
//! and the words say which of the two it was,
//!  so a reader is not sent looking for a restart that never happened.
//!  The words therefore say what is gone,
//! that nothing was sent through another transport,
//! and the one command that pushes the branch:
//! the same refspec the service would have used,
//! run from the shell that still has the settings.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const words = await wordsOfAPushWithoutItsTransport(git, item); // a skip's text, shown by the person's next command
//! ```

use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::pushing_a_landed_commit::{
    Planned,
    push_arguments,
};
use crate::merging_without_touching_your_files::the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes::auto_push_awaiting::plan_named_push_awaiting;
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::PushGit;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote;

/// What:
///  Why the transport settings of the command that asked for a push are not there.
/// Why:
///   The person's next step depends on which one it is:
/// after a restart the settings are held nowhere and the one command pushes the branch,
/// while a value this release cannot write in a line has to be pushed by hand from that shell every time,
/// so the words must not send its reader looking for a restart that never happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TransportGone = 'theServiceWasStartedAgain' | 'theValueCouldNotTravel';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransportGone {
    /// The service that held the settings was started again,
    /// or the command never reached it,
    /// so nothing of them is left.
    TheServiceWasStartedAgain,
    /// The command set one of the names to a value that is not text,
    /// which a protocol line cannot carry,
    /// so that value never reached the service.
    TheValueCouldNotTravel,
}

/// What:
///  Why a push that chose its transport must stop here,
///  or nothing when it may run.
/// Why:
///   The record on disk is the only thing left that says the command chose a transport,
/// so the answer is read from it and from the list this service holds for it:
/// a service that was started again holds no list,
/// and a value that is not text never reached it,
/// while a list that holds the chosen value lets the push run.
/// The decision sits beside the words it chooses,
/// so both are read together and neither has to be reconstructed where the push is run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gone = (held, transport) => !transport ? undefined : held === undefined ? 'theServiceWasStartedAgain' : held.notText.some(isTransportName) ? 'theValueCouldNotTravel' : undefined;
/// ```
pub fn gone(
    held: Option<&crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::PushPrograms>,
    transport: bool,
) -> Option<TransportGone> {
    if !transport {
        return None;
    }
    let Some(programs) = held else {
        return Some(TransportGone::TheServiceWasStartedAgain);
    };
    let mut unspellable: bool = false;
    for name in &programs.not_text {
        if crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::TRANSPORT
            .contains(&name.as_str())
        {
            unspellable = true;
            break;
        }
    }
    return if unspellable {
        Some(TransportGone::TheValueCouldNotTravel)
    } else {
        None
    };
}

/// What:
///  The words a push is skipped with,
///  because the transport settings of the command that asked for it are gone.
/// Why:
///   The person must learn three things:
/// which push stopped,
/// why its settings are gone rather than merely unavailable,
/// and the command that pushes without them.
/// The command is the push the service would have made,
/// against the branch as it stands,
/// so the person runs exactly what they asked for in the first place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `the push of ${branch} of ${repository} was not made: ... run: ${git push ...}`
/// ```
pub async fn words(
    git: &PushGit,
    item: &WorkItem,
    gone: TransportGone,
) -> String {
    let command: Option<String> = push_command(git, item).await;
    // The command is the last line and on its own, so a person copies one line and a control can run exactly what is printed.
    let repository: String = item.repository.display().to_string();
    let run: String = match command {
        Some(printed) => format!("\nRun this in {repository}: {printed}"),
        // A branch with no upstream and no `origin` has nowhere to be pushed, so no command names a way out and the words say
        //  only what happened; the push this replaces would have been skipped for the same reason.
        None => String::from(
            "\nThis branch names no remote to push to, so give it one and push it yourself.",
        ),
    };
    let reason: &str = match gone {
        TransportGone::TheServiceWasStartedAgain => {
            "The command that asked for it set GIT_SSH, GIT_SSH_COMMAND or GIT_PROXY_COMMAND, and those settings are held only in \
             the memory of the commit service; the service that holds this push has been started again since, or the command \
             that asked could not reach it, so the settings are gone, and nothing was sent through another transport."
        }
        TransportGone::TheValueCouldNotTravel => {
            "The command that asked for it set GIT_SSH, GIT_SSH_COMMAND or GIT_PROXY_COMMAND to a value that is not valid text, \
             and a request to the commit service is a line of text, so that value could not travel with the push's request: this \
             push was not made, and nothing was sent through another transport."
        }
    };
    return format!(
        "the push of {branch} of {repository} was not made. {reason}{run}",
        branch = item.branch_ref,
        repository = repository,
        run = run
    );
}

/// What:
///  The command that pushes this branch from a shell,
///  with its arguments quoted for a shell.
/// Why:
///  The person pastes it,
/// so every argument is quoted as the shell reads it,
/// and the arguments are the ones the service's own push would have run (`push_arguments`),
/// so the command sends what that push would have sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plan = await planNamedPush(git, branchRef); return plan.kind === 'push' ? 'git ' + pushArguments(branchRef, plan.sent, plan.setUpstream).map(quote).join(' ') : undefined;
/// ```
async fn push_command(
    git: &PushGit,
    item: &WorkItem,
) -> Option<String> {
    // The plan is the service's own, asked of the local repository only: it names the remote and the refspec, and it starts
    //  nothing that reaches the network.
    let planned: Planned =
        plan_named_push_awaiting(
            git,
            item.branch_ref.as_str(),
            item.oid.as_str(),
            &mut std::io::sink(),
        )
        .await
        .ok()?;
    let (sent, set_upstream): (crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::pushing_a_landed_commit::Sent, bool) = match planned {
        Planned::Skip(_) => return None,
        Planned::Push {
            sent,
            set_upstream,
            ..
        } => (sent, set_upstream),
    };
    let arguments: Vec<String> = push_arguments(item.branch_ref.as_str(), &sent, set_upstream);
    let mut quoted: Vec<String> = vec![String::from("git")];
    for argument in &arguments {
        quoted.push(shell_quote(argument.as_bytes()));
    }
    return Some(quoted.join(" "));
}

/// The controls of the words and of the command they name are in the sidecar.
#[cfg(test)]
#[path = "push_without_its_transport_tests.rs"]
mod tests;
