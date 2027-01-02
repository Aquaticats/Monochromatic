//! The later start's side of the Windows named pipe.
//!
//! It connects to the running player's pipe within the crate's bound,
//! gives that player the right to come to the foreground,
//! sends its paths or none,
//! waits for the one-byte answer before the same deadline,
//! and reports whether the running player took them.

/// Imports the pipe address type.
/// What:
///     `PipeAddress` holds the pipe's full Win32 name and its SDDL permission list.
/// Why:
///     The client opens the pipe by its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PipeAddress } from './pipe_identity';
/// ```
use super::pipe_identity::PipeAddress;
/// Imports the bounded reader for the one-byte answer.
/// What:
///     `read_exact_pipe` fills a buffer before a deadline.
/// Why:
///     The client waits for the running player's one-byte yes or refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readExactPipe } from '../pipe_io';
/// ```
use super::pipe_io::read_exact_pipe;
/// Imports the pipe event,
/// handle and remaining-time helpers.
/// What:
///     `OwnedHandle` owns the opened pipe;
///     `OwnedEvent` is the event its overlapped write and read wait on;
///     `create_event` makes that event;
///     `remaining_millis` converts the deadline to a Win32 wait count;
///     `win32_code` reads the plain Win32 error number.
/// Why:
///     The client opens an overlapped pipe and bounds every step with the shared helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OwnedEvent, OwnedHandle, createEvent, remainingMillis, win32Code } from './pipe_io';
/// ```
use super::pipe_io::{
    OwnedEvent,
    OwnedHandle,
    create_event,
    remaining_millis,
    win32_code,
};
/// Imports the request writer and the answer byte constant.
/// What:
///     `write_request` sends the paths;
///     `ACCEPTED_BYTE` is the one-byte yes.
/// Why:
///     The client speaks the same request format the server decodes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ACCEPTED_BYTE, write_request } from './wire';
/// ```
use super::wire::{
    ACCEPTED_BYTE,
    write_request,
};
/// Imports the owned path type.
/// What:
///     `PathBuf` is an owned file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     The later start sends its borrowed list of paths as a request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;
/// Imports the deadline type and the longest wait for a busy pipe.
/// What:
///     `Duration` is a length of time;
///     `Instant` is a monotonic time point.
/// Why:
///     One deadline bounds connecting,
/// sending and waiting for the answer together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; type Instant = number;
/// ```
use std::time::Instant;
/// Imports the generic read and write rights.
/// What:
///     `GENERIC_READ` and `GENERIC_WRITE` request read and write access.
/// Why:
///     `CreateFileW` opens the pipe for a request and its answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle and access flags.
/// ```
use windows::Win32::Foundation::{
    GENERIC_READ,
    GENERIC_WRITE,
};
/// Imports the file-open call and its pipe flags.
/// What:
///     `CreateFileW` opens an existing named pipe;
///     `FILE_FLAG_OVERLAPPED` makes reads and writes bounded by events;
///     `FILE_SHARE_NONE` lets no other handle share this connection;
///     `OPEN_EXISTING` connects to the running player's pipe.
/// Why:
///     The client's send and wait must be interruptible at the crate's deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 pipe open call.
/// ```
use windows::Win32::Storage::FileSystem::{
    CreateFileW,
    FILE_FLAG_OVERLAPPED,
    FILE_SHARE_NONE,
    OPEN_EXISTING,
};
/// Imports the wait-for-busy-pipe and server-process calls.
/// What:
///     `WaitNamedPipeW` waits until an instance of the named pipe is free;
///     `GetNamedPipeServerProcessId` names the process serving the connected pipe.
/// Why:
///     The owner serves each connection on its own worker,
///     and only that owner process should receive the foreground right.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 named-pipe calls.
/// ```
use windows::Win32::System::Pipes::{
    GetNamedPipeServerProcessId,
    WaitNamedPipeW,
};
/// Imports the foreground-right call.
/// What:
///     `AllowSetForegroundWindow(pid)` lets the named process take the foreground once.
/// Why:
///     The later start must give the running player the right to come forward before it sends its request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 foreground permission call.
/// ```
use windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow;
/// Imports the borrowed and owned UTF-16 string types.
/// What:
///     `HSTRING` owns the UTF-16 pipe name;
///     `PCWSTR` lends its pointer to a Win32 call.
/// Why:
///     `CreateFileW` and `WaitNamedPipeW` read the pipe name as UTF-16.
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
///     `ERROR_FILE_NOT_FOUND` is Win32's code for no pipe of that name existing.
/// Why:
///     That answer tells the caller no player is running and it should try to become the owner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ERROR_FILE_NOT_FOUND = 2;
/// ```
const ERROR_FILE_NOT_FOUND: u32 = 2;
/// What:
///     `ERROR_PIPE_BUSY` is Win32's code for every instance of the pipe being connected.
/// Why:
///     That answer tells the client to wait for the next instance and retry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ERROR_PIPE_BUSY = 231;
/// ```
const ERROR_PIPE_BUSY: u32 = 231;
/// What:
///     `WAIT_CHUNK_MILLIS` is the longest one `WaitNamedPipeW` call waits before the client checks the deadline.
/// Why:
///     A short chunk keeps the overall connect bound accurate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAIT_CHUNK_MILLIS = 100;
/// ```
const WAIT_CHUNK_MILLIS: u32 = 100;

