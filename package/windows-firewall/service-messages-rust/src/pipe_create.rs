//! What:
//!     Creating one local byte-mode overlapped named pipe with an SDDL permission list.
//! Why:
//!     The service pipes and the console's private raised pipe share one creation path.

/// What:
///     `windows::Win32::Foundation::{ HANDLE, HLOCAL, INVALID_HANDLE_VALUE, LocalFree }` own and free native values.
/// Why:
///     Pipe creation releases the descriptor and refuses an invalid handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle and memory helpers.
/// ```
use windows::Win32::Foundation::{
    HANDLE,
    HLOCAL,
    INVALID_HANDLE_VALUE,
    LocalFree,
};
/// What:
///     `windows::Win32::Security::Authorization::{ ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1 }`
///     build the pipe permission list from SDDL text.
/// Why:
///     Each pipe gets one explicit permission list at creation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 SDDL conversion.
/// ```
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW,
    SDDL_REVISION_1,
};
/// What:
///     `windows::Win32::Security::{ PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES }` hold the pipe descriptor.
/// Why:
///     CreateNamedPipeW takes the DACL through security attributes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 security descriptor wrapper.
/// ```
use windows::Win32::Security::{
    PSECURITY_DESCRIPTOR,
    SECURITY_ATTRIBUTES,
};
/// What:
///     `windows::Win32::Storage::FileSystem::{ FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, PIPE_ACCESS_DUPLEX }`
///     choose the overlapped duplex pipe mode.
/// Why:
///     The same pipe mode serves every wfwc pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 pipe creation flags.
/// ```
use windows::Win32::Storage::FileSystem::{
    FILE_FLAG_FIRST_PIPE_INSTANCE,
    FILE_FLAG_OVERLAPPED,
    PIPE_ACCESS_DUPLEX,
};
/// What:
///     `windows::Win32::System::Pipes::{ CreateNamedPipeW, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_WAIT }`
///     create the local byte-mode pipe.
/// Why:
///     Every pipe rejects remote clients and uses byte mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 named-pipe calls and flags.
/// ```
use windows::Win32::System::Pipes::{
    CreateNamedPipeW,
    PIPE_READMODE_BYTE,
    PIPE_REJECT_REMOTE_CLIENTS,
    PIPE_TYPE_BYTE,
    PIPE_WAIT,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR }` are the `windows` crate's UTF-16 string types:
///     `HSTRING` owns the UTF-16 buffer,
///     while `PCWSTR` is a borrowed pointer to UTF-16 code units
///     that a Win32 call reads only during that call.
/// Why:
///     `create_local_pipe` passes both the SDDL permission text and the pipe name as wide strings
///     to `ConvertStringSecurityDescriptorToSecurityDescriptorW` and `CreateNamedPipeW`,
///     each borrowed from an `HSTRING` that outlives its call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A native addon converts a JS string with Buffer.from(text, 'utf16le').
/// const wide = new Uint16Array(Array.from(text, (c) => c.charCodeAt(0)));
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `PIPE_BUFFER_BYTES` is the kernel buffer size for one pipe direction.
/// Why:
///     One confirmed action or a full reply fits without stalling the writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PIPE_BUFFER_BYTES = 64 * 1024;
/// ```
pub const PIPE_BUFFER_BYTES: u32 = 64 * 1024;

