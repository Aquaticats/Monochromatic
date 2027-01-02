//! How the server ends:
//! for a client of another build,
//! after its idle time,
//! and at once when another server runs already.

use crate::running_server;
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
use browser_selector_shared_by_client_and_server::command_line_of_the_server_program::SERVER_PROGRAM_NAME;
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
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Answer;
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
use connection_between_a_client_and_its_server::connection;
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
    let address =
        connection::address_for(SERVER_PROGRAM_NAME, &server.runtime).expect("an address");
    assert!(
        connection::connect(&address, std::time::Duration::from_secs(10)).is_err(),
        "the server still listens"
    );
    assert!(
        connection::listen(&address)
            .expect("try the address")
            .is_some(),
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
    assert_eq!(
        server.session.ask("ping"),
        "ok",
        "the server ended with a window open"
    );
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

/// What:
///     A request's focus permission is taken by the window made for it,
///     and a request without one takes none.
///     The server's own lines say so;
///     the nested compositor has no activation protocol,
///     so what a desktop then does with it is not seen here.
/// Why:
///     Slint asks its hook for a window's settings at a moment of its own choosing;
///     the permission must be in place just then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('a focus permission reaches its window', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_request_s_focus_permission_reaches_its_window() {
    let mut server = running_server::start("focus-permission", 3);
    let home = server.folder.home();
    let mut request = server.request(&home, &["https://example.test/focus"]);
    request.focus_permission = "token-of-this-request".into();
    let allowed = server.send(&request);
    server.wait_for_windows(1);
    let plain = server.send_link("https://example.test/no-permission");
    server.wait_for_windows(2);
    server.key("esc");
    server.wait_for_windows(1);
    server.key("esc");
    server.wait_for_windows(0);
    // `drop` closes both client ends, so the server has nothing left to wait for.
    drop((allowed, plain));
    let log = server.wait_for_end();
    assert!(
        log.contains("request 1: window opened with its focus permission\n"),
        "{log}"
    );
    assert!(log.contains("request 2: window opened\n"), "{log}");
}

/// What:
///     A server whose compositor goes away ends.
///     The server here is a second program of the compositor and not the one it hosts,
///     so the compositor's end does not end it by force.
/// Why:
///     A server left over from an ended desktop session would keep the address,
///     and the next session's links would reach a program that can draw nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('a server without its compositor ends', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_server_ends_when_its_compositor_goes_away() {
    let mut hosting = running_server::start_without_a_server("compositor-gone");
    let display = hosting.display();
    // What:     The server is started by the test itself, on the compositor's display, and in its runtime folder.
    // Why:      The test holds its process and can see it end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const server = spawn(SERVER_PROGRAM, [], { env: { XDG_RUNTIME_DIR, WAYLAND_DISPLAY, HOME } });
    // ```
    let server = Command::new(SERVER_PROGRAM)
        .env_clear()
        .env("XDG_RUNTIME_DIR", &hosting.runtime)
        // The display's full path, which Wayland allows beside the name inside the runtime folder.
        .env("WAYLAND_DISPLAY", hosting.runtime.join(&display))
        .env("HOME", hosting.folder.home())
        .env("XDG_DATA_DIRS", hosting.folder.path.join("no-system-data"))
        .spawn()
        .expect("start a server on the compositor's display");
    // A window shows that the server is up and drawing before the compositor goes.
    let _open = hosting.send_link("https://example.test/before-the-compositor-goes");
    hosting.wait_for_windows(1);
    assert_eq!(hosting.session.ask("quit"), "ok");
    // The server ends on its own; its status is not required to be success, since its display broke.
    ended_in_time(server);
}

/// What:
///     With `--idle-seconds 0` the server does not end on its own.
/// Why:
///     Bazel's option means the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('zero means never', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn an_idle_time_of_zero_never_ends_the_server() {
    let mut server = running_server::start("idle-never", 0);
    let _bound = server.connect();
    // Longer than a timer of zero would take, and than the server takes to start its event loop.
    std::thread::sleep(Duration::from_secs(3));
    let _window = server.send_link("https://example.test/still-there");
    server.wait_for_windows(1);
}

/// What:
///     Ten requests opened and cancelled leave the server with no more open files and threads than three did.
/// Why:
///     The server stays for hours and takes one request for each link:
///     a connection,
///     a thread or a window kept after each would pile up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('nothing piles up', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn closed_requests_leave_no_open_file_or_thread_behind() {
    let mut server = running_server::start("nothing-piles-up", 300);
    // What:     A closure that opens one window and cancels it, `times` over. `|running, times| ...` is an
    //           arrow function; `for _ in 0..times` repeats that many times.
    // Why:      The first requests start threads that stay, so they are not counted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const openAndCancel = (running, times) => { for (let i = 0; i < times; i++) { /* ... */ } };
    // ```
    let open_and_cancel = |running: &mut running_server::RunningServer, times: usize| {
        for _ in 0..times {
            let mut request = running.send_link("https://example.test/again");
            running.wait_for_windows(1);
            running.key("esc");
            assert_eq!(answer(&mut request), Some(Answer::Done));
            assert_eq!(answer(&mut request), None);
            running.wait_for_windows(0);
        }
    };
    open_and_cancel(&mut server, 3);
    let (files_before, threads_before) = server.open_files_and_threads();
    open_and_cancel(&mut server, 10);
    // What:     The conversation threads end a moment after their connections, so the counts are looked at until
    //           they are low enough or the time is up.
    // Why:      A kept connection would add one file for each request, ten in all; two is slack for a thread the
    //           libraries start late.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (tooMany(this.openFilesAndThreads())) { await sleep(50); }
    // ```
    let began = Instant::now();
    loop {
        let (files, threads) = server.open_files_and_threads();
        if files <= files_before + 2 && threads <= threads_before + 2 {
            break;
        }
        assert!(
            began.elapsed() < Duration::from_secs(20),
            "after three requests {files_before} files and {threads_before} threads, after thirteen {files} and {threads}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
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
