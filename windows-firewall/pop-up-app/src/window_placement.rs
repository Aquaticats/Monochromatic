//! What:
//!     Native Win32 placement and window-style calls for the pop-up and its choice list windows.
//! Why:
//!     Windows must keep the windows out of the taskbar and never activate them,
//!     while placing them in the work area's bottom-right corner above the taskbar.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function placeMainWindow(title: string, marginPx: number): PixelRect | undefined;
//! function placeListWindow(title: string, x: number, y: number): PixelRect | undefined;
//! ```

/// Import `c_void` for the untyped work-area pointer Win32 asks for.
/// What:
///     `core::ffi::c_void` is the C `void` type used in raw pointers of foreign function signatures.
/// Why:
///     `SystemParametersInfoW` takes a `*mut c_void` output pointer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type VoidPointer = unknown;
/// ```
use core::ffi::c_void;

/// Import the rectangle and window-handle types from Win32 Foundation.
/// What:
///     `RECT` holds four screen pixel edges and `HWND` is a window handle.
/// Why:
///     Placement reads window rectangles and asks Windows to move and restyle handles by value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RECT, HWND } from 'windows-sys/Win32/Foundation';
/// ```
use windows_sys::Win32::Foundation::{
    HWND,
    POINT,
    RECT,
};

/// Import the window-style and placement calls this module uses.
/// What:
///     `FindWindowW` finds a window by title,
/// `GetWindowRect` reads its physical rectangle,
/// `GetWindowLongPtrW` and `SetWindowLongPtrW` read and replace its extended style bits,
/// `SetWindowPos` moves it and sets its Z-order,
/// and `SystemParametersInfoW` reads the primary monitor's work area.
/// Why:
///     These calls apply the never-activate style,
/// keep the window topmost and compute the bottom-right position above the taskbar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FindWindowW, GetWindowLongPtrW, GetWindowRect, SetWindowLongPtrW, SetWindowPos, SystemParametersInfoW } from 'windows-sys';
/// ```
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW,
    GA_ROOT,
    GWL_EXSTYLE,
    GetAncestor,
    GetCursorPos,
    GetWindowLongPtrW,
    GetWindowRect,
    HWND_NOTOPMOST,
    HWND_TOPMOST,
    IsWindowVisible,
    SPI_GETWORKAREA,
    SWP_NOACTIVATE,
    SWP_NOMOVE,
    SWP_NOSIZE,
    SWP_SHOWWINDOW,
    SetWindowLongPtrW,
    SetWindowPos,
    SystemParametersInfoW,
    WS_EX_APPWINDOW,
    WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW,
    WindowFromPoint,
};

/// Import the DPI awareness and scale-factor calls.
/// What:
///     `SetProcessDpiAwarenessContext` tells Windows this process works in real physical pixels,
/// and `GetDpiForSystem` returns the primary display's DPI.
/// Why:
///     The window's corner position must be computed in physical pixels at 100,
///     150 and 200 percent scaling,
/// and a window position set before creation needs that scale.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetProcessDpiAwarenessContext, GetDpiForSystem } from 'windows-sys/Win32/UI/HiDpi';
/// ```
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    GetDpiForSystem,
    SetProcessDpiAwarenessContext,
};

/// Import the shared window geometry constants.
/// What:
///     `crate::layout` holds the logical window size and screen margin used before the window exists.
/// Why:
///     The initial position is computed from the same design geometry as the markup and after-creation placement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SCREEN_MARGIN, WINDOW_HEIGHT, WINDOW_WIDTH } from './layout';
/// ```
use crate::layout::{
    SCREEN_MARGIN,
    WINDOW_HEIGHT,
    WINDOW_WIDTH,
    action_button_at,
};

/// Import the shared physical rectangle type.
/// What:
///     `crate::layout::PixelRect` stores left,
/// top,
/// right and bottom physical pixels for the placement arithmetic.
/// Why:
///     Returning this type lets the app place lists with the pure helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PixelRect } from './layout';
/// ```
use crate::layout::PixelRect;

/// Import the action button names used by the pointer presence check.
/// What:
///     `crate::click_guard::ActionButton` names Allow and Block,
///     the two buttons the pointer presence check maps the real pointer onto.
/// Why:
///     `pointer_presence` returns which action button currently has the pointer over it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ActionButton } from './click_guard';
/// ```
use crate::click_guard::ActionButton;

