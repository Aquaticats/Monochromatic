//! Creating waiting pipe instances and handing a connected instance to its worker.
//!
//! The first instance claims the pipe name,
//! each later waiting instance joins it,
//! and the next waiting instance exists before the connected one is served.

/// Imports the lock helper that recovers the gather's lock after a worker panic.
/// What:
///     `lock_recovering` hands back the guarded value after a poisoned lock.
/// Why:
///     One panicking client must not stop another worker adding its paths.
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
///     Every waiting instance uses the same name and security descriptor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PipeAddress } from './pipe_identity';
/// ```
use super::pipe_identity::PipeAddress;
/// Imports the pipe handles,
/// event and bounded write used by a worker.
/// What:
///     `OwnedEvent` owns a worker's wait event;
///     `OwnedHandle` owns a pipe instance or connected pipe;
///     `create_event` makes the worker's event;
///     `write_all_pipe` writes the busy byte before a deadline.
/// Why:
///     A worker serves one connected pipe beside the listener,
///     and a refused worker answers busy at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OwnedEvent, OwnedHandle, createEvent, writeAllPipe } from './pipe_io';
/// ```
use super::pipe_io::{
    OwnedEvent,
    OwnedHandle,
    create_event,
    write_all_pipe,
};
/// Imports the one-client serving routine.
/// What:
///     `serve_connected` reads one client's request,
///     feeds the gather or the delivery,
///     and answers it before the bound.
/// Why:
///     Each connected instance is handed to a worker that runs this routine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { serveConnected } from './serve_client';
/// ```
use super::serve_client::serve_connected;
/// Imports the zero busy answer byte.
/// What:
///     `BUSY_BYTE` tells a later start that no worker can serve it now.
/// Why:
///     A refused worker answers at once instead of leaving the client waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BUSY_BYTE } from './wire';
/// ```
use super::wire::BUSY_BYTE;
/// Imports the shared delivery queue and callback.
/// What:
///     `DeliveryState` stores opens before the program's callback exists,
///     then hands every open to it in arrival order.
/// Why:
///     Each worker passes its request to the same state the holder owns.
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
///     Each worker adds its client's paths to the gather the listener delivers from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Gather } from '../gathering_the_paths_of_one_burst';
/// ```
use crate::gathering_the_paths_of_one_burst::Gather;
/// Imports the plain hand-off decision tested on Linux.
/// What:
///     `hand_off_connected` creates the next waiting instance before serving the connected one.
/// Why:
///     Its ordering and refusal rules stay separate from Win32 calls and are tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { handOffConnected } from '../handing_off_a_connected_pipe';
/// ```
use crate::handing_off_a_connected_pipe::hand_off_connected;
/// Imports the shared owner and lock for the worker's handle slot.
/// What:
///     `Arc` counts owners of one value across threads;
///     `Mutex` gives the listener and a worker turns at the handle slot.
/// Why:
///     The listener recovers the connected pipe when a worker thread is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: shared objects behind a lock.
/// ```
use std::sync::{
    Arc,
    Mutex,
};
/// Imports the thread sleep and builder calls.
/// What:
///     `thread::sleep` pauses a refused replacement briefly;
///     `thread::Builder` starts a worker and reports a refused thread.
/// Why:
///     A refused instance must not spin,
///     and a refused thread must not panic the listener.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:worker_threads';
/// ```
use std::thread;
/// Imports the time types used by the retry pause and busy write deadline.
/// What:
///     `Duration` is a length of time;
///     `Instant` is a monotonic time point.
/// Why:
///     A refused instance pauses briefly and a busy answer has a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; type Instant = number;
/// ```
use std::time::{
    Duration,
    Instant,
};
/// Imports the Win32 handle and memory-freeing calls.
/// What:
///     `HANDLE` is a Win32 handle;
///     `HLOCAL` and `LocalFree` free the security descriptor text.
/// Why:
///     `CreateNamedPipeW` returns a handle directly and the descriptor allocation is freed once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle and memory helpers.
/// ```
use windows::Win32::Foundation::{
    ERROR_ACCESS_DENIED,
    ERROR_ALREADY_EXISTS,
    ERROR_FILE_EXISTS,
    ERROR_PIPE_BUSY,
    GetLastError,
    HANDLE,
    HLOCAL,
    LocalFree,
    WAIT_OBJECT_0,
};
/// Imports the security-descriptor conversion and structs.
/// What:
///     `ConvertStringSecurityDescriptorToSecurityDescriptorW` builds a descriptor from SDDL text;
///     `SDDL_REVISION_1` is the SDDL version;
///     `PSECURITY_DESCRIPTOR` and `SECURITY_ATTRIBUTES` pass it to pipe creation.
/// Why:
///     The pipe's DACL allows only the current person's SID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 security descriptor helpers.
/// ```
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW,
    SDDL_REVISION_1,
};
/// Imports the security descriptor and security-attributes types.
/// What:
///     `PSECURITY_DESCRIPTOR` is the converted descriptor;
///     `SECURITY_ATTRIBUTES` passes it to `CreateNamedPipeW`.
/// Why:
///     The pipe receives its per-person DACL through these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES } from 'win32-security';
/// ```
use windows::Win32::Security::{
    PSECURITY_DESCRIPTOR,
    SECURITY_ATTRIBUTES,
};
/// Imports the pipe creation flags.
/// What:
///     `FILE_FLAG_FIRST_PIPE_INSTANCE` claims the name against a racing first start;
///     `FILE_FLAG_OVERLAPPED` allows bounded I/O;
///     `PIPE_ACCESS_DUPLEX` allows both directions.
/// Why:
///     The owner claims the name once and its instances allow timed I/O.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 pipe flags.
/// ```
use windows::Win32::Storage::FileSystem::{
    FILE_FLAG_FIRST_PIPE_INSTANCE,
    FILE_FLAG_OVERLAPPED,
    PIPE_ACCESS_DUPLEX,
};
/// Imports the pipe creation call and mode flags.
/// What:
///     `CreateNamedPipeW` makes one pipe instance;
///     `PIPE_TYPE_BYTE`,
/// `PIPE_READMODE_BYTE`,
/// `PIPE_WAIT` and `PIPE_REJECT_REMOTE_CLIENTS` describe the byte-mode local pipe;
///     `PIPE_UNLIMITED_INSTANCES` allows a waiting instance beside each worker.
/// Why:
///     Every later start gets its own instance while the pipe name keeps a waiting one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 named-pipe creation.
/// ```
use windows::Win32::System::Pipes::{
    CreateNamedPipeW,
    PIPE_READMODE_BYTE,
    PIPE_REJECT_REMOTE_CLIENTS,
    PIPE_TYPE_BYTE,
    PIPE_UNLIMITED_INSTANCES,
    PIPE_WAIT,
};
/// Imports the non-waiting stop-event check.
/// What:
///     `WaitForSingleObject` checks whether the stop event is already signalled.
/// Why:
///     A refused waiting instance is retried only while the program still serves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 event wait.
/// ```
use windows::Win32::System::Threading::WaitForSingleObject;
/// Imports the UTF-16 string types.
/// What:
///     `HSTRING` owns the UTF-16 name and SDDL text;
///     `PCWSTR` lends them to Win32 calls.
/// Why:
///     `CreateNamedPipeW` and the SDDL conversion read UTF-16.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native UTF-16 string conversion.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `PIPE_BUFFER_BYTES` is the kernel buffer size for each direction of the pipe.
/// Why:
///     One ack byte or one modest request fits without blocking the writer;
///     larger requests are still read in pieces by the bounded reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PIPE_BUFFER_BYTES = 64 * 1024;
/// ```
const PIPE_BUFFER_BYTES: u32 = 64 * 1024;

