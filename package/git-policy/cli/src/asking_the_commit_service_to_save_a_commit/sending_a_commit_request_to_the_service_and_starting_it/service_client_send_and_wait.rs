//! What:
//!  Sends a commit request to the resident service and waits until it is answered:
//!  the one identity every send carries,
//!  the tries a service that went silent or closed its connection is given,
//!  the renewal of the command's scratch directory while it waits,
//!  and the trace the command's timing record is filled from.
//! Why:
//!   The same identity goes with every send,
//!  so a service that landed the commit and died before answering reports it
//!  as already landed,
//!  and nothing lands twice.
//!  What a wait ends with is another file's question (`service_client_wait_for_the_answer.rs`);
//!  this one only decides whether another try follows.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const result = await submitTraced(config, request, notices, trace); // landed, or prepare again, or a ClientFailure
//! ```

use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_timing_submit::SubmitTrace;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_of_a_wait_for_the_service::silent_notice;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_client_listen_and_ask_to_retire_write_within::{
    Wrote,
    write_within,
};
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_reach_service::reach_current;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_scratch_renewal::renew_scratch;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_settings_and_watches::{
    CONNECT_PAUSE,
    ClientConfig,
    RECONNECTS,
};
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_wait_for_the_answer_state_and_end::{
    TheEndOfTheWait,
    TheWaitForTheAnswer,
};
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_what_a_request_came_to::Submitted;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_what_a_silent_service_is_doing::{
    ServiceIs,
    WatchOfASilentService,
};
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_why_withdrawn::WhyWithdrawn;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_withdraw_a_request::withdraw;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_client_messages::encode_client;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    ClientMessage,
    CommitRequest,
};
use std::io::{
    BufReader,
    Write,
};
use std::os::unix::net::UnixStream;
use std::time::Instant;

/// Tag used for diagnostics from this file.
const TAG: &str = "serviceClient";
/// What:
///  Sends a commit request and waits until it is answered.
/// Why:
///   The same identity goes with every send,
/// so a service that landed the commit and died before answering reports it
///  as already landed,
/// and nothing lands twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await submit(config, request, notices)
/// ```
pub fn submit(
    config: &ClientConfig,
    request: &CommitRequest,
    notices: &mut dyn Write,
) -> Result<Submitted, ClientFailure> {
    return submit_traced(config, request, notices, &mut SubmitTrace::default());
}

/// What:
///  `submit`,
/// leaving in `trace` how the service was reached and how long the answer took.
/// Why:
///   The wrapper's timing record states the tries,
/// the retires and the releases of the reach,
/// the queue positions the service reported and the time between the request being written and the answer;
/// the trace is filled as the send proceeds,
/// so a send that fails still reports what it did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await submitTraced(config, request, notices, trace)
/// ```
pub fn submit_traced(
    config: &ClientConfig,
    request: &CommitRequest,
    notices: &mut dyn Write,
    trace: &mut SubmitTrace,
) -> Result<Submitted, ClientFailure> {
    let began: Instant = Instant::now();
    // What: The programs this shell finds its programs through, and whether it chose the transport they reach the remote
    //  through, go with the request that asks for the push.
    // Why:  The service takes the environment the user manager started it with, which the person cannot see or change; only
    //  this process knows the shell's, and a push must not fail where the same push typed in the same shell would succeed
    //  (`push_record_waiting_for_its_programs`). They travel in the request and live in the service's memory alone: the two
    //  command lines can hold a password, so nothing of them is written anywhere.
    //  A request that already carries a list keeps it, so a caller that gave one is not overruled by this process's environment.
    let mut carried: CommitRequest = request.clone();
    if carried.programs.is_none() {
        carried.programs =
            Some(crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::of_this_process());
    }
    // The signals a waiting commit answers are watched only while it waits: a Ctrl-C before the commit exists, or after it
    //  landed, keeps the ending it has, and the actions that were in place come back with the watch.
    let stop_watch: crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_interrupted::StopWatch =
        crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_interrupted::watch_for_a_stop();
    let answered = submit_loop(config, &carried, notices, trace);
    drop(stop_watch);
    trace.total += began.elapsed();
    return answered;
}

