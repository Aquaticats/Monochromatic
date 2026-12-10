//! What:
//!  Which end of a commit's scratch tree a submitted request leaves it to.
//! Why:
//!  The tree holds the private index and the conclusion copies a landing reads,
//!  so it is removed by the service that took the request,
//!  once that landing is over.
//!  A client that removed it because a submission failed would take those from under a landing
//!  that is still running,
//!  and an unanswered request is not proof that nothing took it.
//!  Kept in a file of its own because the commit path is at its line bound.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const neverTook = (result) => result.kind === 'still-with-service' || ...;
//! ```

/// Why a submission failed.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure;
/// What a submission came to.
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_what_a_request_came_to::Submitted;

/// What:
///  Whether a submission result is a definite answer that the service never took the request,
///  so the commit's scratch tree goes back to this process and is removed as it ends.
/// Why:
///   A request the service took is one whose tree the service removes once its landing is over,
///  so this process leaves it alone.
///  An unanswered result is not proof that nothing took the request:
///  a withdrawal the service did not confirm,
///  a silence and a broken connection can all leave a branch write running,
///  and removing the tree here would take the private index and the conclusion copies
///  from under that landing.
///  Such a tree waits for the service,
///  and when no service ever collected it,
///  for the age sweep of the repository scratch directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const neverTook = (result) => result.kind === 'still-with-service' || result.kind === 'refused' || result.kind === 'did-not-start' || ...;
/// ```
pub(crate) fn the_service_never_took(result: &Result<Submitted, ClientFailure>) -> bool {
    let Err(failure) = result else { return false };
    return matches!(
        failure,
        // The service answered that it withdrew the request, so it will never land and its tree is no landing's to read.
        ClientFailure::StillWithService { .. }
            // The service refused the request before it queued it.
            | ClientFailure::Refused
            // The request never reached the service as one line: it took no part of it,
            // or not the whole of it in time,
            // so the service has no line to act on and no tree to read.
            | ClientFailure::ServiceNotReading { .. }
            // Nothing answered at the service's address, so the request was never sent.
            | ClientFailure::NothingAnswered { .. }
            // No service was reached at all, so nothing was written and nothing can be running.
            | ClientFailure::DidNotStart { .. }
            | ClientFailure::NoActivation(_)
            // The manager never answered, so the service was never asked and no landing can read this tree.
            | ClientFailure::ManagerDidNotAnswer { .. }
            | ClientFailure::OtherAccount
            | ClientFailure::NoCommonVersion
            | ClientFailure::OtherRelease
            | ClientFailure::ProgramMissing(_)
            | ClientFailure::CouldNotStart(_)
            | ClientFailure::UnitInTheWay(_)
    );
}

/// The decision is controlled in the test module.
#[cfg(test)]
#[path = "service_commit_tree_ownership_tests.rs"]
mod tests;
