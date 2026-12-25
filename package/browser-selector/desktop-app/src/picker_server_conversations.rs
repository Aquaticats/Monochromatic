//! Accepts connections and follows the conversation on each,
//! every one on a thread of its own,
//! so a client that is slow holds up no other.
//! What concerns a window is handed to the event loop's thread.

/// Text of the operating system,
/// owned.
/// What:
///     `OsString` is text which need not be valid Unicode.
/// Why:
///     The server's desktop session is compared with each request's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsString;

/// One end of a conversation.
/// What:
///     `Connection` of the library's connection module.
/// Why:
///     Requests are read from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Connection } from '@monochromatic-dev/browser-selector/connection';
/// ```
use browser_selector_shared_by_client_and_server::connection_between_client_and_server::Connection;
/// The server's listening socket.
/// What:
///     `Listener` of the connection module.
/// Why:
///     The accepting thread serves it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Listener } from '@monochromatic-dev/browser-selector/connection';
/// ```
use browser_selector_shared_by_client_and_server::connection_between_client_and_server::Listener;
/// The handle that stops the accepting.
/// What:
///     `Stop` of the connection module.
/// Why:
///     A request of another build stops it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Stop } from '@monochromatic-dev/browser-selector/connection';
/// ```
use browser_selector_shared_by_client_and_server::connection_between_client_and_server::Stop;
/// A program's own lines.
/// What:
///     `write_line` writes to standard error.
/// Why:
///     A conversation that goes wrong says so there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeLine } from '@monochromatic-dev/browser-selector/lines';
/// ```
use browser_selector_shared_by_client_and_server::lines_written_to_standard_error::write_line;
/// Read one message.
/// What:
///     `read_message` of the message format.
/// Why:
///     Requests and reports arrive as messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readMessage } from '@monochromatic-dev/browser-selector/messages';
/// ```
use browser_selector_shared_by_client_and_server::messages_between_client_and_server::read_message;
/// Write one message.
/// What:
///     `write_message` of the message format.
/// Why:
///     The two refusals are written here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeMessage } from '@monochromatic-dev/browser-selector/messages';
/// ```
use browser_selector_shared_by_client_and_server::messages_between_client_and_server::write_message;
/// The answers.
/// What:
///     `Answer` of the shared module of names and fields.
/// Why:
///     The refusals are two of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer } from '@monochromatic-dev/browser-selector/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Answer;
/// The client's reports.
/// What:
///     `Report` of the shared module.
/// Why:
///     Everything after the request is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Report } from '@monochromatic-dev/browser-selector/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Report;
/// A request.
/// What:
///     `Request` of the shared module.
/// Why:
///     The first message is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Request } from '@monochromatic-dev/browser-selector/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Request;
/// Ask whether a request comes from this build.
/// What:
///     `is_of_this_build` reads the first field.
/// Why:
///     Another build's request is answered without reading further.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isOfThisBuild } from '@monochromatic-dev/browser-selector/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::is_of_this_build;

/// The events of the windows,
/// from the file beside this one.
/// What:
///     `crate::` starts a path at this program's own top.
/// Why:
///     What arrives on a connection becomes such an event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as openRequests from './picker_server_open_requests.ts';
/// ```
use crate::picker_server_open_requests;

/// What:
///     Starts the thread that accepts connections.
///     `Listener` is taken over by it.
///     `std::io::Result<()>` is "done,
///     or why no thread could be started".
/// Why:
///     The event loop's thread must stay free for the windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function start(listener: Listener, desktopSession: string): void;
/// ```
pub(crate) fn start(
    listener: Listener,
    desktop_session: OsString,
) -> std::io::Result<()> {
    let stop = listener.stop_handle();
    // What:     `std::thread::Builder::new().name(...).spawn(closure)?` starts a thread with a name, running the
    //           closure; `move` gives the closure the values it uses. `"accept".into()` turns the fixed text into
    //           owned text.
    // Why:      `spawn` through the builder reports a failure instead of ending the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // new Worker(() => acceptLoop(listener, desktopSession));
    // ```
    std::thread::Builder::new()
        .name("accept".into())
        .spawn(move || accept(listener, stop, desktop_session))?;
    return Ok(());
}

