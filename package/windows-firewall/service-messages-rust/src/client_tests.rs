//! Controls for the Windows client pipe checks.

/// Import every name of `client.rs` under test.
/// What:
///     `super::*` is the parent module,
/// `client.rs`;
///     a glob import brings all its names into this test file,
///     private ones included because a child module may read them.
/// Why:
///     The checks below name `ClientError` and the module's client code,
///     which only exist there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as client from './client';
/// ```
use super::*;
/// Import the owner check under test.
/// What:
///     `crate::client_connect::check_pipe_owner` reads the pipe handle's owner SID
///     and refuses a pipe owned by any account other than the system account or administrators.
/// Why:
///     The check is the only reason this file opens real pipes:
///     a pipe this process created must pass it before any caller sends a request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkPipeOwner } from './client_connect';
/// ```
use crate::client_connect::check_pipe_owner;
/// Import the Win32 handle type.
/// What:
///     `HANDLE` is Win32's opaque reference to a kernel object;
///     `u32` or a pointer type would not match the Win32 function signatures that take it.
/// Why:
///     `CreateNamedPipeW` returns one and `CloseHandle` takes it back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A branded number or an opaque object from a native addon.
/// type HANDLE = { readonly __handle: unique symbol };
/// ```
use windows::Win32::Foundation::HANDLE;
/// Import the wide-string helpers the Win32 calls take.
/// What:
///     `HSTRING` is an owned UTF-16 string allocated by the `windows` crate,
///     and `PCWSTR` is a borrowed pointer to UTF-16 code units
///     that a Win32 function reads only during the call.
///     A TypeScript string cannot be handed to Win32 directly.
/// Why:
///     The pipe name is text in this file and `CreateNamedPipeW` reads it as UTF-16,
///     so the name is held in an `HSTRING` that outlives the call
///     and lent to the call as a `PCWSTR`.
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
///     `pipe_created_by_this_process_has_trusted_owner` creates a real local pipe
///     and checks that its owner passes `check_pipe_owner`.
/// Why:
///     This test process runs as an administrator,
///     so a pipe it creates has an owner `check_pipe_owner` must accept;
///     a refusal here would mean no client could ever trust a real service pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a pipe created by this process has a trusted owner', () => { ... });
/// ```
#[test]
fn pipe_created_by_this_process_has_trusted_owner() {
    // What: Build the fixed test pipe name as a wide UTF-16 string.
    // Why: CreateNamedPipeW takes UTF-16, not a Rust string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = toUtf16('\\\\.\\pipe\\wfwc-client-test-owner');
    // ```
    let name: HSTRING = HSTRING::from(r"\\.\pipe\wfwc-client-test-owner");
    // What: Create the pipe with default permissions and keep its handle.
    // Why: The test needs a real kernel pipe object for the owner check to read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle: HANDLE = createNamedPipeOwned(widePointer(name));
    // ```
    let handle: HANDLE = create_named_pipe_owned(PCWSTR(name.as_ptr()));
    // What: Ask the owner check about the handle and require a pass.
    // Why: A fresh pipe in this administrator process must be trusted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(() => checkPipeOwner(handle)).not.toThrow();
    // ```
    assert!(check_pipe_owner(handle).is_ok());
    // What: Close the pipe handle, ignoring a close error.
    // Why: The test would leak a kernel handle without it,
    // and `unsafe` is needed because Win32 calls are unproven by the Rust compiler.
    // Gotcha: The `let _ =` discards the close result on purpose;
    // the assertion above is the test's only verdict.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // closeHandle(handle);
    // ```
    // SAFETY: the handle was created for this test and is closed once.
    unsafe {
        let _ = CloseHandle(handle);
    }
}

