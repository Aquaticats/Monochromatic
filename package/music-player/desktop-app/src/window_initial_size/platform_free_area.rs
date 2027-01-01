//! What:
//! Reads the free area of the primary screen on Windows and macOS,
//! with the title bar and frame removed,
//! and answers the physical pixels a window's content may take there.
//! Why:
//! each system exposes that area through a different API,
//! while the fitting rules in `window_initial_size.rs` need only the resulting size.
//! On Linux the new window gets its free area from Wayland's first configure alone.

/// What:
/// The physical pixel size a window's content may take inside the primary screen's free area,
/// with any title bar or frame removed.
/// Why:
/// The startup hook only needs the size;
/// `os_scale` lets Windows and macOS turn their decorated-frame measurements into physical pixels.
/// On Linux Wayland's first configure gives the bounds,
/// so no size is read here.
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
    /// Import the Windows rectangle record that holds the work area and the frame.
    use windows::Win32::Foundation::RECT;
    /// Import the call that grows a client rectangle by a window's frame at one DPI.
    use windows::Win32::UI::HiDpi::AdjustWindowRectExForDpi;
    /// Import the work-area query,
    /// its flag type,
    /// the window styles winit gives a decorated resizable window,
    /// and the extended styles the player adds.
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
    /// Import the screen and window types whose frame query gives the title-bar size.
    use objc2_app_kit::{
        NSScreen,
        NSWindow,
        NSWindowStyleMask,
    };
    /// Import the point and rectangle values the screen frame is built from,
    /// and the token that keeps this AppKit call on the main thread.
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
