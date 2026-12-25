//! How the server ends:
//! for a client of another build,
//! after its idle time,
//! and at once when another server runs already.

/// The harness,
/// from the file beside this one.
/// What:
///     `crate::` starts a path at this test program's own top.
/// Why:
///     Each test runs one server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as runningServer from './running_server.ts';
/// ```
use crate::running_server;
/// Reading an answer.
/// What:
///     `answer` of the harness.
/// Why:
///     Each test reads the server's answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answer } from './running_server.ts';
/// ```
use crate::running_server::answer;
/// Waiting for a started program.
/// What:
///     `ended_in_time` of the harness.
/// Why:
///     The second server is a program of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { endedInTime } from './running_server.ts';
/// ```
use crate::running_server::ended_in_time;
/// The server program's path.
/// What:
///     `SERVER_PROGRAM` of the harness.
/// Why:
///     The second server is started from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVER_PROGRAM } from './running_server.ts';
/// ```
use crate::running_server::SERVER_PROGRAM;
/// The connection between the client and the server.
/// What:
///     The library's module for the socket.
/// Why:
///     One test asks whether anybody still listens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as connection from '@monochromatic-dev/browser-selector/connection';
/// ```
use browser_selector::connection_between_client_and_server as connection;
/// The answers.
/// What:
///     `Answer` of the library's shared module.
/// Why:
///     The tests compare with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer } from '@monochromatic-dev/browser-selector/requests-and-answers';
/// ```
use browser_selector::requests_and_answers_of_client_and_server::Answer;
/// A started process.
/// What:
///     `Command` describes a process before it starts.
/// Why:
///     The second server is started with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::Command;
/// A length of time.
/// What:
///     `Duration` is a span of time with its unit in the type.
/// Why:
///     The idle time of a test is a few seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number of milliseconds.
/// ```
use std::time::Duration;
/// A moment on a clock that only goes forward.
/// What:
///     `Instant` is such a moment.
/// Why:
///     The tests measure how long the server stayed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `performance.now()`.
/// ```
use std::time::Instant;

/// What:
///     A client of another build is told "other-version";
///     from then on nobody can connect,
///     the open window stays,
///     and the server ends once it is closed.
/// Why:
///     After an install the new client must get a new server without losing the windows already open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('another build', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_client_of_another_build_ends_the_server_once_its_windows_are_closed() {
    let mut server = running_server::start("other-build", 300);
    let mut open = server.send_link("https://example.test/open");
    server.wait_for_windows(1);
    server.wait_for_text("Alpha Browser");
    let home = server.folder.home();
    let mut request = server.request(&home, &["https://example.test/newer"]);
    // `.to_vec()` copies fixed bytes into an owned list.
    request.build_id = b"another build".to_vec();
    let mut newer = server.send(&request);
    assert_eq!(answer(&mut newer), Some(Answer::OtherVersion));
    assert_eq!(answer(&mut newer), None);
    // What:     The same address a client would use, tried once.
    // Why:      After the answer the address must be free: nobody listens on it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.throws(() => connect(addressForRuntimeFolder(runtime)));
    // ```
    let address = connection::address_for_runtime_folder(&server.runtime).expect("an address");
    assert!(connection::connect(&address).is_err(), "the server still listens");
    assert!(
        connection::listen(&address).expect("try the address").is_some(),
        "a newer server cannot take the address"
    );
    server.wait_for_windows(1);
    server.key("esc");
    assert_eq!(answer(&mut open), Some(Answer::Done));
    server.wait_for_end();
}

/// What:
///     With an idle time of five seconds the server stays as long as a window is open,
///     and ends five seconds after the last one closed.
/// Why:
///     The idle time counts from the moment the last window closed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('idle after the last window', async () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn the_idle_stop_ends_the_server_after_the_last_window_closed() {
    let idle = Duration::from_secs(5);
    let mut server = running_server::start("idle-after-window", idle.as_secs());
    let mut open = server.send_link("https://example.test/idle");
    server.wait_for_windows(1);
    server.wait_for_text("Alpha Browser");
    // What:     `std::thread::sleep` waits; `idle + Duration::from_secs(2)` is longer than the idle time.
    // Why:      A server with a window open must outlast it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await sleep(idle + 2000);
    // ```
    std::thread::sleep(idle + Duration::from_secs(2));
    assert_eq!(server.session.ask("ping"), "ok", "the server ended with a window open");
    server.wait_for_windows(1);
    let closed = Instant::now();
    server.key("esc");
    assert_eq!(answer(&mut open), Some(Answer::Done));
    server.wait_for_end();
    assert!(
        closed.elapsed() >= idle,
        "the server ended {:?} after its last window closed",
        closed.elapsed()
    );
}

/// A server that never got a request ends after its idle time too.
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_server_that_never_opened_a_window_ends_after_the_idle_time() {
    let server = running_server::start("idle-without-window", 2);
    server.wait_for_end();
}

/// What:
///     A second server in the same runtime folder ends with success at once,
///     and the first one goes on.
/// Why:
///     Two clients starting a server at the same moment must end with one server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('a second server', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_second_server_in_the_same_runtime_folder_ends_with_success() {
    let mut server = running_server::start("second-server", 300);
    let _bound = server.connect();
    // What:     The second server gets the same runtime folder and no display.
    // Why:      It must leave before it needs one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const second = spawn(SERVER_PROGRAM, [], { env: { XDG_RUNTIME_DIR, HOME } });
    // ```
    let second = Command::new(SERVER_PROGRAM)
        .env_clear()
        .env("XDG_RUNTIME_DIR", &server.runtime)
        .env("HOME", server.folder.home())
        .spawn()
        .expect("start a second server");
    assert!(ended_in_time(second).success());
    let _request = server.send_link("https://example.test/after-the-second");
    server.wait_for_windows(1);
}
