//! The named-pipe server.
//!
//! What:
//!     This module creates one LocalSystem-only named-pipe instance and serves CLI requests such as status and sync.
//!     It runs on a dedicated thread and sends wake-ups to the runtime thread instead of touching the firewall itself.
//! Why:
//!     The CLI must read status and request a sync without sharing a COM apartment with the service's firewall thread.
//!     The pipe is the only inter-process channel between `wfwc.exe` and `wfwc-svc.exe`.
//!
//! Runs on its own thread and does not touch COM.
//! A request that needs the firewall is turned into a `Wake` for the runtime thread,
//! which owns the apartment — see the threading note in `runtime.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // startPipeServer(onWake): listen on a Windows named pipe under LocalSystem and dispatch frames.
//! ```

/// Import the buffered reader and writer wrappers for the pipe file.
/// What:
///     `std::io::BufReader` wraps a byte reader and buffers small reads into larger ones.
///     Its sibling `BufWriter` wraps a byte writer and batches small writes until flushed.
///     Both are used around the pipe file so the framed protocol does a few syscalls.
/// Why:
///     The protocol reads and writes length-prefixed messages over one handle,
///     and the buffered wrappers keep that framing simple and efficient.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node streams have internal buffering; there is no separate BufReader class.
/// ```
use std::io::{
    BufReader,
    BufWriter,
};

/// Import the trait that owns a file handle created from a raw Win32 handle.
/// What:
///     `std::os::windows::io::FromRawHandle` is the trait that constructs a `std::fs::File` from a raw Windows `HANDLE`.
///     Its sibling `AsRawHandle` goes the other way and lends the raw handle out of an existing file.
/// Why:
///     The Win32 pipe APIs produce a raw `HANDLE`,
///     and `File::from_raw_handle` lets the frame helpers read and write it with ordinary `std::io` types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: Node wraps native handles in fs streams via addons.
/// ```
use std::os::windows::io::FromRawHandle;

/// Import the atomic counter type and its memory ordering selector.
/// What:
///     `AtomicUsize` is a lock-free unsigned integer sized like a pointer,
///     whose siblings are `AtomicU64`,
/// `AtomicU32` and `AtomicUsize` is used for the counters shared with the pipe thread.
///     `Ordering` chooses how strictly the atomic operations are ordered relative to other memory.
/// Why:
///     The runtime thread writes status counters while the pipe thread reads them,
///     and relaxed atomics let both threads share the numbers without a mutex.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node has no shared Atomics outside a SharedArrayBuffer; use Int32Array with Atomics.load/store.
/// ```
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};

/// Import the channel sender used to signal the runtime thread.
/// What:
///     `std::sync::mpsc::Sender<T>` is the cloning send end of Rust's multi-producer channel.
///     Its sibling `Receiver<T>` is the single consuming end,
/// which the runtime owns.
/// Why:
///     A pipe request that needs the firewall sends a `Wake` to the runtime thread rather than touching COM here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { Sender } from './channel.ts';
/// ```
use std::sync::mpsc::Sender;

/// Import the tracing macros used by the pipe thread.
/// What:
///     `tracing` supplies `debug!`,
/// `error!` and `warn!` logging macros.
///     Each writes one structured event at its level,
///     while the sibling `info!` macro is used elsewhere in the crate.
/// Why:
///     Pipe errors and malformed requests must be visible without stopping the server,
///     and the macros share the same subscriber as the rest of the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // console.debug(...), console.error(...), console.warn(...)
/// ```
use tracing::{
    debug,
    error,
    warn,
};

/// Import the shared IPC protocol names and frame helpers.
/// What:
///     `wfwc_core::ipc` is the protocol module shared with the CLI.
///     `PIPE_NAME` is the named pipe path,
///     `Request` and `Response` are the message enums,
///     `read_frame` reads one length-prefixed request from a reader,
///     and `write_frame` writes one length-prefixed response to a writer.
/// Why:
///     Both sides of the pipe must agree on the exact name,
/// message shapes and framing,
///     so the service imports them from the shared crate rather than duplicating them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PIPE_NAME, Request, Response, readFrame, writeFrame } from '../core/ipc.ts';
/// ```
use wfwc_core::ipc::{
    PIPE_NAME,
    Request,
    Response,
    read_frame,
    write_frame,
};

/// Import the Win32 handle types and close function.
/// What:
///     `CloseHandle` releases an owned Windows kernel handle,
///     `HANDLE` is the raw handle value wrapper,
///     and `INVALID_HANDLE_VALUE` is the sentinel meaning a handle creation failed.
///     Their siblings include `NULL`-valued handles and Rust `OwnedHandle` wrappers.
/// Why:
///     `serve_one` creates a pipe handle and must close it explicitly after serving one client,
///     while `handle_client` borrows the same handle through a `File`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Win32 handle type in Node; native addons close descriptors with their own bindings.
/// ```
use windows::Win32::Foundation::{
    CloseHandle,
    HANDLE,
    INVALID_HANDLE_VALUE,
};