/// What:
///     Serves the listener,
///     giving each connection a thread and a number.
/// Why:
///     A number names a request in events and lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function accept(listener: Listener, stop: Stop, desktopSession: string): void;
/// ```
fn accept(
    listener: Listener,
    stop: Stop,
    desktop_session: OsString,
) {
    // `let mut` declares a count that changes; `u64` is 64 bits without a sign.
    let mut number: u64 = 0;
    // What:     `listener.serve(|connection| ...)` hands each connection to the closure until accepting stops.
    //           `stop.clone()` and `desktop_session.clone()` are copies each thread takes over.
    // Why:      Each conversation waits on its own client.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await listener.serve((connection) => new Worker(() => converse(connection, ++number)));
    // ```
    let served = listener.serve(|connection| {
        number += 1;
        let stop_for_thread = stop.clone();
        let session_for_thread = desktop_session.clone();
        // `number` is copied into the closure as it is now.
        let this_number = number;
        let spawned = std::thread::Builder::new()
            .name(format!("request {this_number}"))
            .spawn(move || {
                // `if let Err(error) = ...` writes a line when the conversation ended in a failure.
                if let Err(error) =
                    converse(this_number, connection, &stop_for_thread, &session_for_thread)
                {
                    write_line(&format!("picker server: request {this_number}: {error:#}"));
                }
            });
        if let Err(error) = spawned {
            write_line(&format!("picker server: request {this_number}: no thread: {error}"));
        }
    });
    // What:     A failure of accepting ends it; the server then leaves once its windows are closed.
    // Why:      A server that cannot accept would hold the address without answering.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (served failed) invokeFromEventLoop(leave);
    // ```
    if let Err(error) = served {
        write_line(&format!("picker server: accepting failed: {error}"));
        hand_over(picker_server_open_requests::leave);
    }
}

/// What:
///     Follows one connection from its request to its end.
///     `&Stop` and `&OsString` are lent;
///     `anyhow::Result<()>` is "done,
///     or any failure with its explanation".
/// Why:
///     One conversation is one request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function converse(number: number, connection: Connection, stop: Stop, desktopSession: string): void;
/// ```
fn converse(
    number: u64,
    mut connection: Connection,
    stop: &Stop,
    desktop_session: &OsString,
) -> anyhow::Result<()> {
    // What:     `read_message(&mut connection)?` reads the first message; `let Some(fields) = ... else` leaves when
    //           the other end closed without sending one.
    // Why:      A connection that asks nothing needs no answer, as the one that wakes the listener to stop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fields = readMessage(connection); if (fields === undefined) return;
    // ```
    let Some(fields) = read_message(&mut connection)? else {
        return Ok(());
    };
    // `!` before a value is "not"; `&fields` lends the list and `.as_bytes()` views the identity as bytes.
    if !is_of_build(&fields, BUILD_ID.as_bytes()) {
        write_line(&format!(
            "picker server: request {number}: from another build: accepting no more requests"
        ));
        // What:     Closes the listening socket first, and answers once it is closed.
        // Why:      The client starts a new server on the answer, which needs the address to be free.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await stop.stopAndWait();
        // ```
        stop.stop_and_wait();
        hand_over(picker_server_open_requests::leave);
        return refuse(connection, &Answer::OtherVersion);
    }
    // `?` returns at once when the fields are no request.
    let request = Request::from_fields(fields)?;
    // `!=` compares the two texts.
    if request.desktop_session != *desktop_session {
        write_line(&format!("picker server: request {number}: from another desktop session"));
        return refuse(connection, &Answer::OtherDesktopSession);
    }
    // What:     `.try_clone()?` is a second handle on the connection, for the window's thread to write to.
    // Why:      This thread goes on reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const writer = connection; // one object does both in Node
    // ```
    let writer = connection.try_clone()?;
    // What:     `move || ...` is an arrow function without parameters that takes over `request` and `writer`.
    // Why:      The window is made on the event loop's thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // invokeFromEventLoop(() => openRequests.open(number, request, writer));
    // ```
    hand_over(move || picker_server_open_requests::open(number, request, writer));
    // What:     `let outcome = loop { ... break value ... };` repeats until a `break`, whose value the loop has.
    // Why:      The reports are read until the client closes its end, or the server closes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (;;) { const fields = readMessage(connection); if (fields === undefined) break; report(fields); }
    // ```
    let outcome = loop {
        let report_fields = match read_message(&mut connection) {
            Ok(Some(received)) => received,
            Ok(None) => break Ok(()),
            Err(error) => break Err(error.into()),
        };
        match Report::from_fields(report_fields) {
            Ok(report) => hand_over(move || {
                picker_server_open_requests::client_reported(number, report);
            }),
            // `.into()` converts the failure into `anyhow`'s.
            Err(error) => break Err(error.into()),
        }
    };
    // Every end of the reading takes the window with it.
    hand_over(move || picker_server_open_requests::client_left(number));
    return outcome;
}