/// What:
///     `NEXT_INSTANCE_RETRY_PAUSE` is how long a refused next waiting instance waits before trying again.
/// Why:
///     The firewall service's replacement loop uses the same 20 ms pause so a resource refusal does not spin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEXT_INSTANCE_RETRY_PAUSE_MS = 20;
/// ```
const NEXT_INSTANCE_RETRY_PAUSE: Duration = Duration::from_millis(20);

/// What:
///     `CreatePipeFailure` says why the owner could not create the listening pipe.
/// Why:
///     A racing first start's name conflict leads to a connect retry;
///     any other failure starts alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CreatePipeFailure = { kind: 'nameTaken' } | { kind: 'other'; reason: string };
/// ```
#[derive(Debug)]
pub(crate) enum CreatePipeFailure {
    /// Another process already owns the name.
    NameTaken,
    /// Creation failed for another reason,
    /// with Windows' words.
    Other(
        /// Windows' explanation of the creation failure.
        String,
    ),
}

/// What:
///     `create_listening_pipe` creates the one local byte-mode overlapped pipe
///     with `address`'s name and per-person DACL,
///     marking it as the first instance.
/// Why:
///     Only one start can own the pipe for an application,
///     session and person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createListeningPipe(address: PipeAddress): OwnedHandle
/// ```
pub(crate) fn create_listening_pipe(
    address: &PipeAddress
) -> Result<OwnedHandle, CreatePipeFailure> {
    return create_pipe_instance(address, true);
}

