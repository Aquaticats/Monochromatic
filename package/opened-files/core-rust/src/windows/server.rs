//! The running player's side of the named pipe:
//! it keeps one waiting instance with a per-person DACL,
//! hands each connected later start to its own worker,
//! gathers paths that arrive together
//! and hands them to the program as one open.

/// Imports the helper that recovers the gather's lock after a worker panic.
/// What:
///     `lock_recovering` hands back the guarded value after a poisoned lock.
/// Why:
///     One panicking worker must not stop the listener or another worker gathering paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lockRecovering } from './windows';
/// ```
use super::lock_recovering;
/// Imports the pipe address type.
/// What:
///     `PipeAddress` holds the pipe's full Win32 name and its SDDL permission list.
/// Why:
///     The owner creates the pipe under that name and security descriptor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PipeAddress } from './pipe_identity';
/// ```
use super::pipe_identity::PipeAddress;
/// Imports the pipe creation and connected-instance hand-off helpers.
/// What:
///     `hand_off_connected_pipe` creates the next waiting instance before serving the connected one;
///     `create_listening_pipe` creates the first instance;
///     `CreatePipeFailure` names why the first instance was not made.
/// Why:
///     The listener keeps its loop here while creation and hand-off stay in a sibling file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { handOffConnectedPipe } from './pipe_instances';
/// ```
use super::pipe_instances::hand_off_connected_pipe;
/// Hands the pipe creation names to the callers that already asked the server for them.
/// What:
///     `CreatePipeFailure` and `create_listening_pipe` are re-exported from `pipe_instances`.
/// Why:
///     Windows and embedding starts name them through the server module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { CreatePipeFailure, createListeningPipe } from './pipe_instances';
/// ```
pub(crate) use super::pipe_instances::{
    CreatePipeFailure,
    create_listening_pipe,
};
/// Imports the pipe handle,
/// event,
/// wait and I/O helpers.
/// What:
///     `OwnedHandle` owns the listening pipe;
///     `OwnedEvent` owns its wait event;
///     `ConnectWait` names which signal ended the listener's wait;
///     `win32_code` reads Win32 codes;
///     `cancel_and_complete`,
/// `remaining_millis` and `wait_on_connect_or_gather` bound overlapped and listener waits.
/// Why:
///     The server shares the same bounded overlapped primitives as the client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from './pipe_io';
/// ```
use super::pipe_io::{
    ConnectWait,
    OwnedEvent,
    OwnedHandle,
    cancel_and_complete,
    remaining_millis,
    wait_on_connect_or_gather,
    win32_code,
};
/// Imports the path sorter the gathered paths go through before delivery.
/// What:
///     `sort_paths` orders gathered paths by their case-folded UTF-16 units.
/// Why:
///     Twenty or fewer processes started together make one list in a stable order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sortPaths } from './wire';
/// ```
use super::wire::sort_paths;
/// Imports what one received open says.
/// What:
///     `Opened` holds the paths and activation token of one open.
/// Why:
///     A gathered batch becomes one `Opened` with no activation token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Opened } from '../lib';
/// ```
use crate::Opened;
/// Imports the shared delivery queue and callback.
/// What:
///     `DeliveryState` stores opens before the program's callback exists,
///     then hands every open to it in arrival order.
/// Why:
///     The server thread pushes each gathered batch of paths into the same state the holder owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DeliveryState } from '../delivery';
/// ```
use crate::delivery::DeliveryState;
/// Imports the pending path gather.
/// What:
///     `Gather` holds paths received in one burst and decides when to deliver them.
/// Why:
///     The server loop receives paths into it and delivers one sorted list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Gather } from '../gathering_the_paths_of_one_burst';
/// ```
use crate::gathering_the_paths_of_one_burst::{
    Gather,
    ListenerWake,
};
/// Imports the owned path type and its sorting helper.
/// What:
///     `PathBuf` is an owned file path;
///     `sort_paths` orders gathered paths by their exact UTF-16 units.
/// Why:
///     Twenty or fewer processes started together make one list in a stable order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sortPaths } from './wire';
/// ```
use std::path::PathBuf;
/// Imports the shared owner of the delivery state.
/// What:
///     `Arc` counts owners of one value across threads.
/// Why:
///     The pipe thread and the holder both own the delivery state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared by reference.
/// ```
use std::sync::{
    Arc,
    Mutex,
};
/// Imports the length of time.
/// What:
///     `Duration` is a length of time,
///     the sibling of `Instant`,
/// a point on a monotonic clock.
/// Why:
///     The listener gives each client request its bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number;
/// ```
use std::time::Duration;
/// Imports the Win32 wait result constant.
/// What:
///     `WAIT_OBJECT_0` means the stop event is signalled.
/// Why:
///     The loop checks quit without waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAIT_OBJECT_0 = 0;
/// ```
use windows::Win32::Foundation::WAIT_OBJECT_0;
/// Imports the overlapped control block and its completion call.
/// What:
///     `OVERLAPPED` carries one pending connect;
///     `GetOverlappedResult` reads its final result.
/// Why:
///     A pending client connect is kept across gather timeouts without cancelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 overlapped connect helpers.
/// ```
use windows::Win32::System::IO::{
    GetOverlappedResult,
    OVERLAPPED,
};
/// Imports the pipe calls.
/// What:
///     `ConnectNamedPipe` accepts a client;
///     `DisconnectNamedPipe` releases a connected instance.
/// Why:
///     The listener waits for each later start and workers release their client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 named-pipe calls.
/// ```
use windows::Win32::System::Pipes::{
    ConnectNamedPipe,
    DisconnectNamedPipe,
};
/// Imports the Win32 event,
/// wait and stop calls.
/// What:
///     `ResetEvent` clears the connect event;
///     `SetEvent` signals the stop event;
///     `WaitForSingleObject` checks whether stop was already signalled;
///     `INFINITE` is the unbounded wait count.
/// Why:
///     The server ends promptly when the player releases its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 event and wait calls.
/// ```
use windows::Win32::System::Threading::{
    INFINITE,
    ResetEvent,
    SetEvent,
    WaitForSingleObject,
};

