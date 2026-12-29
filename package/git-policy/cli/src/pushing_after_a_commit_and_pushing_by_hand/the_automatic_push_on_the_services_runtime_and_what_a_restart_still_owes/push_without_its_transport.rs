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
    AutoPushResult,
    held_back_result,
    push_arguments,
};
/// Import the records that say which commits the service holds back.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_holding::{
    blocked_verdicts,
    undecided_commits,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_held_back_by_a_blocked_commit::WhereThePushStops;
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::run_query_awaiting;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes::deciding_what_a_push_would_send::{
    Prepared,
    prepare_push_awaiting,
};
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
    let repository: String = item.repository.display().to_string();
    let run: String = what_the_person_can_do(git, item, repository.as_str()).await;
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

/// The commit the branch names now,
/// or why Git answers none.
async fn commit_the_branch_names_awaiting(
    git: &PushGit,
    branch_ref: &str,
) -> Result<String, String> {
    let asked: String = format!("{branch_ref}^{{commit}}");
    let arguments: Vec<std::ffi::OsString> = ["rev-parse", "--verify", "--quiet", asked.as_str()]
        .iter()
        .map(std::ffi::OsString::from)
        .collect();
    let answer = match run_query_awaiting(git, &arguments).await {
        Ok(answer) => answer,
        Err(error) => return Err(error.to_string()),
    };
    if answer.code != Some(0) {
        return Err(format!("{branch_ref} names no commit"));
    }
    return Ok(String::from_utf8_lossy(answer.stdout.as_slice())
        .trim()
        .to_owned());
}

/// The words for a push that could not be planned.
fn could_not_be_asked(why: &str) -> String {
    return format!("\nWhere this push would go could not be read: {why}");
}

/// What:
///  What the person can do about the push that was not made:
///  the command that makes it,
///  or why there is none.
/// Why:
///   The questions are the service's own,
///  asked with its code (`prepare_push_awaiting`) and of the same records:
///  a commit a gate refused or still checks is not in the command,
///  and a push the plan skips gives the plan's own reason.
///  The person pastes the command,
///  so every argument is quoted as the shell reads it,
///  and it stands alone at the end of the last line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = await preparePush(git, branchRef, await tipOf(branchRef), blockedVerdicts(work), undecidedCommits(work, branchRef), sink);
/// ```
async fn what_the_person_can_do(
    git: &PushGit,
    item: &WorkItem,
    repository: &str,
) -> String {
    // The plan asks the local repository only and starts nothing that reaches the network.
    let tip: String = match commit_the_branch_names_awaiting(git, item.branch_ref.as_str()).await {
        Ok(found) => found,
        Err(why) => return could_not_be_asked(why.as_str()),
    };
    let work: std::path::PathBuf = work_directory(item.git_dir.as_path());
    // What: The undecided records are read before the refused ones, as the push's own job reads them.
    // Why:  A gate writes its refusal into the held record and its durable verdict record before it gives the held record up
    //       (`work_item_holding.rs`, `service_handoff.rs`), so a refusal between these two reads is still in one list;
    //       reading the refused list first could miss a commit the gate refuses before the undecided read.
    let undecided: Vec<String> = undecided_commits(work.as_path(), item.branch_ref.as_str());
    let blocked = blocked_verdicts(work.as_path());
    let mut said: Vec<u8> = Vec::new();
    let prepared = prepare_push_awaiting(
        git,
        item.branch_ref.as_str(),
        tip.as_str(),
        blocked.as_slice(),
        undecided.as_slice(),
        &mut said,
    )
    .await;
    let ready = match prepared {
        Ok(Prepared::Send(ready)) => ready,
        Ok(Prepared::AlreadyHeld(remote)) => {
            return format!(
                "\nThe remote {remote} already holds what this branch names, so there is nothing to push."
            );
        }
        Ok(Prepared::Nothing(result)) if result.shown.is_empty() => {
            return String::from(
                "\nThis branch names no remote to push to, so give it one and push it yourself.",
            );
        }
        Ok(Prepared::Nothing(result)) => return format!("\n{}", result.shown),
        Err(error) => return could_not_be_asked(error.to_string().as_str()),
    };
    let mut quoted: Vec<String> = vec![String::from("git")];
    for argument in &push_arguments(
        ready.refspec.source.as_str(),
        &ready.sent,
        ready.refspec.set_upstream,
    ) {
        quoted.push(shell_quote(argument.as_bytes()));
    }
    let printed: String = quoted.join(" ");
    if ready.stop == WhereThePushStops::Nothing {
        return format!("\nRun this in {repository}: {printed}");
    }
    // What: The line the service holds the branch back with, and then the command for the commit that may go.
    // Why:  A command that sent the whole branch would publish what a gate refused or still checks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return heldBackLine + '\nOnly ' + pinned + ' and what is below it may go. Run this in ' + repository + ': ' + printed;
    // ```
    let held: AutoPushResult =
        held_back_result(ready.pushed_ref.as_str(), &ready.stop, &mut std::io::sink());
    return format!(
        "\n{}\nOnly the commit {} and what is below it may go. Run this in {repository}: {printed}",
        held.shown, ready.pinned
    );
}

/// The controls of the words and of the command they name are in the sidecar.
#[cfg(test)]
#[path = "push_without_its_transport_tests.rs"]
mod tests;