/// Import the Win32 security descriptor builder and its revision constant.
/// What:
///     `ConvertStringSecurityDescriptorToSecurityDescriptorW` turns an SDDL text string into a binary security descriptor.
///     `SDDL_REVISION_1` is the only supported SDDL revision passed to that call.
///     Their siblings in the same module include ACL conversion helpers.
/// Why:
///     The pipe's access list is written once as readable SDDL text and converted at runtime,
///     so the authorisation rule stays visible in the source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in SDDL parser; Windows native APIs expose this conversion only.
/// ```
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW,
    SDDL_REVISION_1,
};

/// Import the security descriptor pointer and attributes struct for pipe creation.
/// What:
///     `PSECURITY_DESCRIPTOR` is the Win32 pointer wrapper around an allocated security descriptor.
///     Its sibling `PSID` points at a security identifier instead.
///     `SECURITY_ATTRIBUTES` is the struct Win32 takes when a new kernel object needs a security descriptor.
/// Why:
///     `CreateNamedPipeW` accepts a `SECURITY_ATTRIBUTES` that carries the pipe's DACL,
///     so the descriptor built from SDDL travels through these two types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent; native Win32 security structs are addon-level.
/// ```
use windows::Win32::Security::{
    PSECURITY_DESCRIPTOR,
    SECURITY_ATTRIBUTES,
};

/// Import the pipe access-rights flag.
/// What:
///     `PIPE_ACCESS_DUPLEX` is the Win32 flag that makes a named pipe readable and writable by both ends.
///     Its siblings include `PIPE_ACCESS_INBOUND` and `PIPE_ACCESS_OUTBOUND` for one-way pipes.
/// Why:
///     The CLI sends a request and reads a response on the same connection,
///     so the pipe must be two-way rather than one of the one-way flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const PIPE_ACCESS_DUPLEX = 0x00000003;
/// ```
use windows::Win32::Storage::FileSystem::PIPE_ACCESS_DUPLEX;

/// Import the Win32 named-pipe functions and mode constants.
/// What:
///     `CreateNamedPipeW` creates a pipe instance,
///     `ConnectNamedPipe` waits for a client to attach,
///     and `DisconnectNamedPipe` tears the connection down.
///     `PIPE_TYPE_BYTE` and `PIPE_READMODE_BYTE` select byte-stream mode,
///     while `PIPE_WAIT` makes calls block instead of returning immediately.
///     Their sibling `PIPE_TYPE_MESSAGE` selects message-mode framing.
/// Why:
///     The service serves one synchronous client at a time with ordinary byte framing from `wfwc_core::ipc`,
///     so byte mode and blocking waits match that protocol.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in named-pipe API; Node exposes TCP sockets and addons wrap Win32 pipes.
/// ```
use windows::Win32::System::Pipes::{
    ConnectNamedPipe,
    CreateNamedPipeW,
    DisconnectNamedPipe,
    PIPE_READMODE_BYTE,
    PIPE_TYPE_BYTE,
    PIPE_WAIT,
};

/// Import the Windows UTF-16 string types used for pipe names and SDDL text.
/// What:
///     `HSTRING` is the `windows` crate's owned UTF-16 string,
///     while `PCWSTR` is a borrowed pointer to a null-terminated UTF-16 buffer.
///     Their sibling Rust types are `String` and `&str`,
/// which are UTF-8 instead.
/// Why:
///     Both `CreateNamedPipeW` and `ConvertStringSecurityDescriptorToSecurityDescriptorW` take wide strings,
///     so the SDDL and pipe name are converted into owned `HSTRING` buffers and lent as `PCWSTR`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TextEncoder('utf-16le') produces bytes for a native addon to pass as a wide string pointer.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// Import the wake-up enum sent to the runtime thread.
/// What:
///     `runtime::Wake` is the enum representing a stop request or a filesystem-change wake-up.
///     It comes from the same binary crate,
/// so the TypeScript analogue is the sibling module's exported type.
/// Why:
///     The pipe thread only ever needs to ask the runtime to sweep again,
///     and reusing the runtime's own wake type keeps the shared channel signature uniform.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Wake } from './runtime.ts';
/// ```
use crate::runtime::Wake;

