//! What:
//!     Asking Windows whether this session is shutting down.
//! Why:
//!     The take-over decision reads one boolean,
//!     while the Win32 call that gives it lives in this Windows-only file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function windowsIsShuttingDown(): boolean
//! ```

/// What:
///     `GetSystemMetrics` reads one Windows system value,
///     and `SM_SHUTTINGDOWN` asks whether this session is shutting down.
/// Why:
///     Windows starts no service while it shuts down,
///     so the take-over stops at its saved step instead of putting the older version back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GetSystemMetrics, SM_SHUTTINGDOWN } from 'windows';
/// ```
use windows::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics,
    SM_SHUTTINGDOWN,
};

/// What:
///     `windows_is_shutting_down` asks Windows whether the current session is shutting down.
/// Why:
///     A process of an administrator whose session closes during shutdown gets a nonzero answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsIsShuttingDown(): boolean {
///   return GetSystemMetrics(SM_SHUTTINGDOWN) !== 0;
/// }
/// ```
pub(crate) fn windows_is_shutting_down() -> bool {
    // SAFETY: reading one system metric takes no pointers and has no failure mode.
    let value: i32 = unsafe { GetSystemMetrics(SM_SHUTTINGDOWN) };
    return value != 0;
}
