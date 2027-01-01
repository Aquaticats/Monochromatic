//! What:
//! Chooses the content size of a window before its first show,
//! so it never starts taller or wider than the free area of the screen it opens on.
//! Why:
//! The window's preferred size (480 by 600 logical units) becomes 900 pixels tall at a 150 % scale,
//! which is taller than a 1280 by 800 screen and puts the lower controls off the screen (issue 7354).
//! On Wayland the compositor reports the free area,
//! title bar included,
//! only in its first configure;
//! winit enforces those bounds on an initial size the window already has,
//! while Slint's own first-show resize would replace it afterwards.
//! Setting the size explicitly before the window exists stops that resize and keeps the bounds.
//! Once the native window exists,
//! its compositor-clamped physical size is copied into Slint before Slint's timers run,
//! because the screen's scale arrives with that window and Slint would otherwise keep the preferred size at the new scale.
//! On Windows and macOS the work area and decoration needed for the inner size are read here.

/// What:
/// The fitted Slint logical size of a new window.
/// Why:
/// The startup hook hands it to `Window::set_size`.
pub struct FittedWindowSize {
    /// Width in Slint logical units.
    pub width: f32,
    /// Height in Slint logical units.
    pub height: f32,
}

/// What:
/// The scale factor Slint uses:
/// its `SLINT_SCALE_FACTOR` override when that names a positive number,
/// otherwise the operating system's scale.
/// Why:
/// The override changes how many physical pixels one Slint logical unit takes,
/// so a work area in pixels must be divided by this factor,
/// not by the OS scale.
pub fn slint_scale_factor(os_scale: f64) -> f64 {
    let override_text = std::env::var("SLINT_SCALE_FACTOR").ok();
    return slint_scale_factor_from_text(os_scale, override_text.as_deref());
}

/// What:
/// Slint's `SLINT_SCALE_FACTOR` override when it names a positive number.
/// Why:
/// On Wayland before the compositor reports its scale,
/// the hook must know whether Slint's scale comes from the override,
/// because the override converts a logical size to physical pixels at window creation.
pub fn slint_scale_factor_override() -> Option<f64> {
    let override_text = std::env::var("SLINT_SCALE_FACTOR").ok();
    let parsed = override_text
        .as_deref()
        .and_then(|text| return text.parse::<f32>().ok())
        .filter(|value| return *value > 0.0)
        .map(f64::from);
    return parsed;
}

/// What:
/// `slint_scale_factor` with the environment text passed in,
/// for tests.
/// Why:
/// Reading the process environment in a test would race with other tests.
fn slint_scale_factor_from_text(
    os_scale: f64,
    override_text: Option<&str>,
) -> f64 {
    let override_scale = override_text
        .and_then(|text| return text.parse::<f32>().ok())
        .filter(|value| return *value > 0.0)
        .map(f64::from);
    return override_scale.unwrap_or(os_scale);
}

/// What:
/// Clamps the preferred logical size to the available pixels divided by `slint_scale`.
/// `available_pixels` is `None` when the platform does not report a free area before the window opens;
/// then the preferred size is returned unchanged and the compositor's first configure decides,
/// whose clamped size the startup hook copies into Slint once the native window exists.
/// Why:
/// The rounding is down so the resulting physical size cannot be one pixel past the free area.
pub fn fitted_size(
    preferred_width: f32,
    preferred_height: f32,
    available_pixels: Option<(u32, u32)>,
    slint_scale: f64,
) -> FittedWindowSize {
    let Some((available_width, available_height)) = available_pixels else {
        return FittedWindowSize {
            width: preferred_width,
            height: preferred_height,
        };
    };
    if slint_scale <= 0.0 || available_width == 0 || available_height == 0 {
        return FittedWindowSize {
            width: preferred_width,
            height: preferred_height,
        };
    }
    let max_width = ((f64::from(available_width) / slint_scale).floor() as f32).max(1.0);
    let max_height = ((f64::from(available_height) / slint_scale).floor() as f32).max(1.0);
    return FittedWindowSize {
        width: preferred_width.min(max_width),
        height: preferred_height.min(max_height),
    };
}

