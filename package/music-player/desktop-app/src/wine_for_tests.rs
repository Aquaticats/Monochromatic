//! Whether the test process runs under Wine.
//!
//! What:
//! `runs_under_wine` answers whether this Windows program is Wine's
//! and not Windows itself.
//! Why:
//! a few tests need what Windows answers and Wine's Z:
//! drive does not,
//! and they must keep running on real Windows.

/// Import the string loader and the question whether ntdll carries a symbol,
/// only in a Windows build.
/// What:
/// `GetModuleHandleW` answers the loaded module of a DLL name,
/// `GetProcAddress` answers one function of it,
/// and the `windows` crate has the three types the two calls take and return.
/// Why:
/// Only Windows exports `ntdll.dll`,
/// so only a Windows build can ask it for `wine_get_version`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dlopen } from 'node:process';
/// ```
#[cfg(windows)]
use windows::core::{
    PCSTR,
    w,
};
/// Import the two Win32 calls that find out whether `ntdll` belongs to Wine.
/// What:
/// `GetModuleHandleW` gives the module of an already loaded DLL,
/// and `GetProcAddress` gives the address of one of its functions.
/// Why:
/// Wine's `ntdll.dll` exports `wine_get_version`,
/// and Windows' `ntdll.dll` does not,
/// which is how the tests tell the two apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.report.getReport() names the platform, not the compatibility layer.
/// ```
#[cfg(windows)]
use windows::Win32::System::LibraryLoader::{
    GetModuleHandleW,
    GetProcAddress,
};

/// What:
/// `runs_under_wine` is true when the program runs under Wine
/// and false on Windows and on every other system.
/// Why:
/// A test that needs a Windows answer Wine does not give
/// returns early only where this is true.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runsUnderWine = (): boolean => process.platform === "win32" && hasWineNtdllExport();
/// ```
pub(crate) fn runs_under_wine() -> bool {
    // What:     `#[cfg(windows)]` keeps this block in the Windows build only.
    // Why:      Only Windows has `ntdll.dll`, and Linux and macOS never run under Wine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.platform === "win32") { return hasWineNtdllExport(); }
    // return false;
    // ```
    #[cfg(windows)]
    {
        // What:     `GetModuleHandleW(w!("ntdll.dll"))` asks for the already loaded ntdll module.
        //           The `?` like `let Ok(..) = ... else` stops with `false` when it cannot be found.
        // Why:      Wine puts `wine_get_version` in ntdll, and Windows never loads it there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ntdll = getModuleHandle("ntdll.dll");
        // if (ntdll === undefined) return false;
        // ```
        let Ok(ntdll) = (unsafe { GetModuleHandleW(w!("ntdll.dll")) }) else {
            // What:     `false` is the answer "not Wine".
            // Why:      Without ntdll there is no Wine export to find.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return false;
            // ```
            return false;
        };
        // What:     `b"wine_get_version\0"` is the function's name as a null-terminated byte string;
        //           `PCSTR` wraps the pointer to it, and `unsafe` marks the call into Windows.
        // Why:      A found function means Wine's ntdll; `None` from `GetProcAddress` means Windows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = getProcAddress(ntdll, "wine_get_version");
        // ```
        let found = unsafe { GetProcAddress(ntdll, PCSTR(b"wine_get_version\0".as_ptr())) };
        // What:     `found.is_some()` is true when the symbol exists.
        // Why:      Only Wine exports this symbol.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return found !== null;
        // ```
        return found.is_some();
    }
    // What:     `#[cfg(not(windows))]` keeps the answer `false` on Linux and macOS.
    // Why:      Those systems never run Windows programs under Wine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return false;
    // ```
    #[cfg(not(windows))]
    {
        return false;
    }
}