/// What:
///     `create_waiting_pipe` creates one more waiting instance,
///     under the same name and per-person DACL,
///     without claiming the name as the first instance.
/// Why:
///     The next later start finds a waiting instance before the current one is served.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createWaitingPipe(address: PipeAddress): OwnedHandle
/// ```
pub(crate) fn create_waiting_pipe(address: &PipeAddress) -> Result<OwnedHandle, String> {
    // What:     `created` makes one instance that joins the existing pipe.
    // Why:      The first instance already claimed the name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const created = createPipeInstance(address, false);
    // ```
    return match create_pipe_instance(address, false) {
        Ok(pipe) => Ok(pipe),
        Err(CreatePipeFailure::NameTaken) => {
            Err("creating the next waiting pipe instance found the name taken".to_string())
        }
        Err(CreatePipeFailure::Other(reason)) => Err(reason),
    };
}

/// What:
///     `create_pipe_instance` creates one local byte-mode overlapped pipe,
///     with `address`'s name and per-person DACL,
///     marking it as the first instance only when `first_instance` is true.
/// Why:
///     The first start claims the name and every later waiting instance joins it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createPipeInstance(address: PipeAddress, firstInstance: boolean): OwnedHandle
/// ```
fn create_pipe_instance(
    address: &PipeAddress,
    first_instance: bool,
) -> Result<OwnedHandle, CreatePipeFailure> {
    // What:     `descriptor` receives the security descriptor built from the SDDL permission list.
    // Why:      `CreateNamedPipeW` takes the DACL through security attributes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let descriptor: PSECURITY_DESCRIPTOR = null;
    // ```
    let mut descriptor: PSECURITY_DESCRIPTOR = PSECURITY_DESCRIPTOR::default();
    // What:     `wide_sddl` holds the SDDL text as UTF-16.
    // Why:      The conversion call reads UTF-16.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wideSddl = toUtf16(address.sddl);
    // ```
    let wide_sddl: HSTRING = HSTRING::from(address.sddl.as_str());
    // What:     Converts the SDDL text into a security descriptor.
    // Why:      The pipe's DACL must allow only this person.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // convertStringSecurityDescriptorToSecurityDescriptorW(wideSddl, SDDL_REVISION_1, descriptor);
    // ```
    // SAFETY: the SDDL text outlives the call and the descriptor is freed below.
    if let Err(error) = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            PCWSTR(wide_sddl.as_ptr()),
            SDDL_REVISION_1,
            &mut descriptor,
            None,
        )
    } {
        // What:     Returns the SDDL conversion failure.
        // Why:      No pipe may be created without its permission list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'other', reason: `cannot build the pipe permission list: ${error.message}` };
        // ```
        return Err(CreatePipeFailure::Other(format!(
            "cannot build the pipe permission list: {error}"
        )));
    }
    // What:     `attributes` pairs the descriptor with no handle inheritance.
    // Why:      `CreateNamedPipeW` reads its security from this struct.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attributes = { nLength: sizeOf(SECURITY_ATTRIBUTES), lpSecurityDescriptor: descriptor, bInheritHandle: 0 };
    // ```
    let attributes: SECURITY_ATTRIBUTES = SECURITY_ATTRIBUTES {
        nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: descriptor.0,
        bInheritHandle: windows::core::BOOL(0),
    };
    // What:     `wide_name` holds the pipe's full name as UTF-16.
    // Why:      `CreateNamedPipeW` reads the name as UTF-16.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wideName = toUtf16(address.name);
    // ```
    let wide_name: HSTRING = HSTRING::from(address.name.as_str());
    // What:     `mode` combines byte type, byte read mode, wait mode and remote-client refusal.
    // Why:      The pipe is a local byte stream with bounded framing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mode = PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS;
    // ```
    let mode = PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS;
    // What:     `open_mode` asks for duplex overlapped access and, for the first instance, the first-instance flag.
    // Why:      One owner claims the name while each waiting instance allows timed I/O.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const openMode = PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED | (firstInstance ? FILE_FLAG_FIRST_PIPE_INSTANCE : 0);
    // ```
    let open_mode = if first_instance {
        PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED | FILE_FLAG_FIRST_PIPE_INSTANCE
    } else {
        PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED
    };
    // What:     Creates one pipe instance with the name, modes, buffer sizes, no default timeout and the attributes.
    // Why:      If the name is already taken, Windows refuses this call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const raw = createNamedPipeW(wideName, openMode, mode, PIPE_UNLIMITED_INSTANCES, PIPE_BUFFER_BYTES, PIPE_BUFFER_BYTES, 0, attributes);
    // ```
    // SAFETY: the name and attributes outlive the call; the returned handle is checked below.
    let raw: HANDLE = unsafe {
        CreateNamedPipeW(
            PCWSTR(wide_name.as_ptr()),
            open_mode,
            mode,
            PIPE_UNLIMITED_INSTANCES,
            PIPE_BUFFER_BYTES,
            PIPE_BUFFER_BYTES,
            0,
            Some(&attributes),
        )
    };
    // What:     `last_error` captures the Win32 error before freeing the descriptor.
    // Why:      `LocalFree` may overwrite the thread's last error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lastError = raw === INVALID ? getLastError() : 0;
    // ```
    let last_error: Option<u32> = if raw.is_invalid() {
        Some(unsafe { GetLastError() }.0)
    } else {
        None
    };
    // What:     Frees the security descriptor allocated by the conversion.
    // Why:      The pipe keeps its own copy and the allocation must not leak.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // localFree(descriptor);
    // ```
    // SAFETY: the descriptor came from the conversion and is freed once.
    unsafe {
        let _ = LocalFree(Some(HLOCAL(descriptor.0)));
    }
    // What:     `match last_error` either reports success or classifies the failure.
    // Why:      A taken name starts a race retry; other failures start alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (lastError === null) return new OwnedHandle(raw);
    // if (nameTaken(lastError)) return { kind: 'nameTaken' };
    // return { kind: 'other', reason: `cannot create the pipe: Windows error ${lastError}` };
    // ```
    return match last_error {
        None => Ok(OwnedHandle::new(raw)),
        Some(code) => {
            // What:     `if code is one of the name-taken codes` checks the documented Win32 refusals.
            // Why:      Another first start may have created the pipe between the connect look and this create.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if ([ERROR_ACCESS_DENIED.0, ERROR_ALREADY_EXISTS.0, ERROR_FILE_EXISTS.0, ERROR_PIPE_BUSY.0].includes(code)) return { kind: 'nameTaken' };
            // ```
            if code == ERROR_ACCESS_DENIED.0
                || code == ERROR_ALREADY_EXISTS.0
                || code == ERROR_FILE_EXISTS.0
                || code == ERROR_PIPE_BUSY.0
            {
                // What:     Returns the name-taken outcome.
                // Why:      The caller retries connecting to the winner.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { kind: 'nameTaken' };
                // ```
                Err(CreatePipeFailure::NameTaken)
            } else {
                // What:     Returns any other creation failure with its Windows code.
                // Why:      The caller logs it and starts without a pipe.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { kind: 'other', reason: `cannot create the pipe: Windows error ${code}` };
                // ```
                Err(CreatePipeFailure::Other(format!(
                    "cannot create the pipe: Windows error {code}"
                )))
            }
        }
    };
}