/// What:
///     `PIPE_SDDL` is the pipe's access-control list written in SDDL text.
///     Its type is `&str`,
///     a borrowed string slice baked into the binary;
///     its sibling `String` is an owned growable text buffer.
///     The value `"D:P(A;;GA;;;SY)(A;;GA;;;BA)"` grants full access only to LocalSystem and Builtin Administrators.
/// Why:
///     The pipe's DACL.
///
///     * `D:P` — inheritance blocked,
///       so nothing from a default descriptor leaks in.
///     * `(A;;GA;;;SY)` — LocalSystem,
///       all access.
///       The service itself.
///     * `(A;;GA;;;BA)` — Builtin Administrators,
///       all access.
///       The elevated CLI.
///
///     Nothing else is listed,
///     so an unprivileged process cannot open the pipe at all.
///     That is the authorisation check in its entirety:
///     there is no token inspection on the server side because there is no unprivileged caller to inspect.
///     An unprivileged process that could ask a LocalSystem service to
///     write firewall rules would be a privilege-escalation path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PIPE_SDDL = "D:P(A;;GA;;;SY)(A;;GA;;;BA)";
/// ```
const PIPE_SDDL: &str = "D:P(A;;GA;;;SY)(A;;GA;;;BA)";

/// What:
///     `LAST_SWEEP_UNIX` is an `AtomicUsize` holding the Unix timestamp of the last completed sweep,
///     or zero before the first.
///     `AtomicUsize` is used for a lock-free shared integer;
///     its siblings `AtomicU64`,
///     `AtomicU32` and `Mutex<usize>` are alternatives,
///     and `usize` matches the `as usize` casts in `runtime.rs`.
/// Why:
///     Rules and watches last reported,
///     so `Status` can answer without touching COM from this thread.
///     The pipe thread reads the timestamp without locking while the runtime thread updates it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LAST_SWEEP_UNIX = new Int32Array(new SharedArrayBuffer(8));
/// ```
pub static LAST_SWEEP_UNIX: AtomicUsize = AtomicUsize::new(0);

/// What:
///     `LAST_WATCH_COUNT` is an `AtomicUsize` holding the number of configured watch roots from the last sweep.
///     Its siblings are `AtomicU64`,
///     `AtomicU32` and `AtomicU32` is smaller while `usize` matches the runtime's counter casts.
/// Why:
///     The pipe thread reads this count to answer `Status` without asking the COM thread,
///     and an atomic lets the runtime publish it on every sweep with no lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let LAST_WATCH_COUNT = 0;
/// ```
pub static LAST_WATCH_COUNT: AtomicUsize = AtomicUsize::new(0);

/// What:
///     `LAST_RULE_COUNT` is an `AtomicUsize` holding the number of discovered executable rules from the last sweep.
///     Its siblings `AtomicU64`,
///     `AtomicU32` and `Mutex<usize>` are alternatives,
///     while `usize` is the width `runtime.rs` already casts counts to.
/// Why:
///     `Status` and `Sync` responses report this number from the pipe thread,
///     and an atomic publishes it safely from the runtime thread without a lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let LAST_RULE_COUNT = 0;
/// ```
pub static LAST_RULE_COUNT: AtomicUsize = AtomicUsize::new(0);

/// What:
///     `spawn` starts the pipe server on a background thread and returns immediately.
///     It takes `wake: Sender<Wake>` by value because the new thread owns the sender it uses to wake the runtime.
/// Why:
///     Start the pipe server.
///     Returns immediately;
///     the server runs until the process exits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spawn(wake: Sender<Wake>): void {
///   new Worker(() => { while (true) serveOne(wake); });
/// }
/// ```
pub fn spawn(wake: Sender<Wake>) {
    // What:     `std::thread::spawn` creates an OS thread and runs the `move ||` closure on it.
    //           `move` transfers ownership of `wake` into the thread,
    //           while `&wake` inside the loop borrows it read-only for each call to `serve_one`.
    // Why:      The pipe server blocks in `ConnectNamedPipe`,
    //           so it must not share the runtime thread that keeps sweeping and owning COM.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // spawnThread(() => { while (true) { ... } });
    // ```
    std::thread::spawn(move || {
        // What:     `loop` repeats forever until the thread returns or the process exits.
        // Why:      The pipe server has no shutdown signal of its own;
        //           the process exit ends this loop after the runtime stops.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (true) { ... }
        // ```
        loop {
            // What:     `match serve_one(&wake)` matches the `Result<(), String>` returned for one client.
            //           `Ok(())` ignores a clean service, and `Err(e)` logs the message and backs off.
            // Why:      A malformed or failed client must not kill the server thread;
            //           the error arm sleeps so a persistent failure does not spin a core.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { serveOne(wake); } catch (e) { console.error(e); sleep(5000); }
            // ```
            match serve_one(&wake) {
                // One client was served; immediately accept the next connection.
                Ok(()) => {}
                // The error string explains why this one connection failed.
                Err(e) => {
                    // Log the pipe server failure to the file log.
                    error!("pipe server error: {e}");
                    // Back off so a persistent failure (a name collision, a
                    // security descriptor the OS rejects) does not spin a core.
                    // Sleep the fixed five-second delay before the next attempt.
                    std::thread::sleep(std::time::Duration::from_secs(5));
                }
            }
        }
    });
}

