//! Serving one connected later-start client on the running player's pipe.
//!
//! The server reads the one request,
//! answers with its accepted or refused byte before the bound,
//! and either adds an ordinary start's paths to the gather
//! or hands a complete dropped list directly to the holder's delivery.

/// Imports the owned path type.
/// What:
///     `PathBuf` is an owned file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     One complete dropped list is moved from the decoded request into the delivery.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;
/// Imports the shared owner of the delivery state and the gather's lock.
/// What:
///     `Arc` counts owners of one value across threads,
///     the sibling of the single-thread `Rc`;
///     `Mutex` gives the listener and worker threads turns at the gather.
/// Why:
///     The server thread,
/// workers and the holder share the same delivery queue and gather.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared by reference.
/// ```
use std::sync::{
    Arc,
    Mutex,
};
/// Imports the time types for the request deadline.
/// What:
///     `Duration` is a length of time;
///     `Instant` is a monotonic time point.
/// Why:
///     A half-connected client must not hold the server thread past the crate bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; type Instant = number;
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Imports the lock helper that recovers a poisoned gather mutex.
/// What:
///     `lock_recovering` takes the guarded gather after a worker panic.
/// Why:
///     One panicking client must not stop every later start being gathered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lockRecovering } from './windows';
/// ```
use super::lock_recovering;
/// Imports the pipe handle,
/// event,
/// failure and bounded I/O calls.
/// What:
///     `OwnedHandle` is the connected pipe;
///     `OwnedEvent` is its overlapped wait event;
///     `PipeFailure` names malformed or ended requests;
///     `read_pipe` drains the client after the answer;
///     `write_all_pipe` sends the one-byte answer.
/// Why:
///     The server answers each client within the bound and then disconnects it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from './pipe_io';
/// ```
use super::pipe_io::{
    OwnedEvent,
    OwnedHandle,
    PipeFailure,
    read_pipe,
    write_all_pipe,
};
/// Imports the request reader and answer bytes.
/// What:
///     `read_request` reads and decodes one whole client request;
///     `ACCEPTED_BYTE` is the one-byte yes answer;
///     `BUSY_BYTE` is the zero refusal answer.
/// Why:
///     The client waits for that answer before ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ACCEPTED_BYTE, BUSY_BYTE, read_request } from './wire';
/// ```
use super::wire::{
    ACCEPTED_BYTE,
    BUSY_BYTE,
    read_request,
};
/// Imports what one opening of songs carries.
/// What:
///     `Opened` holds the paths,
///     the token that lets a window come to the front and whether to start playing.
/// Why:
///     A complete list from another start is handed on as one of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Opened } from '../lib';
/// ```
use crate::Opened;
/// Imports the delivery queue.
/// What:
///     `DeliveryState` receives a complete dropped list directly.
/// Why:
///     A complete list skips the gather and goes straight to the program's callback or queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DeliveryState } from '../delivery';
/// ```
use crate::delivery::DeliveryState;
/// Imports the pending path gather.
/// What:
///     `Gather` holds ordinary starts' paths until their quiet window ends.
/// Why:
///     Command-line starts still gather as before;
///     only a complete dropped list bypasses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Gather } from '../gathering_the_paths_of_one_burst';
/// ```
use crate::gathering_the_paths_of_one_burst::Gather;
/// Imports the Win32 handle type.
/// What:
///     `HANDLE` is Win32's opaque kernel-handle value.
/// Why:
///     The server and its I/O calls pass raw handles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HANDLE = number;
/// ```
use windows::Win32::Foundation::HANDLE;
/// Imports the call that ends the talk with one client.
/// What:
///     `DisconnectNamedPipe` frees a connected pipe for the next client.
/// Why:
///     One worker serves one connected later start,
///     and its instance closes after.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 call; in Node: socket.destroy()
/// ```
use windows::Win32::System::Pipes::DisconnectNamedPipe;