/// What:
///     Writes a refusing answer and ends the conversation.
///     `connection` is taken over,
///     so it is closed when this returns.
/// Why:
///     Both refusals end this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuse(connection: Connection, answer: Answer): void;
/// ```
fn refuse(
    mut connection: Connection,
    answer: &Answer,
) -> anyhow::Result<()> {
    write_message(&mut connection, &answer.to_fields())?;
    connection.finish();
    return Ok(());
}

/// What:
///     Runs `event` on the event loop's thread,
///     after the events handed over before it.
///     `impl FnOnce() + Send + 'static` is a closure called once that may move to another thread and borrows
///     nothing from this one;
///     `'static` is such a lifetime,
///     the name Rust gives to "for as long as the program runs".
/// Why:
///     Windows may only be touched there,
///     and the order of one client's events is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOver(event: () => void): void { queueMicrotask(event); }
/// ```
fn hand_over(event: impl FnOnce() + Send + 'static) {
    // What:     `slint::invoke_from_event_loop` queues the closure for the thread running the loop. It fails once
    //           the loop has ended.
    // Why:      An event that arrives while the server ends has nothing left to change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { mainThread.postMessage(event); } catch { writeLine(...); }
    // ```
    if let Err(error) = slint::invoke_from_event_loop(event) {
        write_line(&format!("picker server: an event could not be handed over: {error}"));
    }
}/// Ask whether a request comes from a program of one build.
/// What:
///     `is_of_build` reads the first field and compares it with the identity it is given.
/// Why:
///     Another build's request is answered without reading further.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isOfBuild } from '@monochromatic-dev/browser-selector/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::is_of_build;
/// The identity of this program's build,
/// from the library.
/// What:
///     A fixed text the build script made from the sources.
/// Why:
///     A request from a program of this build starts with the same text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BUILD_ID } from '@monochromatic-dev/browser-selector/identity-of-this-build';
/// ```
use browser_selector::identity_of_this_build::BUILD_ID;

/// The events of the windows,
/// from the file beside this one.
/// What:
///     `crate::` starts a path at this program's own top.
/// Why:
///     What arrives on a connection becomes such an event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as openRequests from './picker_server_open_requests.ts';
/// ```
use crate::picker_server_open_requests;

/// What:
///     Starts the thread that accepts connections.
///     `Listener` is taken over by it.
///     `std::io::Result<()>` is "done,
///     or why no thread could be started".
/// Why:
///     The event loop's thread must stay free for the windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function start(listener: Listener, desktopSession: string): void;
/// ```
pub(crate) fn start(
    listener: Listener,
    desktop_session: OsString,
) -> std::io::Result<()> {
    let stop = listener.stop_handle();
    // What:     `std::thread::Builder::new().name(...).spawn(closure)?` starts a thread with a name, running the
    //           closure; `move` gives the closure the values it uses. `"accept".into()` turns the fixed text into
    //           owned text.
    // Why:      `spawn` through the builder reports a failure instead of ending the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // new Worker(() => acceptLoop(listener, desktopSession));
    // ```
    std::thread::Builder::new()
        .name("accept".into())
        .spawn(move || accept(listener, stop, desktop_session))?;
    return Ok(());
}

/// What:
///     Serves the listener,
///     giving each connection a thread and a number.
/// Why:
///     A number names a request in events and lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function accept(listener: Listener, stop: Stop, desktopSession: string): void;
/// ```
fn accept(
    listener: Listener,
    stop: Stop,
    desktop_session: OsString,
) {
    // `let mut` declares a count that changes; `u64` is 64 bits without a sign.
    let mut number: u64 = 0;
    // What:     `listener.serve(|connection| ...)` hands each connection to the closure until accepting stops.
    //           `stop.clone()` and `desktop_session.clone()` are copies each thread takes over.
    // Why:      Each conversation waits on its own client.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await listener.serve((connection) => new Worker(() => converse(connection, ++number)));
    // ```
    let served = listener.serve(|connection| {
        number += 1;
        let stop_for_thread = stop.clone();
        let session_for_thread = desktop_session.clone();
        // `number` is copied into the closure as it is now.
        let this_number = number;
        let spawned = std::thread::Builder::new()
            .name(format!("request {this_number}"))
            .spawn(move || {
                // `if let Err(error) = ...` writes a line when the conversation ended in a failure.
                if let Err(error) =
                    converse(this_number, connection, &stop_for_thread, &session_for_thread)
                {
                    write_line(&format!("picker server: request {this_number}: {error:#}"));
                }
            });
        if let Err(error) = spawned {
            write_line(&format!("picker server: request {this_number}: no thread: {error}"));
        }
    });
    // What:     A failure of accepting ends it; the server then leaves once its windows are closed.
    // Why:      A server that cannot accept would hold the address without answering.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (served failed) invokeFromEventLoop(leave);
    // ```
    if let Err(error) = served {
        write_line(&format!("picker server: accepting failed: {error}"));
        hand_over(picker_server_open_requests::leave);
    }
}

