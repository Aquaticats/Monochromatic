//! What:
//!  The plain failure a person reads for each code the service answers with,
//!  the read-only one that says whether a repository move froze this repository,
//!  and how many times the service builds a batch again before it reports a branch that keeps changing.
//! Why:
//!  The service answers with a code and nothing a person can read;
//!  this is the one place a code becomes a sentence of `service_messages.rs`,
//!  so the waiting path never spells the words and no two paths can disagree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const failureFor = (code: FailureCode, request: CommitRequest): ClientFailure => { ... };
//! ```

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    CommitRequest,
    FailureCode,
};
use std::path::Path;

/// How many times a batch is built again when the branch moved under it before the failure is reported.
pub const LANDING_ATTEMPTS: usize = 3;

/// What:
///  The failure for a repository whose filesystem is read-only:
/// the frozen-move one when the state of a repository move says it froze this repository,
/// the plain read-only one otherwise.
/// Why:
///  The sentence about a move is told only when the move's own record says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readOnlyFailure(repository, stateFolder)
/// ```
pub fn read_only_failure(
    repository: &str,
    state_folder: Option<&Path>,
) -> ClientFailure {
    if let Some(folder) = state_folder
        && crate::rules_about_what_a_command_may_do::checking_the_repository_link::repository_move_freeze::freeze_covers(
            folder,
            Path::new(repository),
        )
    {
        return ClientFailure::RepositoryFrozen(repository.to_string());
    }
    return ClientFailure::RepositoryReadOnly(repository.to_string());
}

/// What:
///  The user-facing failure for a code the service gave,
///  and the cause the service stated itself for it.
/// Why:
///   The code says which kind of refusal it was,
///  and the cause,
///  where the service sent one,
///  is the sentence that names what to repair;
///  a service of an older release sends none,
///  which keeps the words the code always had.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// failureFor(code, request, cause)
/// ```
pub fn failure_for(
    code: FailureCode,
    request: &CommitRequest,
    cause: Option<String>,
) -> ClientFailure {
    let repository: String = request.repository.display().to_string();
    return match code {
        FailureCode::RepositoryFull => ClientFailure::RepositoryFull(repository),
        FailureCode::RepositoryReadOnly => read_only_failure(
            repository.as_str(),
            crate::rules_about_what_a_command_may_do::checking_the_repository_link::repository_move_freeze::move_state_folder().as_deref(),
        ),
        FailureCode::PermissionDenied => ClientFailure::PermissionDenied(repository),
        FailureCode::IndexInUse => ClientFailure::IndexInUse(String::from("Another program")),
        FailureCode::ReferenceLocked => ClientFailure::ReferenceLocked {
            branch: request.reference.short().spoken(),
            words: String::new(),
        },
        FailureCode::Rejected => ClientFailure::Refused,
        FailureCode::BranchKeepsChanging => ClientFailure::BranchKeepsChanging {
            branch: request.reference.short().spoken(),
            times: LANDING_ATTEMPTS,
        },
        FailureCode::BranchMoved => ClientFailure::BranchMoved {
            branch: request.reference.short().spoken(),
        },
        FailureCode::StepTooSlow => ClientFailure::StepTooSlow,
        FailureCode::Unavailable => ClientFailure::Unavailable {
            // The commit the service was asked about, when this command built one before it asked:
            // its object is in the repository, and a refusal must not deny it (`service_messages.rs`).
            built: request.commit.clone(),
            // What: the sentence the service stated for this refusal, and nothing when it stated none.
            // Why:  a refusal it can explain names the cause to the person who typed the command (issue 6289).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // cause,
            // ```
            cause,
        },
    };
}
