//! Checks what the client does for each thing a server can say or fail to say,
//! against a server of the test's own that follows a script.
//! The real server and client are tested together in the nested compositor.

use super::ASKS_PER_LINK;
/// The function under test.
/// What:
///     `have_the_picker_shown` of the file under test.
/// Why:
///     Every test calls it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { haveThePickerShown } from './picker_client_conversation.ts';
/// ```
use super::have_the_picker_shown;
/// How often a link is asked.
/// What:
///     `super::` starts a path at the module that declares this one.
/// Why:
///     The bound on the asks is checked against it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ASKS_PER_LINK } from './picker_client_conversation.ts';
/// ```
use browser_selector_shared_by_client_and_server::command_line_of_the_server_program::SERVER_PROGRAM_NAME;
/// The server's answers.
/// What:
///     `Answer` of the shared crate.
/// Why:
///     The script says them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer } from '@monochromatic-dev/browser-selector-shared/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Answer;
/// Whether to wait for a program.
/// What:
///     `HowToStart` of the shared crate.
/// Why:
///     A "start" answer holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HowToStart } from '@monochromatic-dev/browser-selector-shared/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::HowToStart;
/// The client's reports.
/// What:
///     `Report` of the shared crate.
/// Why:
///     The script's server checks what it heard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Report } from '@monochromatic-dev/browser-selector-shared/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Report;
/// A request.
/// What:
///     `Request` of the shared crate.
/// Why:
///     The client sends one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Request } from '@monochromatic-dev/browser-selector-shared/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Request;
/// The socket between the two sides.
/// What:
///     The shared crate's connection module.
/// Why:
///     The scripted server listens with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as connection from '@monochromatic-dev/browser-selector-shared/connection';
/// ```
use connection_between_a_client_and_its_server::connection;
/// Read one message.
/// What:
///     `read_message` of the message format.
/// Why:
///     The scripted server reads the request and the reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readMessage } from '@monochromatic-dev/browser-selector-shared/messages';
/// ```
use connection_between_a_client_and_its_server::messages::read_message;
/// Send one message.
/// What:
///     `write_message` of the message format.
/// Why:
///     The scripted server answers with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeMessage } from '@monochromatic-dev/browser-selector-shared/messages';
/// ```
use connection_between_a_client_and_its_server::messages::write_message;
/// A borrowed path.
/// What:
///     `Path` views text as a path.
/// Why:
///     The scripted server's address is made from a folder's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;
/// A way to send values from one thread to another.
/// What:
///     `mpsc` ("many producers,
/// single consumer") makes a pair:
/// a sender and a receiver.
/// Why:
///     The scripted server's thread tells the test what it heard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A channel: `new MessageChannel()`.
/// ```
use std::sync::mpsc;

/// What:
///     One thing the scripted server does on a connection,
///     after it read the request.
///     An `enum` is a type whose value is exactly one of the listed cases.
/// Why:
///     A test writes a server's behavior as a list of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Step = { say: Answer } | { sayFields: Uint8Array[] } | 'hear a report';
/// ```
enum Step {
    /// Send an answer.
    Say(Answer),
    /// Send fields that are no answer.
    SayNonsense,
    /// Read one report and keep it for the test.
    Hear,
}

/// What:
///     A scripted server that is listening.
/// Why:
///     The test connects to it,
///     reads what it heard and stops it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Scripted = { address: Address; stop: Stop; asks: Receiver<void>; reports: Receiver<Report> };
/// ```
struct Scripted {
    /// Where it listens.
    address: connection::Address,
    /// How to end it.
    stop: connection::Stop,
    /// One value for each request it read.
    asks: mpsc::Receiver<()>,
    /// The reports it heard.
    reports: mpsc::Receiver<Report>,
}

