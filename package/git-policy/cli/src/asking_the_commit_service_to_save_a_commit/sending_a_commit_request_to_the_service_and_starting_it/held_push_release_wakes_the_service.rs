//! What:
//!  The wake a command gives the commit service when it releases a held push by itself:
//!  the record became runnable,
//!  and the service that makes it has to look.
//! Why:
//!  A held record is promoted only by the command that landed the commit,
//! and that command woke the service itself.
//! A command that settles a record from the verdict a dead command left is not the command that landed the commit,
//! so nothing else would tell the service the push is now runnable,
//! and the branch's backup would wait for the next commit,
//! which may never come
//! (`doc/handover/questions-for-the-owner.md`,
//! "A commit whose command died before its checks ran now stays local").
//! The wake is best effort:
//! a machine with no service to reach leaves the record in `pending`,
//! where the next service to look makes it
//! (`service_claim_watch.rs`),
//! and the line the command printed says exactly that.
//! The seam is injected so a control never reaches a service or the session bus,
//! as the push line's own proof is
//!  (`held_push_commit_on_the_remote.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! wakeTheService(gitDir); // route from the environment, start, wake; a failure is not the command's
//! ```

use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_route::{
    Route,
    route_from_environment,
};
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_settings_and_watches::{
    Activation,
    ClientConfig,
};
/// Import the wake that answers what became of it.
/// What:
///     `wake_and_answer` sends the wake and returns a `Woken` value instead of dropping it.
/// Why:
///     The line about a queued push says whether a service read the wake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wakeAndAnswer } from './serviceClientWake';
/// ```
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_wake::wake_and_answer;
/// Import the cases of what became of a wake.
/// What:
///     `Woken` says whether the service read,
/// refused or never took the line.
/// Why:
///     Only `Taken` proves a service has seen the repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Woken } from './serviceClientWhatBecameOfAWake';
/// ```
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_what_became_of_a_wake::Woken;
/// Import the one word each failure goes by.
/// What:
///     `failure_code` names a `ClientFailure` in one hyphenated word.
/// Why:
///     The sentences a failure renders speak of a commit that was not made,
///     and a queued push is of one that was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { failureCode } from './serviceMessagesOfAFailure';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_of_a_failure::failure_code;
/// Import the failures of reaching a service.
/// What:
///     `ClientFailure` is the set of ways a request to the service can fail.
/// Why:
///     Each is worded for the line about a queued push.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ClientFailure } from './serviceMessages';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure;
/// The one step that starts this worktree's service and reports a start that sent no greeting.
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_server_start_by_the_wrapper::start_the_server_of;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::HEARTBEAT_SILENCE;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::{
    ANSWER_CEILING,
    HAND_OVER_GREETING_WAIT,
    SHORT_EXTRA_WAIT,
    WITHDRAW_CEILING,
    waiting_notice_after,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::path::Path;

/// What:
///  What the wake of one command showed about the commit service of a repository.
///  It is an `enum`:
///  a value that is exactly one of these cases,
///  each carrying its own data,
///  like a TypeScript discriminated union (a `bool` could not say why).
/// Why:
///   The line about a queued push says only what was looked at,
///  and the wake is the one question a command already asks a service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WakeAnswer = { kind: 'read' } | { kind: 'not-read' | 'no-service'; why: string } | { kind: 'no-way' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WakeAnswer {
    /// A service read the wake and closed the connection.
    Read,
    /// A service was reached and did not take the wake;
    /// `why` says what it did instead.
    NotRead {
        /// What the service did instead,
        /// in words a person reads.
        why: String,
    },
    /// No service could be reached or started;
    /// `why` says what the attempt met.
    NoService {
        /// What the attempt met,
        /// in words a person reads.
        why: String,
    },
    /// This command has no address to reach a service at,
    /// so nothing was asked.
    NoWayToAsk,
}

/// What:
///  What a failed attempt to reach a service met,
///  as a clause of the line about a queued push.
/// Why:
///   That line is about a commit that was made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whyNoService = (failure: ClientFailure): string => ...;
/// ```
pub(crate) fn why_no_service(failure: &ClientFailure) -> String {
    // What: `match` picks by the case; `{ .. }` ignores the data the case carries.
    // Why:  The two a command meets when no service runs are said in words; the rest by their one word.
    return match failure {
        ClientFailure::DidNotStart {
            ..
        } => String::from("a commit service was started and sent no greeting"),
        ClientFailure::NothingAnswered {
            ..
        } => String::from("nothing answered at the service's address"),
        other => format!("the attempt ended as `{}`", failure_code(other)),
    };
}

/// What:
///  How a command tells the commit service to look at a repository now.
/// Why:
///   The step reaches a socket,
/// a service manager and the session bus,
/// and a control of the held line must do none of those.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface WakeTheService { wake(gitDir: string): void }
/// ```
pub trait WakeTheService {
    /// Says that a repository has a runnable record now,
    /// and answers what became of saying it.
    fn wake(
        &self,
        git_dir: &Path,
    ) -> WakeAnswer;

    /// What:
    ///  Says that the push records `records` can no longer run,
    ///  so the service gives up the programs and transport settings it holds against them.
    /// Why:
    ///   A record a command settles here is one the service learns nothing about from the queue,
    /// and the values it was given live in the service's memory alone (`push_record_waiting_for_its_programs`).
    /// Best effort,
    /// as the wake is.
    fn forget_programs(
        &self,
        git_dir: &Path,
        records: &[String],
    );
}