/// What:
///     `serve_one` creates one pipe instance,
///     waits for one client,
///     serves it and tears the instance down.
///     It takes `wake: &Sender<Wake>`,
///     a borrowed sender that only calls `send` without consuming it.
///     It returns `Result<(), String>`,
///     where `Result` is Rust's success-or-error type and `String` is the owned error message.
/// Why:
///     Create an instance,
///     wait for one client,
///     serve it,
///     tear it down.
///
///     One instance at a time is deliberate.
///     Requests are cheap and rare — a human running a command,
///     not a service bus — and a single instance means no
///     concurrency to reason about on top of the reconcile lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serveOne(wake: Sender<Wake>): void {
///   // build ACL, create pipe, accept one client, handle it, disconnect and close.
/// }
/// ```
fn serve_one(wake: &Sender<Wake>) -> Result<(), String> {
    // What:     `let mut security_descriptor = PSECURITY_DESCRIPTOR::default()` makes a mutable default pointer wrapper.
    //           `mut` lets the conversion call write its allocated descriptor into the value,
    //           and `.default()` asks the Windows wrapper type for its zero/default value.
    // Why:      `ConvertStringSecurityDescriptorToSecurityDescriptorW` writes the resulting pointer through `&mut`,
    //           and `PSECURITY_DESCRIPTOR` is the type that holds a pointer rather than a Rust integer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let securityDescriptor = 0; // receives a native allocation
    // ```
    let mut security_descriptor = PSECURITY_DESCRIPTOR::default();
    // What:     `HSTRING::from(PIPE_SDDL)` copies the SDDL `&str` into an owned UTF-16 `HSTRING`.
    //           `HSTRING` is the owned wide string, while its sibling `PCWSTR` only borrows one.
    // Why:      The conversion API takes a null-terminated wide string and only reads it during the call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sddl = utf16z(PIPE_SDDL);
    // ```
    let sddl = HSTRING::from(PIPE_SDDL);

    // What:     This `unsafe` block calls the Win32 security-descriptor converter.
    //           `.map_err(|e| format!("cannot build the pipe ACL: {e}"))` turns its Windows error into our `String`,
    //           and `?` returns that error early from `serve_one` on failure.
    //           `&mut security_descriptor` lends the pointer wrapper mutably so the call can fill it,
    //           `None` is the absent optional argument for a custom allocation size,
    //           and `PCWSTR(sddl.as_ptr())` borrows the wide SDDL buffer.
    // Why:      FFI is `unsafe`,
    //           and a descriptor that cannot be built leaves no safe pipe to create.
    // Gotcha:   The error conversion closure `|e|` borrows `e` for the format call only,
    //           and `?` uses `Result`'s early return so the temporary descriptor is not leaked after failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let securityDescriptor;
    // try { securityDescriptor = convertSddl(sddl); }
    // catch (e) { throw new Error(`cannot build the pipe ACL: ${e}`); }
    // ```
    // SAFETY: `sddl` outlives the call; `security_descriptor` receives a LocalAlloc'd descriptor
    // freed at the end of this function.
    unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            PCWSTR(sddl.as_ptr()),
            SDDL_REVISION_1,
            &mut security_descriptor,
            None,
        )
        .map_err(|e| format!("cannot build the pipe ACL: {e}"))?;
    }

    // What:     This struct literal builds the Win32 `SECURITY_ATTRIBUTES` descriptor for the pipe.
    //           `nLength: size_of::<SECURITY_ATTRIBUTES>() as u32` uses turbofish generics and checks the struct's byte size,
    //           casting it with `as u32` because Win32 stores the length in `u32`.
    //           `lpSecurityDescriptor: security_descriptor.0` reads the tuple field `0` holding the raw pointer.
    //           `bInheritHandle: false.into()` converts the Rust `bool` into the Win32 BOOL wrapper.
    // Why:      `CreateNamedPipeW` needs the byte length, the descriptor pointer and a non-inheritable flag,
    //           and the conversion `.into()` turns the bool into the binding's BOOL type without a manual integer literal.
    // Gotcha:   `size_of::<T>()` is a compile-time byte size in `usize`,
    //           while the `as u32` cast could truncate only for a struct larger than four gigabytes,
    //           which this fixed Win32 struct is not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attrs = { nLength: 24, lpSecurityDescriptor: pointer, bInheritHandle: 0 };
    // ```
    let attrs = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: security_descriptor.0,
        bInheritHandle: false.into(),
    };

    // Convert the shared pipe name into another owned UTF-16 string for the creation call.
    let name = HSTRING::from(PIPE_NAME);

    // What:     This `unsafe` block calls `CreateNamedPipeW` to create one pipe instance.
    //           `Some(&attrs)` passes the security attributes as an optional pointer,
    //           `&attrs` borrows the struct rather than moving it out of this stack frame.
    //           `PCWSTR(name.as_ptr())` borrows the wide pipe name.
    // Why:      Creating a named pipe is FFI,
    //           and the ACL-bearing attributes must stay alive for the call.
    // Gotcha:   `Some(&attrs)` is an `Option` containing a shared borrow,
    //           so the `attrs` local must not be moved or dropped before the call returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = createNamedPipe(name, PIPE_ACCESS_DUPLEX, byteFlags, 1, 65536, 65536, 0, attrs);
    // ```
    // SAFETY: `name` and `attrs` outlive the call.
    let handle = unsafe {
        CreateNamedPipeW(
            PCWSTR(name.as_ptr()),
            PIPE_ACCESS_DUPLEX,
            // Byte mode, so the client can be an ordinary std::fs::File. The
            // explicit length prefix in wfwc_core::ipc supplies the framing that
            // message mode would otherwise provide.
            PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
            1,
            64 * 1024,
            64 * 1024,
            0,
            Some(&attrs),
        )
    };

    // What:     This `unsafe` block frees the LocalAlloc'd security descriptor with `LocalFree`.
    //           `HLOCAL(security_descriptor.0)` wraps the raw pointer in the allocation-handle tuple struct,
    //           `Some(...)` wraps that handle as the present optional argument,
    //           and `let _ =` discards the function's `Result`.
    // Why:      The converter allocated native memory that `CreateNamedPipeW` has already copied,
    //           so it must be released here or each served client leaks descriptor memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // free(securityDescriptor);
    // ```
    // SAFETY: the descriptor came from a LocalAlloc inside the conversion.
    unsafe {
        let _ = windows::Win32::Foundation::LocalFree(Some(windows::Win32::Foundation::HLOCAL(
            security_descriptor.0,
        )));
    }

    // What:     `if handle == INVALID_HANDLE_VALUE` tests creation failure against Win32's invalid sentinel.
    // Why:      A failed `CreateNamedPipeW` returns the sentinel rather than a Rust error,
    //           so this check turns it into the function's error string before any use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (handle === INVALID_HANDLE_VALUE) throw new Error("CreateNamedPipeW failed");
    // ```
    if handle == INVALID_HANDLE_VALUE {
        // What:     `"CreateNamedPipeW failed".to_string()` converts the borrowed literal into an owned `String`.
        //           `Err(...)` is the failure variant of `Result`.
        //           `.to_string()` copies the bytes because the function's error channel owns a `String`,
        //           while the sibling `.to_owned()` would do the same conversion from a slice.
        // Why:      The caller logs a `String` after this stack frame returns,
        //           so a borrowed `&str` literal could not carry the message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error("CreateNamedPipeW failed");
        // ```
        return Err("CreateNamedPipeW failed".to_string());
    }

    // What:     This `const` declares the local Win32 status code for a client that connected before `ConnectNamedPipe` ran.
    //           `0x8007_0217u32 as i32` is the unsigned 32-bit hex literal with digit separators cast to signed `i32`,
    //           because `e.code().0` compares against that signed width.
    // Why:      `ERROR_PIPE_CONNECTED` means success rather than failure,
    //           and the named local keeps the magic status value explained beside its use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const HRESULT_PIPE_CONNECTED = 0x80070217 | 0;
    // ```
    // SAFETY: `handle` is a valid pipe instance. This blocks until a client
    // connects. ERROR_PIPE_CONNECTED means one connected between creation and
    // this call, which is success, not failure.
    // ERROR_PIPE_CONNECTED (535 = 0x217) as an HRESULT. Not a failure: it means a
    // client connected between CreateNamedPipeW and this call, so the pipe is
    // already in the state we were asking for.
    /// What:
    ///     `HRESULT_PIPE_CONNECTED` is the signed 32-bit Win32 status value for a pipe that is already connected.
    ///     Its siblings `i64`,
    ///     `u32` and `isize` are wider or unsigned,
    ///     while `i32` matches the signed code returned by `windows::core::Error`.
    /// Why:
    ///     `ConnectNamedPipe` returns this status when the client connected between creation and the wait,
    ///     and the wait must treat it as success rather than log it as an error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const HRESULT_PIPE_CONNECTED = 0x80070217 | 0;
    /// ```
    const HRESULT_PIPE_CONNECTED: i32 = 0x8007_0217u32 as i32;

    // What:     `ConnectNamedPipe(handle, None)` waits for a client inside an `unsafe` block.
    //           `None` says no overlapped I/O structure is supplied, so the call blocks.
    // Why:      The server accepts one synchronous client at a time,
    //           and a blocking wait lets this thread sleep until the CLI opens the pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let connected;
    // try { connected = connectNamedPipe(handle); } catch (e) { connected = e; }
    // ```
    let connected = unsafe { ConnectNamedPipe(handle, None) };
    // What:     This `if let` chains two patterns with `&&`.
    //           `Err(e)` matches the failure result, and `e.code().0 != HRESULT_PIPE_CONNECTED` filters out the one success status.
    // Why:      A client that connected just before this call yields `ERROR_PIPE_CONNECTED`,
    //           which is not a failure and must still proceed to `handle_client`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (connected instanceof Error && connected.code !== HRESULT_PIPE_CONNECTED) {
    //   console.debug(`ConnectNamedPipe: ${connected}`);
    // }
    // ```
    if let Err(e) = connected
        && e.code().0 != HRESULT_PIPE_CONNECTED
    {
        // Log the unexpected connect failure at debug level; serving continues so the client can still time out or disconnect.
        debug!("ConnectNamedPipe: {e}");
    }

    // What:     `handle_client(handle, wake)` serves the one connected client with the owned handle.
    // Why:      Its result is saved until the connection is flushed and closed below,
    //           so cleanup runs even when reading or writing the request failed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = handleClient(handle, wake);
    // ```
    let result = handle_client(handle, wake);

    // Disconnecting throws away whatever the client has not read yet, so wait until it has.
    // A client that already left makes this fail at once, which needs no action.
    // What:     `FlushFileBuffers(handle)` waits for the client to drain the written response before disconnect.
    //           `let _flushed = unsafe { ... }` stores and ignores the boolean result.
    // Why:      `DisconnectNamedPipe` drops unread bytes,
    //           so flushing first gives the CLI its complete response before the pipe closes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { fs.fsyncSync(handle); } catch { /* client already left */ }
    // ```
    // SAFETY: flushes the handle we own.
    let _flushed = unsafe { windows::Win32::Storage::FileSystem::FlushFileBuffers(handle) };

    // What:     This `unsafe` block calls `DisconnectNamedPipe(handle)` then `CloseHandle(handle)`.
    //           Both results are discarded with `let _ =` because cleanup cannot fail meaningfully here.
    // Why:      The one pipe instance must be disconnected and closed after serving a client,
    //           so the next `CreateNamedPipeW` call does not collide with this instance.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { disconnectNamedPipe(handle); } finally { closeHandle(handle); }
    // ```
    // SAFETY: disconnecting and closing a handle we own; no client I/O is in
    // flight because handle_client has returned.
    unsafe {
        let _ = DisconnectNamedPipe(handle);
        let _ = CloseHandle(handle);
    }

    // Return the client-handling result after cleanup has run.
    return result;
}