/// What:
///     `create_named_pipe_owned` calls `CreateNamedPipeW` for one byte-mode duplex test pipe.
/// Why:
///     `pipe_created_by_this_process_has_trusted_owner` needs a real pipe handle
///     but none of the checks in this file need the service's permission list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createNamedPipeOwned(name: PCWSTR): HANDLE
/// ```
fn create_named_pipe_owned(name: PCWSTR) -> HANDLE {
    // What: `unsafe { ... }` runs Win32 calls the compiler cannot check,
    // and its tail expression is this function's return value.
    // Why: `CreateNamedPipeW` returns the new handle directly,
    // which is what the test passes to the owner check.
    // Gotcha: This is a tail expression, so there is no `return` keyword
    // even though the block returns a `HANDLE`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return unsafeCall(() => CreateNamedPipeW(name, PIPE_ACCESS_DUPLEX, ..., None));
    // ```
    return unsafe {
        // What: Create a duplex byte-mode pipe with no power-of-two buffer demand.
        // Why: The owner check reads only the handle's security descriptor,
        // so any valid local pipe works here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return CreateNamedPipeW(name, PIPE_ACCESS_DUPLEX, PIPE_TYPE_BYTE | ..., 255, 1024, 1024, 0, null);
        // ```
        windows::Win32::System::Pipes::CreateNamedPipeW(
            // What: The wide pipe name lent to Win32 for this call only.
            // Why: The kernel object is created under this name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // name
            // ```
            name,
            // What: Open the pipe in both directions.
            // Why: A duplex pipe is the mode every service pipe uses.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // PIPE_ACCESS_DUPLEX
            // ```
            windows::Win32::Storage::FileSystem::PIPE_ACCESS_DUPLEX,
            // What: `|` combines the three pipe mode flags into one bit mask.
            // Why: Byte mode,
            // byte read mode and blocking waits match the real service pipes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT
            // ```
            windows::Win32::System::Pipes::PIPE_TYPE_BYTE
                | windows::Win32::System::Pipes::PIPE_READMODE_BYTE
                | windows::Win32::System::Pipes::PIPE_WAIT,
            // What: Allow any number of instances of this pipe name.
            // Why: One test pipe is all this test creates.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // PIPE_UNLIMITED_INSTANCES
            // ```
            windows::Win32::System::Pipes::PIPE_UNLIMITED_INSTANCES,
            // What: In and out buffer sizes in bytes.
            // Why: The check never sends data, so the small default size suffices.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // 1024, 1024
            // ```
            1024,
            1024,
            // What: Default open timeout in milliseconds.
            // Why: Zero means the default wait when a client connects.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // 0
            // ```
            0,
            // What: No security attributes, so Windows gives the pipe default permissions.
            // Why: The owner of a default-permission pipe is this test process.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // null
            // ```
            None,
        )
    };
}

/// What:
///     `missing_pipe_is_not_running_fast` calls `connect_named_pipe` on a name no service uses
///     and requires `NotRunning` within half a second.
/// Why:
///     A command that finds no service must fail at once with the right reason
///     instead of waiting out the whole client time limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a missing service pipe is reported as not running fast', () => { ... });
/// ```
#[test]
fn missing_pipe_is_not_running_fast() {
    // What: Record the moment the connect attempt starts.
    // Why: The check below measures how long the failed connect took.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = Date.now();
    // ```
    let started = std::time::Instant::now();
    // What: Try to connect to a pipe name that does not exist.
    // Why: No service listens on this name,
    // so the call must report the service missing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = connectNamedPipe('\\\\.\\pipe\\wfwc-not-running-test');
    // ```
    let result = crate::client_connect::connect_named_pipe(r"\\.\pipe\wfwc-not-running-test");
    // What: `matches!` compares the result against the `NotRunning` pattern
    // and yields a boolean the assertion checks.
    // Why: A `Busy` or `Pipe` classification would be the wrong message
    // for a name nothing listens on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(result.error?.kind).toBe('NotRunning');
    // ```
    assert!(matches!(result, Err(ClientError::NotRunning)));
    // What: Check the elapsed time is under 500 milliseconds.
    // Why: A failed connect must not burn the ten-second client limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(Date.now() - started).toBeLessThan(500);
    // ```
    assert!(started.elapsed() < std::time::Duration::from_millis(500));
}