/// What:
///     Starts a server that answers its connections by the scripts,
///     one script for each connection in turn,
///     and closes a connection after its script.
///     `Vec<Vec<Step>>` is a list of lists.
/// Why:
///     Each test says exactly what the server does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scriptedServer(name: string, scripts: Step[][]): Scripted;
/// ```
fn scripted_server(
    name: &str,
    scripts: Vec<Vec<Step>>,
) -> Scripted {
    // What:     `format!` builds a folder name of this process and this test; no such folder exists, and only its
    //           name makes the address. `.expect(text)` takes a value out of a `Result` or `Option` or fails.
    // Why:      Two tests at once must not share an address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const address = addressForRuntimeFolder(`/nonexistent/...`);
    // ```
    let folder = format!(
        "/nonexistent/browser-selector-conversation-{}-{name}",
        std::process::id()
    );
    let address =
        connection::address_for(SERVER_PROGRAM_NAME, Path::new(&folder)).expect("an address");
    let listener = connection::listen(&address)
        .expect("listen")
        .expect("a free address");
    let stop = listener.stop_handle();
    // `mpsc::channel()` answers the two ends of a new channel.
    let (ask_sender, asks) = mpsc::channel();
    let (report_sender, reports) = mpsc::channel();
    // What:     `std::thread::spawn` runs the closure on a new thread; `move` gives it the listener, the scripts
    //           and the senders. `listener.serve(|mut link| ...)` hands each connection to the closure in turn.
    // Why:      Serving blocks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // serve((link) => { ... });
    // ```
    // What:     `std::sync::Mutex::new` puts the shared values behind one lock apiece.
    // Why:      Handler threads share the closure by reference, which values behind a mutex allow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let waiting = scripts[Symbol.iterator]();
    // ```
    let waiting = std::sync::Mutex::new(scripts.into_iter());
    let shared_ask_sender = std::sync::Mutex::new(ask_sender);
    let shared_report_sender = std::sync::Mutex::new(report_sender);
    std::thread::spawn(move || {
        let _ = listener.serve(usize::MAX, move |mut link| {
            // A connection that sends no request is not an ask.
            let Ok(Some(_request)) = read_message(&mut link) else {
                return;
            };
            // `.lock()` takes the lock for the one send; `.send(())` hands the unit value over the channel.
            let _ = shared_ask_sender
                .lock()
                .expect("hold the ask sender")
                .send(());
            // `.lock()` takes the lock for the one script; `.next()` hands over the next one.
            let script = waiting
                .lock()
                .expect("hold the scripts")
                .next()
                // `.unwrap_or_default()` gives an empty script once the scripts are used up.
                .unwrap_or_default();
            for step in script {
                // `match` picks the branch of the step's case.
                match step {
                    Step::Say(answer) => {
                        let _ = write_message(&mut link, &answer.to_fields());
                    }
                    Step::SayNonsense => {
                        let _ = write_message(&mut link, &[b"nonsense"]);
                    }
                    Step::Hear => {
                        let Ok(Some(fields)) = read_message(&mut link) else {
                            return;
                        };
                        let _ = shared_report_sender
                            .lock()
                            .expect("hold the report sender")
                            .send(Report::from_fields(fields).expect("a report"));
                    }
                }
            }
            link.finish();
        });
    });
    return Scripted {
        address,
        stop,
        asks,
        reports,
    };
}

/// What:
///     One client conversation against a scripted server:
///     its outcome,
///     how often it asked and what it reported.
/// Why:
///     Every test compares these three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function converse(server: Scripted): { outcome: string | undefined; asks: number; reports: Report[] };
/// ```
fn converse(server: Scripted) -> (Result<(), String>, usize, Vec<Report>) {
    // What:     A record of made-up values; `.into()` converts fixed text into the field's type and `vec![...]` builds
    //           a list.
    // Why:      The scripted server reads the request and nothing of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = { buildId: 'a build', ... };
    // ```
    let request = Request {
        build_id: b"a build".to_vec(),
        desktop_session: "/run/a/wayland-0".into(),
        focus_permission: "".into(),
        current_folder: "/".into(),
        arguments: vec!["https://example.test/".into()],
    };
    // `|| ...` is an arrow function without parameters; `&server.address` lends the address.
    let outcome = have_the_picker_shown(&request, || {
        return connection::connect(&server.address, std::time::Duration::from_secs(10))
            .map_err(|error| return error.to_string());
    });
    server.stop.stop_and_wait();
    // `.iter().count()` reads every value the channel holds until its senders are gone.
    let asks = server.asks.iter().count();
    let reports = server.reports.iter().collect();
    return (outcome, asks, reports);
}

/// What:
///     A "start" answer that runs a shell's script.
/// Why:
///     The shell stands for any program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const start = (how: HowToStart, script: string): Answer => ({ name: 'start', how, program: '/bin/sh', arguments: ['-c', script] });
/// ```
fn start(
    how: HowToStart,
    script: &str,
) -> Step {
    return Step::Say(Answer::Start {
        how,
        program: "/bin/sh".into(),
        arguments: vec!["-c".into(), script.into()],
    });
}

/// What:
///     "done" ends the conversation with success after one ask.
/// Why:
///     The user cancelled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('done ends with success', () => { });
/// ```
#[test]
fn done_ends_with_success_after_one_ask() {
    let server = scripted_server("done", vec![vec![Step::Say(Answer::Done)]]);
    assert_eq!(converse(server), (Ok(()), 1, Vec::new()));
}

/// What:
///     A server of another build and a connection that ends without an answer are each asked again.
/// Why:
///     In both cases a new server serves the next ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a server that left is asked again', () => { });
/// ```
#[test]
fn another_build_and_a_server_that_left_are_asked_again() {
    let server = scripted_server(
        "again",
        vec![
            vec![Step::Say(Answer::OtherVersion)],
            Vec::new(),
            vec![Step::Say(Answer::Done)],
        ],
    );
    assert_eq!(converse(server), (Ok(()), 3, Vec::new()));
}