/// What:
///     `ConnectOutcome` says what happened when a later start looked for the running player's pipe.
/// Why:
///     The caller starts as owner only when no pipe exists,
///     becomes a client when one exists,
///     and starts alone when the wait ran out or failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ConnectOutcome = { kind: 'connected'; handle: OwnedHandle } | { kind: 'noPipe' } | { kind: 'timedOut' } | { kind: 'failed'; reason: string };
/// ```
pub(crate) enum ConnectOutcome {
    /// The pipe was opened and is ready for the request.
    Connected(
        /// The opened pipe handle owned by this client.
        OwnedHandle,
    ),
    /// No pipe of that name exists.
    NoPipe,
    /// Every instance stayed busy until the deadline passed.
    TimedOut,
    /// Opening failed for another Windows reason.
    Failed(
        /// Windows' explanation of the failure.
        String,
    ),
}

/// What:
///     `try_connect` opens the named pipe before `deadline`,
///     waiting while every waiting instance is busy.
/// Why:
///     A later start connects to the running player or learns that none runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tryConnect(address: PipeAddress, deadline: Instant): ConnectOutcome
/// ```
pub(crate) fn try_connect(
    address: &PipeAddress,
    deadline: Instant,
) -> ConnectOutcome {
    // What:     `wide_name` holds the pipe name as UTF-16 for every retry.
    // Why:      `CreateFileW` and `WaitNamedPipeW` both read it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wideName = toUtf16(address.name);
    // ```
    let wide_name: HSTRING = HSTRING::from(address.name.as_str());
    // What:     `loop` retries while the pipe is busy and time remains.
    // Why:      The owner may be serving another later start for a moment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { ... }
    // ```
    loop {
        // What:     Opens the existing pipe with read and write access and overlapped I/O.
        // Why:      The client must send a request and read the one-byte answer within its deadline.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const opened = createFileW(wideName, GENERIC_READ | GENERIC_WRITE, 0, null, OPEN_EXISTING, FILE_FLAG_OVERLAPPED, null);
        // ```
        // SAFETY: the UTF-16 name outlives the call and the returned handle is owned below.
        let opened = unsafe {
            CreateFileW(
                PCWSTR(wide_name.as_ptr()),
                (GENERIC_READ | GENERIC_WRITE).0,
                FILE_SHARE_NONE,
                None,
                OPEN_EXISTING,
                FILE_FLAG_OVERLAPPED,
                None,
            )
        };
        // What:     `match opened` handles the opened handle or the Windows error.
        // Why:      No pipe, a busy pipe and other failures lead to different next steps.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (opened instanceof Error) { ... } else { return { kind: 'connected', handle: opened }; }
        // ```
        match opened {
            Ok(raw) => {
                // What:     Wraps the opened pipe handle as owned.
                // Why:      It closes when this client finishes.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { kind: 'connected', handle: new OwnedHandle(raw) };
                // ```
                return ConnectOutcome::Connected(OwnedHandle::new(raw));
            }
            Err(error) => {
                // What:     `code` is the plain Win32 error number.
                // Why:      The branches below compare it with the two pipe codes.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const code = win32Code(error);
                // ```
                let code: u32 = win32_code(&error);
                // What:     `if code == ERROR_FILE_NOT_FOUND` reports that no player runs.
                // Why:      The caller then tries to become the first player.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (code === ERROR_FILE_NOT_FOUND) return { kind: 'noPipe' };
                // ```
                if code == ERROR_FILE_NOT_FOUND {
                    // What:     Returns the no-pipe outcome.
                    // Why:      The caller may create the pipe as the first start.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return { kind: 'noPipe' };
                    // ```
                    return ConnectOutcome::NoPipe;
                }
                // What:     `if code != ERROR_PIPE_BUSY` reports any other failure.
                // Why:      Only a busy pipe is worth waiting for.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (code !== ERROR_PIPE_BUSY) return { kind: 'failed', reason: error.message };
                // ```
                if code != ERROR_PIPE_BUSY {
                    // What:     Returns the Windows failure message.
                    // Why:      The caller logs it and starts alone.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return { kind: 'failed', reason: error.message };
                    // ```
                    return ConnectOutcome::Failed(format!(
                        "cannot open the running player's pipe: {error}"
                    ));
                }
            }
        }
        // What:     `left` is the milliseconds left before the deadline.
        // Why:      The wait must not pass the crate's total bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const left = remainingMillis(deadline);
        // ```
        let left: u32 = match remaining_millis(deadline) {
            Some(millis) => millis,
            None => return ConnectOutcome::TimedOut,
        };
        // What:     Waits for a free pipe instance for at most the remaining time,
        //           in short chunks so the deadline is checked again.
        // Why:      The owner may be serving another later start for a moment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // waitNamedPipe(wideName, Math.min(left, WAIT_CHUNK_MILLIS));
        // ```
        // SAFETY: the UTF-16 name outlives the call and the wait is bounded.
        let _ = unsafe { WaitNamedPipeW(PCWSTR(wide_name.as_ptr()), left.min(WAIT_CHUNK_MILLIS)) };
    }
}