/// What:
///     `hand_off_connected_pipe` creates the next waiting instance,
///     then starts a worker for `connected`
///     or answers it busy when the thread or instance is refused.
///     `connected`,
///     `address`,
///     `event`,
///     `gather`,
///     `delivery`,
///     `bound` and `stop_event` are the connected pipe,
///     its address,
///     the listener's wait event,
///     the shared gather,
///     the delivery state,
///     the request bound
///     and the shared stop event.
/// Why:
///     The listener always keeps one waiting instance and its decisions stay in the tested plain function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOffConnectedPipe(connected: OwnedHandle, address: PipeAddress, event: OwnedEvent, gather: Arc<Mutex<Gather>>, delivery: Arc<DeliveryState>, bound: Duration, stopEvent: Arc<OwnedEvent>): OwnedHandle | undefined
/// ```
pub(super) fn hand_off_connected_pipe(
    connected: OwnedHandle,
    address: &PipeAddress,
    event: &OwnedEvent,
    gather: &Arc<Mutex<Gather>>,
    delivery: &Arc<DeliveryState>,
    bound: Duration,
    stop_event: &Arc<OwnedEvent>,
) -> Option<OwnedHandle> {
    // What:     `stop_handle` is the stop event's raw handle for the closures below.
    // Why:      The shared owner keeps the event open while the call runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stopHandle = stopEvent.raw();
    // ```
    let stop_handle: HANDLE = stop_event.raw();
    // What:     `hand_off_connected` decides the order and refusal outcomes.
    // Why:      The Win32 calls here only carry out its decision.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return handOffConnected(connected, ...);
    // ```
    return hand_off_connected(
        connected,
        || {
            // What:     `if stopped` ends the replacement attempts once the program quits.
            // Why:      A refused instance is retried only while the service stands.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (stopped()) return undefined;
            // ```
            // SAFETY: the shared stop event is live for this call.
            if unsafe { WaitForSingleObject(stop_handle, 0) } == WAIT_OBJECT_0 {
                return None;
            }
            // What:     `match create_waiting_pipe(address)` creates the next waiting instance or pauses before another try.
            // Why:      A refused instance never ends the running program's service.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { return createWaitingPipe(address); } catch (reason) { log(reason); sleep(20); return undefined; }
            // ```
            return match create_waiting_pipe(address) {
                Ok(next) => Some(next),
                Err(reason) => {
                    tracing::debug!(%reason, "creating the next waiting pipe instance was refused; trying again");
                    thread::sleep(NEXT_INSTANCE_RETRY_PAUSE);
                    None
                }
            };
        },
        // What:     `stop_requested` checks the stop event without waiting.
        // Why:      The plain decision alternates between retrying and ending.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // () => waitForSingleObject(stopHandle, 0) === WAIT_OBJECT_0;
        // ```
        || {
            // SAFETY: the shared stop event is live for this call.
            return unsafe { WaitForSingleObject(stop_handle, 0) } == WAIT_OBJECT_0;
        },
        |connection: OwnedHandle| -> Result<(), OwnedHandle> {
            // What:     `slot` lets the listener get the connected pipe back if the worker thread is refused.
            // Why:      A refused thread must answer busy instead of dropping the client unanswered.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const slot = new SharedBox(connection);
            // ```
            let slot: Arc<Mutex<Option<OwnedHandle>>> = Arc::new(Mutex::new(Some(connection)));
            // What:     `worker_slot` is the worker's shared owner of that slot.
            // Why:      The worker takes the pipe once it runs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const workerSlot = slot;
            // ```
            let worker_slot: Arc<Mutex<Option<OwnedHandle>>> = Arc::clone(&slot);
            // What:     `worker_gather`, `worker_delivery` and `worker_stop_event` are the worker's shared owners.
            // Why:      The worker serves beside the listener and shares the gather, delivery and stop event.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const workerGather = gather; const workerDelivery = delivery; const workerStop = stopEvent;
            // ```
            let worker_gather: Arc<Mutex<Gather>> = Arc::clone(gather);
            let worker_delivery: Arc<DeliveryState> = Arc::clone(delivery);
            let worker_stop_event: Arc<OwnedEvent> = Arc::clone(stop_event);
            // What:     `spawned` starts one worker thread with a builder that reports refusal.
            // Why:      A refused thread must not panic the listener.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const spawned = spawnThread('opened-files-pipe-client', () => serveConnected(...));
            // ```
            let spawned = thread::Builder::new()
                .name("opened-files-pipe-client".to_string())
                .spawn(move || {
                    // What:     `handle` takes the connected pipe out of the shared slot.
                    // Why:      The worker owns and closes that one instance after serving it.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const handle = workerSlot.take(); if (!handle) return;
                    // ```
                    let handle: OwnedHandle = match lock_recovering(&worker_slot).take() {
                        Some(found) => found,
                        None => return,
                    };
                    // What:     `worker_event` is this connection's overlapped wait event.
                    // Why:      Each worker needs its own event beside the listener's connect event.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const workerEvent = createEvent();
                    // ```
                    let worker_event: OwnedEvent = match create_event() {
                        Ok(created) => created,
                        Err(reason) => {
                            tracing::debug!(%reason, "a later start's pipe wait event could not be created");
                            return;
                        }
                    };
                    // What:     `serve_connected(...)` reads, answers and closes this one client.
                    // Why:      Its bound and stop event keep it from holding anything for good.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // serveConnected(handle, workerEvent, workerGather, workerDelivery, bound, workerStop.raw());
                    // ```
                    serve_connected(
                        &handle,
                        &worker_event,
                        &worker_gather,
                        &worker_delivery,
                        bound,
                        worker_stop_event.raw(),
                    );
                });
            // What:     `match spawned` reports success or takes the connection back for a busy answer.
            // Why:      A refused thread leaves the waiting instance and answers this client busy.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return spawned.ok ? ok() : err(slot.take());
            // ```
            return match spawned {
                Ok(_handle) => Ok(()),
                Err(error) => {
                    tracing::debug!(%error, "a later start's worker thread was refused; answering it busy");
                    match lock_recovering(&slot).take() {
                        Some(refused) => Err(refused),
                        None => Ok(()),
                    }
                }
            };
        },
        |busy: OwnedHandle| {
            // What:     `deadline` bounds the busy byte's write.
            // Why:      The answer goes at once and cannot stall the listener.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const deadline = performance.now() + bound;
            // ```
            let deadline: Instant = Instant::now() + bound;
            // What:     Sends the zero busy byte on the connected pipe and closes it.
            // Why:      The later start hears busy without waiting for another one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // writeAllPipe(busy.raw(), event.raw(), [BUSY_BYTE], deadline, stopHandle);
            // ```
            let _ = write_all_pipe(
                busy.raw(),
                event.raw(),
                &[BUSY_BYTE],
                deadline,
                Some(stop_handle),
            );
            tracing::debug!("a later start was answered busy because its worker was refused");
        },
    );
}
