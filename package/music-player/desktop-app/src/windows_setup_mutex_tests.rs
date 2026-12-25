//! Tests for the Windows setup mutex guard.

// What:     `use super::*;` imports the guard and `hold` under test.
// Why:      The tests call the same entry the player uses at startup.
use super::*;

// What:     `use windows::Win32::Foundation::{CloseHandle, HANDLE};` imports the handle wrapper and
//           the call that closes it.
// Why:      The test closes the second handle it opens and names its return type.
use windows::Win32::Foundation::{
    CloseHandle,
    HANDLE,
};

// What:     `use windows::Win32::System::Threading::{MUTEX_ALL_ACCESS, OpenMutexW};` imports the
//           call that opens an existing mutex and the access mask it takes.
// Why:      The test asks Windows whether the name exists before and after the guard drops.
use windows::Win32::System::Threading::{
    MUTEX_ALL_ACCESS,
    OpenMutexW,
};

// What:     `use windows::core::{HSTRING, PCWSTR};` imports the wide-string owner and pointer type.
// Why:      `OpenMutexW` takes a NUL-terminated UTF-16 name.
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `fn open_the_named_mutex() -> windows::core::Result<HANDLE>` asks Windows for an existing
///     mutex of the player's setup name.
///     `Result<HANDLE>` is a handle or the Windows error;
///     the sibling `Option<HANDLE>` would lose
///     the error code.
/// Why:
///     The test checks the name exists while the guard is held and is gone after it drops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openTheNamedMutex(): number { return openMutex("Monochromatic.MusicPlayer.Running"); }
/// ```
fn open_the_named_mutex() -> windows::core::Result<HANDLE> {
    // What:     `HSTRING::from(crate::identity::WINDOWS_SETUP_MUTEX)` owns the UTF-16 copy;
    //           `OpenMutexW(MUTEX_ALL_ACCESS, false, PCWSTR(...))` asks for the existing name.
    // Why:      The call returns `Ok` only while some handle to the name is open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return openMutexW(MUTEX_ALL_ACCESS, false, new WideString(WINDOWS_SETUP_MUTEX));
    // ```
    let wide = HSTRING::from(crate::identity::WINDOWS_SETUP_MUTEX);
    // What:     The `unsafe` block passes the raw wide pointer to `OpenMutexW`.
    // Why:      `HSTRING` keeps the buffer alive across the call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return unsafeOpenMutexW(MUTEX_ALL_ACCESS, false, wide.ptr);
    // ```
    return unsafe {
        OpenMutexW(
            MUTEX_ALL_ACCESS,
            false,
            PCWSTR(wide.as_ptr()),
        )
    };
}

// What:     `#[test]` marks a function the test runner calls.
// Why:      Setup and removal rely on the mutex existing only while the player runs.
// In TS you'd write (pseudocode): test('hold creates and drop removes the mutex', () => { ... });
#[test]
fn hold_creates_the_named_mutex_and_drop_removes_it() {
    // What:     `let held = hold().expect("...")` opens the mutex and panics if Windows refused.
    // Why:      The guard must exist before checking its name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = hold() ?? throw new Error("mutex not opened");
    // ```
    let held = hold().expect("the setup mutex should open");
    // What:     `let opened = open_the_named_mutex().expect("...")` opens a second handle to the
    //           same name; `CloseHandle(opened)` closes that second handle.
    // Why:      Opening the name proves the first handle exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opened = openTheNamedMutex();
    // closeHandle(opened);
    // ```
    let opened = open_the_named_mutex().expect("the held mutex should exist");
    // What:     `CloseHandle(opened)` releases the second handle without touching the guard;
    //           `.expect("...")` panics if Windows refused to close it.
    // Why:      The test closes what it opened and reports a refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // closeHandle(opened);
    // ```
    unsafe { CloseHandle(opened) }.expect("the second mutex handle should close");
    // What:     `drop(held)` drops the guard, whose `Drop` closes its handle.
    // Why:      The name must disappear when the player stops.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // held.release();
    // ```
    drop(held);
    // What:     `assert!(open_the_named_mutex().is_err())` checks Windows refuses the name after
    //           the guard is gone.
    // Why:      A guard that never closed would leave setup asking to close a dead player.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(openTheNamedMutex()).toThrow();
    // ```
    assert!(
        open_the_named_mutex().is_err(),
        "the setup mutex name must be gone after the guard drops"
    );
}