/// What:
///     `ERROR_PIPE_CONNECTED` is Win32's code for a client already waiting when `ConnectNamedPipe` starts.
/// Why:
///     Windows reports that successful connect as an error value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ERROR_PIPE_CONNECTED = 535;
/// ```
const ERROR_PIPE_CONNECTED: u32 = 535;
/// What:
///     `ERROR_IO_PENDING` is Win32's code for a connect that started but waits for a client.
/// Why:
///     The connect is then waited on through its event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ERROR_IO_PENDING = 997;
/// ```
const ERROR_IO_PENDING: u32 = 997;

/// What:
///     `EventWake` signals the listener's gather wake whenever a worker adds paths.
/// Why:
///     The listener waits on that event beside the connect event and the stop event,
///     so paths added after it looked are still delivered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class EventWake implements ListenerWake { constructor(private event: HANDLE) {} wake() { setEvent(this.event); } }
/// ```
struct EventWake {
    /// The auto-reset event the listener waits on for added paths.
    event: Arc<OwnedEvent>,
}
/// What:
///     `impl ListenerWake for EventWake` makes the gather's wake the listener's event.
/// Why:
///     A worker's push then ends the listener's wait at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class EventWake implements ListenerWake
/// ```
impl ListenerWake for EventWake {
    /// What:
    ///     `wake` sets the listener's gather wake event.
    /// Why:
    ///     The listener looks at the gather again and delivers a due burst.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wake(): void { setEvent(this.event); }
    /// ```
    fn wake(&self) {
        // SAFETY: the event is live for as long as the gather holds one of its shared owners.
        let _ = unsafe { SetEvent(self.event.raw()) };
    }
}

