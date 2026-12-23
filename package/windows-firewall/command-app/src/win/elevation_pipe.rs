//! What:
//!     One private local named pipe between the console and its raised copy:
//!     a random name made before the permission window,
//!     a first instance that refuses remote clients and other accounts,
//!     and both ends checking the other process id.
//! Why:
//!     No confirmed action or result sits in a folder another program of the same person can write,
//!     and neither side acts on messages from any other process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function randomPipeName(): Result<string, string>
//! export function createServerPipe(name: string): Result<HANDLE, string>
//! export function openClientPipe(name: string, parentPid: number): Result<PipeStream, string>
//! export async function acceptClient(server: HANDLE, process: HANDLE): Promise<Result<PipeStream, string>>
//! ```

/// What:
///     `crate::win::elevation_pipe_io::{ PipeStream, connect_overlapped }` wrap the pipe and wait for its client.
/// Why:
///     Both ends use the same overlapped stream and connection wait.
use crate::win::elevation_pipe_io::{
    PipeStream,
    connect_overlapped,
};

/// What:
///     `windows::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE, HLOCAL, LocalFree}`
///     own handles and free the security descriptor.
/// Why:
///     Pipe creation and failed checks release every native value once.
use windows::Win32::Foundation::{
    CloseHandle,
    HANDLE,
    HLOCAL,
    INVALID_HANDLE_VALUE,
    LocalFree,
};

/// What:
///     `windows::Win32::Security::Authorization::{ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1}`
///     build the pipe permission descriptor from one SDDL text.
/// Why:
///     Only the system account and administrators may connect as the raised side.
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW,
    SDDL_REVISION_1,
};

/// What:
///     `windows::Win32::Security::Cryptography::{BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom}`
///     fill the pipe name with system random bytes.
/// Why:
///     Another process cannot guess the pipe name before the console creates it.
use windows::Win32::Security::Cryptography::{
    BCRYPT_USE_SYSTEM_PREFERRED_RNG,
    BCryptGenRandom,
};

/// What:
///     `windows::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES}` hold the pipe descriptor.
/// Why:
///     CreateNamedPipeW takes the DACL through security attributes.
use windows::Win32::Security::{
    PSECURITY_DESCRIPTOR,
    SECURITY_ATTRIBUTES,
};

/// What:
///     `windows::Win32::Storage::FileSystem::{CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, FILE_READ_DATA, FILE_SHARE_NONE, FILE_WRITE_DATA, OPEN_EXISTING, PIPE_ACCESS_DUPLEX, READ_CONTROL, SECURITY_IDENTIFICATION, SECURITY_SQOS_PRESENT, SYNCHRONIZE}`
///     create or open the pipe with the right sharing and client security.
/// Why:
///     The pipe is first instance,
///     local only,
///     and the client lets the server identify it but never act as it.
use windows::Win32::Storage::FileSystem::{
    CreateFileW,
    FILE_FLAG_FIRST_PIPE_INSTANCE,
    FILE_FLAG_OVERLAPPED,
    FILE_READ_DATA,
    FILE_SHARE_NONE,
    FILE_WRITE_DATA,
    OPEN_EXISTING,
    PIPE_ACCESS_DUPLEX,
    READ_CONTROL,
    SECURITY_IDENTIFICATION,
    SECURITY_SQOS_PRESENT,
    SYNCHRONIZE,
};

/// What:
///     `windows::Win32::System::Pipes::{CreateNamedPipeW, GetNamedPipeClientProcessId, GetNamedPipeServerProcessId, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_WAIT}`
///     create the first instance and read both process ids.
/// Why:
///     The server rejects any client that is not the process ShellExecuteExW returned,
///     and the client rejects any server that is not its parent.
use windows::Win32::System::Pipes::{
    CreateNamedPipeW,
    GetNamedPipeClientProcessId,
    GetNamedPipeServerProcessId,
    PIPE_READMODE_BYTE,
    PIPE_REJECT_REMOTE_CLIENTS,
    PIPE_TYPE_BYTE,
    PIPE_WAIT,
};