/// What:
///     `fn become_dpi_aware()` tells Windows the process works in physical pixels.
/// Why:
///     Per-monitor DPI awareness keeps the window sharp and its coordinates real at 100,
///     150 and 200 percent scaling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function becomeDpiAware(): void
/// ```
pub fn become_dpi_aware() {
    // What: Ask Windows for per-monitor v2 DPI awareness.
    // Why: Winit sets the same awareness when it creates its event loop; setting
    //      it first lets the initial corner position read real physical pixels.
    // Gotcha: This is an unsafe foreign call; a false result just means awareness
    //         was already set or is unavailable on this Windows version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); };
    // ```
    let _already_set =
        unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
}

/// What:
///     `fn system_scale_factor() -> f32` returns the primary display's scale as a multiplier of 96 DPI.
/// Why:
///     A position set before the window exists scales the logical design size by this factor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function systemScaleFactor(): number
/// ```
pub fn system_scale_factor() -> f32 {
    // What: Read the primary display's DPI.
    // Why: Windows reports 96 at 100 percent, 144 at 150 and 192 at 200.
    // Gotcha: This is an unsafe foreign call; a zero result falls back to 100 percent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dpi = unsafe { GetDpiForSystem() };
    // ```
    let dpi = unsafe { GetDpiForSystem() };
    // What: Treat an unavailable DPI as the standard 96.
    // Why: A zero divisor would break every scaled coordinate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (dpi === 0) return 1;
    // ```
    if dpi == 0 {
        // What: Return the unscaled factor.
        // Why: The window stays usable at the standard size.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 1;
        // ```
        return 1.0;
    }
    // What: Divide the DPI by the standard 96 to get the scale factor.
    // Why: Winit and Slint use the same ratio for physical pixels.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return dpi / 96;
    // ```
    return dpi as f32 / 96.0;
}

/// What:
///     `fn initial_main_position(scale: f32) -> Option<(i32, i32)>` computes the
///     physical corner position before the pop-up window exists.
/// Why:
///     Giving winit the position before creation means the first painted frame is
///     already in the bottom-right corner instead of flashing at the default spot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function initialMainPosition(scale: number): { x: number; y: number } | undefined
/// ```
pub fn initial_main_position(scale: f32) -> Option<(i32, i32)> {
    // What: Read the work area the initial bottom-right corner sits in.
    // Why: The corner sits above the taskbar inside that rectangle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const work = workArea();
    // ```
    let work = work_area()?;
    // What: Scale the logical window width and height to physical pixels.
    // Why: The window is created with those physical dimensions at this DPI.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const width = Math.round(440 * scale);
    // ```
    let width = ((WINDOW_WIDTH as f32) * scale).round() as i32;
    // What: Scale the logical window height to physical pixels.
    // Why: The bottom edge needs the full physical height.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const height = Math.round(288 * scale);
    // ```
    let height = ((WINDOW_HEIGHT as f32) * scale).round() as i32;
    // What: Scale the screen margin to physical pixels.
    // Why: The gap stays visually the same at every scaling level.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const margin = Math.round(12 * scale);
    // ```
    let margin = ((SCREEN_MARGIN as f32) * scale).round() as i32;
    // What: Compute the right-aligned x position.
    // Why: The window's right edge keeps the margin.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const x = work.right - width - margin;
    // ```
    let x = work.right - width - margin;
    // What: Compute the bottom-aligned y position above the taskbar.
    // Why: The window's bottom edge keeps the margin.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const y = work.bottom - height - margin;
    // ```
    let y = work.bottom - height - margin;
    // What: Return the computed physical corner position.
    // Why: The app passes it to the window before showing it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { x, y };
    // ```
    return Some((x, y));
}

/// What:
///     `fn wide_title(title: &str) -> Vec<u16>` encodes a Rust string as a
///     null-terminated UTF-16 array for Win32 calls.
/// Why:
///     Windows `FindWindowW` takes a null-terminated wide string,
///     and the title contains only ASCII letters,
///     digits and a process number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wideTitle(title: string): number[]
/// ```
fn wide_title(title: &str) -> Vec<u16> {
    // What: Encode the title and append the terminating zero.
    // Why: Win32 wide-string APIs read until a 0 code unit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const units = [...title].map(c => c.charCodeAt(0)); units.push(0);
    // ```
    let mut units: Vec<u16> = title.encode_utf16().collect();
    // What: Append the null terminator Win32 expects.
    // Why: Without it Windows reads past the buffer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // units.push(0);
    // ```
    units.push(0);
    // What: Return the wide string buffer.
    // Why: The caller keeps it alive for the duration of the call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return units;
    // ```
    return units;
}