/// What:
/// The physical pixel size a window's content may take inside the primary screen's free area,
/// with any title bar or frame removed.
/// Why:
/// The startup hook only needs the size;
/// `os_scale` lets Windows and macOS turn their
/// decorated-frame measurements into physical pixels.
pub fn available_content_pixels(os_scale: f64) -> Option<(u32, u32)> {
    #[cfg(target_os = "linux")]
    {
        let _ = os_scale;
        return None;
    }
    #[cfg(windows)]
    {
        return available_content_pixels_windows(os_scale);
    }
    #[cfg(target_os = "macos")]
    {
        return available_content_pixels_macos(os_scale);
    }
    #[cfg(not(any(target_os = "linux", windows, target_os = "macos")))]
    {
        let _ = os_scale;
        return None;
    }
}

/// What:
/// Reads Windows' primary work area with `SPI_GETWORKAREA` and subtracts the frame that
/// `AdjustWindowRectExForDpi` adds to the styles winit gives a decorated resizable Slint window.
/// Why:
/// The work area excludes the taskbar but not the title bar;
/// the frame calculation converts a client rectangle into the outer rectangle for the current DPI.
#[cfg(windows)]
fn available_content_pixels_windows(os_scale: f64) -> Option<(u32, u32)> {
    use windows::Win32::Foundation::RECT;
    use windows::Win32::UI::HiDpi::AdjustWindowRectExForDpi;
    use windows::Win32::UI::WindowsAndMessaging::{
        SPI_GETWORKAREA,
        SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
        SystemParametersInfoW,
        WS_EX_ACCEPTFILES,
        WS_EX_APPWINDOW,
        WS_EX_WINDOWEDGE,
        WS_OVERLAPPEDWINDOW,
    };
    let mut work_area = RECT::default();
    unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(std::ptr::addr_of_mut!(work_area).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    }
    .ok()?;
    let work_width = u32::try_from(work_area.right - work_area.left).ok()?;
    let work_height = u32::try_from(work_area.bottom - work_area.top).ok()?;
    if work_width == 0 || work_height == 0 {
        return None;
    }
    let mut frame = RECT {
        left: 0,
        top: 0,
        right: i32::try_from(work_width).ok()?,
        bottom: i32::try_from(work_height).ok()?,
    };
    let dpi = (os_scale * 96.0).round().max(1.0) as u32;
    let ex_style = WS_EX_WINDOWEDGE | WS_EX_ACCEPTFILES | WS_EX_APPWINDOW;
    unsafe { AdjustWindowRectExForDpi(&mut frame, WS_OVERLAPPEDWINDOW, false, ex_style, dpi) }
        .ok()?;
    let frame_width = u32::try_from(frame.right - frame.left).ok()?;
    let frame_height = u32::try_from(frame.bottom - frame.top).ok()?;
    let extra_width = frame_width.saturating_sub(work_width);
    let extra_height = frame_height.saturating_sub(work_height);
    return Some((
        work_width.saturating_sub(extra_width),
        work_height.saturating_sub(extra_height),
    ));
}

/// What:
/// Reads macOS's main screen `visibleFrame` and subtracts the frame of a titled,
/// resizable window.
/// Why:
/// `visibleFrame` excludes the menu bar and Dock in points;
/// `frameRectForContentRect:styleMask:` supplies the title bar height for the style Slint uses.
#[cfg(target_os = "macos")]
fn available_content_pixels_macos(os_scale: f64) -> Option<(u32, u32)> {
    use objc2_app_kit::{
        NSScreen,
        NSWindow,
        NSWindowStyleMask,
    };
    use objc2_foundation::{
        MainThreadMarker,
        NSPoint,
        NSRect,
        NSSize,
    };
    let main_thread = MainThreadMarker::new()?;
    let screen = NSScreen::mainScreen(main_thread)?;
    let visible = screen.visibleFrame();
    let content = NSRect::new(
        NSPoint::new(0.0, 0.0),
        NSSize::new(visible.size.width, visible.size.height),
    );
    let style = NSWindowStyleMask::Titled
        | NSWindowStyleMask::Closable
        | NSWindowStyleMask::Miniaturizable
        | NSWindowStyleMask::Resizable;
    let frame = NSWindow::frameRectForContentRect_styleMask(content, style, main_thread);
    let extra_width = (frame.size.width - visible.size.width).max(0.0);
    let extra_height = (frame.size.height - visible.size.height).max(0.0);
    let width_points = (visible.size.width - extra_width).max(0.0);
    let height_points = (visible.size.height - extra_height).max(0.0);
    let width = (width_points * os_scale).floor();
    let height = (height_points * os_scale).floor();
    if width <= 0.0 || height <= 0.0 {
        return None;
    }
    return Some((width as u32, height as u32));
}

/// Tests of the pure fitting and scale rules.
#[cfg(test)]
#[path = "window_initial_size_tests.rs"]
mod tests;
