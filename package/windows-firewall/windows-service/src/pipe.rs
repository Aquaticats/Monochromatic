//! The named-pipe server.
//!
//! Runs on its own thread and does not touch COM.
//! A request that needs the
//! firewall is turned into a `Wake` for the runtime thread,
//! which owns the
//! apartment — see the threading note in `runtime.rs`.

use std::io::{
    BufReader,
    BufWriter,
};
use std::os::windows::io::FromRawHandle;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
use std::sync::mpsc::Sender;

use tracing::{
    debug,
    error,
    warn,
};
use wfwc_core::ipc::{
    PIPE_NAME,
    Request,
    Response,
    read_frame,
    write_frame,
};
use windows::Win32::Foundation::{
    CloseHandle,
    HANDLE,
    INVALID_HANDLE_VALUE,
};
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW,
    SDDL_REVISION_1,
};
use windows::Win32::Security::{
    PSECURITY_DESCRIPTOR,
    SECURITY_ATTRIBUTES,
};
use windows::Win32::Storage::FileSystem::PIPE_ACCESS_DUPLEX;
use windows::Win32::System::Pipes::{
    ConnectNamedPipe,
    CreateNamedPipeW,
    DisconnectNamedPipe,
    PIPE_READMODE_BYTE,
    PIPE_TYPE_BYTE,
    PIPE_WAIT,
};
use windows::core::{
    HSTRING,
    PCWSTR,
};

use crate::runtime::Wake;

/// The pipe's DACL.
///
/// * `D:P` — inheritance blocked,
///   so nothing from a default descriptor leaks in.
/// * `(A;;GA;;;SY)` — LocalSystem,
///   all access.
///   The service itself.
/// * `(A;;GA;;;BA)` — Builtin Administrators,
///   all access.
///   The elevated CLI.
///
/// Nothing else is listed,
/// so an unprivileged process cannot open the pipe at
/// all.
/// That is the authorisation check in its entirety:
/// there is no token
/// inspection on the server side because there is no unprivileged caller to
/// inspect.
/// An unprivileged process that could ask a LocalSystem service to
/// write firewall rules would be a privilege-escalation path.
const PIPE_SDDL: &str = "D:P(A;;GA;;;SY)(A;;GA;;;BA)";

/// Rules and watches last reported,
/// so `Status` can answer without touching COM
/// from this thread.
pub static LAST_SWEEP_UNIX: AtomicUsize = AtomicUsize::new(0);
pub static LAST_WATCH_COUNT: AtomicUsize = AtomicUsize::new(0);
pub static LAST_RULE_COUNT: AtomicUsize = AtomicUsize::new(0);

/// Start the pipe server.
/// Returns immediately;
/// the server runs until the process
/// exits.
pub fn spawn(wake: Sender<Wake>) {
    std::thread::spawn(move || {
        loop {
            match serve_one(&wake) {
                Ok(()) => {}
                Err(e) => {
                    error!("pipe server error: {e}");
                    // Back off so a persistent failure (a name collision, a
                    // security descriptor the OS rejects) does not spin a core.
                    std::thread::sleep(std::time::Duration::from_secs(5));
                }
            }
        }
    });
}