/// What:
///     `fn find_window(title: &str) -> Option<HWND>` finds our top-level window by its title.
/// Why:
///     Slint does not expose the Win32 handle directly,
///     and the title carries the process number so no other window can match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findWindow(title: string): HWND | undefined
/// ```
fn find_window(title: &str) -> Option<HWND> {
    // What: Encode the title for the wide-string lookup.
    // Why: Win32 looks up titles as UTF-16 code units.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wide = wideTitle(title);
    // ```
    let wide = wide_title(title);
    // What: Ask Windows for the top-level window with that exact title.
    // Why: The title is unique to this process instance.
    // Gotcha: This is an unsafe foreign call; `null()` means no class filter and
    //         the pointer must stay valid during the call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = unsafe { FindWindowW(null, wide.as_ptr()) };
    // ```
    let handle = unsafe { FindWindowW(std::ptr::null(), wide.as_ptr()) };
    // What: Treat the null handle as no window found.
    // Why: A failed lookup must not pass a null pointer to other calls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (handle.isNull()) return undefined;
    // ```
    if handle.is_null() {
        // What: Return the absent result.
        // Why: The caller reports a placement failure instead of acting on null.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What: Return the found window handle.
    // Why: Style and position calls address this handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return handle;
    // ```
    return Some(handle);
}

/// What:
///     `fn work_area() -> Option<PixelRect>` reads the primary monitor's work area in physical pixels.
/// Why:
///     "Bottom right above the taskbar" means the work area Windows reports,
///     which excludes the taskbar and follows the active DPI.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function workArea(): PixelRect | undefined
/// ```
pub fn work_area() -> Option<PixelRect> {
    // What: Prepare zeroed storage for the work-area rectangle.
    // Why: Win32 fills the four edges through this pointer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let rect = { left: 0, top: 0, right: 0, bottom: 0 };
    // ```
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    // What: Ask Windows for the primary monitor's work area.
    // Why: The placement keeps the pop-up above the taskbar inside this rectangle.
    // Gotcha: This is an unsafe foreign call; the pointer must be valid and typed
    //         as a void pointer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ok = unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut rect, 0) };
    // ```
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            std::ptr::addr_of_mut!(rect).cast::<c_void>(),
            0,
        )
    };
    // What: Treat a zero result as no usable work area.
    // Why: Placement must not compute with an empty rectangle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ok === 0) return undefined;
    // ```
    if ok == 0 {
        // What: Return the absent work area.
        // Why: The caller leaves the window where the system placed it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What: Return the rectangle in the layout module's physical type.
    // Why: The pure placement helper accepts this type on every platform.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { left: rect.left, top: rect.top, right: rect.right, bottom: rect.bottom };
    // ```
    return Some(PixelRect {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    });
}