/// What:
///     `handle_client` reads one framed request from the pipe,
///     dispatches it and writes one framed response.
///     It takes `handle: HANDLE` by value and `wake: &Sender<Wake>`,
///     a borrowed sender for the dispatcher.
///     It returns `Result<(), String>`,
///     using the owned `String` error like `serve_one`.
/// Why:
///     One client connection carries exactly one request and one response,
///     and wrapping the raw handle in a temporary `File` lets the shared frame helpers read and write it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleClient(handle: number, wake: Sender<Wake>): void {
///   // read frame, dispatch, write frame.
/// }
/// ```
fn handle_client(
    handle: HANDLE,
    wake: &Sender<Wake>,
) -> Result<(), String> {
    // What:     `File::from_raw_handle(handle.0 as *mut _)` wraps the raw Win32 handle in a `std::fs::File`.
    //           `handle.0` extracts the raw pointer field,
    //           and `as *mut _` casts it to the opaque pointer type `from_raw_handle` expects without naming that type.
    // Why:      The shared `read_frame` and `write_frame` take ordinary `std::io` readers and writers,
    //           so the pipe handle must be wrapped once.
    // Gotcha:   `from_raw_handle` takes ownership and would close the handle when the `File` drops,
    //           so later `std::mem::forget(file)` prevents a double close after `serve_one` closes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = new FileHandle(handle);
    // ```
    // SAFETY: takes ownership of the handle for the duration of this call. The
    // File is forgotten below so the explicit CloseHandle in serve_one is not a
    // double free.
    let file = unsafe { std::fs::File::from_raw_handle(handle.0 as *mut _) };

    // What:     `BufReader::new(&file)` wraps a shared borrow of the file in a buffered reader.
    //           `let mut reader` makes the binding mutable because reading advances its buffer.
    //           `&file` lends the file read-only; its sibling `&mut file` would be exclusive.
    // Why:      `read_frame` needs a `Read` value by mutable reference,
    //           and buffering keeps the small protocol reads from issuing many syscalls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = bufferedReader(file);
    // ```
    let mut reader = BufReader::new(&file);
    // What:     `match read_frame(&mut reader)` matches the `Result<Request, error>` from reading one frame.
    //           `&mut reader` lends the reader mutably for the read,
    //           `Ok(r) => r` extracts the request, and the `Err(e)` arm handles an unreadable connection.
    // Why:      A client that connects and disconnects without sending is normal,
    //           so read errors are logged and treated as a clean no-op rather than a server error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let request;
    // try { request = readFrame(reader); }
    // catch (e) { console.debug("no readable request:", e); return; }
    // ```
    let request: Request = match read_frame(&mut reader) {
        // The complete request frame was decoded into the shared `Request` enum.
        Ok(r) => r,
        // The client sent nothing or disconnected mid-frame.
        Err(e) => {
            // A client that connects and disconnects without sending is normal —
            // that is exactly what a liveness probe looks like when it gives up.
            // Log the unreadable request at debug level.
            debug!("no readable request: {e}");
            // What:     `std::mem::forget(file)` consumes the `File` without running its destructor.
            // Why:      The `File` borrowed ownership of the Win32 handle;
            //           forgetting it leaves `serve_one`'s explicit `CloseHandle` as the only close, avoiding a double free.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // Do not close the handle here; the caller closes it once.
            // ```
            std::mem::forget(file);
            // What:     `Ok(())` returns the success variant after a harmless empty connection.
            // Why:      A probe that gives up is not an error for the server loop.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return;
            // ```
            return Ok(());
        }
    };

    // Compute the response on this thread; only requests that need the firewall send a wake-up.
    let response = dispatch(request, wake);

    // What:     `BufWriter::new(&file)` wraps the same file in a mutable buffered writer for the response.
    // Why:      `write_frame` writes the length prefix and payload through a `Write` value,
    //           and buffering batches them before the buffer is dropped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const writer = bufferedWriter(file);
    // ```
    let mut writer = BufWriter::new(&file);
    // What:     `write_frame(&mut writer, &response)` writes the response through a mutable writer borrow and a shared response borrow.
    // Why:      `&mut writer` is needed because writing advances the buffer,
    //           and `&response` is read-only because the frame encoder does not need ownership.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { writeFrame(writer, response); } catch (e) { console.warn("cannot write the response:", e); }
    // ```
    if let Err(e) = write_frame(&mut writer, &response) {
        // A failed response write is logged as a warning; the connection still tears down cleanly.
        warn!("cannot write the response: {e}");
    }
    // What:     `drop(writer)` explicitly ends the mutable borrow of the file before the handle is forgotten.
    // Why:      Rust's borrow checker needs the writer gone before `file` is moved into `mem::forget`,
    //           and dropping flushes the buffered response bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writer.end();
    // ```
    drop(writer);

    // The handle is closed by serve_one, not by dropping this File.
    // What:     This second `std::mem::forget(file)` hands the handle back to `serve_one`'s explicit close.
    // Why:      Dropping the `File` would close the Win32 handle,
    //           and `serve_one` still needs it for `FlushFileBuffers`, `DisconnectNamedPipe` and `CloseHandle`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Leave closing to the caller.
    // ```
    std::mem::forget(file);
    // Return success for the completed exchange.
    return Ok(());
}