/// Create an instance,
/// wait for one client,
/// serve it,
/// tear it down.
///
/// One instance at a time is deliberate.
/// Requests are cheap and rare — a human
/// running a command,
/// not a service bus — and a single instance means no
/// concurrency to reason about on top of the reconcile lock.
fn serve_one(wake: &Sender<Wake>) -> Result<(), String> {
    let mut security_descriptor = PSECURITY_DESCRIPTOR::default();
    let sddl = HSTRING::from(PIPE_SDDL);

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

    let attrs = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: security_descriptor.0,
        bInheritHandle: false.into(),
    };

    let name = HSTRING::from(PIPE_NAME);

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

    // SAFETY: the descriptor came from a LocalAlloc inside the conversion.
    unsafe {
        let _ = windows::Win32::Foundation::LocalFree(Some(windows::Win32::Foundation::HLOCAL(
            security_descriptor.0,
        )));
    }

    if handle == INVALID_HANDLE_VALUE {
        return Err("CreateNamedPipeW failed".to_string());
    }

    // SAFETY: `handle` is a valid pipe instance. This blocks until a client
    // connects. ERROR_PIPE_CONNECTED means one connected between creation and
    // this call, which is success, not failure.
    // ERROR_PIPE_CONNECTED (535 = 0x217) as an HRESULT. Not a failure: it means a
    // client connected between CreateNamedPipeW and this call, so the pipe is
    // already in the state we were asking for.
    const HRESULT_PIPE_CONNECTED: i32 = 0x8007_0217u32 as i32;

    let connected = unsafe { ConnectNamedPipe(handle, None) };
    if let Err(e) = connected
        && e.code().0 != HRESULT_PIPE_CONNECTED
    {
        debug!("ConnectNamedPipe: {e}");
    }

    let result = handle_client(handle, wake);

    // Disconnecting throws away whatever the client has not read yet, so wait until it has.
    // A client that already left makes this fail at once, which needs no action.
    // SAFETY: flushes the handle we own.
    let _flushed = unsafe { windows::Win32::Storage::FileSystem::FlushFileBuffers(handle) };

    // SAFETY: disconnecting and closing a handle we own; no client I/O is in
    // flight because handle_client has returned.
    unsafe {
        let _ = DisconnectNamedPipe(handle);
        let _ = CloseHandle(handle);
    }

    return result;
}

fn handle_client(
    handle: HANDLE,
    wake: &Sender<Wake>,
) -> Result<(), String> {
    // SAFETY: takes ownership of the handle for the duration of this call. The
    // File is forgotten below so the explicit CloseHandle in serve_one is not a
    // double free.
    let file = unsafe { std::fs::File::from_raw_handle(handle.0 as *mut _) };

    let mut reader = BufReader::new(&file);
    let request: Request = match read_frame(&mut reader) {
        Ok(r) => r,
        Err(e) => {
            // A client that connects and disconnects without sending is normal —
            // that is exactly what a liveness probe looks like when it gives up.
            debug!("no readable request: {e}");
            std::mem::forget(file);
            return Ok(());
        }
    };

    let response = dispatch(request, wake);

    let mut writer = BufWriter::new(&file);
    if let Err(e) = write_frame(&mut writer, &response) {
        warn!("cannot write the response: {e}");
    }
    drop(writer);

    // The handle is closed by serve_one, not by dropping this File.
    std::mem::forget(file);
    return Ok(());
}

fn dispatch(
    request: Request,
    wake: &Sender<Wake>,
) -> Response {
    match request {
        Request::Ping => {
            return Response::Pong {
                version: env!("CARGO_PKG_VERSION").to_string(),
            };
        }

        Request::Sync => {
            // The firewall belongs to the runtime thread, which owns the COM
            // apartment, so this thread only asks. The reply reports that the
            // sweep was requested rather than its outcome — the sweep is
            // asynchronous, and blocking a pipe thread on it would mean holding
            // the single pipe instance for the duration.
            if wake.send(Wake::FilesChanged).is_err() {
                return Response::Error {
                    message: "the service is shutting down".to_string(),
                };
            }
            return Response::Synced {
                added: 0,
                removed: 0,
                discovered: LAST_RULE_COUNT.load(Ordering::Relaxed),
            };
        }

        Request::Status => {
            return Response::Status {
                watches: LAST_WATCH_COUNT.load(Ordering::Relaxed),
                rules: LAST_RULE_COUNT.load(Ordering::Relaxed),
                last_sweep_secs_ago: last_sweep_age(),
            };
        }
    }
}

fn last_sweep_age() -> Option<u64> {
    let then = LAST_SWEEP_UNIX.load(Ordering::Relaxed) as u64;
    if then == 0 {
        return None;
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs();
    return Some(now.saturating_sub(then));
}