/// What:
///     `windows::Win32::System::Threading::{CreateEventW, GetProcessId, WaitForSingleObject, INFINITE}`
///     create the connect event and read the launched process id.
/// Why:
///     Connect waits on the event and the process handle and compares the client id.
use windows::Win32::System::Threading::{
    CreateEventW,
    GetProcessId,
    INFINITE,
    WaitForSingleObject,
};

/// What:
///     `windows::core::{HSTRING, PCWSTR}` own and lend UTF-16 names and SDDL text.
/// Why:
///     The Windows calls take wide strings.
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `PIPE_NAME_PREFIX` starts every console-to-raised pipe name.
/// Why:
///     The random suffix keeps other processes from finding the pipe.
const PIPE_NAME_PREFIX: &str = r"\\.\pipe\wfwc-elevate-";
/// What:
///     `RANDOM_NAME_BYTES` is the number of system random bytes in the pipe name.
/// Why:
///     Sixteen bytes make guessing the name impractical.
const RANDOM_NAME_BYTES: usize = 16;
/// What:
///     `CONTROL_PIPE_SDDL` grants only the system account and administrators full access.
/// Why:
///     The raised side may run as another administrator account when a person types a password.
const CONTROL_PIPE_SDDL: &str = "D:P(A;;GA;;;SY)(A;;GA;;;BA)";
/// What:
///     `PIPE_BUFFER_BYTES` is the kernel buffer size for one pipe direction.
/// Why:
///     One confirmed action or result fits without stalling the writer.
const PIPE_BUFFER_BYTES: u32 = 64 * 1024;
/// What:
///     `PIPE_CLIENT_ACCESS` is read and write access plus the synchronise right.
/// Why:
///     One connected handle carries both directions of the conversation.
const PIPE_CLIENT_ACCESS: u32 =
    FILE_READ_DATA.0 | FILE_WRITE_DATA.0 | READ_CONTROL.0 | SYNCHRONIZE.0;

/// What:
///     `random_pipe_name` makes one random local pipe name before the permission window.
/// Why:
///     Another program cannot open or squat the pipe before the console creates it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function randomPipeName(): Result<string, string>
/// ```
pub fn random_pipe_name() -> Result<String, String> {
    let mut bytes: [u8; RANDOM_NAME_BYTES] = [0u8; RANDOM_NAME_BYTES];
    // SAFETY: the buffer is writable for its length and the system generator needs no handle.
    let status =
        unsafe { BCryptGenRandom(None, bytes.as_mut_slice(), BCRYPT_USE_SYSTEM_PREFERRED_RNG) };
    if status.is_err() {
        return Err(format!("cannot make a random pipe name: {status:?}"));
    }
    let mut text: String = String::from(PIPE_NAME_PREFIX);
    for byte in bytes {
        text.push_str(format!("{byte:02x}").as_str());
    }
    return Ok(text);
}

/// What:
///     `create_server_pipe` makes the first instance of the console's pipe with its protected permissions.
/// Why:
///     No other process can create a second instance of the same name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createServerPipe(name: string): Result<HANDLE, string>
/// ```
pub fn create_server_pipe(name: &str) -> Result<HANDLE, String> {
    let mut descriptor: PSECURITY_DESCRIPTOR = PSECURITY_DESCRIPTOR::default();
    let wide_sddl: HSTRING = HSTRING::from(CONTROL_PIPE_SDDL);
    // SAFETY: the SDDL text outlives the call and the descriptor is freed below.
    let converted = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            PCWSTR(wide_sddl.as_ptr()),
            SDDL_REVISION_1,
            &mut descriptor,
            None,
        )
    };
    if let Err(error) = converted {
        return Err(format!("cannot build the pipe permission list: {error}"));
    }
    let attrs: SECURITY_ATTRIBUTES = SECURITY_ATTRIBUTES {
        nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: descriptor.0,
        bInheritHandle: windows::core::BOOL(0),
    };
    let wide_name: HSTRING = HSTRING::from(name);
    let open_mode = PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED | FILE_FLAG_FIRST_PIPE_INSTANCE;
    let pipe_mode = PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS;
    // SAFETY: the name, attributes and descriptor all outlive the creation call.
    let handle: HANDLE = unsafe {
        CreateNamedPipeW(
            PCWSTR(wide_name.as_ptr()),
            open_mode,
            pipe_mode,
            1,
            PIPE_BUFFER_BYTES,
            PIPE_BUFFER_BYTES,
            0,
            Some(&raw const attrs),
        )
    };
    // SAFETY: the descriptor came from the conversion call and is freed once.
    unsafe {
        let _ = LocalFree(Some(HLOCAL(descriptor.0)));
    }
    if handle == INVALID_HANDLE_VALUE || handle.is_invalid() {
        return Err("cannot create the console pipe".to_string());
    }
    return Ok(handle);
}

