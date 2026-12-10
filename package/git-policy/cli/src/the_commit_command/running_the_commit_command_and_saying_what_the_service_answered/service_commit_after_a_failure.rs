//! What:
//!  What a commit does when the service answered without landing it:
//!  the words for content a prune removed,
//!  and the aftermath of a service that went silent,
//!  failed,
//!  or could not be reached after the request was sent.
//! Why:
//!   Every one of these endings is the commit's,
//!  and each needs the same facts about the attempt:
//!  what was prepared,
//!  what the person typed,
//!  and which commit the request named.
//!  They sit beside the commit path and not in it,
//!  because that path is at the file limit the repository linter enforces
//!  (`monochromatic-lint.config.jsonc`,
//!  `rust/max-lines`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! return answerAfterFailure({ failure, sent, ready, invocation, ... }) // the commit the journal names, or the failure's own words
//! ```

use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_transaction::{
    CommitInvocation,
    TransactionStop,
};
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_amend_replayed_the_commit_made_again::AmendedCommit;
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_commit_input_notes_and_embedded_commit::Embedded;
use crate::the_background_commit_helper::sending_the_commit_request_and_settling_what_landed::service_commit_looking_for_what_landed::journal_of_request;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::service_landed_aftermath::ServiceCommit;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::service_landed_aftermath::{
    LandedAftermath,
    after_a_silent_or_failed_service,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure;
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_prepare_ready_shapes::{NativeInputs, Ready};
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_pruned::the_objects_it_names_are_gone;
use crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::PolicyEvent;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_settings_and_watches::ClientConfig;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::CommitRequest;
use std::path::{
    Path,
    PathBuf,
};

/// What a commit knows about the attempt the service did not land.
pub(crate) struct FailedAttempt<'a> {
    /// What the service answered.
    pub failure: ClientFailure,
    /// What the attempt sent.
    pub sent: &'a CommitRequest,
    /// The events the preparation captured.
    pub events: &'a [PolicyEvent],
    /// The preparation the attempt read.
    pub ready: &'a Ready,
    /// The invocation whose commit this is.
    pub invocation: &'a CommitInvocation<'a>,
    /// The native inputs of the commit line.
    pub native_inputs: &'a NativeInputs,
    /// The branch value the commit was made on.
    pub first_parent: &'a str,
    /// The file holding a typed message,
    /// when one was kept.
    pub fixed_message: Option<&'a PathBuf>,
    /// The commit the service built from the request,
    /// when it did.
    pub embedded_in_use: Option<&'a Embedded>,
    /// The amend whose change became a new commit,
    /// when the branch moved.
    pub amended_as_new: Option<&'a AmendedCommit>,
    /// The commits earlier attempts prepared and left behind.
    pub unlanded: &'a [String],
    /// The identity the request was sent with.
    pub request_id: &'a str,
    /// How to reach the service afterwards.
    pub config: &'a ClientConfig,
}

/// What:
///  The ending of a request whose objects a prune removed from the repository.
/// Why:
///  The service answers `unavailable` when a commit it was told to land names an object that is gone,
///  and the worktree is not read again to make that commit:
///  the person is told that the content it captured is no longer there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new TransactionStop(render(ClientFailure.ContentPruned))
/// ```
pub(crate) fn content_was_pruned() -> TransactionStop {
    return crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_transaction::client_stop(ClientFailure::ContentPruned);
}

/// What:
///  The ending of a request the service answered without landing,
///  after the journal was asked whether the commit landed anyway.
/// Why:
///  A commit that landed before its answer was lost is reported as the commit it made,
///  and every other ending is the failure's own words,
///  so nothing is reported as not made when the branch shows it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// afterASilentOrFailedService(failure, { ...landed, journal: journalOfRequest(sent), commit: sent.commit })
/// ```
///
/// # Errors
///
/// `TransactionStop` with the failure's own words when nothing landed.
pub(crate) fn answer_after_a_failure(
    attempt: FailedAttempt<'_>
) -> Result<ServiceCommit, TransactionStop> {
    // What: The commit this request built, named as Git's own summary line named it.
    // Why:  A refusal of a commit whose object exists says what stands and names it (`service_messages.rs`),
    //       and the name a person can match against the line above it is the one Git printed,
    //       which the wrapper reproduces with the function its own summary line uses (issue 6290).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failure = built ? { kind: 'unavailable', built: shortName(context, cwd, store, config, built) } : attempt.failure;
    // ```
    let failure: ClientFailure = match attempt.failure {
        ClientFailure::Unavailable {
            built: Some(commit),
            cause,
        } => ClientFailure::Unavailable {
            built: Some(
                crate::the_background_commit_helper::sending_the_commit_request_and_settling_what_landed::service_commit_requests_and_landing_report::abbreviated_name(
                    attempt.invocation,
                    attempt.native_inputs,
                    commit.as_str(),
                ),
            ),
            // What: the cause the service stated, kept beside the shortened name.
            // Why:  the sentence a person reads for a record that could not be written must survive this shortening
            //       unchanged (issue 6289).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // cause,
            // ```
            cause,
        },
        other => other,
    };
    // Content a prune removed is its own ending: the service answered that the commit names an object that is gone, and the
    //  worktree is not read again to make that commit.
    if matches!(failure, ClientFailure::Unavailable { .. })
        && the_objects_it_names_are_gone(
            attempt.invocation.context,
            attempt.ready.repository.as_path(),
            attempt.sent,
            &attempt.native_inputs.capture.layout,
        )
    {
        return Err(content_was_pruned());
    }
    let journal: Option<PathBuf> = journal_of_request(attempt.sent);
    let config: ClientConfig = attempt.config.clone();
    return after_a_silent_or_failed_service(
        failure,
        LandedAftermath {
            invocation: attempt.invocation,
            ready: attempt.ready,
            events: attempt.events.to_vec(),
            native_inputs: attempt.native_inputs,
            commit: attempt.sent.commit.as_deref(),
            first_parent: attempt.first_parent.to_string(),
            fixed_message: attempt.fixed_message,
            embedded_in_use: attempt.embedded_in_use,
            amended_as_new: attempt.amended_as_new,
            unlanded: attempt.unlanded,
            request_id: attempt.request_id,
            journal: journal.as_deref() as Option<&Path>,
            config,
        },
    );
}
