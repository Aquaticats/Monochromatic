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
///     `windows::core::{ HSTRING, PCWSTR }` own and lend UTF-16 strings.
/// Why:
///     Pipe names and SDDL text pass as wide strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // UTF-16 string helpers for the Win32 boundary.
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
    let mut descriptor: PSECURITY_DESCRIPTOR = PSECURITY_DESCRIPTOR::default();
    let wide_sddl: HSTRING = HSTRING::from(sddl);
    // SAFETY: the SDDL string outlives the call and the descriptor is freed below.
    let converted = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            PCWSTR(wide_sddl.as_ptr()),
            SDDL_REVISION_1,
            &mut descriptor,
            None,
        )
    };
    if let Err(error) = converted {
        // `Err(...)` reports the bad permission list.
        return Err(format!("cannot build the pipe permission list: {error}"));
    }
    let attrs: SECURITY_ATTRIBUTES = SECURITY_ATTRIBUTES {
        nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: descriptor.0,
        bInheritHandle: windows::core::BOOL(0),
    };
    let name: HSTRING = HSTRING::from(pipe_name);
    let mode = PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS;
    let open_mode: windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES =
        PIPE_ACCESS_DUPLEX
            | FILE_FLAG_OVERLAPPED
            | if first_instance {
                FILE_FLAG_FIRST_PIPE_INSTANCE
            } else {
                windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES(0)
            };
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
    // SAFETY: the descriptor was allocated by the conversion and is freed once.
    unsafe {
        let _ = LocalFree(Some(HLOCAL(descriptor.0)));
    }
    if handle == INVALID_HANDLE_VALUE || handle.is_invalid() {
        // `Err(...)` reports that the pipe name was unavailable.
        return Err("cannot create a local pipe".to_string());
    }
    // `Ok(handle)` wraps the new pipe instance.
    return Ok(handle);
}