/// What:
///     `give_foreground_right` asks the connected pipe for its server process
///     and calls `AllowSetForegroundWindow` for that one process.
/// Why:
///     Windows lets a process move another process's window to the front only after that right is granted,
///     and granting it to one named server does not grant it to every program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function giveForegroundRight(handle: OwnedHandle): number {
///   const pid = getNamedPipeServerProcessId(handle.raw());
///   allowSetForegroundWindow(pid);
///   return pid;
/// }
/// ```
pub(crate) fn give_foreground_right(handle: &OwnedHandle) -> Result<u32, String> {
    // What:     `server_pid` receives the process id of the pipe's owner.
    // Why:      The foreground right is granted to that one process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let serverPid = 0;
    // ```
    let mut server_pid: u32 = 0;
    // SAFETY: the connected pipe handle is open and the out slot is writable.
    unsafe { GetNamedPipeServerProcessId(handle.raw(), &mut server_pid) }
        .map_err(|error| return format!("cannot name the running player's process: {error}"))?;
    // What:     Calls `AllowSetForegroundWindow` for the running player's process id.
    // Why:      Only that player may take the foreground.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // allowSetForegroundWindow(serverPid);
    // ```
    // SAFETY: the call takes one integer and has no pointer preconditions.
    unsafe { AllowSetForegroundWindow(server_pid) }.map_err(|error| {
        return format!("cannot give the running player the foreground right: {error}");
    })?;
    // What:     Returns the server process id given the right.
    // Why:      Tests can check that the pipe's own process received it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return serverPid;
    // ```
    return Ok(server_pid);
}

/// What:
///     `send_to_owner` gives the foreground right,
///     sends `paths` and `start_playing` (possibly empty paths) and waits for the running player's one-byte answer before `deadline`.
/// Why:
///     A later start hands itself over only when the running player took its request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sendToOwner(handle: OwnedHandle, paths: string[], startPlaying: boolean, deadline: Instant): boolean
/// ```
pub(crate) fn send_to_owner(
    handle: &OwnedHandle,
    paths: &[PathBuf],
    start_playing: bool,
    complete: bool,
    deadline: Instant,
) -> bool {
    // What:     Gives the running player the right to come forward before sending.
    // Why:      Windows refuses `SetForegroundWindow` in the running player without this right.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // giveForegroundRight(handle);
    // ```
    if let Err(reason) = give_foreground_right(handle) {
        // What:     Logs the foreground call's refusal but still sends the request.
        // Why:      The songs can be handed over even when Windows withheld the foreground right.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.debug(reason);
        // ```
        tracing::debug!(%reason, "the later start could not give the foreground right");
    }
    // What:     `event` is the wait event for the overlapped request write and answer read.
    // Why:      Both operations on this overlapped handle need one event.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const event = createEvent();
    // ```
    let event: OwnedEvent = match create_event() {
        Ok(created) => created,
        Err(reason) => {
            // What:     Logs why no wait event could be made and gives up the hand-over.
            // Why:      Without the event the client cannot bound its read or write.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.warn(reason);
            // return false;
            // ```
            tracing::warn!(%reason, "the later start could not prepare its pipe wait");
            return false;
        }
    };
    // What:     Sends the encoded request before the deadline.
    // Why:      The running player receives all paths or none and the request layout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeRequest(handle.raw(), event, paths, startPlaying, deadline, null);
    // ```
    match write_request(
        handle.raw(),
        &event,
        paths,
        start_playing,
        complete,
        deadline,
        None,
    ) {
        Ok(()) => {}
        Err(failure) => {
            // What:     Logs why the request did not reach the owner.
            // Why:      The later start then goes on as its own program.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.warn(`sending failed: ${failure}`);
            // return false;
            // ```
            tracing::warn!(%failure, "the later start could not send its request to the running player");
            return false;
        }
    }
    // What:     `answer` receives the running player's one-byte response.
    // Why:      The later start waits for the answer within the same bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = new Uint8Array(1);
    // ```
    let mut answer: [u8; 1] = [0u8; 1];
    // What:     Reads the answer byte before the deadline.
    // Why:      A hung owner ends at the bound and leaves this start alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readExactPipe(handle.raw(), event, answer, deadline, null);
    // ```
    match read_exact_pipe(handle.raw(), event.raw(), &mut answer, deadline, None) {
        Ok(()) => {}
        Err(failure) => {
            // What:     Logs why no answer came and gives up the hand-over.
            // Why:      A stalled owner must not hold the start.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.warn(`the answer failed: ${failure}`);
            // return false;
            // ```
            tracing::warn!(%failure, "the running player did not answer the later start");
            return false;
        }
    }
    // What:     `answer[0] == ACCEPTED_BYTE` checks for the one-byte yes.
    // Why:      Any other value is a refusal, and the start goes on alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return answer[0] === ACCEPTED_BYTE;
    // ```
    if answer[0] == ACCEPTED_BYTE {
        // What:     Returns true for the accepted hand-over.
        // Why:      The caller ends this start with success.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return true;
        // ```
        return true;
    }
    // What:     Returns false for any refusal byte.
    // Why:      The caller starts as its own program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return false;
    // ```
    return false;
}