/// What:
///     `fn window_rect(handle: HWND) -> Option<PixelRect>` reads a window's physical screen rectangle.
/// Why:
///     The actual window size after Windows' scaling decides the bottom-right position and the list clamp.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowRect(handle: HWND): PixelRect | undefined
/// ```
fn window_rect(handle: HWND) -> Option<PixelRect> {
    // What: Prepare zeroed storage for the window rectangle.
    // Why: Win32 writes the four physical screen edges into it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let rect = { left: 0, top: 0, right: 0, bottom: 0 };
    // ```
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    // What: Ask Windows for the window's screen rectangle.
    // Why: The width and height include the active DPI scaling.
    // Gotcha: This is an unsafe foreign call; the handle must be a live window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ok = unsafe { GetWindowRect(handle, &mut rect) };
    // ```
    let ok = unsafe { GetWindowRect(handle, &mut rect) };
    // What: Treat a zero result as an unreadable rectangle.
    // Why: Placement must not use a zero-sized window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ok === 0) return undefined;
    // ```
    if ok == 0 {
        // What: Return no window rectangle when `GetWindowRect` failed.
        // Why: The caller skips placement on this failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What: Return the rectangle in the shared physical type.
    // Why: The app uses its width and height for placement arithmetic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { left: rect.left, top: rect.top, right: rect.right, bottom: rect.bottom };
    // ```
    return Some(PixelRect {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    });
}

/// What:
///     `fn apply_no_activate_style(handle: HWND)` sets the extended window style
///     bits that keep a window inactive and out of the taskbar.
/// Why:
///     `WS_EX_NOACTIVATE` stops clicks from making the window active,
///     and `WS_EX_TOOLWINDOW` keeps it out of the taskbar and Alt-Tab list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyNoActivateStyle(handle: HWND): void
/// ```
fn apply_no_activate_style(handle: HWND) {
    // What: Read the window's current extended style bits.
    // Why: The new flags are added without clearing winit's existing styles.
    // Gotcha: This is an unsafe foreign call; the handle must be a live window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const oldStyle = unsafe { GetWindowLongPtrW(handle, GWL_EXSTYLE) };
    // ```
    let old_style = unsafe { GetWindowLongPtrW(handle, GWL_EXSTYLE) };
    // What: Add the never-activate and tool-window bits.
    // Why: The window must never take the keyboard and must not appear on the taskbar.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const newStyle = oldStyle | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW;
    // ```
    let no_activate = WS_EX_NOACTIVATE as isize;
    // What: Convert the tool-window bit to the platform integer width.
    // Why: `SetWindowLongPtrW` takes an `isize` style word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const toolWindow = WS_EX_TOOLWINDOW;
    // ```
    let tool_window = WS_EX_TOOLWINDOW as isize;
    // What: Convert the app-window bit to the platform integer width.
    // Why: Winit sets it for normal windows and it asks the taskbar to show a
    //      button, which this pop-up must not have.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const appWindow = WS_EX_APPWINDOW;
    // ```
    let app_window = WS_EX_APPWINDOW as isize;
    // What: Combine the old style without the app-window bit with both new bits.
    // Why: The window stays out of the taskbar and never activates while other
    //      winit styles stay intact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const newStyle = (oldStyle & ~appWindow) | noActivate | toolWindow;
    // ```
    let new_style = (old_style & !app_window) | no_activate | tool_window;
    // What: Write the combined style back to the window.
    // Why: The click-activation change takes effect from this call onward.
    // Gotcha: This is an unsafe foreign call; the value is a style bit mask.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // unsafe { SetWindowLongPtrW(handle, GWL_EXSTYLE, newStyle) };
    // ```
    let _previous = unsafe { SetWindowLongPtrW(handle, GWL_EXSTYLE, new_style) };
}

/// What:
///     `fn place_main_window(title: &str, margin_px: i32) -> Option<PixelRect>` puts
///     the pop-up in the work area's bottom-right corner at topmost order,
///     with the no-activate style.
/// Why:
///     The window opens at the bottom right and must never become active.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placeMainWindow(title: string, marginPx: number): PixelRect | undefined
/// ```
pub fn place_main_window(
    title: &str,
    margin_px: i32,
) -> Option<PixelRect> {
    // What: Find our pop-up window by its unique title.
    // Why: Style and placement calls need its handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = findWindow(title);
    // ```
    let handle = find_window(title)?;
    // What: Apply the never-activate and tool-window extended styles.
    // Why: Clicking the window may not make it active or put it on the taskbar.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // applyNoActivateStyle(handle);
    // ```
    apply_no_activate_style(handle);
    // What: Read the work area the placed main window's corner sits in.
    // Why: The corner is relative to the area above the taskbar.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const work = workArea();
    // ```
    let work = work_area()?;
    // What: Read the window's actual physical rectangle after DPI scaling.
    // Why: The size multiplies the logical design size by the active scale.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rect = windowRect(handle);
    // ```
    let rect = window_rect(handle)?;
    // What: Refuse a zero-sized window rectangle.
    // Why: A window without an area cannot be seen by the person.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (rect.width() <= 0 || rect.height() <= 0) return undefined;
    // ```
    if rect.width() <= 0 || rect.height() <= 0 {
        // What: Report no placed window.
        // Why: The placement retry then keeps waiting or ends with an error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What: Compute the right-aligned x position.
    // Why: The window's right edge keeps the margin from the work area's right.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let x = work.right - rect.width() - marginPx;
    // ```
    let mut x = work.right - rect.width() - margin_px;
    // What: Keep the window on screen when the work area is narrower than it.
    // Why: A clamped position is better than an unreachable window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (x < work.left) x = work.left;
    // ```
    if x < work.left {
        // What: Clamp to the work area's left edge.
        // Why: The window stays fully on screen.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // x = work.left;
        // ```
        x = work.left;
    }
    // What: Compute the bottom-aligned y position above the taskbar.
    // Why: The window's bottom edge keeps the margin from the work area's bottom.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let y = work.bottom - rect.height() - marginPx;
    // ```
    let mut y = work.bottom - rect.height() - margin_px;
    // What: Keep the window below the work area's top edge.
    // Why: A clamped position stays reachable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (y < work.top) y = work.top;
    // ```
    if y < work.top {
        // What: Clamp to the work area's top edge.
        // Why: The window stays fully on screen.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // y = work.top;
        // ```
        y = work.top;
    }
    // What: Move the window to the corner at topmost order without activating it.
    // Why: The initial show already avoided activation, and this call keeps that
    //      while raising the window above other programs.
    // Gotcha: This is an unsafe foreign call; the flags forbid activation and keep
    //         the current size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ok = unsafe { SetWindowPos(handle, HWND_TOPMOST, x, y, 0, 0, SWP_NOACTIVATE | SWP_NOSIZE | SWP_SHOWWINDOW) };
    // ```
    let flags = SWP_NOACTIVATE | SWP_NOSIZE | SWP_SHOWWINDOW;
    // What: Apply the computed position and topmost order.
    // Why: The pop-up must sit above other windows in the corner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ok = unsafe { SetWindowPos(handle, HWND_TOPMOST, x, y, 0, 0, flags) };
    // ```
    let ok = unsafe { SetWindowPos(handle, HWND_TOPMOST, x, y, 0, 0, flags) };
    // What: Treat a zero result as a placement failure.
    // Why: The caller must know the window did not move.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ok === 0) return undefined;
    // ```
    if ok == 0 {
        // What: Return no placed window rectangle when `SetWindowPos` failed.
        // Why: The caller retries or reports that the window never appeared.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What: Ask Windows whether the placed window is actually visible.
    // Why: A hidden window must count as never seen so the program can error instead of answering.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!IsWindowVisible(handle)) return undefined;
    // ```
    let visible = unsafe { IsWindowVisible(handle) };
    // What: Refuse to report success for a hidden window.
    // Why: The retry loop then keeps trying or ends with the startup error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (visible === 0) return undefined;
    // ```
    if visible == 0 {
        // What: Return no placed window.
        // Why: The caller treats a hidden window as not yet shown.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What: Report the window's new physical rectangle.
    // Why: The list placement anchors to the choice buttons inside it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { left: x, top: y, right: x + rect.width(), bottom: y + rect.height() };
    // ```
    return Some(PixelRect {
        left: x,
        top: y,
        right: x + rect.width(),
        bottom: y + rect.height(),
    });
}

/// What:
///     `fn place_list_window(title: &str, x: i32, y: i32) -> Option<PixelRect>` moves
///     a choice list window to the given physical corner,
///     topmost and never active.
/// Why:
///     The list windows are separate windows and need the same no-activate style
///     and topmost order as the pop-up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placeListWindow(title: string, x: number, y: number): PixelRect | undefined
/// ```
pub fn place_list_window(
    title: &str,
    x: i32,
    y: i32,
) -> Option<PixelRect> {
    // What: Find the list window by its unique title.
    // Why: Style and position calls address its handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = findWindow(title);
    // ```
    let handle = find_window(title)?;
    // What: Apply the never-activate and tool-window styles.
    // Why: Clicking a list row may not activate the list window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // applyNoActivateStyle(handle);
    // ```
    apply_no_activate_style(handle);
    // What: Read the list window's physical size after scaling.
    // Why: The caller needs the rectangle to place later positions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rect = windowRect(handle);
    // ```
    let rect = window_rect(handle)?;
    // What: Move the list to the given corner at topmost order without activation.
    // Why: The list must appear above the pop-up and stay inactive.
    // Gotcha: `SWP_NOSIZE` keeps the size Slint chose for the item count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ok = unsafe { SetWindowPos(handle, HWND_TOPMOST, x, y, 0, 0, SWP_NOACTIVATE | SWP_NOSIZE | SWP_SHOWWINDOW) };
    // ```
    let flags = SWP_NOACTIVATE | SWP_NOSIZE | SWP_SHOWWINDOW;
    // What: Apply the position and topmost order.
    // Why: The list window becomes visible above the pop-up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ok = unsafe { SetWindowPos(handle, HWND_TOPMOST, x, y, 0, 0, flags) };
    // ```
    let ok = unsafe { SetWindowPos(handle, HWND_TOPMOST, x, y, 0, 0, flags) };
    // What: Treat a zero result as a placement failure.
    // Why: The caller then reports no list rectangle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ok === 0) return undefined;
    // ```
    if ok == 0 {
        // What: Return no placed list rectangle when `SetWindowPos` failed.
        // Why: The caller can keep the list hidden or leave it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What: Report the moved list's physical rectangle.
    // Why: The app knows the list is on screen at the chosen corner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { left: x, top: y, right: x + rect.width(), bottom: y + rect.height() };
    // ```
    return Some(PixelRect {
        left: x,
        top: y,
        right: x + rect.width(),
        bottom: y + rect.height(),
    });
}

/// What:
///     `fn hide_topmost(title: &str)` removes a helper window from the topmost layer while Slint hides it.
/// Why:
///     A hidden list window must not keep a topmost slot that could affect Z-order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hideTopmost(title: string): void
/// ```
pub fn hide_topmost(title: &str) {
    // What: Find the helper window by title.
    // Why: Hidden windows need no style change if they never existed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = findWindow(title);
    // ```
    let found = find_window(title);
    // What: Move the window out of the topmost layer when found.
    // Why: Hidden helper windows should not hold topmost priority.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (handle) SetWindowPos(handle, HWND_NOTOPMOST, 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_HIDEWINDOW);
    // ```
    if let Some(handle) = found {
        // What: Clear the topmost state without activating or resizing.
        // Why: The list is being hidden by Slint anyway.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // unsafe { SetWindowPos(handle, HWND_NOTOPMOST, 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE); };
        // ```
        let flags = SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE;
        // What: Perform the Z-order change.
        // Why: The hidden helper leaves the topmost layer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // unsafe { SetWindowPos(handle, HWND_NOTOPMOST, 0, 0, 0, 0, flags) };
        // ```
        let _ok = unsafe { SetWindowPos(handle, HWND_NOTOPMOST, 0, 0, 0, 0, flags) };
    }
}

/// What:
///     `fn pointer_position() -> Option<(i32, i32)>` reads the real pointer's physical screen position.
/// Why:
///     Pointer reconciliation and movement checks need where the pointer is even when no Slint callback fired.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pointerPosition(): { x: number; y: number } | undefined
/// ```
pub fn pointer_position() -> Option<(i32, i32)> {
    // What: Prepare zeroed storage for Windows' cursor point.
    // Why: `GetCursorPos` writes the two coordinates through this pointer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let point = { x: 0, y: 0 };
    // ```
    let mut point = POINT {
        x: 0,
        y: 0,
    };
    // What: Ask Windows for the current pointer position.
    // Why: The result is in physical screen pixels.
    // Gotcha: This is an unsafe foreign call; a zero result means the query failed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ok = unsafe { GetCursorPos(&mut point) };
    // ```
    let ok = unsafe { GetCursorPos(&mut point) };
    // What: Treat a zero result as no known pointer position.
    // Why: A failed query must not reconcile against a made-up point.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ok === 0) return undefined;
    // ```
    if ok == 0 {
        // What: Return the absent point.
        // Why: Callers skip reconciliation until Windows answers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What: Return the physical coordinates as a pair.
    // Why: The hit test takes the two axis values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { x: point.x, y: point.y };
    // ```
    return Some((point.x, point.y));
}

/// What:
///     `fn main_window_is_under_point(title, x, y) -> bool` says whether this pop-up is the topmost window at a point.
/// Why:
///     A choice list or another window over the button must clear its pointer rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mainWindowIsUnderPoint(title: string, x: number, y: number): boolean
/// ```
fn main_window_is_under_point(
    title: &str,
    x: i32,
    y: i32,
) -> bool {
    // What: Find our main window by its unique title.
    // Why: The root window under the point must be this exact window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const main = findWindow(title); if (!main) return false;
    // ```
    let main = match find_window(title) {
        // What: Use the found main window handle.
        // Why: The topmost window under the pointer is compared with it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some(value) => value
        // ```
        Some(value) => value,
        // What: Report false when the main window is not found.
        // Why: No button exists to hold a pointer rest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // None => return false
        // ```
        None => return false,
    };
    // What: Build the Win32 point for the topmost lookup.
    // Why: `WindowFromPoint` takes the point by value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const point = { x, y };
    // ```
    let point = POINT {
        x,
        y,
    };
    // What: Ask Windows which window is at the point.
    // Why: A list window or another program may cover the main window.
    // Gotcha: This is an unsafe foreign call; a null result means no window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hit = unsafe { WindowFromPoint(point) };
    // ```
    let hit = unsafe { WindowFromPoint(point) };
    // What: Report false when no window lies at the point.
    // Why: An empty hit cannot be our main window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (hit.isNull()) return false;
    // ```
    if hit.is_null() {
        // What: Return the absent hit.
        // Why: No window means no pointer over the button.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return false;
        // ```
        return false;
    }
    // What: Walk from a child window to its top-level root.
    // Why: The point may hit a child handle belonging to the same top-level window.
    // Gotcha: This is an unsafe foreign call; the handle came from Windows above.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = unsafe { GetAncestor(hit, GA_ROOT) };
    // ```
    let root = unsafe { GetAncestor(hit, GA_ROOT) };
    // What: Compare the root with our main window handle.
    // Why: Only when the pop-up itself is on top does the pointer rest on its button.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return root == main;
    // ```
    return root == main;
}

/// What:
///     `fn pointer_over_action_buttons(title, main_rect) -> (bool, bool)` says whether the real pointer is on Allow or Block.
/// Why:
///     Both readiness painting and pointer reconciliation need the same measured presence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pointerOverActionButtons(title: string, mainRect: PixelRect): [boolean, boolean]
/// ```
pub fn pointer_over_action_buttons(
    title: &str,
    main_rect: PixelRect,
) -> (bool, bool) {
    // What: Read the real pointer position or report neither button.
    // Why: Without a pointer position neither button holds the pointer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const point = cursorPoint(); if (!point) return [false, false];
    // ```
    let point = match pointer_position() {
        // What: Use the measured physical point.
        // Why: The hit test and topmost window check need its coordinates.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some(value) => value
        // ```
        Some(value) => value,
        // What: Report neither button when the cursor query failed.
        // Why: There is no proved pointer presence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // None => return [false, false]
        // ```
        None => return (false, false),
    };
    // What: Check whether this main window is topmost under the pointer.
    // Why: A list or another program over the button means the button is not hovered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!mainWindowIsUnderPoint(title, point.x, point.y)) return [false, false];
    // ```
    if !main_window_is_under_point(title, point.0, point.1) {
        // What: Report neither button under a covering window.
        // Why: A covered button cannot receive or count a pointer click.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [false, false];
        // ```
        return (false, false);
    }
    // What: Hit test the physical point against the main window's button spans.
    // Why: The pure layout helper owns the shared button geometry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const button = actionButtonAt(point.x, point.y, mainRect);
    // ```
    let button = action_button_at(point.0, point.1, main_rect);
    // What: Map the hit button to the Allow and Block presence pair.
    // Why: Reconciliation updates each button's own rest cell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (button) { case 'allow': return [true, false]; case 'block': return [false, true]; default: return [false, false]; }
    // ```
    match button {
        // What: Report Allow under the pointer.
        // Why: Allow's entry follows presence on its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some(ActionButton::Allow) => (true, false)
        // ```
        Some(ActionButton::Allow) => return (true, false),
        // What: Report Block under the pointer.
        // Why: Block's entry follows presence on its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some(ActionButton::Block) => (false, true)
        // ```
        Some(ActionButton::Block) => return (false, true),
        // What: Report neither button for a point outside both.
        // Why: Margins and the gap hold no pointer rest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // None => (false, false)
        // ```
        None => return (false, false),
    }
}
