//! Bringing the standing player window forward on Windows.
//!
//! The later start gives the running player the foreground right with `AllowSetForegroundWindow`
//! before it sends its request;
//! this module then restores a minimized window and calls `SetForegroundWindow`.
//! When Windows refuses,
//! the caller asks for taskbar attention instead.

/// Imports winit's raw window handle accessors.
/// What:
///     `HasWindowHandle` hands out the platform window handle;
///     `RawWindowHandle` is the enum of every platform's handle.
/// Why:
///     The window's Win32 `HWND` is needed for the foreground calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the window object carries its native handle.
/// ```
use i_slint_backend_winit::winit::raw_window_handle::{
    HasWindowHandle,
    RawWindowHandle,
};
/// Imports winit's window type.
/// What:
///     `Window` is winit's handle of one window on the window system.
/// Why:
///     The function reads its Win32 handle from winit's window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Window = { nativeHandle: unknown };
/// ```
use i_slint_backend_winit::winit::window::Window;
use std::sync::atomic::{
    AtomicIsize,
    Ordering,
};
/// Imports the Win32 window handle type.
/// What:
///     `HWND` is Win32's opaque window handle.
/// Why:
///     `SetForegroundWindow`,
/// `IsIconic` and `ShowWindow` take an `HWND`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HWND = number;
/// ```
use windows::Win32::Foundation::HWND;
/// Imports the Win32 foreground and restore calls and their flag.
/// What:
///     `SetForegroundWindow` asks Windows to bring a window to the front;
///     `IsIconic` says whether it is minimized;
///     `ShowWindow` with `SW_RESTORE` restores a minimized window;
///     `SW_RESTORE` is that show command.
/// Why:
///     The running player restores and brings its window forward when Windows allows it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 window calls.
/// ```
use windows::Win32::UI::WindowsAndMessaging::{
    IsIconic,
    SW_RESTORE,
    SetForegroundWindow,
    ShowWindow,
};

/// The window handle remembered for a click on the app's own notification.
static STANDING_HWND: AtomicIsize = AtomicIsize::new(0);

/// Remember the standing window's handle while it exists.
pub(crate) fn remember_standing_window(window: &Window) {
    if let Ok(handle) = window.window_handle()
        && let RawWindowHandle::Win32(win32) = handle.as_raw()
    {
        STANDING_HWND.store(win32.hwnd.get(), Ordering::Relaxed);
    }
}

/// Try to bring the standing window forward on the thread that heard the click.
pub(crate) fn raise_on_click_thread() -> bool {
    let raw: isize = STANDING_HWND.load(Ordering::Relaxed);
    if raw == 0 {
        tracing::debug!(
            raised = false,
            "a notification body click had no remembered window handle"
        );
        return false;
    }
    let hwnd: HWND = HWND(raw as *mut core::ffi::c_void);
    let raised: bool = unsafe { SetForegroundWindow(hwnd) }.as_bool();
    tracing::debug!(
        raised,
        "a notification body click tried SetForegroundWindow on its own thread"
    );
    return raised;
}

/// What:
///     `raise_standing_window` restores `window` if still minimized and calls `SetForegroundWindow`.
/// Why:
///     A later start gave this process the foreground right;
///     Windows still decides whether the window may come forward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function raiseStandingWindow(window: Window): boolean {
///   const hwnd = window.windowHandle().win32.hwnd;
///   if (isIconic(hwnd)) showWindow(hwnd, SW_RESTORE);
///   return setForegroundWindow(hwnd);
/// }
/// ```
pub(crate) fn raise_standing_window(window: &Window) -> bool {
    // What:     `handle` is winit's raw window handle or its error.
    // Why:      A window without a Win32 handle cannot be raised here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = window.windowHandle();
    // ```
    let handle = match window.window_handle() {
        Ok(found) => found,
        Err(_) => return false,
    };
    // What:     `raw` views the handle as the platform enum.
    // Why:      Only the Win32 variant carries the `HWND` these calls need.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const raw = handle.asRaw();
    // ```
    let raw = handle.as_raw();
    // What:     `win32` extracts the Win32 variant or returns false for another platform.
    // Why:      The Win32 calls take no handle on another platform.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (raw.platform !== 'win32') return false;
    // const win32 = raw;
    // ```
    let win32 = match raw {
        RawWindowHandle::Win32(found) => found,
        _ => return false,
    };
    // What:     `hwnd` wraps the handle's integer as Win32's `HWND`.
    // Why:      The window calls take that type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hwnd = win32.hwnd;
    // ```
    let hwnd = HWND(win32.hwnd.get() as *mut core::ffi::c_void);
    // What:     `if IsIconic(hwnd)` checks whether the window is still minimized.
    // Why:      Only a minimized window needs `SW_RESTORE`;
    //           calling it on a maximized window would unmaximize it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isIconic(hwnd)) showWindow(hwnd, SW_RESTORE);
    // ```
    // SAFETY: `hwnd` is the live window handle winit lent for this window.
    if unsafe { IsIconic(hwnd) }.as_bool() {
        // What:     Restores the minimized window to its normal or previous shown size.
        // Why:      `SetForegroundWindow` cannot bring a minimized window forward.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // showWindow(hwnd, SW_RESTORE);
        // ```
        // SAFETY: the handle belongs to the live window.
        let _ = unsafe { ShowWindow(hwnd, SW_RESTORE) };
    }
    // What:     Asks Windows to bring the window to the foreground and reports whether it did.
    // Why:      Windows may refuse; the caller then asks for taskbar attention.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return setForegroundWindow(hwnd);
    // ```
    // SAFETY: the handle belongs to the live window.
    return unsafe { SetForegroundWindow(hwnd) }.as_bool();
}
