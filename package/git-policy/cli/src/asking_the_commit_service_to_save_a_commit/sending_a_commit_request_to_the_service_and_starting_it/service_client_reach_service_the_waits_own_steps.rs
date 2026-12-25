//! What:
//!  The wait for a service that speaks this release:
//! connecting,
//! asking the service manager about the unit,
//! asking for a start or a repair,
//! saying what the wait is for,
//! and ending it when nothing can answer.
//! Why:
//!  Reaching a service of this release is a second loop of its own (`service_client_reach_service.rs`):
//! this one brings a service up,
//! and the other one makes sure the service that answers speaks this release.
//! Every decision of one turn is a named function here,
//! so the loop reads as the steps it takes:
//! how long a greeting may be waited for,
//! what the end of such a wait says,
//! whether the manager is due to be asked again,
//! and how its last answer is named.
//!  A unit the manager calls `failed` is asked to be reset and started once,
//! and a unit it calls `inactive` is asked to start at the first answer,
//! each bounded by the same wait.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { stream, version } = await reach(config, notices, announced, trace, serviceSeen);
//! ```

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_of_a_wait_for_the_service::starting_notice;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::{
    ManagerLastWords,
    RequestedStart,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_client_listen_and_ask_to_retire::{
    Heard,
    Reached,
    listen,
};
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_what_a_silent_service_is_doing::{
    ServiceIs,
    WatchOfASilentService,
};
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_settings_and_watches::{
    Activation,
    CONNECT_PAUSE,
    ClientConfig,
    ManagerAnswer,
    START_NOTICE_GRACE,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::ServiceMessage;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::ReachTrace;
use std::io::{
    BufReader,
    Write,
};
use std::os::unix::net::UnixStream;
use std::time::{
    Duration,
    Instant,
};

/// What:
///  Connects,
/// waiting for a start the operating system performs,
/// and returns the stream with the service's version.
/// Why:
///   With a manager to ask,
/// the wait ends when the service greets,
/// when the manager has said twice in a row that the unit failed,
/// or at `START_CEILING` (one minute).
/// A unit the manager calls `failed` is asked to be reset and started once,
/// and a unit it calls `inactive` is asked to start at the first answer,
/// because nothing else repairs either state.
/// When an earlier release gave up the address after a retirement request,
/// a command that knows how to start its own service starts the replacement once.
/// Where the manager cannot be asked it ends at the start wait,
/// as it always did.
/// Once a service has greeted during this command (`service_seen`),
/// a service that then greets nothing within the silence bound is the one that stopped,
/// and that ends the wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { stream, version } = await reach(config, notices, serviceSeen)
/// ```
pub(crate) fn reach(
    config: &ClientConfig,
    notices: &mut dyn Write,
    announced: &mut bool,
    trace: &mut ReachTrace,
    service_seen: bool,
    after_retirement_request: bool,
) -> Result<(BufReader<UnixStream>, u32, Option<String>), ClientFailure> {
    let started: Instant = Instant::now();
    let mut refused_here: bool = false;
    // The client asks for retirement before writing any request. A lost answer after a write is a different case.
    let mut may_replace: bool = after_retirement_request && !service_seen;
    // Nothing has been asked of the manager yet: the first connection that finds nothing listening asks at once, because a unit
    //  that stopped is unloaded and only a start loads it again (`ManagerAnswer`).
    let mut last_asked: Option<Instant> = None;
    let mut failed_answers: u32 = 0;
    let mut cannot_ask: bool = false;
    let mut last_start_request: Option<Instant> = None;
    let mut repairs: u32 = 0;
    // What the manager last answered about the unit, which the notice names and the restart is decided on: nothing until it
    //  is asked. The answer itself is kept, not only its state word: a manager that answered that it holds no such unit
    //  answered every poll, and folding that into "nothing" is what made a wait read as a manager that was silent.
    let mut last_answer: Option<ManagerAnswer> = None;
    // What this command asked the manager to do about the unit, which the words at the end name: nothing until it asks.
    let mut requested: RequestedStart = RequestedStart::Nothing;
    // Whether anything took a connection at the address, which is the one fact that tells an address nothing listens on from
    //  one whose connections nothing answers.
    let mut connected: bool = false;
    // What: What the looks at a quiet service remember, and when the first greeting's wait last looked and what it found.
    // Why:  A service that is alive and slow is waited for past the start's own waits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const watch = new WatchOfASilentService(); let looked: [at: Instant, working: boolean] | undefined;
    // ```
    let mut quiet: WatchOfASilentService = WatchOfASilentService::default();
    let mut looked: Option<(Instant, bool)> = None;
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
    loop {
        trace.tries += 1;
        // What: One connection try of this wait.
        // Why:  A service that is not listening yet costs tries, and a control that counted only the last one would blame the
        //       connect of a try for the whole wait.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // mark(scope, 'client/try-began');
        // ```
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::mark(scope, "client/try-began");
        // The account-aware call of this file's own name for its wait loop: nothing else asks who took the connection.
        match crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_client_listen_and_ask_to_retire::reach(&config.address) {
            Reached::Ours(stream) => {
                connected = true;
                // What: The connection this try took was accepted by the kernel's socket.
                // Why:  A greeting that is late once a connection exists is the service's own start or its accept, not the
                //       address.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // mark(scope, 'client/connected');
                // ```
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::mark(scope, "client/connected");
                let patience: Duration = match (&config.start_watch, service_seen) {
                    (_, true) => config.heartbeat_silence,
                    (Some(watch), false) => watch.every,
                    (None, false) => greeting_patience_without_a_manager(config, started),
                };
                let _timeout = stream.set_read_timeout(Some(patience));
                let mut reader: BufReader<UnixStream> = BufReader::new(stream);
                let mut heard: Heard = listen(&mut reader);
                // What: While a service that greeted this command before says nothing, its process is looked at and the
                //       greeting is listened for again on the same connection.
                // Why:  A service that is alive and slow is waited for; one whose process ended has a successor starting,
                //       which is given the start's whole wait; a stopped or stuck one ends the wait below.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // while (serviceSeen && heard === 'silent' && worthWaiting(watch.look(address))) heard = listen(reader);
                // ```
                while service_seen
                    && matches!(heard, Heard::Silent)
                    && started.elapsed() < config.answer_ceiling
                {
                    let found: ServiceIs = quiet.look(&config.address);
                    if let Some(words) = found.words(started.elapsed()) {
                        let _written = writeln!(notices, "{words}");
                    }
                    let a_successor_is_starting: bool = matches!(found, ServiceIs::Ended { .. })
                        && started.elapsed() < config.start_ceiling;
                    if !(found.is_working() || a_successor_is_starting)
                        || crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_interrupted::stop().is_some()
                    {
                        break;
                    }
                    heard = listen(&mut reader);
                }
                match heard {
                    Heard::Message(ServiceMessage::Welcome {
                        version,
                        release,
                    }) => {
                        // What: The greeting of a service that speaks this build's protocol reached this client.
                        // Why:  The wait that ends here is over; a step after this one is the request's own.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // mark(scope, 'client/greeted');
                        // ```
                        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::mark(scope, "client/greeted");
                        let _widened = reader
                            .get_ref()
                            .set_read_timeout(Some(config.heartbeat_silence));
                        trace.saw_release(release.as_deref());
                        if refused_here {
                            trace.start_waited += started.elapsed();
                        }
                        return Ok((reader, version, release));
                    }
                    // A service that greeted before and now greets nothing is the one that stopped.
                    Heard::Silent if service_seen => return Err(ClientFailure::ServiceSilent),
                    // Connected, but nothing greeted: the service is still starting or is going away.
                    Heard::Message(_) | Heard::Closed | Heard::Broken | Heard::Silent => {
                        // What: A connection this try took answered no greeting.
                        // Why:  This is the step a wait for a service that has not reached its accept yet spends, and a
                        //       measurement that did not name it would read as a slow connect.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // mark(scope, 'client/no-greeting');
                        // ```
                        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::mark(scope, "client/no-greeting");
                        trace.refused += 1;
                        refused_here = true;
                    }
                }
            }
            // What: A connection another account's process took ends the wait at once.
            // Why:  A service is this account's own, and an address no directory protects (an abstract name,
            //       `service_address_of_a_worktree.rs`) is held to the kernel's word about who took the connection. Waiting
            //       out the start would send this commit's request to that process or tell the person nothing.
            Reached::OtherAccount => return Err(ClientFailure::OtherAccount),
            Reached::Nothing => match config.activation {
                Activation::Unsupported(platform) => {
                    return Err(ClientFailure::NoActivation(platform));
                }
                Activation::Managed | Activation::ByWrapper(_) => {
                    // What: Nothing was listening at the address when this try asked.
                    // Why:  The difference between this and a connection nothing greets is whose start is owed, and a control
                    //       reads it to tell a service that is not up from one that is.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // mark(scope, 'client/nothing-listening');
                    // ```
                    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::mark(scope, "client/nothing-listening");
                    trace.refused += 1;
                    refused_here = true;
                    // Only an empty address after the retirement request licenses this start.
                    // The normal starter shares its marker with concurrent commands and checks the address again.
                    if may_replace
                        && let Activation::ByWrapper(host) = &config.activation
                        && let Some(remaining) = config.start_wait.checked_sub(started.elapsed())
                        && !remaining.is_zero()
                    {
                        may_replace = false;
                        super::service_server_start_by_the_wrapper::start_the_server_within(host, remaining)?;
                        continue;
                    }
                }
            },
        }
        if let Some(watch) = config.start_watch.as_ref()
            && a_poll_is_due(last_asked, watch.every)
        {
            last_asked = Some(Instant::now());
            let answer: ManagerAnswer = (watch.state)(watch.bus.as_path(), watch.unit.as_str());
            last_answer = Some(answer.clone());
            // What: A unit the manager answers `inactive` for, and one it holds no such unit for, is asked to start at
            //       once, then again after each start wait while it stays that way.
            // Why:  The client's connection was refused, so nothing of this worktree listens and nothing is starting it: an
            //       `inactive` unit is the answer a person's `systemctl --user stop` leaves, and this reader counts the
            //       socket file it kept as in place, so nothing else starts it. Waiting the start wait (ten seconds)
            //       before asking made that commit ten seconds slower than native Git
            //       (`doc/planning/cli-git-entry-and-service-lifecycle-route-findings-on-main.md`, finding 5). A unit that
            //       is `activating` is being started and is left alone.
            //       A unit the manager holds no such unit for is the state of every stopped service: the manager unloads
            //       it and `GetUnit` then answers `NoSuchUnit`, so a client that waited for `inactive` waited for an answer
            //       the manager never gives, and the start that loads the unit was never asked for. Every merge's hand-off
            //       of one worktree after its service retired and stopped its own socket then ended with "the commit service
            //       did not start" on 2026-11-14T20:51-05:00, its socket off and its unit unloaded
            //       (`service_own_socket_of_a_retire_that_served_nothing.rs`).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if ((answer.state === 'inactive' || answer.notHeld) && (lastStartRequest === undefined || lastStartRequest.elapsed() >= startWait)) { await start(unit); }
            // ```
            let asks_for_a_start: bool = match &answer {
                // A unit the manager holds no such unit for is one that stopped and was unloaded: the start loads it again.
                ManagerAnswer::NotHeld => true,
                ManagerAnswer::State(state) => state == "inactive",
                ManagerAnswer::Unreachable => false,
            };
            if asks_for_a_start
                && match last_start_request {
                    Some(at) => at.elapsed() >= config.start_wait,
                    None => true,
                }
            {
                let _taken = (watch.start)(watch.bus.as_path(), watch.unit.as_str());
                last_start_request = Some(Instant::now());
                requested = RequestedStart::Start;
            }
            cannot_ask = answer == ManagerAnswer::Unreachable;
            // What: A unit the manager calls `failed` is asked to be reset and started, once, and the wait goes on.
            // Why:  Provisioning finds the unit text current and the socket file there (systemd keeps it) and so
            //       leaves the failed state alone, and a unit in that state never comes back by itself; the
            //       command would fail with "run the commit again", which reproduces the same state. The reset
            //       comes first because a unit that failed too often refuses a start as "repeated too quickly".
            //       One repair only, and a second `failed` answer still ends the wait, so a unit that cannot start fails
            //       the commit in seconds.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (answer === 'failed' && repairs++ === 0) { await reset(unit); await start(unit); failedAnswers = 0; }
            // ```
            if answer.state() == Some("failed") && repairs == 0 {
                repairs += 1;
                // The service unit requires the socket unit, so one start covers both and both states are forgotten.
                let _forgotten = (watch.reset)(watch.bus.as_path(), watch.unit.as_str());
                let _socket_forgotten =
                    (watch.reset)(watch.bus.as_path(), watch.socket_unit.as_str());
                let _taken = (watch.start)(watch.bus.as_path(), watch.unit.as_str());
                last_start_request = Some(Instant::now());
                requested = RequestedStart::ResetAndStart;
                failed_answers = 0;
            }
            failed_answers = if answer.state() == Some("failed") {
                failed_answers + 1
            } else {
                0
            };
        }
        // What: The wait says what it waits for and on whom, once it has lasted long enough to matter.
        // Why:  A commit with a service that answers nothing printed nothing for ten seconds and then named a cause that was
        //       not true, and an add printed nothing for 613 s (`~/.claude/../report.md`, findings 3 and 5 of the
        //       after-alpha.9 audit): a wait nobody can see is indistinguishable from a hang, and the state the manager
        //       reports is what tells a service that is starting from one that is not.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!announced && started.elapsed() >= START_NOTICE_GRACE) { announced = true; write(startingNotice(addressText(address), who(lastState))) }
        // ```
        if !*announced && started.elapsed() >= START_NOTICE_GRACE {
            *announced = true;
            let address: String =
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::address_text(&config.address);
            let who: String = match (&config.start_watch, last_answer.as_ref()) {
                (None, _) => String::from("and no service manager can be asked to start it"),
                (Some(watch), Some(ManagerAnswer::State(state))) => {
                    format!("the service manager says {} is {state}", watch.unit)
                }
                (Some(watch), Some(ManagerAnswer::NotHeld)) => format!(
                    "and the service manager holds no {}, so it was asked to start it",
                    watch.unit
                ),
                (Some(watch), Some(ManagerAnswer::Unreachable)) => format!(
                    "and the service manager could not be asked about {}",
                    watch.unit
                ),
                (Some(watch), None) => format!(
                    "and the service manager gave no answer about {} yet",
                    watch.unit
                ),
            };
            let _written = writeln!(
                notices,
                "{}",
                starting_notice(address.as_str(), who.as_str())
            );
        }
        // What: Whether the start's own wait is over while the service that took this command's connection is shown to
        //       work. The process is looked at once in each silence bound, and `is_none_or` is true with no earlier look.
        // Why:  Ending such a wait failed the commit of a service that was only slow, and a command that starts its own
        //       server ends one it takes for silent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stillWorking = connected && waitIsOver && watch.look(address).kind === 'working';
        // ```
        let patience_over: bool = match &config.start_watch {
            Some(_) => started.elapsed() >= config.start_ceiling,
            None => started.elapsed() >= config.start_wait,
        };
        if patience_over
            && connected
            && looked.is_none_or(|(at, _)| return at.elapsed() >= config.heartbeat_silence)
        {
            let found: ServiceIs = quiet.look(&config.address);
            if let Some(words) = found.words(started.elapsed()) {
                let _written = writeln!(notices, "{words}");
            }
            looked = Some((Instant::now(), found.is_working()));
        }
        let still_working: bool = patience_over
            && started.elapsed() < config.answer_ceiling
            && matches!(looked, Some((_, true)));
        match &config.start_watch {
            // One answer of "failed" can be the unit's last run, before the connection made the manager start it again. A start the
            //  manager reports as under way is waited for until the start ceiling and no longer (owner, 2026-11-03: "nothing
            //  should ever wait forever or indefinitely").
            //  The failure carries which unit the manager was asked about and what it last said, because "the commit service did
            //  not start" alone said nothing about the wait that ended: a start that was never asked for leaves the service's own
            //  log empty, and that is what left the merges of 2026-11-14T20:51-05:00 unexplained.
            Some(watch)
                if failed_answers >= 2
                    || (cannot_ask && started.elapsed() >= config.start_wait && !still_working)
                    || (started.elapsed() >= config.start_ceiling && !still_working) =>
            {
                return Err(ClientFailure::DidNotStart {
                    unit: Some(watch.unit.clone()),
                    answer: manager_last_words(last_answer.as_ref()),
                    asked: requested,
                });
            }
            Some(_) => {}
            // Without a manager to ask, nothing can start the service: what the wait comes to is the truth about the address.
            None if started.elapsed() >= config.start_wait && !still_working => {
                return Err(nothing_answered(config, connected, started.elapsed()));
            }
            None => {}
        }
        std::thread::sleep(CONNECT_PAUSE);
    }
}

/// What:
///  The longest one connection attempt may wait for the greeting where no service manager can be asked,
///  which is the notice grace or what is left of the start wait,
/// whichever is shorter.
/// Why:
///   A read that lasts the whole start wait spends the entire wait inside one socket read,
/// so the loop that says what the wait is for never gets to say it:
/// a commit against a service stopped inside its own process printed nothing for ten
///  seconds and then named a cause that was not true
/// (`~/.claude/../sonnet-audits/integration-tip-never-stuck/report.md`,
/// finding 3 of the after-alpha.9 audit).
/// The bound itself does not move:
/// what is left of the start wait caps the last attempt,
/// so the wait still ends at the bound it was granted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// greetingPatienceWithoutAManager(config, started) // min(START_NOTICE_GRACE, startWait - elapsed)
/// ```
fn greeting_patience_without_a_manager(
    config: &ClientConfig,
    started: Instant,
) -> Duration {
    let remaining: Duration = config.start_wait.saturating_sub(started.elapsed());
    // A read timeout of no time at all is refused by the system, so one millisecond is the shortest attempt there is.
    return remaining
        .min(START_NOTICE_GRACE)
        .max(Duration::from_millis(1));
}

/// What:
///  The end of a wait where no manager could be asked and nothing answered,
/// worded from what the wait proved.
/// Why:
///  `DidNotStart` was printed here where the service had started and then stopped inside its own process,
/// which sent the person to a log that holds nothing about it;
/// an address nothing listens on and an address whose connections go unanswered are two different
///  states with two different next steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// nothingAnswered(config, connected, waited) // { nothing-answered } | { did-not-start }
/// ```
fn nothing_answered(
    config: &ClientConfig,
    connected: bool,
    waited: Duration,
) -> ClientFailure {
    if !connected {
        // No manager can be asked here (`start_watch` is absent), so no unit was named to anyone and none answered.
        return ClientFailure::DidNotStart {
            unit: None,
            answer: ManagerLastWords::Silent,
            asked: RequestedStart::Nothing,
        };
    }
    return ClientFailure::NothingAnswered {
        address: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::address_text(&config.address),
        waited,
    };
}

/// What:
///  Whether the service manager is due to be asked again,
///  which is the first time and then once every `every`.
/// Why:
///  A named function keeps the condition of the wait readable and keeps no closure over the watch it belongs to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// aPollIsDue(lastAsked, every) // lastAsked === undefined || now - lastAsked >= every
/// ```
fn a_poll_is_due(
    last_asked: Option<Instant>,
    every: Duration,
) -> bool {
    return match last_asked {
        Some(at) => at.elapsed() >= every,
        None => true,
    };
}

/// What:
///  The last answer of the service manager as the words at the end name it,
///  keeping "it holds no such unit" and "it gave no answer" apart.
/// Why:
///   A unit the manager unloaded is one it answered every poll that it holds no such unit for,
///   and a manager whose exchange failed is one that answered nothing:
///   the two have different next steps,
///   and the wait records the answer itself so the words can say which happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// managerLastWords(lastAnswer) // 'state' | 'not-held' | 'silent'
/// ```
fn manager_last_words(answer: Option<&ManagerAnswer>) -> ManagerLastWords {
    return match answer {
        None | Some(ManagerAnswer::Unreachable) => ManagerLastWords::Silent,
        Some(ManagerAnswer::NotHeld) => ManagerLastWords::NotHeld,
        Some(ManagerAnswer::State(state)) => ManagerLastWords::State(state.clone()),
    };
}