/// What:
///     `serve_connected` reads one client's request,
///     adds its paths to `gather` for an ordinary start,
///     or hands a complete dropped list directly to `delivery`,
///     sends the one-byte answer and disconnects the client.
///     `pipe` and `event` are the connected pipe and its wait event;
///     `gather` is the locked ordinary burst gather;
///     `delivery` is the running player's delivery queue;
///     `bound` bounds the request read and answer;
///     `stop_event` ends a wait when the owner quits.
/// Why:
///     Each later start gets an answer promptly and a dropped selection stays one list in its own order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serveConnected(pipe: OwnedHandle, event: OwnedEvent, gather: Gather, delivery: DeliveryState, bound: Duration, stopEvent: HANDLE): void
/// ```
pub(crate) fn serve_connected(
    pipe: &OwnedHandle,
    event: &OwnedEvent,
    gather: &Mutex<Gather>,
    delivery: &Arc<DeliveryState>,
    bound: Duration,
    stop_event: HANDLE,
) {
    // What:     `deadline` is the bound for reading this client's request and sending its answer.
    // Why:      A half-connected client must not hold the server thread past the crate's bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = performance.now() + bound;
    // ```
    let deadline: Instant = Instant::now() + bound;
    // What:     `request` reads and decodes the request before that deadline.
    // Why:      The paths join the gather or delivery only when the whole request arrived.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = readRequest(pipe.raw(), event, deadline, stopEvent);
    // ```
    match read_request(pipe.raw(), event, deadline, stop_event) {
        Ok(request) => {
            // What:     `files` records the path count before the list moves on.
            // Why:      The log line names how many paths this client sent.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const files = request.paths.length;
            // ```
            let files: usize = request.paths.len();
            if request.complete {
                // What:     `queued` is the paths of one complete dropped list.
                // Why:      The list came from Explorer in one call and needs no gather or sort.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const queued = request.paths;
                // ```
                let queued: Vec<PathBuf> = request.paths;
                // What:     Hands the complete list directly to the running player's delivery.
                // Why:      The drop target's one list stays one list in Explorer's order.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // delivery.openReceived({ paths: queued, activationToken: undefined, startPlaying: request.startPlaying });
                // ```
                delivery.open_received(Opened {
                    paths: queued,
                    activation_token: None,
                    start_playing: request.start_playing,
                });
                // What:     Logs the direct dropped-list delivery.
                // Why:      The trial log shows the complete list arrived without a gather wait.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // console.debug(`delivered ${files} dropped files directly`);
                // ```
                tracing::debug!(
                    files,
                    "the running player took a complete dropped list directly"
                );
            } else {
                // What:     Adds the ordinary start's paths and playing flag to the pending burst.
                // Why:      Command-line starts still combine within the quiet window and sort.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // gather.push(request.paths, request.startPlaying);
                // ```
                let mut locked_gather = lock_recovering(gather);
                locked_gather.push(request.paths, request.start_playing);
            }
            // What:     `answer` holds the accepted byte.
            // Why:      The later start reads this one byte to learn the owner took its request.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const answer = new Uint8Array([ACCEPTED_BYTE]);
            // ```
            let answer: [u8; 1] = [ACCEPTED_BYTE];
            // What:     Sends the accepted byte before the deadline.
            // Why:      The client waits for this answer within its bound.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // writeAllPipe(pipe.raw(), event.raw(), answer, deadline, stopEvent);
            // ```
            if let Err(failure) =
                write_all_pipe(pipe.raw(), event.raw(), &answer, deadline, Some(stop_event))
            {
                // What:     Logs that the answer did not reach the later start.
                // Why:      The paths already joined the gather; the client will start alone.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // console.debug(`the answer did not reach the later start: ${failure}`);
                // ```
                tracing::debug!(%failure, "the answer did not reach the later start");
            }
            // What:     Logs the accepted request.
            // Why:      The trial log names each hand-over.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.debug(`accepted ${files} files from a later start`);
            // ```
            tracing::debug!(
                files,
                "a later start handed its paths to the running player"
            );
        }
        Err(PipeFailure::Failed(reason)) => {
            // What:     Logs the malformed request.
            // Why:      The server refuses it and goes on serving later starts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.warn(reason);
            // ```
            tracing::warn!(%reason, "a later start sent a request this player refused");
            // What:     Sends the zero busy byte before the deadline.
            // Why:      The later start ends alone rather than waiting for its full bound.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const refused = new Uint8Array([BUSY_BYTE]);
            // writeAllPipe(pipe.raw(), event.raw(), refused, deadline, stopEvent);
            // ```
            let refused: [u8; 1] = [BUSY_BYTE];
            let _ = write_all_pipe(
                pipe.raw(),
                event.raw(),
                &refused,
                deadline,
                Some(stop_event),
            );
        }
        Err(failure) => {
            // What:     Logs a client that closed, timed out or stopped before a whole request.
            // Why:      The server keeps running for other starts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.debug(`a later start ended before its request: ${failure}`);
            // ```
            tracing::debug!(%failure, "a later start ended before its request arrived");
        }
    }
    // What:     Waits for the client to read its answer and close, then disconnects the instance.
    // Why:      DisconnectNamedPipe discards unread bytes; the server keeps the instance connected until then.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // waitForClientClose(pipe, event, deadline, stopEvent);
    // ```
    wait_for_client_close(pipe, event, deadline, stop_event);
    // What:     Disconnects this worker's connected instance.
    // Why:      This worker owns this connected instance and closes it after.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // disconnectNamedPipe(pipe.raw());
    // ```
    // SAFETY: the pipe handle is open and this call releases the connected instance.
    let _ = unsafe { DisconnectNamedPipe(pipe.raw()) };
}

/// What:
///     `wait_for_client_close` reads until the client closes its end,
///     its deadline passes or the owner stops.
/// Why:
///     `DisconnectNamedPipe` discards unread bytes,
///     so the accepted answer must be read by the client first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForClientClose(pipe: OwnedHandle, event: OwnedEvent, deadline: Instant, stopEvent: HANDLE): void
/// ```
fn wait_for_client_close(
    pipe: &OwnedHandle,
    event: &OwnedEvent,
    deadline: Instant,
    stop_event: HANDLE,
) {
    // What:     `sink` absorbs any extra bytes the client sends.
    // Why:      Only the close, timeout or stop ends this wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sink = new Uint8Array(64);
    // ```
    let mut sink: [u8; 64] = [0u8; 64];
    // What:     `loop` reads until the client closes the pipe.
    // Why:      The answer stays in the pipe until the client reads it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { ... }
    // ```
    loop {
        // What:     `read_pipe` returns Ok for bytes, or Err for close, timeout, stop or failure.
        // Why:      Any error ends this drain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (readPipe(pipe.raw(), event.raw(), sink, deadline, stopEvent) instanceof Error) return;
        // ```
        match read_pipe(
            pipe.raw(),
            event.raw(),
            &mut sink,
            deadline,
            Some(stop_event),
        ) {
            Ok(_) => {}
            Err(_) => return,
        }
    }
}
