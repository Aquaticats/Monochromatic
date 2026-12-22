//! Is this process running elevated?
//!
//! wfwc checks this *before* building a mutation plan rather than discovering it
//! from an `E_ACCESSDENIED` halfway through applying one.
//! The difference matters:
//! a plan that fails at rule 40 of 120 leaves the firewall in a state the user did not ask for and did not see coming.
//!
//! Note this answers "is the current token elevated",
//! not "is the user an administrator".
//! On a machine with UAC enabled those differ:
//! an admin running a normal shell has a *filtered* token and is not elevated.
//! The filtered token is exactly the case that produces confusing access-denied failures,
//! so the elevation flag is the right question.

/// What:
///     `use windows::Win32::Foundation::{ CloseHandle, HANDLE, };` imports `CloseHandle`,
///     `HANDLE` from Microsoft's official `windows` crate binding for `windows::Win32::Foundation`,
///     the same Win32 API the firewall itself uses.
/// Why:
///     This file needs `CloseHandle`,
///     `HANDLE` for its job:
///     Is this process running elevated?
///     wfwc checks this *before* building a mutation plan rather than discovering it from an `E_ACCESSDENIED` halfway through applying one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in Node module; native FFI bindings to the same Win32 functions.
/// ```
use windows::Win32::Foundation::{
    CloseHandle,
    HANDLE,
};
/// What:
///     `use windows::Win32::Security::{ GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation, };` imports `GetTokenInformation`,
///     `TOKEN_ELEVATION`,
///     `TOKEN_QUERY`,
///     `TokenElevation` from Microsoft's official `windows` crate binding for `windows::Win32::Security`,
///     the same Win32 API the firewall itself uses.
/// Why:
///     This file needs `GetTokenInformation`,
///     `TOKEN_ELEVATION`,
///     `TOKEN_QUERY`,
///     `TokenElevation` for its job:
///     Is this process running elevated?
///     wfwc checks this *before* building a mutation plan rather than discovering it from an `E_ACCESSDENIED` halfway through applying one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in Node module; native FFI bindings to the same Win32 functions.
/// ```
use windows::Win32::Security::{
    GetTokenInformation,
    TOKEN_ELEVATION,
    TOKEN_QUERY,
    TokenElevation,
};
/// What:
///     `use windows::Win32::System::Threading::{ GetCurrentProcess, OpenProcessToken, };` imports `GetCurrentProcess`,
///     `OpenProcessToken` from Microsoft's official `windows` crate binding for `windows::Win32::System::Threading`,
///     the same Win32 API the firewall itself uses.
/// Why:
///     This file needs `GetCurrentProcess`,
///     `OpenProcessToken` for its job:
///     Is this process running elevated?
///     wfwc checks this *before* building a mutation plan rather than discovering it from an `E_ACCESSDENIED` halfway through applying one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in Node module; native FFI bindings to the same Win32 functions.
/// ```
use windows::Win32::System::Threading::{
    GetCurrentProcess,
    OpenProcessToken,
};

/// True when the current process token carries elevated privileges.
///
/// Returns `false` rather than an error if the token cannot be queried at all —
/// a machine where `OpenProcessToken` on our own process fails is broken in a way wfwc cannot help with,
/// and the conservative answer keeps the caller on the path that produces a clear "re-run elevated" message.
pub fn is_elevated() -> bool {
    // SAFETY: GetCurrentProcess returns a pseudo-handle that is always valid and
    // must NOT be closed; OpenProcessToken writes a real handle we do close.
    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return false;
        }

        // TOKEN_ELEVATION is a single DWORD wrapped in a struct. GetTokenInformation
        // is a generic "give me this class of info" call, so it takes a raw
        // buffer plus its size and reports back how much it wrote.
        let mut elevation = TOKEN_ELEVATION::default();
        let mut returned: u32 = 0;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            // Cast to the void* the API expects. The size below must match the
            // struct exactly or the call fails with ERROR_BAD_LENGTH.
            Some((&raw mut elevation).cast()),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut returned,
        )
        .is_ok();

        // The pseudo-handle from GetCurrentProcess is not closed, but the token
        // handle is a real one and would leak otherwise. Errors ignored: there
        // is nothing sensible to do if closing our own token fails.
        let _ = CloseHandle(token);

        return ok && elevation.TokenIsElevated != 0;
    }
}