/// What:
///     `accept_client` waits for the raised copy to connect and checks its process id.
/// Why:
///     A same-user program connecting first is refused and the pipe is closed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function acceptClient(server: HANDLE, process: HANDLE): Promise<Result<PipeStream, string>>
/// ```
pub fn accept_client(
    server: HANDLE,
    process: HANDLE,
) -> Result<PipeStream, String> {
    // SAFETY: creates one auto-reset event for the connect wait and closes it below.
    let event: HANDLE = match unsafe { CreateEventW(None, false, false, None) } {
        Ok(value) => value,
        Err(error) => {
            // SAFETY: the server handle is owned here and closed once on this error path.
            let _ = unsafe { CloseHandle(server) };
            return Err(format!("cannot create the pipe wait event: {error}"));
        }
    };
    let connected: Result<(), String> = connect_overlapped(server, event, process);
    // SAFETY: the connect event is owned here and closed once.
    let _ = unsafe { CloseHandle(event) };
    if let Err(message) = connected {
        // SAFETY: the server handle is owned here and closed once on this error path.
        let _ = unsafe { CloseHandle(server) };
        return Err(message);
    }
    let expected: u32 = unsafe { GetProcessId(process) };
    let mut client: u32 = 0;
    // SAFETY: the pipe is connected and the out value receives its client process id.
    let read = unsafe { GetNamedPipeClientProcessId(server, &raw mut client) };
    if read.is_err() || client == 0 || client != expected {
        // SAFETY: the server handle is owned here and closed once on this error path.
        let _ = unsafe { CloseHandle(server) };
        return Err("the pipe client is not the raised part".to_string());
    }
    return PipeStream::new(server);
}

/// What:
///     `open_client_pipe` connects the raised copy with identification-only security
///     and checks its server is the console process that started it.
/// Why:
///     The raised copy sends its answer only to its own parent,
///     and the server can never act as the raised administrator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openClientPipe(name: string, parentPid: number): Result<PipeStream, string>
/// ```
pub fn open_client_pipe(
    name: &str,
    parent_pid: u32,
) -> Result<PipeStream, String> {
    let wide_name: HSTRING = HSTRING::from(name);
    // SAFETY: the wide name outlives the call and the returned handle is owned below.
    let opened = unsafe {
        CreateFileW(
            PCWSTR(wide_name.as_ptr()),
            PIPE_CLIENT_ACCESS,
            FILE_SHARE_NONE,
            None,
            OPEN_EXISTING,
            FILE_FLAG_OVERLAPPED | SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION,
            None,
        )
    };
    let handle: HANDLE = match opened {
        Ok(value) => value,
        Err(error) => {
            return Err(format!("cannot connect to the console pipe: {error}"));
        }
    };
    let mut server: u32 = 0;
    // SAFETY: the pipe is connected and the out value receives its server process id.
    let read = unsafe { GetNamedPipeServerProcessId(handle, &raw mut server) };
    if read.is_err() || server != parent_pid {
        // SAFETY: the pipe handle is owned here and closed once on this error path.
        let _ = unsafe { CloseHandle(handle) };
        return Err("the pipe server is not the process that started wfwc".to_string());
    }
    return PipeStream::new(handle);
}

/// What:
///     `wait_for_process_exit` waits until the raised process ends.
/// Why:
///     Closing the pipe after the raised part exits avoids cutting off its last answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForProcessExit(process: HANDLE): void
/// ```
pub fn wait_for_process_exit(process: HANDLE) {
    if process.is_invalid() {
        return;
    }
    // SAFETY: the process handle came from ShellExecuteEx and is waited on once.
    let _ = unsafe { WaitForSingleObject(process, INFINITE) };
}
