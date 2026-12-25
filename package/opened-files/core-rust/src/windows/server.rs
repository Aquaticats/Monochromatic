//! The running player's side of the named pipe:
//! it creates the one local pipe with a per-person DACL,
//! answers each later start,
//! gathers paths that arrive together
//! and hands them to the program as one open.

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
use std::sync::Arc;
/// Imports the thread sleep call used after a failed connect start.
/// What:
///     `thread::sleep` pauses the pipe thread briefly.
/// Why:
///     A broken connect start must not spin the server loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:worker_threads';
/// ```
use std::thread;
/// Imports the time types and deadline helpers.
/// What:
///     `Duration` is a length of time;
///     `Instant` is a monotonic time point.
/// Why:
///     Gathering uses short quiet and longest windows,
/// and each client read has the crate bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; type Instant = number;
/// ```
use std::time::{
    Duration,
    Instant,
};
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
/// Imports the pipe handle,
/// event,
/// failure,
/// wait and I/O helpers.
/// What:
///     `OwnedHandle` owns the listening pipe;
///     `OwnedEvent` owns its wait event;
///     `PipeFailure` names failed requests;
///     `WaitResult` names wait outcomes;
///     `win32_code` reads Win32 codes;
///     `read_exact_pipe` and `write_all_pipe` are the bounded I/O calls.
/// Why:
///     The server shares the same bounded overlapped primitives as the client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from './pipe_io';
/// ```
use super::pipe_io::{
    OwnedEvent,
    OwnedHandle,
    PipeFailure,
    WaitResult,
    cancel_and_complete,
    remaining_millis,
    wait_on_event_or_stop,
    win32_code,
    write_all_pipe,
};
/// Imports the request reader and its accepted byte.
/// What:
///     `read_request` reads one later start's paths;
///     `ACCEPTED_BYTE` is the one-byte yes answer.
/// Why:
///     The server reads each request and answers with the accepted byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ACCEPTED_BYTE, read_request } from './wire';
/// ```
use super::wire::{
    ACCEPTED_BYTE,
    Request,
    read_request,
    sort_paths,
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
///     The owner takes the one name and serves each connection with overlapped calls.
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
/// Imports the pipe calls and mode flags.
/// What:
///     `CreateNamedPipeW` makes the listening pipe;
///     `ConnectNamedPipe` accepts a client;
///     `DisconnectNamedPipe` releases the instance for the next client;
///     `PIPE_TYPE_BYTE`,
/// `PIPE_READMODE_BYTE`,
/// `PIPE_WAIT` and `PIPE_REJECT_REMOTE_CLIENTS` describe the byte-mode local pipe.
/// Why:
///     Every later start is a short local connection on one instance.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 named-pipe calls.
/// ```
use windows::Win32::System::Pipes::{
    ConnectNamedPipe,
    CreateNamedPipeW,
    DisconnectNamedPipe,
    PIPE_READMODE_BYTE,
    PIPE_REJECT_REMOTE_CLIENTS,
    PIPE_TYPE_BYTE,
    PIPE_WAIT,
};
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
    WaitForSingleObject,
};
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
///     `GATHER_QUIET` is how long the owner waits after the last new request before delivering the gathered paths.
/// Why:
///     One song waits only this short quiet time,
///     far below a wait a person feels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GATHER_QUIET_MS = 100;
/// ```
const GATHER_QUIET: Duration = Duration::from_millis(100);

/// What:
///     `GATHER_LONGEST` caps how long a continuing trickle of requests can hold the first batch.
/// Why:
///     Nothing larger than twenty processes started together has to combine;
///     the cap keeps a steady stream from postponing delivery forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GATHER_LONGEST_MS = 2000;
/// ```
const GATHER_LONGEST: Duration = Duration::from_millis(2000);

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
///     `CreatePipeFailure` says why the owner could not create the listening pipe.
/// Why:
///     A racing first start's name conflict leads to a connect retry;
///     any other failure starts alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CreatePipeFailure = { kind: 'nameTaken' } | { kind: 'other'; reason: string };
/// ```
pub(crate) enum CreatePipeFailure {
    /// Another process already owns the name.
    NameTaken,
    /// Creation failed for another reason,
    /// with Windows' words.
    Other(String),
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
pub(crate) fn create_listening_pipe(address: &PipeAddress) -> Result<OwnedHandle, CreatePipeFailure> {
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
    // What:     `open_mode` asks for duplex overlapped access and the first-instance flag.
    // Why:      One owner claims the name while its pipe allows timed I/O.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const openMode = PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED | FILE_FLAG_FIRST_PIPE_INSTANCE;
    // ```
    let open_mode = PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED | FILE_FLAG_FIRST_PIPE_INSTANCE;
    // What:     Creates the one listening pipe instance with the name, modes, buffer sizes, no default timeout and the attributes.
    // Why:      If the name is already taken, Windows refuses this call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const raw = createNamedPipeW(wideName, openMode, mode, 1, PIPE_BUFFER_BYTES, PIPE_BUFFER_BYTES, 0, attributes);
    // ```
    // SAFETY: the name and attributes outlive the call; the returned handle is checked below.
    let raw: HANDLE = unsafe {
        CreateNamedPipeW(
            PCWSTR(wide_name.as_ptr()),
            open_mode,
            mode,
            1,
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
                Err(CreatePipeFailure::Other(format!("cannot create the pipe: Windows error {code}")))
            }
        }
    };
}