/// What:
///     A server that ends every conversation is given up after `ASKS_PER_LINK` asks.
/// Why:
///     The asks are bounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the asks are bounded', () => { });
/// ```
#[test]
fn a_server_that_always_leaves_is_given_up_after_the_bound() {
    // What:     `(0..ASKS_PER_LINK + 1).map(|_| ...).collect()` builds one more silent connection than the bound.
    // Why:      A client that asked past the bound would be seen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scripts = Array.from({ length: ASKS_PER_LINK + 1 }, () => []);
    // ```
    let scripts = (0..ASKS_PER_LINK + 1).map(|_| return Vec::new()).collect();
    let server = scripted_server("always-leaves", scripts);
    let (outcome, asks, reports) = converse(server);
    assert_eq!(
        outcome,
        Err(
            "no picker server took the link in 3 tries: each one left or is of another build"
                .to_owned()
        )
    );
    assert_eq!(asks, ASKS_PER_LINK);
    assert!(reports.is_empty());
    // A server that says every time that it is of another build is given up after the same number of asks.
    let other_builds = (0..ASKS_PER_LINK + 1)
        .map(|_| return vec![Step::Say(Answer::OtherVersion)])
        .collect();
    let (given_up, other_build_asks, _) =
        converse(scripted_server("always-another-build", other_builds));
    assert!(
        given_up
            .unwrap_err()
            .starts_with("no picker server took the link")
    );
    assert_eq!(other_build_asks, ASKS_PER_LINK);
}

/// What:
///     Another desktop session and an answer of no known form give up at once.
/// Why:
///     Asking the same server again would get the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('no second ask', () => { });
/// ```
#[test]
fn another_desktop_session_and_nonsense_give_up_at_once() {
    let elsewhere = scripted_server(
        "elsewhere",
        vec![vec![Step::Say(Answer::OtherDesktopSession)]],
    );
    assert_eq!(
        converse(elsewhere),
        (
            Err("the picker server shows its windows in another desktop session".to_owned()),
            1,
            Vec::new()
        )
    );
    let garbled = scripted_server("garbled", vec![vec![Step::SayNonsense]]);
    let (outcome, asks, _reports) = converse(garbled);
    // `.unwrap_err()` takes the words out of the failure, or fails the test.
    assert!(
        outcome
            .unwrap_err()
            .starts_with("the picker server's answer could not be understood")
    );
    assert_eq!(asks, 1);
}

/// What:
///     A started program is reported "started";
///     a failed one is reported with its words,
///     and the next choice is carried out.
/// Why:
///     The window shows the words and the user chooses again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a failed start is followed by the next choice', () => { });
/// ```
#[test]
fn each_start_is_reported_and_a_failure_waits_for_the_next_choice() {
    let started = scripted_server(
        "started",
        vec![vec![
            start(HowToStart::WaitUntilItEnds, "exit 0"),
            Step::Hear,
        ]],
    );
    assert_eq!(converse(started), (Ok(()), 1, vec![Report::Started]));
    let again = scripted_server(
        "chosen-again",
        vec![vec![
            start(HowToStart::WaitUntilItEnds, "echo refused >&2; exit 1"),
            Step::Hear,
            start(HowToStart::LeaveItRunning, "exit 0"),
            Step::Hear,
        ]],
    );
    assert_eq!(
        converse(again),
        (
            Ok(()),
            1,
            vec![
                Report::Failed {
                    text: "refused".to_owned()
                },
                Report::Started
            ]
        )
    );
}

/// What:
///     "done" after a failure,
///     also one that arrives while the program is being started,
///     ends with success;
///     a server that ends then leaves the picker to run on its own.
/// Why:
///     A cancel is the user's answer;
///     a server that died leaves the link unopened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('cancel after a failure', () => { });
/// ```
#[test]
fn done_after_a_failure_ends_with_success_and_a_lost_server_does_not() {
    let cancelled = scripted_server(
        "cancelled-after-failure",
        vec![vec![
            start(HowToStart::WaitUntilItEnds, "exit 1"),
            Step::Hear,
            Step::Say(Answer::Done),
        ]],
    );
    let (outcome, _asks, reports) = converse(cancelled);
    assert_eq!(outcome, Ok(()));
    assert_eq!(reports.len(), 1);
    // The cancel is sent right after "start", before the program ends.
    let meanwhile = scripted_server(
        "cancelled-meanwhile",
        vec![vec![
            start(HowToStart::WaitUntilItEnds, "sleep 1; exit 1"),
            Step::Say(Answer::Done),
        ]],
    );
    assert_eq!(converse(meanwhile).0, Ok(()));
    let lost = scripted_server(
        "lost-after-failure",
        vec![vec![
            start(HowToStart::WaitUntilItEnds, "exit 1"),
            Step::Hear,
        ]],
    );
    assert_eq!(
        converse(lost).0,
        Err(
            "the picker server ended while its window showed why a program could not be started"
                .to_owned()
        )
    );
}

/// What:
///     With no connection to be had,
///     the words why are the outcome.
/// Why:
///     The client then runs the picker on its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('no server', () => { });
/// ```
#[test]
fn no_connection_gives_the_words_why() {
    let request = Request {
        build_id: Vec::new(),
        desktop_session: "".into(),
        focus_permission: "".into(),
        current_folder: "/".into(),
        arguments: Vec::new(),
    };
    assert_eq!(
        have_the_picker_shown(&request, || return Err("nothing to talk to".to_owned())),
        Err("nothing to talk to".to_owned())
    );
}