/// The sends and the waits of `submit_traced`.
///
/// A service that does not greet is looked at before the command gives up on it,
/// and one that works is tried again
/// (`service_client_what_a_silent_service_is_doing.rs`).
///
/// The wait for the answer lasts as long as the service keeps sending,
/// and ends when the service goes silent for the silence bound or at `ANSWER_CEILING` (twenty minutes,
/// `wait_ceilings.rs`),
/// where the request is withdrawn.
/// The request is then sent again with the same identity,
/// so nothing lands twice,
/// and the command ends when every try has met silence or a closed connection.
fn submit_loop(
    config: &ClientConfig,
    request: &CommitRequest,
    notices: &mut dyn Write,
    trace: &mut SubmitTrace,
) -> Result<Submitted, ClientFailure> {
    let line: String = encode_client(&ClientMessage::Commit(Box::new(request.clone())));
    // What: The scope this client's steps are recorded under: the path of the socket it reaches, and nothing for an address
    //       that has no path of its own.
    // Why:  A control of a fixture owns that socket and no other, so the steps of this client reach its answer alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scope = scopeOfAddress(config.address);
    // ```
    let scope: Option<&std::path::Path> =
        crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_settings_and_watches::the_scope_of(config);
    // What: The identity every step of this request is recorded under, which is what tells this client's steps from the
    //        other clients of the same fixture.
    // Why:   A fixture of a threaded control sends two and three requests to one socket, and a control reads one request's
    //        steps by this text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const id = request.id;
    // ```
    let id: &str = request.id.as_str();
    let mut announced: bool = false;
    let mut breaks: usize = 0;
    // The place the person was last told.
    let mut told_place: Option<Option<usize>> = None;
    // When the request line first reached the service, which is where the wait the telling answers begins.
    let mut parked: Option<Instant> = None;
    let mut holder: Option<String> = None;
    let mut service_seen: bool = false;
    let mut last_break_was_silence: bool;
    // The scratch directory of a command that waits is renewed at once and then as often as the config says, whatever the
    //  service sends, so a wait longer than the sweep's age never has its directory swept.
    let waiting_since: Instant = Instant::now();
    let mut last_blocker: Option<String> = None;
    // Whether the service said this request is inside its stuck branch write, and when the extra wait for that write ends.
    let mut inside_write: bool = false;
    // The words of the write this command's own request is inside that the person was told last.
    let mut inside_told: Option<String> = None;
    // The wait for the answer ends here, and the extra wait for a write the request is inside ends the extra wait after it: both
    // are measured from the start of the wait, not from the moment a loop first notices them.
    let answer_deadline: Instant = waiting_since + config.answer_ceiling;
    let mut last_renewed: Option<Instant> = None;
    // What: What the looks at a service that could not be reached remember between each other.
    // Why:  Only two looks show that a process runs no more, and each failed try to reach it makes one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const watch = new WatchOfASilentService();
    // ```
    let mut watch: WatchOfASilentService = WatchOfASilentService::default();
    // When a service was first found ended, and nothing while none has been.
    let mut ended_since: Option<Instant> = None;
    loop {
        // What:
        //  A person who interrupts the commit withdraws its request.
        // Why:
        //  Native Git makes no commit when it is interrupted,
        //  and the request this command sent is the service's,
        //  so ending here would leave it to land with nobody to read the answer.
        //  The withdrawal is asked for and its answer is the command's end:
        //  a commit that landed before the signal came stays landed and says so,
        //  and one the service gives up was not made.
        if let Some((signal, sender)) = crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_interrupted::stop() {
            trace.answer_wait += waiting_since.elapsed();
            return withdraw(
                config,
                request.id.as_str(),
                last_blocker.take(),
                Instant::now(),
                WhyWithdrawn::Interrupted {
                    signal,
                    sender,
                },
            );
        }
        // What:
        //  The connection that can answer this request,
        // or the end of the command when no service can.
        // Why:
        //  A request that was already sent may have landed,
        // and failing to reach a service again cannot say it did not:
        // the service that took it may have landed it and died,
        // or a service of another release may hold it now.
        //  Such a failure therefore ends with the words for a result that is not known,
        // as a silence does,
        // and the landing path looks for the commit before it says anything
        // (`service_commit_looking_for_what_landed.rs`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reader = await reachCurrent(config); // after a send: a failure means 'not known', never 'not made'
        // ```
        let reaching_since: Instant = Instant::now();
        let mut reader: BufReader<UnixStream> = match reach_current(
            config,
            notices,
            &mut announced,
            &mut trace.reach,
            service_seen,
        ) {
            Ok(reached) => reached,
            Err(failure) => {
                // What: A service that did not greet in time is looked at before the command gives up on it; `match` on the
                //       failure leaves every other one alone.
                // Why:  A service that is alive and slow is tried again, under the same ceiling as the wait for its answer;
                //       only one that has ended, is shown to be stuck or cannot be seen ends the command.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const found = didNotGreet(failure) ? watch.lookAndSay(address, waited, notices) : { kind: 'unseen' };
                // ```
                let found: ServiceIs = match failure {
                    ClientFailure::ServiceSilent
                    | ClientFailure::NothingAnswered {
                        ..
                    }
                    | ClientFailure::DidNotStart {
                        ..
                    } => watch.look_and_say(&config.address, waiting_since.elapsed(), notices),
                    _ => ServiceIs::Unseen,
                };
                // What: Whether a manager may still be starting the service that takes the ended one's place:
                //       `get_or_insert_with(Instant::now)` stores the time of the first such finding and lends it back, and
                //       `&&` asks it only when a manager is watched.
                // Why:  A successor that is slow to greet is a slow service too, and the note names the ended one until the
                //       successor writes its own. With no manager nothing starts one, so nothing is waited for.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const successor = found.kind === 'ended' && manager && elapsed(endedSince ??= now()) < startCeiling;
                // ```
                let a_successor_is_starting: bool = matches!(found, ServiceIs::Ended { .. })
                    && config.start_watch.is_some()
                    && ended_since.get_or_insert_with(Instant::now).elapsed()
                        < config.start_ceiling;
                if a_successor_is_starting {
                    let _written = writeln!(
                        notices,
                        "This commit waits for the service that takes its place."
                    );
                }
                if (found.is_working() || a_successor_is_starting)
                    && waiting_since.elapsed() < config.answer_ceiling
                {
                    renew_scratch(config, &mut last_renewed);
                    // What: The rest of one silence bound is waited out where the try to reach the service took less.
                    // Why:  A try that fails at once would otherwise repeat without a pause and fill the terminal.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // await sleep(Math.max(0, silence - elapsed(reachingSince)));
                    // ```
                    std::thread::sleep(
                        config
                            .heartbeat_silence
                            .saturating_sub(reaching_since.elapsed()),
                    );
                    continue;
                }
                if trace.sends == 0 {
                    return Err(failure);
                }
                debug(TAG, format!("the service could not be reached again after the request was sent ({failure:?}), so the result is not known").as_str());
                return Err(match found {
                    ServiceIs::Ended {
                        ..
                    } => ClientFailure::MayNotHaveLanded,
                    _ => ClientFailure::ServiceSilent,
                });
            }
        };
        service_seen = true;
        let mut payload: String = line.clone();
        payload.push('\n');
        // What:
        //  The request is written within a bound, and the wait is on progress rather than on a clock; a give-up says
        //  "never taken" only when this command never put one whole request line on the wire.
        // Why:
        //  One `write_all` of a request waits in the kernel until the service reads it,
        //  and a service that stopped reading never does:
        // a request of one mebibyte fills both buffers of the connection and then waits with no end,
        //  so no ceiling of this client was ever looked at again
        //  (the audit of release 0.6.1-alpha.12 that stopped the service during the write of its request).
        //  `trace.sends` counts the attempts that put the whole line on the wire, so it is what tells the two ends apart:
        // with none, no line ever reached the service whole and, the service refusing a line that ends without its newline
        //  (`service_server_connection_handling.rs`), nothing of this commit can be taken or land later;
        // with one, an earlier attempt may already be the service's, so the result is not known and the commit's scratch
        //  tree stays with the service's claim on it (the review of this change, finding 1).
        let before_the_write: usize = trace.sends;
        match write_within(
            reader.get_ref(),
            payload.as_bytes(),
            crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::REQUEST_WRITE_SILENCE,
            crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::REQUEST_WRITE_CEILING,
        ) {
            Wrote::All => {}
            Wrote::Ended => {
                breaks += 1;
                trace.reconnects += 1;
                if breaks > RECONNECTS {
                    return Err(ClientFailure::MayNotHaveLanded);
                }
                continue;
            }
            Wrote::NothingTaken | Wrote::TooSlow if before_the_write > 0 => {
                // An earlier attempt delivered this request whole, so it may be the service's however this one ended.
                return Err(ClientFailure::MayNotHaveLanded);
            }
            Wrote::NothingTaken => {
                return Err(ClientFailure::ServiceNotReading {
                    took_nothing: true,
                });
            }
            Wrote::TooSlow => {
                return Err(ClientFailure::ServiceNotReading {
                    took_nothing: false,
                });
            }
        }
        trace.sends += 1;
        // What: The whole request line is now on the wire, on a connection this try opened.
        // Why:  A control reads this step beside the service's own reading of the line, and their distance is the wait the
        //       request spent before the service could take it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // markOf(scope, 'client/request-written', id);
        // ```
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::mark_of(scope, "client/request-written", id);
        if parked.is_none() {
            parked = Some(Instant::now());
        }
        renew_scratch(config, &mut last_renewed);
        let written_at: Instant = Instant::now();
        // What: The wait for an answer to the request just written, with everything it remembers between two messages.
        // Why:  It is a step of its own (`service_client_wait_for_the_answer.rs`): it ends at the ceiling or on a stop and
        //  tells the person where the commit stands, while this loop only decides whether another try follows its end.
        let end: TheEndOfTheWait = {
            let mut the_wait: TheWaitForTheAnswer<'_> = TheWaitForTheAnswer {
                config,
                request,
                notices,
                trace,
                parked,
                told_place: &mut told_place,
                inside_told: &mut inside_told,
                last_blocker: &mut last_blocker,
                last_renewed: &mut last_renewed,
                inside_write: &mut inside_write,
                holder: &mut holder,
                waiting_since,
                answer_deadline,
                written_at,
            };
            the_wait.the_answer(&mut reader)
        };
        match end {
            // The wait itself counted this wait's time in the trace before it ended the command.
            TheEndOfTheWait::DecidedByTheWait(done) => {
                // What: The wait ended the command itself, by a stop or by its ceiling.
                // Why:  A control that found a failure of the request reads whether the command gave up before the service answered.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // markOf(scope, 'client/decided-by-the-wait', id);
                // ```
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::mark_of(
                    scope,
                    "client/decided-by-the-wait",
                    id,
                );
                return done;
            }
            TheEndOfTheWait::Answered(done) => {
                trace.answer_wait += written_at.elapsed();
                // What: The service's answer to this request reached the client.
                // Why:  This is the end of the wait, and a control measures the distance from the request's own steps to it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // markOf(scope, 'client/answered', id);
                // ```
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::mark_of(scope, "client/answered", id);
                return done;
            }
            TheEndOfTheWait::WentSilent => {
                trace.answer_wait += written_at.elapsed();
                last_break_was_silence = true;
                // What: The connection said nothing for the whole silence bound.
                // Why:  A control tells a service that stopped from one whose connection was closed by this step.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // markOf(scope, 'client/went-silent', id);
                // ```
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::mark_of(scope, "client/went-silent", id);
            }
            TheEndOfTheWait::Closed => {
                trace.answer_wait += written_at.elapsed();
                last_break_was_silence = false;
                // What: The service's side of this connection ended before it answered.
                // Why:  The client sends the same request again after this step, so the count of these is the count of
                //       sends a control sees, and the moment of each is what says whether the service closed at once.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // markOf(scope, 'client/closed', id);
                // ```
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::mark_of(scope, "client/closed", id);
            }
        } // What:
        //  The service went silent or the connection broke before an answer,
        //  and the same request is sent again with the same identity.
        // Why:
        //  A silence is the service saying nothing for the whole heartbeat silence,
        //  and the connection made again is what tells a
        //  service that stopped from one whose beats were late:
        // a service that still runs greets a new connection at once,
        //  however busy its
        //  landing is,
        // and a service that stopped greets nothing,
        // which ends the command at this bound rather than after another
        //  request.
        //  A commit never lands twice,
        // because the identity goes with every send and the service answers a repeated
        //  identity as already landed,
        // so sending it again costs nothing that was not already spent.
        breaks += 1;
        if breaks > RECONNECTS {
            // What: The request was sent again as many times as a client may, and this command cannot say what became of it.
            // Why:  A control of this control's red shape reads whether the giving up came from a hundred reconnects or from one
            //       answer that never came.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // markOf(scope, 'client/gave-up', id);
            // ```
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::mark_of(scope, "client/gave-up", id);
            return Err(if last_break_was_silence {
                ClientFailure::ServiceSilent
            } else {
                ClientFailure::MayNotHaveLanded
            });
        }
        if last_break_was_silence {
            let _written = writeln!(notices, "{}", silent_notice(config.heartbeat_silence));
        }
        std::thread::sleep(CONNECT_PAUSE * u32::try_from(breaks).unwrap_or(1));
    }
}