/// What:
///     `Gather` holds paths received in one burst and decides when to deliver them.
/// Why:
///     Explorer starts one process per selected song;
///     a short quiet window combines their paths into one list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Gather { paths: string[]; hasPending: boolean; first: Instant; last: Instant; }
/// ```
pub(crate) struct Gather {
    /// The paths received since the last delivery.
    paths: Vec<PathBuf>,
    /// Whether a request arrived,
    /// also when it had no paths.
    has_pending: bool,
    /// Whether any request in this burst asked to start playing at once.
    start_playing: bool,
    /// When the first request of this burst arrived.
    first: Instant,
    /// When the most recent request of this burst arrived.
    last: Instant,
}

/// Methods of `Gather`.
impl Gather {
    /// What:
    ///     `new` starts a gather with the owner's own initial paths and start-playing flag.
    /// Why:
    ///     The first start's own named paths join the later starts of the same burst.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(initial: string[], startPlaying: boolean): Gather
    /// ```
    pub(crate) fn new(
        initial: Vec<PathBuf>,
        start_playing: bool,
    ) -> Gather {
        // What:     `now` is the single arrival time for an initial nonempty path list.
        // Why:      Initial paths start the same quiet window as a client request.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const now = performance.now();
        // ```
        let now: Instant = Instant::now();
        // What:     `has_initial` records whether the owner brought its own paths.
        // Why:      An owner started without songs waits for the first later request instead of delivering an empty open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const hasInitial = initial.length > 0;
        // ```
        let has_initial: bool = !initial.is_empty();
        // What:     `gather` holds the initial paths and their times.
        // Why:      The server thread takes it from here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Gather(initial, hasInitial, startPlaying && hasInitial, now, now);
        // ```
        return Gather {
            paths: initial,
            has_pending: has_initial,
            start_playing: start_playing && has_initial,
            first: now,
            last: now,
        };
    }

    /// What:
    ///     `push` adds one later start's paths and start-playing flag to the pending burst,
    ///     keeping an empty request as a pending open that brings the window forward.
    /// Why:
    ///     A start without songs is handed over too,
    ///     and a burst's paths wait for its quiet time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// push(paths: string[], startPlaying: boolean): void { if (!this.hasPending) this.first = now(); this.hasPending = true; this.paths.push(...paths); if (startPlaying && paths.length > 0) this.startPlaying = true; this.last = now(); }
    /// ```
    pub(crate) fn push(
        &mut self,
        paths: Vec<PathBuf>,
        start_playing: bool,
    ) {
        // What:     `asks_to_play` records a start-playing request that names at least one path.
        // Why:      An empty activation always carries false, and any one request in the burst turns playing on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const asksToPlay = startPlaying && paths.length > 0;
        // ```
        let asks_to_play: bool = start_playing && !paths.is_empty();
        if asks_to_play {
            self.start_playing = true;
        }
        // What:     `now` is this request's arrival time.
        // Why:      Both the longest and quiet deadlines use arrival times.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const now = performance.now();
        // ```
        let now: Instant = Instant::now();
        // What:     `if !self.has_pending` starts a new burst.
        // Why:      The first arrival fixes the longest deadline.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.hasPending) { this.hasPending = true; this.first = now; }
        // ```
        if !self.has_pending {
            // What:     Marks the burst as pending and fixes its start.
            // Why:      The first request of a burst starts the longest window.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.hasPending = true;
            // this.first = now;
            // ```
            self.has_pending = true;
            self.first = now;
        }
        // What:     Appends this request's paths, possibly none.
        // Why:      All paths of the burst become one opened list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.paths.push(...paths);
        // ```
        self.paths.extend(paths);
        // What:     Sets the last arrival to now.
        // Why:      The quiet deadline counts from the last request.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.last = now;
        // ```
        self.last = now;
    }

