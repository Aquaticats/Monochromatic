//! What:
//!  Tests of the one check a server's own test makes.
//! Why:
//!  Each of the six states is shown red with a small server having that fault,
//!  and all six are shown green with the small server that is right.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const fault of faults) expect(() => new TestServer(fault).check()).to...
//! ```
#![cfg(target_os = "linux")]

use monochromatic_empty_home as _;

mod support;

use std::time::Duration;
use support::{
    Fault,
    RED_BOUND,
    TestServer,
};

const ALL_WORK_IS_STUCK: &str = "all the work the server does at once is stuck";
const CLIENTS_THAT_SAY_NOTHING: &str = "more clients than it can serve have connected and say nothing, or stop in the middle of a message";
const NO_OPEN_FILE_IS_LEFT: &str = "it has no open file left";
const NO_FURTHER_THREAD: &str = "the system gives it no further thread";
const JUST_STARTED: &str = "it has just started, and is not ready for work yet";
const ENDING_AND_WAITING: &str = "it is ending, and still waits for work it began";
/// The fixed number of silent and partial clients the old check held together.
const OLD_FIXED_CLIENT_COUNT: usize = 16 + 16;
/// A capacity one above the old fixed client count,
/// so the old check left its probe a free slot.
const CAPACITY_ABOVE_THE_OLD_FIXED_CLIENT_COUNT: usize = OLD_FIXED_CLIENT_COUNT + 1;

fn failure_of(fault: Fault) -> String {
    let server = TestServer::new(fault);
    let error = server
        .check(Some(RED_BOUND))
        .expect_err("a faulty small server must fail the check");
    return error.to_string();
}

#[test]
fn a_good_small_server_takes_a_new_client_in_every_state() {
    let server = TestServer::new(Fault::Right);
    server
        .check(None)
        .expect("a right small server must pass every state");
}

#[test]
fn handling_clients_on_the_accepting_thread_fails_when_work_is_stuck_and_clients_are_silent() {
    let failure: String = failure_of(Fault::HandlesClientsOnTheAcceptingThread);
    assert!(
        failure.contains(ALL_WORK_IS_STUCK),
        "the failure must name the stuck-work state:\n{failure}"
    );
    assert!(
        failure.contains(CLIENTS_THAT_SAY_NOTHING),
        "the failure must name the silent-client state:\n{failure}"
    );
    assert!(
        failure.contains("a connection without a word after"),
        "the failure must say the client got a connection without a word and after how long:\n{failure}"
    );
}

#[test]
fn a_server_serving_more_clients_than_the_old_check_held_fails_when_silent_clients_exceed_it() {
    let server = TestServer::new(Fault::StopsAtItsCapacity)
        .with_serves_at_once(CAPACITY_ABOVE_THE_OLD_FIXED_CLIENT_COUNT);
    let error = server.check(Some(RED_BOUND)).expect_err(
        "a server that stops above its capacity must fail when more silent clients arrive",
    );
    let failure: String = error.to_string();
    assert!(
        failure.contains(CLIENTS_THAT_SAY_NOTHING),
        "the failure must name the silent-client state:\n{failure}"
    );
}

#[test]
fn removing_the_socket_when_ending_passes_the_ending_state() {
    let server = TestServer::new(Fault::RemovesSocketWhileEnding);
    server
        .check(Some(RED_BOUND))
        .expect("a server that removes its socket while ending closes its door and must pass");
}

#[test]
fn refusing_connections_when_ending_passes_the_ending_state() {
    let server = TestServer::new(Fault::RefusesWhileEnding);
    server.check(Some(RED_BOUND)).expect(
        "a server whose socket refuses connections while ending closes its door and must pass",
    );
}

#[test]
fn stopping_at_no_open_file_left_fails_for_that_state_only() {
    let failure: String = failure_of(Fault::StopsWhenNoOpenFileIsLeft);
    assert!(
        failure.contains(NO_OPEN_FILE_IS_LEFT),
        "the failure must name the no-open-file state:\n{failure}"
    );
    assert!(
        !failure.contains(NO_FURTHER_THREAD),
        "the no-open-file fault must not be reported as the no-thread state:\n{failure}"
    );
    assert!(
        failure.contains("a connection without a word after"),
        "the failure must say the client got a connection without a word and after how long:\n{failure}"
    );
}

#[test]
fn a_slow_faulty_server_is_still_brought_into_no_open_file_and_seen() {
    let failure: String = failure_of(Fault::StopsWhenNoOpenFileIsLeftAfterAWait);
    assert!(
        failure.contains(NO_OPEN_FILE_IS_LEFT),
        "the failure must name the no-open-file state:\n{failure}"
    );
    assert!(
        !failure.contains(NO_FURTHER_THREAD),
        "the no-open-file fault must not be reported as the no-thread state:\n{failure}"
    );
    assert!(
        failure.contains("a connection without a word after"),
        "the failure must say the client got a connection without a word and after how long:\n{failure}"
    );
}