/// What:
///     `dispatch` turns one decoded `Request` into one `Response` without doing firewall work on the pipe thread.
///     It takes `request: Request` by value and `wake: &Sender<Wake>` as a borrowed wake channel.
///     It returns `Response`,
///     the shared protocol enum.
/// Why:
///     Each request arm answers from cached atomics or sends a wake-up,
///     so the pipe thread never blocks on COM or the reconcile lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dispatch(request: Request, wake: Sender<Wake>): Response {
///   // switch on the request kind.
/// }
/// ```
fn dispatch(
    request: Request,
    wake: &Sender<Wake>,
) -> Response {
    // What:     `match request` pattern-matches the request enum's variant and builds the corresponding response.
    // Why:      The protocol has a fixed set of request kinds,
    //           and an exhaustive match makes a new variant fail to compile until it is answered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (request.kind) { ... }
    // ```
    match request {
        // What:     `Request::Ping` answers with `Response::Pong` carrying the crate version as an owned `String`.
        //           `env!("CARGO_PKG_VERSION")` is a compile-time string literal macro,
        //           and `.to_string()` converts that borrowed `&str` into the owned `String` the response enum stores.
        // Why:      The CLI uses ping to check that the service is alive and which version answered,
        //           and an owned response string outlives this stack frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case Request.Ping: return { kind: Response.Pong, version: PACKAGE_VERSION };
        // ```
        Request::Ping => {
            return Response::Pong {
                version: env!("CARGO_PKG_VERSION").to_string(),
            };
        }

        // The sync request asks the runtime thread to sweep again and replies immediately.
        Request::Sync => {
            // The firewall belongs to the runtime thread, which owns the COM
            // apartment, so this thread only asks. The reply reports that the
            // sweep was requested rather than its outcome — the sweep is
            // asynchronous, and blocking a pipe thread on it would mean holding
            // the single pipe instance for the duration.
            // What:     `wake.send(Wake::FilesChanged)` sends the wake-up enum value and returns a `Result`.
            //           `.is_err()` turns that result into a boolean saying the receiver is gone.
            // Why:      The single pipe instance must not wait for a sweep to finish,
            //           so dispatch just signals the runtime thread and answers at once.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!wake.tryPost({ kind: "filesChanged" })) { return { kind: "Error", message: "the service is shutting down" }; }
            // ```
            if wake.send(Wake::FilesChanged).is_err() {
                // What:     `Response::Error { message: "the service is shutting down".to_string() }` builds the error response.
                //           `.to_string()` copies the literal into the owned string the response enum needs.
                // Why:      A closed channel means the runtime loop has stopped,
                //           so telling the CLI the service is shutting down is more accurate than pretending the sync happened.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { kind: "Error", message: "the service is shutting down" };
                // ```
                return Response::Error {
                    message: "the service is shutting down".to_string(),
                };
            }
            // What:     `Response::Synced { added: 0, removed: 0, discovered: ... }` reports the requested sweep.
            //           `LAST_RULE_COUNT.load(Ordering::Relaxed)` reads the shared count atomically.
            // Why:      Sync is asynchronous, so the response cannot report new counts;
            //           it confirms the request and returns the last published discovered count.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: "Synced", added: 0, removed: 0, discovered: Atomics.load(lastRuleCount, 0) };
            // ```
            return Response::Synced {
                added: 0,
                removed: 0,
                discovered: LAST_RULE_COUNT.load(Ordering::Relaxed),
            };
        }

        // What:     `Request::Status` answers the cached watch count, rule count and sweep age.
        //           The atomic `.load(Ordering::Relaxed)` calls read the shared counters,
        //           and `last_sweep_age()` turns the timestamp into an optional age.
        // Why:      Status must never touch COM,
        //           so it reports the numbers the runtime published on its last sweep.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return {
        //   kind: "Status",
        //   watches: Atomics.load(lastWatchCount, 0),
        //   rules: Atomics.load(lastRuleCount, 0),
        //   lastSweepSecsAgo: lastSweepAge(),
        // };
        // ```
        Request::Status => {
            return Response::Status {
                watches: LAST_WATCH_COUNT.load(Ordering::Relaxed),
                rules: LAST_RULE_COUNT.load(Ordering::Relaxed),
                last_sweep_secs_ago: last_sweep_age(),
            };
        }
    }
}