    /// What:
    ///     `deadline` answers when the pending burst is due,
    ///     or nothing when no request waits.
    /// Why:
    ///     The server loop waits until that moment,
    ///     whichever comes first:
    ///     quiet or longest.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// deadline(): Instant | undefined { return this.hasPending ? min(this.last + QUIET, this.first + LONGEST) : undefined; }
    /// ```
    pub(crate) fn deadline(&self) -> Option<Instant> {
        // What:     `if !self.has_pending` answers no deadline.
        // Why:      An idle server waits only for a client or its stop event.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.hasPending) return undefined;
        // ```
        if !self.has_pending {
            // What:     Returns no deadline.
            // Why:      Nothing is waiting to be delivered.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            return None;
        }
        // What:     `quiet_at` is when the quiet window ends.
        // Why:      A gap of `GATHER_QUIET` since the last request ends the burst.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const quietAt = this.last + QUIET;
        // ```
        let quiet_at: Instant = self.last + GATHER_QUIET;
        // What:     `longest_at` is when the longest window ends.
        // Why:      Even a steady trickle cannot postpone the first batch past it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const longestAt = this.first + LONGEST;
        // ```
        let longest_at: Instant = self.first + GATHER_LONGEST;
        // What:     Returns whichever deadline comes first.
        // Why:      The burst ends at the earlier of quiet and longest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return quietAt < longestAt ? quietAt : longestAt;
        // ```
        return Some(if quiet_at < longest_at {
            quiet_at
        } else {
            longest_at
        });
    }

    /// What:
    ///     `take_if_due` takes and sorts the pending paths and start-playing flag when their deadline has passed.
    /// Why:
    ///     The server loop turns a due burst into one opened value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takeIfDue(): Request | undefined
    /// ```
    pub(crate) fn take_if_due(&mut self) -> Option<Request> {
        // What:     `deadline` is the burst's due time, or nothing.
        // Why:      The check below compares now with it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const deadline = this.deadline();
        // ```
        let deadline: Option<Instant> = self.deadline();
        // What:     `let Some(at) = deadline` extracts the due time or returns nothing.
        // Why:      An empty gather has nothing to take.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!deadline || performance.now() < deadline) return undefined;
        // ```
        let Some(at) = deadline else {
            return None;
        };
        // What:     `if Instant::now() < at` checks the quiet window is still running.
        // Why:      The burst is not delivered early.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (performance.now() < at) return undefined;
        // ```
        if Instant::now() < at {
            // What:     Returns no paths yet.
            // Why:      The quiet time has not passed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            return None;
        }
        // What:     `paths` takes the pending list and leaves an empty one behind.
        // Why:      The next burst starts fresh.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const paths = this.paths; this.paths = []; this.hasPending = false;
        // ```
        let mut paths: Vec<PathBuf> = std::mem::take(&mut self.paths);
        // What:     `start_playing` is true only when paths remain and a request asked to play.
        // Why:      An empty activation carries false and one visit carries the flag of any request in the burst.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const startPlaying = this.startPlaying && paths.length > 0;
        // ```
        let start_playing: bool = self.start_playing && !paths.is_empty();
        // What:     Marks the gather empty again.
        // Why:      The next request starts a new burst.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.hasPending = false; this.startPlaying = false;
        // ```
        self.has_pending = false;
        self.start_playing = false;
        // What:     Sorts the paths into the stable case-insensitive order.
        // Why:      Explorer's process start order does not decide the list order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // paths.sort(comparePaths);
        // ```
        sort_paths(&mut paths);
        // What:     Returns the sorted paths and start-playing flag.
        // Why:      The server delivers them as one open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { paths, startPlaying };
        // ```
        return Some(Request {
            paths,
            start_playing,
        });
    }
}