/// What:
///     Follows one connection from its request to its end.
///     `&Stop` and `&OsString` are lent;
///     `anyhow::Result<()>` is "done,
///     or any failure with its explanation".
/// Why:
///     One conversation is one request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function converse(number: number, connection: Connection, stop: Stop, desktopSession: string): void;
/// ```
fn converse(
    number: u64,
    mut connection: Connection,
    stop: &Stop,
    desktop_session: &OsString,
) -> anyhow::Result<()> {
    // What:     `read_message(&mut connection)?` reads the first message; `let Some(fields) = ... else` leaves when
    //           the other end closed without sending one.
    // Why:      A connection that asks nothing needs no answer, as the one that wakes the listener to stop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fields = readMessage(connection); if (fields === undefined) return;
    // ```
    let Some(fields) = read_message(&mut connection)? else {
        return Ok(());
    };
    // `!` before a value is "not"; `&fields` lends the list.
    if !is_of_this_build(&fields) {
        write_line(&format!(
            "picker server: request {number}: from another build: accepting no more requests"
        ));
        // What:     Closes the listening socket first, and answers once it is closed.
        // Why:      The client starts a new server on the answer, which needs the address to be free.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await stop.stopAndWait();
        // ```
        stop.stop_and_wait();
        hand_over(picker_server_open_requests::leave);
        return refuse(connection, &Answer::OtherVersion);
    }
    // `?` returns at once when the fields are no request.
    let request = Request::from_fields(fields)?;
    // `!=` compares the two texts.
    if request.desktop_session != *desktop_session {
        write_line(&format!("picker server: request {number}: from another desktop session"));
        return refuse(connection, &Answer::OtherDesktopSession);
    }
    // What:     `.try_clone()?` is a second handle on the connection, for the window's thread to write to.
    // Why:      This thread goes on reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const writer = connection; // one object does both in Node
    // ```
    let writer = connection.try_clone()?;
    // What:     `move || ...` is an arrow function without parameters that takes over `request` and `writer`.
    // Why:      The window is made on the event loop's thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // invokeFromEventLoop(() => openRequests.open(number, request, writer));
    // ```
    hand_over(move || picker_server_open_requests::open(number, request, writer));
    // What:     `let outcome = loop { ... break value ... };` repeats until a `break`, whose value the loop has.
    // Why:      The reports are read until the client closes its end, or the server closes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (;;) { const fields = readMessage(connection); if (fields === undefined) break; report(fields); }
    // ```
    let outcome = loop {
        let report_fields = match read_message(&mut connection) {
            Ok(Some(received)) => received,
            Ok(None) => break Ok(()),
            Err(error) => break Err(error.into()),
        };
        match Report::from_fields(report_fields) {
            Ok(report) => hand_over(move || {
                picker_server_open_requests::client_reported(number, report);
            }),
            // `.into()` converts the failure into `anyhow`'s.
            Err(error) => break Err(error.into()),
        }
    };
    // Every end of the reading takes the window with it.
    hand_over(move || picker_server_open_requests::client_left(number));
    return outcome;
}

/// What:
///     Writes a refusing answer and ends the conversation.
///     `connection` is taken over,
///     so it is closed when this returns.
/// Why:
///     Both refusals end this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuse(connection: Connection, answer: Answer): void;
/// ```
fn refuse(
    mut connection: Connection,
    answer: &Answer,
) -> anyhow::Result<()> {
    write_message(&mut connection, &answer.to_fields())?;
    connection.finish();
    return Ok(());
}

/// What:
///     Runs `event` on the event loop's thread,
///     after the events handed over before it.
///     `impl FnOnce() + Send + 'static` is a closure called once that may move to another thread and borrows
///     nothing from this one;
///     `'static` is such a lifetime,
///     the name Rust gives to "for as long as the program runs".
/// Why:
///     Windows may only be touched there,
///     and the order of one client's events is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOver(event: () => void): void { queueMicrotask(event); }
/// ```
fn hand_over(event: impl FnOnce() + Send + 'static) {
    // What:     `slint::invoke_from_event_loop` queues the closure for the thread running the loop. It fails once
    //           the loop has ended.
    // Why:      An event that arrives while the server ends has nothing left to change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { mainThread.postMessage(event); } catch { writeLine(...); }
    // ```
    if let Err(error) = slint::invoke_from_event_loop(event) {
        write_line(&format!("picker server: an event could not be handed over: {error}"));
    }
}
