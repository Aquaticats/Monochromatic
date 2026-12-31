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
//! On X11,
//! Windows and macOS the work area and decoration needed for the inner size are read here.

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
        .and_then(|text| text.parse::<f32>().ok())
        .filter(|value| *value > 0.0)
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
        .and_then(|text| text.parse::<f32>().ok())
        .filter(|value| *value > 0.0)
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
        return available_content_pixels_x11();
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

/// How long an X11 window manager's frame-extents answer is awaited.
/// TODO:
/// measure an Openbox answer and cite it here.
#[cfg(target_os = "linux")]
const FRAME_EXTENTS_ANSWER_WAIT: std::time::Duration = std::time::Duration::from_millis(50);

/// How long one wait between two reads of the X11 answer lasts.
/// TODO:
/// measure an Openbox answer and cite it here.
#[cfg(target_os = "linux")]
const FRAME_EXTENTS_POLL_INTERVAL: std::time::Duration = std::time::Duration::from_millis(1);

/// What:
/// Reads EWMH's `_NET_WORKAREA` of the current desktop and asks the window manager for the frame extents
/// it would put around a new window,
/// then subtracts those extents.
/// Why:
/// X11 reports the free area without the decorations,
/// and `_NET_WORKAREA` spans the desktop;
/// a temporary unmapped window answers the frame extents through `_NET_REQUEST_FRAME_EXTENTS`.
#[cfg(target_os = "linux")]
fn available_content_pixels_x11() -> Option<(u32, u32)> {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::ConnectionExt;
    let (connection, screen_number) = x11rb::connect(None).ok()?;
    let screen = connection.setup().roots.get(screen_number)?;
    let root = screen.root;
    let intern_atom = |name: &[u8]| -> Option<u32> {
        return Some(connection.intern_atom(false, name).ok()?.reply().ok()?.atom);
    };
    let work_area_atom = intern_atom(b"_NET_WORKAREA");
    let (work_width, work_height) = match work_area_atom {
        Some(atom) => {
            let desktop_atom = intern_atom(b"_NET_CURRENT_DESKTOP");
            let desktop: u32 = desktop_atom
                .and_then(|desktop_atom| {
                    let reply = connection
                        .get_property(
                            false,
                            root,
                            desktop_atom,
                            x11rb::protocol::xproto::AtomEnum::CARDINAL,
                            0,
                            1,
                        )
                        .ok()?
                        .reply()
                        .ok()?;
                    return reply.value32()?.next();
                })
                .unwrap_or(0);
            let offset = desktop.checked_mul(4)?;
            let reply = connection
                .get_property(
                    false,
                    root,
                    atom,
                    x11rb::protocol::xproto::AtomEnum::CARDINAL,
                    offset,
                    4,
                )
                .ok()?
                .reply()
                .ok()?;
            let mut values = reply.value32()?;
            let (_x, _y, width, height) = (
                values.next()?,
                values.next()?,
                values.next()?,
                values.next()?,
            );
            (width, height)
        }
        None => (
            u32::from(screen.width_in_pixels),
            u32::from(screen.height_in_pixels),
        ),
    };
    if work_width == 0 || work_height == 0 {
        return None;
    }
    let (left, right, top, bottom) = frame_extents_x11(&connection, root).unwrap_or((0, 0, 0, 0));
    return Some((
        work_width.saturating_sub(left.saturating_add(right)),
        work_height.saturating_sub(top.saturating_add(bottom)),
    ));
}

/// What:
/// Asks the X11 window manager for the frame extents it would give an unmapped temporary window.
/// Why:
/// `_NET_FRAME_EXTENTS` is only set on a mapped window by itself;
/// `_NET_REQUEST_FRAME_EXTENTS` is EWMH's question for a window before it is shown.
#[cfg(target_os = "linux")]
fn frame_extents_x11(
    connection: &x11rb::rust_connection::RustConnection,
    root: u32,
) -> Option<(u32, u32, u32, u32)> {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{
        AtomEnum,
        ClientMessageEvent,
        ConnectionExt,
        CreateWindowAux,
        EventMask,
        WindowClass,
    };
    let intern_atom = |name: &[u8]| -> Option<u32> {
        return Some(connection.intern_atom(false, name).ok()?.reply().ok()?.atom);
    };
    let frame_extents_atom = intern_atom(b"_NET_FRAME_EXTENTS")?;
    let wm_check_atom = intern_atom(b"_NET_SUPPORTING_WM_CHECK")?;
    let wm_check = connection
        .get_property(false, root, wm_check_atom, AtomEnum::WINDOW, 0, 1)
        .ok()?
        .reply()
        .ok()?;
    if wm_check.value32()?.next().is_none() {
        return Some((0, 0, 0, 0));
    }
    let request_atom = intern_atom(b"_NET_REQUEST_FRAME_EXTENTS")?;
    let temporary_window = connection.generate_id().ok()?;
    connection
        .create_window(
            0,
            temporary_window,
            root,
            0,
            0,
            1,
            1,
            0,
            WindowClass::INPUT_OUTPUT,
            0,
            &CreateWindowAux::new().event_mask(EventMask::PROPERTY_CHANGE),
        )
        .ok()?;
    let request = ClientMessageEvent::new(32, temporary_window, request_atom, [0u32; 5]);
    connection
        .send_event(
            false,
            root,
            EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
            request,
        )
        .ok()?;
    connection.flush().ok()?;
    let deadline = std::time::Instant::now().checked_add(FRAME_EXTENTS_ANSWER_WAIT)?;
    let mut extents = None;
    while std::time::Instant::now() < deadline {
        if let Ok(cookie) = connection.get_property(
            false,
            temporary_window,
            frame_extents_atom,
            AtomEnum::CARDINAL,
            0,
            4,
        ) {
            if let Ok(reply) = cookie.reply() {
                if let Some(mut values) = reply.value32() {
                    if let (Some(left), Some(right), Some(top), Some(bottom)) =
                        (values.next(), values.next(), values.next(), values.next())
                    {
                        extents = Some((left, right, top, bottom));
                        break;
                    }
                }
            }
        }
        std::thread::sleep(FRAME_EXTENTS_POLL_INTERVAL);
    }
    let _ = connection.destroy_window(temporary_window);
    let _ = connection.flush();
    return Some(extents.unwrap_or((0, 0, 0, 0)));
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