/// What:
///     `serve` runs the owner's pipe loop on its own thread until `stop_event` signals.
///     `pipe`,
///     `event` and `initial` are the pipe,
///     its wait event and the owner's own paths.
/// Why:
///     The running player answers later starts while its engine thread does other work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serve(pipe: OwnedHandle, event: OwnedEvent, initial: string[], delivery: DeliveryState, bound: Duration, stopEvent: HANDLE): void
/// ```
pub(crate) fn serve(
    pipe: OwnedHandle,
    event: OwnedEvent,
    initial: Vec<PathBuf>,
    start_playing: bool,
    delivery: Arc<DeliveryState>,
    bound: Duration,
    stop_event: HANDLE,
) {
    // What:     `gather` holds paths waiting for their quiet time.
    // Why:      Initial paths and later starts share one gathering state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gather = new Gather(initial, startPlaying);
    // ```
    let mut gather: Gather = Gather::new(initial, start_playing);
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
        if unsafe { WaitForSingleObject(stop_event, 0) } == WAIT_OBJECT_0 {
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
        if let Some(request) = gather.take_if_due() {
            // What:     `files` records how many paths this open carries for the log.
            // Why:      The log line says what the running player took.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const files = request.paths.length;
            // ```
            let files: usize = request.paths.len();
            // What:     Hands the sorted paths and playing flag to the delivery state as one open.
            // Why:      The program's callback or its waiting queue receives one visit.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // delivery.openReceived({ paths: request.paths, activationToken: undefined, startPlaying: request.startPlaying });
            // ```
            delivery.open_received(Opened {
                paths: request.paths,
                activation_token: None,
                start_playing: request.start_playing,
            });
            // What:     Logs the delivered batch.
            // Why:      The trial and a person reading logs see the hand-over.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.debug(`delivered ${files} files`);
            // ```
            tracing::debug!(files, "the running player took gathered paths from a later start");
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
            let timeout_ms: u32 = match gather.deadline() {
                Some(at) => remaining_millis(at).unwrap_or(0),
                None => INFINITE,
            };
            // What:     `waited` waits for the connect event or the stop event up to that timeout.
            // Why:      A client may connect, the owner may quit, or a gather may fall due.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const waited = waitOnEventOrStop(event.raw(), stopEvent, timeoutMs);
            // ```
            match wait_on_event_or_stop(event.raw(), Some(stop_event), timeout_ms) {
                Ok(WaitResult::Event) => {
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
                            // What:     Serves the connected client.
                            // Why:      Its request becomes part of the gather.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // serveConnected(pipe, event, delivery, gather, bound, stopEvent);
                            // ```
                            serve_connected(&pipe, &event, &mut gather, bound, stop_event);
                        }
                        Err(error) => {
                            // What:     Logs a connect that completed with an error.
                            // Why:      The client may have disconnected before being served.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // console.debug(`connect failed: ${error.message}`);
                            // ```
                            tracing::debug!(%error, "a client connection ended before this player could serve it");
                        }
                    }
                }
                Ok(WaitResult::Stop) => {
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
                    break;
                }
                Ok(WaitResult::Timeout) => {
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
                    // What:     Serves the client that connected at once.
                    // Why:      Windows completed the connect immediately.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // serveConnected(pipe, event, delivery, gather, bound, stopEvent);
                    // ```
                    serve_connected(&pipe, &event, &mut gather, bound, stop_event);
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
                        // What:     Serves the already-connected client.
                        // Why:      A later start connected between create and connect.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // serveConnected(pipe, event, delivery, gather, bound, stopEvent);
                        // ```
                        serve_connected(&pipe, &event, &mut gather, bound, stop_event);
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
                        // What:     Logs an unexpected connect start failure and waits briefly.
                        // Why:      The server must not spin on a broken pipe.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // console.debug(`connect start failed: ${error.message}`);
                        // sleep(10ms);
                        // ```
                        tracing::debug!(%error, "starting a wait for a later start's connection failed");
                        thread::sleep(Duration::from_millis(10));
                    }
                }
            }
        }
    }
}

/// What:
///     `serve_connected` reads one client's request,
///     adds its paths to `gather`,
///     sends the one-byte answer and disconnects the client.
/// Why:
///     Each later start gets an answer promptly and its paths join the burst.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serveConnected(pipe: OwnedHandle, event: OwnedEvent, delivery: DeliveryState, gather: Gather, bound: Duration, stopEvent: HANDLE): void
/// ```
fn serve_connected(
    pipe: &OwnedHandle,
    event: &OwnedEvent,
    gather: &mut Gather,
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
    // Why:      The paths join the gather only when the whole request arrived.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = readRequest(pipe.raw(), event, deadline, stopEvent);
    // ```
    match read_request(pipe.raw(), event, deadline, stop_event) {
        Ok(request) => {
            // What:     `files` records the path count before the list moves into the gather.
            // Why:      The log line names how many paths this client sent.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const files = request.paths.length;
            // ```
            let files: usize = request.paths.len();
            // What:     Adds the paths and playing flag to the pending burst.
            // Why:      The quiet window decides when the program receives them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // gather.push(request.paths, request.startPlaying);
            // ```
            gather.push(request.paths, request.start_playing);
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
            if let Err(failure) = write_all_pipe(
                pipe.raw(),
                event.raw(),
                &answer,
                deadline,
                Some(stop_event),
            ) {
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
            tracing::debug!(files, "a later start handed its paths to the running player");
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
            // What:     Sends the zero byte refusal before the deadline.
            // Why:      The later start ends alone rather than waiting for its full bound.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const refused = new Uint8Array([0]);
            // writeAllPipe(pipe.raw(), event.raw(), refused, deadline, stopEvent);
            // ```
            let refused: [u8; 1] = [0u8; 1];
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
    // What:     Disconnects the instance so the next client can connect.
    // Why:      The pipe has one instance and is reused for every later start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // disconnectNamedPipe(pipe.raw());
    // ```
    // SAFETY: the pipe handle is open and this call releases the connected instance.
    let _ = unsafe { DisconnectNamedPipe(pipe.raw()) };
    // What:     `let _ = ...` ignores the disconnect failure when the client already closed.
    // Why:      The next connect starts a fresh state on the same handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // failure ignored; the next connect will report if the handle is unusable
    // ```
}