/// What:
///  The wake through this process's environment,
/// as a commit's hand-off makes it.
/// Why:
///   A released push is handed over exactly as a landed commit's push is,
/// so both find the service the same way,
/// and the command that printed the queued line has done its part even when the wake fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AskTheService implements WakeTheService { wake(gitDir) { const route = route(gitDir); if (route?.host) start(route.host.server()); config().wake(gitDir) } }
/// ```
pub struct AskTheService<'a> {
    /// The Git this command runs,
    /// which the route is about.
    pub context: &'a GitContext,
}

/// What:
///  The settings a command reaches a route's service with.
/// Why:
///  The wake and the forget reach the same service the same way,
///  so one builder keeps their bounds the same,
///  and the forget's own order is read without a second copy of them.
fn client_config(route: &Route) -> ClientConfig {
    return ClientConfig {
        started_by_this_command: false,
        address: route.address.clone(),
        activation: Activation::for_host(route.host.as_ref()),
        // The held push's record is durable, so the wake waits the hand-over's own greeting bound.
        start_wait: HAND_OVER_GREETING_WAIT,
        heartbeat_silence: HEARTBEAT_SILENCE,
        // What: No process of this program is a unit any more, so nothing watches a manager's answer about one.
        // Why:  The command that starts the service waits for its greeting itself (`service_server_start_by_the_wrapper.rs`).
        start_watch: None,
        keep_fresh: None,
        answer_ceiling: ANSWER_CEILING,
        withdraw_ceiling: WITHDRAW_CEILING,
        waiting_notice_after: waiting_notice_after(),
        extra_wait: SHORT_EXTRA_WAIT,
        start_ceiling: HAND_OVER_GREETING_WAIT,
    };
}

/// What:
///  Tells the service of `route` that the push records `records` can no longer run,
///  starting nothing and writing nothing about the worktree before it asks.
/// Why:
///   The message is told only to a service that already runs:
/// a worktree whose service is down has no memory for the values to be given up from.
///  Nothing starts on a connection,
///  because a command starts the service itself and a connection that finds no address starts none;
///  so this asks the address and no manager,
///  and it writes no unit file of any worktree.
///  A command that only settles a record therefore reads nothing about a worktree's service files
///  (the low a Claude Sonnet review of this branch left).
/// The route is a parameter so a control can hand one whose directory holds no service,
/// and prove that order with no session bus
/// (`a_forget_for_a_service_that_is_not_running_starts_nothing`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// forgetProgramsThrough(route, gitDir, recordIds); // ask the address, then tell only a running service
/// ```
fn forget_programs_through(
    route: &Route,
    git_dir: &Path,
    records: &[String],
) {
    if records.is_empty() {
        return;
    }
    let config: ClientConfig = client_config(route);
    if !crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_wake::a_service_is_running(&config) {
        return;
    }
    // The service asked above is the one told, so nothing here waits for a start or reports one.
    let _forgotten: Result<
        (),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure,
    > = crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_wake::forget_programs(&config, git_dir, records);
}

impl WakeTheService for AskTheService<'_> {
    fn wake(
        &self,
        git_dir: &Path,
    ) -> WakeAnswer {
        let Some(route) = route_from_environment(self.context.real_git.as_path(), git_dir) else {
            return WakeAnswer::NoWayToAsk;
        };
        // What: `if let ... && let Err(..)` runs the block only when there is a host and starting it failed.
        // Why:  A service that did not start is the answer, with the words the failure renders.
        if let Some(host) = route.host.as_ref()
            && let Err(failure) = start_the_server_of(host)
        {
            return WakeAnswer::NoService {
                why: why_no_service(&failure),
            };
        }
        let config: ClientConfig = client_config(&route);
        // The wake's own lines are not the command's report, and a service that cannot be reached is not its failure.
        let mut silent: std::io::Sink = std::io::sink();
        // What: `match` on the `Result`: the service's side of the wake, or the failure to reach one.
        // Why:  Both are said; neither is the command's failure.
        return match wake_and_answer(&config, git_dir, None, &[], &mut silent) {
            Ok(Woken::Taken) => WakeAnswer::Read,
            Ok(other) => WakeAnswer::NotRead {
                why: other.why_nothing_took_it(),
            },
            Err(failure) => WakeAnswer::NoService {
                why: why_no_service(&failure),
            },
        };
    }

    fn forget_programs(
        &self,
        git_dir: &Path,
        records: &[String],
    ) {
        // Nothing to forget costs no connection, and most commands that look at a repository settle no record at all.
        if records.is_empty() {
            return;
        }
        let Some(route) = route_from_environment(self.context.real_git.as_path(), git_dir) else {
            return;
        };
        forget_programs_through(&route, git_dir, records);
    }
}

/// What:
///  A caller that asks nothing of any service:
/// a control,
/// and a command with no repository to wake one for.
/// Why:
///   The line the person reads is about the record's own state,
/// and it must be readable where no service exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nothingWoken = { wake() {} };
/// ```
pub struct NothingWoken;

impl WakeTheService for NothingWoken {
    fn wake(
        &self,
        _git_dir: &Path,
    ) -> WakeAnswer {
        return WakeAnswer::NoWayToAsk;
    }

    fn forget_programs(
        &self,
        _git_dir: &Path,
        _records: &[String],
    ) {
    }
}

/// Controls of the wake stay out of the release executable.
#[cfg(test)]
#[path = "held_push_release_wakes_the_service_tests.rs"]
mod tests;