/// What:
///     `hand_over_to_owner` tries to connect to the running player and send one request before `deadline`.
/// Why:
///     The platform entry point uses one function for both its first connect and a race retry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOverToOwner(address: PipeAddress, paths: string[], deadline: Instant): HandOverAnswer
/// ```
pub(crate) enum OwnerAnswer {
    /// The running player took the request.
    HandedOver,
    /// No pipe existed.
    NoPipe,
    /// The owner existed but the hand-over failed or timed out.
    Alone,
}

/// What:
///     `try_hand_over` connects once and sends `paths` and `start_playing`,
///     answering whether the owner took it or no pipe existed.
/// Why:
///     Both the first look and the post-create race retry share this flow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tryHandOver(address: PipeAddress, paths: string[], startPlaying: boolean, deadline: Instant): OwnerAnswer
/// ```
pub(crate) fn try_hand_over(
    address: &PipeAddress,
    paths: &[PathBuf],
    start_playing: bool,
    complete: bool,
    deadline: Instant,
) -> OwnerAnswer {
    // What:     `outcome` is the result of opening the pipe before the deadline.
    // Why:      Connected leads to sending; no pipe lets the caller become owner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = tryConnect(address, deadline);
    // ```
    return match try_connect(address, deadline) {
        ConnectOutcome::Connected(handle) => {
            // What:     Sends the request and reads the answer on the opened pipe.
            // Why:      The running player takes paths or none and answers yes or no.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const taken = sendToOwner(handle, paths, startPlaying, deadline);
            // return taken ? { kind: 'handedOver' } : { kind: 'alone' };
            // ```
            if send_to_owner(&handle, paths, start_playing, complete, deadline) {
                // What:     Reports the accepted hand-over.
                // Why:      The later start ends without becoming a program.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return 'handedOver';
                // ```
                return OwnerAnswer::HandedOver;
            }
            // What:     Reports that this start goes on alone after a refused or unanswered hand-over.
            // Why:      The running player did not take the request.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'alone';
            // ```
            return OwnerAnswer::Alone;
        }
        ConnectOutcome::NoPipe => OwnerAnswer::NoPipe,
        ConnectOutcome::TimedOut => {
            // What:     Logs that the pipe stayed busy until the bound passed.
            // Why:      The owner exists but did not free an instance in time.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.warn('the running player\'s pipe stayed busy until the bound');
            // ```
            tracing::warn!(
                pipe = %address.name,
                "the running player's pipe stayed busy until the bound; this start is its own program"
            );
            OwnerAnswer::Alone
        }
        ConnectOutcome::Failed(reason) => {
            // What:     Logs the Windows failure opening the pipe.
            // Why:      The start goes on alone and the log names why.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.warn(reason);
            // ```
            tracing::warn!(
                %reason,
                pipe = %address.name,
                "the running player's pipe could not be opened; this start is its own program"
            );
            OwnerAnswer::Alone
        }
    };
}