/// What:
///     `create_local_pipe` creates one local byte-mode overlapped pipe instance with an SDDL DACL.
/// Why:
///     The service pipes and the console's private raised pipe share one creation path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createLocalPipe(pipeName: string, sddl: string, firstInstance: boolean, maxInstances: number): HANDLE
/// ```
pub fn create_local_pipe(
    pipe_name: &str,
    sddl: &str,
    first_instance: bool,
    max_instances: u32,
) -> Result<HANDLE, String> {
    // What: `descriptor` is a security descriptor the SDDL conversion fills;
    // `HSTRING::from(sddl)` allocates the permission text as UTF-16.
    // Why: `ConvertStringSecurityDescriptorToSecurityDescriptorW` reads UTF-16 and writes the descriptor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let descriptor = null;
    // const wideSddl = toUtf16(sddl);
    // ```
    let mut descriptor: PSECURITY_DESCRIPTOR = PSECURITY_DESCRIPTOR::default();
    let wide_sddl: HSTRING = HSTRING::from(sddl);
    // What: `ConvertStringSecurityDescriptorToSecurityDescriptorW(...)` turns the SDDL text
    // into a security descriptor;
    // `PCWSTR(wide_sddl.as_ptr())` borrows the UTF-16 pointer,
    // `SDDL_REVISION_1` selects the SDDL version and `&mut descriptor` lends the output slot.
    // Why: Each pipe gets one explicit permission list at creation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const converted = convertStringSecurityDescriptorToSecurityDescriptorW(wideSddlPtr, SDDL_REVISION_1, descriptor, null);
    // ```
    // SAFETY: the SDDL string outlives the call and the descriptor is freed below.
    let converted = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            PCWSTR(wide_sddl.as_ptr()),
            SDDL_REVISION_1,
            &mut descriptor,
            None,
        )
    };
    // What: `if let Err(error) = converted` runs the block only when the SDDL text is refused.
    // Why: A bad permission list must fail before a pipe is created.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (converted instanceof Error) { ... }
    // ```
    if let Err(error) = converted {
        // What: `format!("...{error}")` builds the message with the Windows text;
        // `Err(...)` wraps it as the plain failure string.
        // Why: The caller reports which permission list failed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Err(`cannot build the pipe permission list: ${error}`);
        // ```
        // `Err(...)` reports the bad permission list.
        return Err(format!("cannot build the pipe permission list: {error}"));
    }
    // What: `SECURITY_ATTRIBUTES { ... }` is the Win32 struct `CreateNamedPipeW` takes:
    // `nLength` is its own byte size (cast `as u32`),
    // `lpSecurityDescriptor` is the descriptor pointer,
    // and `bInheritHandle` wraps `0` in `windows::core::BOOL` to mean no inheritance.
    // Why: The security descriptor reaches the new pipe only through this struct.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attrs: SECURITY_ATTRIBUTES = { nLength: sizeOf(SECURITY_ATTRIBUTES), lpSecurityDescriptor: descriptor, bInheritHandle: 0 };
    // ```
    let attrs: SECURITY_ATTRIBUTES = SECURITY_ATTRIBUTES {
        nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: descriptor.0,
        bInheritHandle: windows::core::BOOL(0),
    };
    // What: `HSTRING::from(pipe_name)` allocates the pipe name as UTF-16.
    // Why: `CreateNamedPipeW` reads the name as wide text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = toUtf16(pipeName);
    // ```
    let name: HSTRING = HSTRING::from(pipe_name);
    // What: `mode` combines the pipe type,
    // read mode,
    // wait mode and remote-client refusal flags with `|`.
    // Why: Every wfwc pipe is byte-mode and rejects remote clients.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mode = PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS;
    // ```
    let mode = PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS;
    // What: `open_mode` combines duplex access with overlapped I/O and adds the
    // first-instance flag only when `first_instance` is true;
    // the `if ... else ...` yields a `FILE_FLAGS_AND_ATTRIBUTES` value either way.
    // Why: A first instance claims the name,
    // and every pipe must allow the timed overlapped calls of its users.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const openMode = PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED | (firstInstance ? FILE_FLAG_FIRST_PIPE_INSTANCE : 0);
    // ```
    let open_mode: windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES =
        PIPE_ACCESS_DUPLEX
            | FILE_FLAG_OVERLAPPED
            | if first_instance {
                FILE_FLAG_FIRST_PIPE_INSTANCE
            } else {
                windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES(0)
            };
    // What: `CreateNamedPipeW(...)` creates the pipe with the name,
    // open mode and instance count,
    // two `PIPE_BUFFER_BYTES` buffers,
    // a zero default timeout and the security attributes wrapped in `Some`.
    // Why: The returned handle is the one new pipe instance the caller owns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = createNamedPipeW(widthPointer(name), openMode, mode, maxInstances, PIPE_BUFFER_BYTES, PIPE_BUFFER_BYTES, 0, attrs);
    // ```
    let handle: HANDLE = unsafe {
        CreateNamedPipeW(
            PCWSTR(name.as_ptr()),
            open_mode,
            mode,
            max_instances,
            PIPE_BUFFER_BYTES,
            PIPE_BUFFER_BYTES,
            0,
            Some(&attrs),
        )
    };
    // What: `unsafe { LocalFree(Some(HLOCAL(descriptor.0))) }` frees the descriptor;
    // `let _ =` discards the result.
    // Why: The descriptor was allocated by the conversion and the pipe holds its own copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // localFree(descriptor);
    // ```
    // SAFETY: the descriptor was allocated by the conversion and is freed once.
    unsafe {
        let _ = LocalFree(Some(HLOCAL(descriptor.0)));
    }
    // What: `handle == INVALID_HANDLE_VALUE || handle.is_invalid()` checks both
    // the Win32 invalid-handle sentinel and the wrapper's own invalid test.
    // Why: `CreateNamedPipeW` reports failure by returning an invalid handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (handle === INVALID_HANDLE_VALUE || handle.isInvalid()) return Err(...);
    // ```
    if handle == INVALID_HANDLE_VALUE || handle.is_invalid() {
        // What: `"...".to_string()` allocates the owned failure sentence.
        // Why: The caller learns that the pipe could not be created.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Err('cannot create a local pipe');
        // ```
        // `Err(...)` reports that the pipe name was unavailable.
        return Err("cannot create a local pipe".to_string());
    }
    // What: `Ok(handle)` wraps the new pipe instance as success.
    // Why: The caller owns the handle and closes it with its stream.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return handle;
    // ```
    // `Ok(handle)` wraps the new pipe instance.
    return Ok(handle);
}