/// What:
///     `last_sweep_age` converts the stored last-sweep Unix timestamp into seconds ago.
///     It returns `Option<u64>`:
///     `Some(seconds)` when a sweep has happened,
///     and `None` before the first one.
///     `Option` is used instead of a sentinel number because "never" is not a duration.
///     `u64` is used for the seconds instead of `u32` or `usize` because it is the type `SystemTime::as_secs` returns.
/// Why:
///     The Status response carries an optional age,
///     and the CLI can print "not yet" instead of a huge bogus difference from timestamp zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lastSweepAge(): number | undefined {
///   // read timestamp, return seconds since it, or undefined before the first sweep.
/// }
/// ```
fn last_sweep_age() -> Option<u64> {
    // Read the atomic timestamp and widen it to the u64 the duration arithmetic below uses.
    let then = LAST_SWEEP_UNIX.load(Ordering::Relaxed) as u64;
    // Zero means the runtime has not published a sweep yet.
    if then == 0 {
        // What:     `None` is the absent variant of `Option`, returned here for "no sweep yet".
        // Why:      A zero timestamp is not a real time in 1970,
        //           so it must not be reported as decades of age.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What:     `SystemTime::now().duration_since(UNIX_EPOCH)` computes the elapsed time since 1970 as a `Result`.
    //           `.ok()` turns that `Result` into an `Option` by discarding a clock-before-epoch error,
    //           and `?` returns `None` from this function when that option is empty.
    //           `.as_secs()` converts the `Duration` to whole `u64` seconds.
    // Why:      The wall clock is the only source for the current Unix time,
    //           and a clock set before 1970 must degrade to "unknown" rather than panic.
    // Gotcha:   `.ok()` drops the `SystemTimeError`,
    //           because the caller only has an optional age to report anyway.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = Math.floor(Date.now() / 1000);
    // ```
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs();
    // What:     `Some(now.saturating_sub(then))` wraps the non-negative difference in `Option`'s present variant.
    //           `.saturating_sub(then)` subtracts and clamps to zero if the clock moved backwards.
    // Why:      A backwards wall-clock jump must report age zero rather than underflow,
    //           and `Some` says a sweep timestamp exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.max(0, now - then);
    // ```
    return Some(now.saturating_sub(then));
}