/// What:
///     `serve` runs the owner's pipe loop on its own thread until `stop_event` signals.
///     `pipe`,
///     `event` and `initial` are the pipe,
///     its wait event and the owner's own paths;
///     `gather_wake` is the event a worker signals after it adds paths to the gather;
///     `address` is the name and permission list for the next waiting instance.
/// Why:
///     The running player answers later starts while its engine thread does other work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serve(pipe: OwnedHandle, event: OwnedEvent, initial: string[], delivery: DeliveryState, bound: Duration, stopEvent: Arc<OwnedEvent>, gatherWake: Arc<OwnedEvent>, address: PipeAddress): void
/// ```
pub(crate) fn serve(
    mut pipe: OwnedHandle,
    event: OwnedEvent,
    initial: Vec<PathBuf>,
    start_playing: bool,
    delivery: Arc<DeliveryState>,
    bound: Duration,
    stop_event: Arc<OwnedEvent>,
    gather_wake: Arc<OwnedEvent>,
    address: PipeAddress,
) {
    // What:     `gather` holds paths waiting for their quiet time.
    // Why:      Initial paths and later starts share one gathering state across the listener and workers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gather = shared(new Gather(initial, startPlaying, new EventWake(gatherWake)));
    // ```
    let gather: Arc<Mutex<Gather>> = Arc::new(Mutex::new(Gather::new(
        initial,
        start_playing,
        Arc::new(EventWake {
            event: Arc::clone(&gather_wake),
        }),
    )));
    // What:     `pending_connect` holds an overlapped connect that is still waiting for a client.
    // Why:      The loop can check gather deadlines and stop without cancelling that connect.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let pendingConnect: OVERLAPPED | null = null;
    // ```
    let mut pending_connect: Option<Box<OVERLAPPED>> = None;
    // What:     `loop` serves clients and delivers gathers until stop signals.
    // Why:      The server lives as long as the player holds the name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { ... }
    // ```
    loop {
        // What:     `if WaitForSingleObject(stop_event, 0) == WAIT_OBJECT_0` checks whether quit already signalled.
        // Why:      The stop event is manual-reset, so it stays signalled.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (waitForSingleObject(stopEvent, 0) === WAIT_OBJECT_0) break;
        // ```
        // SAFETY: the stop event is live for the server thread's life.
        if unsafe { WaitForSingleObject(stop_event.raw(), 0) } == WAIT_OBJECT_0 {
            // What:     Cancels any pending connect before leaving.
            // Why:      Windows must not write the overlapped block after the stack frame is gone.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (pendingConnect) cancelAndComplete(pipe.raw(), pendingConnect);
            // break;
            // ```
            if let Some(overlapped) = pending_connect.as_ref() {
                cancel_and_complete(pipe.raw(), overlapped);
            }
            break;
        }
        // What:     `if let Some(paths) = gather.take_if_due()` delivers a due burst.
        // Why:      The program receives the gathered paths as one open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const due = gather.takeIfDue();
        // if (due) { delivery.openReceived({ paths: due, activationToken: undefined }); continue; }
        // ```
        // What:     `due` takes any burst whose quiet time passed under the gather's lock.
        // Why:      Workers add paths under the same lock while the listener delivers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const due = gather.lock().takeIfDue();
        // ```
        let due = lock_recovering(&gather).take_if_due();
        if let Some((mut paths, burst_start_playing)) = due {
            // What:     `sort_paths` puts the burst's paths in the stable case-insensitive order.
            // Why:      Explorer's process start order does not decide the list order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // paths.sort(comparePaths);
            // ```
            sort_paths(&mut paths);
            // What:     `files` records how many paths this open carries for the log.
            // Why:      The log line says what the running player took.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const files = paths.length;
            // ```
            let files: usize = paths.len();
            // What:     Hands the sorted paths and playing flag to the delivery state as one open.
            // Why:      The program's callback or its waiting queue receives one visit.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // delivery.openReceived({ paths, activationToken: undefined, startPlaying: burstStartPlaying });
            // ```
            delivery.open_received(Opened {
                paths,
                activation_token: None,
                start_playing: burst_start_playing,
            });
            // What:     Logs the delivered batch.
            // Why:      The trial and a person reading logs see the hand-over.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.debug(`delivered ${files} files`);
            // ```
            tracing::debug!(
                files,
                "the running player took gathered paths from a later start"
            );
            continue;
        }
        // What:     `match pending_connect.as_ref()` splits waiting for an existing connect from starting a new one.
        // Why:      A pending connect must be waited on, not restarted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (pendingConnect) { ... } else { ... }
        // ```
        if pending_connect.is_some() {
            // What:     `timeout_ms` is how long to wait before checking gather deadlines again.
            // Why:      The wait wakes for the client, stop, or the next gather due time.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const timeoutMs = gather.deadline() ? remainingMillis(gather.deadline()) : INFINITE;
            // ```
            // What:     `gather_deadline` reads the next due time under the gather's lock.
            // Why:      The lock is given back before the wait so workers can add paths.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const gatherDeadline = gather.lock().deadline();
            // ```
            let gather_deadline = lock_recovering(&gather).deadline();
            let timeout_ms: u32 = match gather_deadline {
                Some(at) => remaining_millis(at).unwrap_or(0),
                None => INFINITE,
            };
            // What:     `waited` waits for the connect event, the stop event or the gather wake up to that timeout.
            // Why:      A client may connect, the owner may quit, a worker may add paths, or a gather may fall due.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const waited = waitOnConnectOrGather(event.raw(), stopEvent.raw(), gatherWake.raw(), timeoutMs);
            // ```
            match wait_on_connect_or_gather(
                event.raw(),
                stop_event.raw(),
                gather_wake.raw(),
                timeout_ms,
            ) {
                Ok(ConnectWait::Connected) => {
                    // What:     `overlapped` takes the pending connect block.
                    // Why:      The completed connect's result is read from it.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const overlapped = pendingConnect; pendingConnect = null;
                    // ```
                    let overlapped: Box<OVERLAPPED> = match pending_connect.take() {
                        Some(found) => found,
                        None => continue,
                    };
                    // What:     `transferred` receives the connect's byte count (zero).
                    // Why:      `GetOverlappedResult` needs an output slot.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // let transferred = 0;
                    // ```
                    let mut transferred: u32 = 0;
                    // What:     Reads the completed connect's result.
                    // Why:      A successful connect moves on to serving the client.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // getOverlappedResult(pipe.raw(), overlapped, transferred, false);
                    // ```
                    let finished = unsafe {
                        GetOverlappedResult(pipe.raw(), &*overlapped, &mut transferred, false)
                    };
                    match finished {
                        Ok(()) => {
                            // What:     `next_pipe` is the waiting instance created before this client is served.
                            // Why:      The next later start does not find a busy pipe.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // const nextPipe = handOffConnectedPipe(pipe, ...);
                            // ```
                            let next_pipe: Option<OwnedHandle> = hand_off_connected_pipe(
                                pipe,
                                &address,
                                &event,
                                &gather,
                                &delivery,
                                bound,
                                &stop_event,
                            );
                            // What:     `match next_pipe` keeps the listener on the new waiting instance or ends it.
                            // Why:      Stopping during a refused instance ends the service.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // if (nextPipe) pipe = nextPipe; else break;
                            // ```
                            match next_pipe {
                                Some(next) => pipe = next,
                                None => break,
                            }
                        }
                        Err(error) => {
                            // What:     Logs a connect that completed with an error and resets the instance.
                            // Why:      Windows answers ERROR_NO_DATA until the broken instance is disconnected.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // console.debug(`connect failed: ${error.message}`);
                            // disconnectNamedPipe(pipe.raw());
                            // ```
                            tracing::debug!(%error, "a client connection ended before this player could serve it");
                            let _ = unsafe { DisconnectNamedPipe(pipe.raw()) };
                        }
                    }
                }
                Ok(ConnectWait::Stopped) => {
                    // What:     Cancels the pending connect and leaves the loop.
                    // Why:      The player is quitting and no new start should be taken.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // cancelAndComplete(pipe.raw(), pendingConnect);
                    // break;
                    // ```
                    if let Some(overlapped) = pending_connect.as_ref() {
                        cancel_and_complete(pipe.raw(), overlapped);
                    }
                    let _ = unsafe { DisconnectNamedPipe(pipe.raw()) };
                    break;
                }
                Ok(ConnectWait::GatherWoke) => {
                    // What:     Continues to the top so the added paths are seen.
                    // Why:      A worker's push ends the wait although no client connected.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // continue;
                    // ```
                    continue;
                }
                Ok(ConnectWait::Timeout) => {
                    // What:     Continues to the top so a due gather can be delivered.
                    // Why:      The connect stays pending across the timeout.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // continue;
                    // ```
                    continue;
                }
                Err(reason) => {
                    // What:     Logs a failed wait and ends the server loop.
                    // Why:      Without the wait event the pipe cannot be served reliably.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // console.warn(reason);
                    // break;
                    // ```
                    tracing::warn!(%reason, "the pipe server stopped waiting for later starts");
                    if let Some(overlapped) = pending_connect.as_ref() {
                        cancel_and_complete(pipe.raw(), overlapped);
                    }
                    let _ = unsafe { DisconnectNamedPipe(pipe.raw()) };
                    break;
                }
            }
        } else {
            // What:     Clears the auto-reset event before a new connect.
            // Why:      The wait must observe only this connect's completion.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // resetEvent(event.raw());
            // ```
            // SAFETY: the event is a live auto-reset event for this pipe.
            let _ = unsafe { ResetEvent(event.raw()) };
            // What:     `overlapped` is the new connect's control block.
            // Why:      `ConnectNamedPipe` writes its status into it while pending.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const overlapped = { ...defaultOverlapped(), hEvent: event.raw() };
            // ```
            let mut overlapped: Box<OVERLAPPED> = Box::new(OVERLAPPED {
                hEvent: event.raw(),
                ..OVERLAPPED::default()
            });
            // What:     Starts waiting for one client on the listening pipe.
            // Why:      Each new later start connects to this instance.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const started = connectNamedPipe(pipe.raw(), overlapped);
            // ```
            // SAFETY: the pipe and the boxed overlapped block outlive the call.
            let started = unsafe { ConnectNamedPipe(pipe.raw(), Some(&mut *overlapped)) };
            match started {
                Ok(()) => {
                    // What:     `next_pipe` is the waiting instance created before this client is served.
                    // Why:      Windows completed the connect immediately and the next start needs a waiting instance.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const nextPipe = handOffConnectedPipe(pipe, ...);
                    // ```
                    let next_pipe: Option<OwnedHandle> = hand_off_connected_pipe(
                        pipe,
                        &address,
                        &event,
                        &gather,
                        &delivery,
                        bound,
                        &stop_event,
                    );
                    // What:     `match next_pipe` keeps the listener on the new waiting instance or ends it.
                    // Why:      Stopping during a refused instance ends the service.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (nextPipe) pipe = nextPipe; else break;
                    // ```
                    match next_pipe {
                        Some(next) => pipe = next,
                        None => break,
                    }
                }
                Err(error) => {
                    // What:     `code` is the plain Win32 code of the failed connect start.
                    // Why:      Already-connected and pending are success forms.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const code = win32Code(error);
                    // ```
                    let code: u32 = win32_code(&error);
                    // What:     `if code == ERROR_PIPE_CONNECTED` serves the waiting client.
                    // Why:      Windows reports that case as an error value.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (code === ERROR_PIPE_CONNECTED) serveConnected(...);
                    // ```
                    if code == ERROR_PIPE_CONNECTED {
                        // What:     `next_pipe` is the waiting instance created before this already-connected client is served.
                        // Why:      A later start connected between create and connect and still needs a next waiting place.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // const nextPipe = handOffConnectedPipe(pipe, ...);
                        // ```
                        let next_pipe: Option<OwnedHandle> = hand_off_connected_pipe(
                            pipe,
                            &address,
                            &event,
                            &gather,
                            &delivery,
                            bound,
                            &stop_event,
                        );
                        // What:     `match next_pipe` keeps the listener on the new waiting instance or ends it.
                        // Why:      Stopping during a refused instance ends the service.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // if (nextPipe) pipe = nextPipe; else break;
                        // ```
                        match next_pipe {
                            Some(next) => pipe = next,
                            None => break,
                        }
                    } else if code == ERROR_IO_PENDING {
                        // What:     Keeps the pending connect for the wait above.
                        // Why:      A client will complete it later.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // pendingConnect = overlapped;
                        // ```
                        pending_connect = Some(overlapped);
                    } else {
                        // What:     Logs an unexpected connect start failure and resets the instance.
                        // Why:      A client that closed before ConnectNamedPipe leaves ERROR_NO_DATA
                        //           until DisconnectNamedPipe makes the instance usable again.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // console.debug(`connect start failed: ${error.message}`);
                        // disconnectNamedPipe(pipe.raw());
                        // ```
                        tracing::debug!(%error, "starting a wait for a later start's connection failed");
                        let _ = unsafe { DisconnectNamedPipe(pipe.raw()) };
                    }
                }
            }
        }
    }
}