#[test]
fn a_server_raising_its_open_file_limit_back_fails_saying_it_could_not_reach_that_state() {
    let failure: String = failure_of(Fault::RaisesTheOpenFileLimitBack);
    assert!(
        failure.contains(NO_OPEN_FILE_IS_LEFT),
        "the failure must name the no-open-file state:\n{failure}"
    );
    assert!(
        failure.contains("cannot bring the server into this state"),
        "the failure must say the check could not bring the server into the state:\n{failure}"
    );
    assert!(
        failure.contains("open-file limit"),
        "the failure must name the server's open-file limit:\n{failure}"
    );
    assert!(
        !failure.contains("a connection without a word after"),
        "an unreached state must fail as its own setup failure and not judge the new client:\n{failure}"
    );
}

#[test]
fn keeping_the_door_open_while_ending_fails_for_that_state_only() {
    let failure: String = failure_of(Fault::KeepsDoorOpenWhileEnding);
    assert!(
        failure.contains(ENDING_AND_WAITING),
        "the failure must name the ending state:\n{failure}"
    );
    assert!(
        !failure.contains(NO_OPEN_FILE_IS_LEFT),
        "the ending fault must not be reported as the no-open-file state:\n{failure}"
    );
    assert!(
        failure.contains("a connection without a word after"),
        "the failure must say the client got a connection without a word and after how long:\n{failure}"
    );
}

#[test]
fn needing_a_thread_fails_when_the_system_gives_no_further_thread() {
    let failure: String = failure_of(Fault::NeedsAThread);
    assert!(
        failure.contains(NO_FURTHER_THREAD),
        "the failure must name the no-further-thread state:\n{failure}"
    );
    assert!(
        failure.contains("a connection closed without a word after"),
        "the failure must say the client got a connection closed without a word and after how long:\n{failure}"
    );
}

#[test]
fn binding_late_after_starting_fails_the_just_started_state() {
    let failure: String = failure_of(Fault::BindsLateAfterStarting);
    assert!(
        failure.contains(JUST_STARTED),
        "the failure must name the just-started state:\n{failure}"
    );
    assert!(
        failure.contains("no connection after"),
        "the failure must say the client got no connection and after how long:\n{failure}"
    );
}

#[test]
fn leaving_out_one_state_runs_the_other_five() {
    let server = TestServer::new(Fault::NeedsAThread);
    let mut observed: Vec<&'static str> = Vec::new();
    let error = {
        let mut observe =
            |state: &'static str, _outcome: &Result<Duration, String>| observed.push(state);
        server
            .check_leaving_out_observing(
                Some(RED_BOUND),
                &[(
                    NO_OPEN_FILE_IS_LEFT,
                    "the runtime itself answers this state",
                )],
                &mut observe,
            )
            .expect_err("the broken no-further-thread state must still be reported")
    };
    assert_eq!(
        observed,
        vec![
            ALL_WORK_IS_STUCK,
            CLIENTS_THAT_SAY_NOTHING,
            NO_FURTHER_THREAD,
            JUST_STARTED,
            ENDING_AND_WAITING,
        ],
        "the check must run exactly the five states not left out"
    );
    let failure: String = error.to_string();
    assert!(
        failure.contains(NO_FURTHER_THREAD),
        "the failure must name the broken no-further-thread state:\n{failure}"
    );
    assert!(
        !failure.contains(NO_OPEN_FILE_IS_LEFT),
        "the left-out no-open-file state must not be run:\n{failure}"
    );
}

#[test]
fn leaving_out_the_no_open_file_state_lets_a_server_with_only_that_fault_pass() {
    let server = TestServer::new(Fault::StopsWhenNoOpenFileIsLeft);
    server
        .check_leaving_out(
            Some(RED_BOUND),
            &[(
                NO_OPEN_FILE_IS_LEFT,
                "the runtime itself answers this state",
            )],
        )
        .expect("the only faulty state was left out, so the check must pass");
}

#[test]
fn leaving_out_a_state_with_an_empty_reason_is_refused() {
    for empty_reason in ["", "   "] {
        let server = TestServer::new(Fault::Right);
        let error = server
            .check_leaving_out(Some(RED_BOUND), &[(NO_OPEN_FILE_IS_LEFT, empty_reason)])
            .expect_err("an empty reason must be refused");
        let failure: String = error.to_string();
        assert!(
            failure.contains("empty reason"),
            "the refusal must say the reason is empty:\n{failure}"
        );
    }
}

#[test]
fn leaving_out_every_state_is_refused() {
    let server = TestServer::new(Fault::Right);
    let error = server
        .check_leaving_out(
            Some(RED_BOUND),
            &[
                (ALL_WORK_IS_STUCK, "reason"),
                (CLIENTS_THAT_SAY_NOTHING, "reason"),
                (NO_OPEN_FILE_IS_LEFT, "reason"),
                (NO_FURTHER_THREAD, "reason"),
                (JUST_STARTED, "reason"),
                (ENDING_AND_WAITING, "reason"),
            ],
        )
        .expect_err("leaving out every state must be refused");
    let failure: String = error.to_string();
    assert!(
        failure.contains("every state"),
        "the refusal must say every state was left out:\n{failure}"
    );
}

#[test]
fn leaving_out_a_state_name_the_check_does_not_know_is_refused() {
    let server = TestServer::new(Fault::Right);
    let error = server
        .check_leaving_out(Some(RED_BOUND), &[("not a state", "reason")])
        .expect_err("an unknown state name must be refused");
    let failure: String = error.to_string();
    assert!(
        failure.contains("not one of the six states"),
        "the refusal must say the state name is unknown:\n{failure}"
    );
}
