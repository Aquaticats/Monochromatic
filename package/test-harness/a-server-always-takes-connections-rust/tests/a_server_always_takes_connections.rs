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
#![cfg(unix)]

use monochromatic_empty_home as _;

mod support;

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
}

#[test]
fn needing_a_thread_fails_when_the_system_gives_no_further_thread() {
    let failure: String = failure_of(Fault::NeedsAThread);
    assert!(
        failure.contains(NO_FURTHER_THREAD),
        "the failure must name the no-further-thread state:\n{failure}"
    );
}

#[test]
fn binding_late_after_starting_fails_the_just_started_state() {
    let failure: String = failure_of(Fault::BindsLateAfterStarting);
    assert!(
        failure.contains(JUST_STARTED),
        "the failure must name the just-started state:\n{failure}"
    );
}
