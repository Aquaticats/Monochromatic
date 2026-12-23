//! Controls for the Windows client pipe checks.

/// Everything in the file under test,
/// its private names included.
use super::*;
use crate::client_connect::check_pipe_owner;
use windows::Win32::Foundation::HANDLE;
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// A pipe created by this administrator test process has an allowed owner.
#[test]
fn pipe_created_by_this_process_has_trusted_owner() {
    let name: HSTRING = HSTRING::from(r"\\.\pipe\wfwc-client-test-owner");
    // SAFETY: creates a local pipe instance with default permissions for this test.
    let handle: HANDLE = create_named_pipe_owned(PCWSTR(name.as_ptr()));
    assert!(check_pipe_owner(handle).is_ok());
    // SAFETY: the handle was created for this test and is closed once.
    unsafe {
        let _ = CloseHandle(handle);
    }
}

/// Creates one test pipe handle with a default security descriptor.
fn create_named_pipe_owned(name: PCWSTR) -> HANDLE {
    return unsafe {
        windows::Win32::System::Pipes::CreateNamedPipeW(
            name,
            windows::Win32::Storage::FileSystem::PIPE_ACCESS_DUPLEX,
            windows::Win32::System::Pipes::PIPE_TYPE_BYTE
                | windows::Win32::System::Pipes::PIPE_READMODE_BYTE
                | windows::Win32::System::Pipes::PIPE_WAIT,
            windows::Win32::System::Pipes::PIPE_UNLIMITED_INSTANCES,
            1024,
            1024,
            0,
            None,
        )
    };
}

/// A missing service pipe is reported as not running within half a second.
#[test]
fn missing_pipe_is_not_running_fast() {
    let started = std::time::Instant::now();
    let result = crate::client_connect::connect_named_pipe(r"\\.\pipe\wfwc-not-running-test");
    assert!(matches!(result, Err(ClientError::NotRunning)));
    assert!(started.elapsed() < std::time::Duration::from_millis(500));
}
