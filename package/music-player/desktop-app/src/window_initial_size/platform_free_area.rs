//! What:
//! Reads the free area of the primary screen on X11,
//! Windows and macOS,
//! with the title bar and frame removed,
//! and answers the physical pixels a window's content may take there.
//! Why:
//! each system exposes that area through a different API,
//! while the fitting rules in `window_initial_size.rs` need only the resulting size.

/// What:
/// The physical pixel size a window's content may take inside the primary screen's free area,
/// with any title bar or frame removed.
/// Why:
/// The startup hook only needs the size;
/// `os_scale` lets Windows and macOS turn their decorated-frame measurements into physical pixels.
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
/// Interns one X11 atom name on `connection` and answers the atom number the server assigned it.
/// Why:
/// both X11 readers need several atom numbers,
/// and one named function replaces the closure they each wrote for the same request.
/// `None` means the connection failed before it answered.
#[cfg(target_os = "linux")]
fn intern_atom_x11(
    connection: &x11rb::rust_connection::RustConnection,
    name: &[u8],
) -> Option<u32> {
    /// Import the X11 request extension that carries `intern_atom`.
    use x11rb::protocol::xproto::ConnectionExt;
    return Some(connection.intern_atom(false, name).ok()?.reply().ok()?.atom);
}

/// What:
/// Reads the number of the desktop currently on screen from the root window's `_NET_CURRENT_DESKTOP` property.
/// Why:
/// `_NET_WORKAREA` holds one work area per desktop,
/// and this number chooses the offset of the one on screen.
/// `None` means the window manager did not answer that property.
#[cfg(target_os = "linux")]
fn current_desktop_index_x11(
    connection: &x11rb::rust_connection::RustConnection,
    root: u32,
    current_desktop_atom: u32,
) -> Option<u32> {
    /// Import the X11 request extension that carries `get_property`.
    use x11rb::protocol::xproto::ConnectionExt;
    let reply = connection
        .get_property(
            false,
            root,
            current_desktop_atom,
            x11rb::protocol::xproto::AtomEnum::CARDINAL,
            0,
            1,
        )
        .ok()?
        .reply()
        .ok()?;
    return reply.value32()?.next();
}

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
    /// Import the X11 connection trait for `setup`,
    /// whose root window this function reads.
    use x11rb::connection::Connection;
    /// Import the X11 request extension that carries `intern_atom` and `get_property`.
    use x11rb::protocol::xproto::ConnectionExt;
    let (connection, screen_number) = x11rb::connect(None).ok()?;
    let screen = connection.setup().roots.get(screen_number)?;
    let root = screen.root;
    let work_area_atom = intern_atom_x11(&connection, b"_NET_WORKAREA");
    let (work_width, work_height) = match work_area_atom {
        Some(atom) => {
            let desktop_atom = intern_atom_x11(&connection, b"_NET_CURRENT_DESKTOP");
            let desktop: u32 = match desktop_atom {
                Some(current_desktop_atom) => {
                    current_desktop_index_x11(&connection, root, current_desktop_atom).unwrap_or(0)
                }
                None => 0,
            };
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
    /// Import the X11 connection trait for `generate_id` and `flush` on the connection.
    use x11rb::connection::Connection;
    /// Import the X11 protocol items this function names:
    /// the property integer type and extension trait,
    /// the client message and its event mask,
    /// the window class,
    /// and the creation options of the temporary window.
    use x11rb::protocol::xproto::{
        AtomEnum,
        ClientMessageEvent,
        ConnectionExt,
        CreateWindowAux,
        EventMask,
        WindowClass,
    };
    let frame_extents_atom = intern_atom_x11(connection, b"_NET_FRAME_EXTENTS")?;
    let wm_check_atom = intern_atom_x11(connection, b"_NET_SUPPORTING_WM_CHECK")?;
    let wm_check = connection
        .get_property(false, root, wm_check_atom, AtomEnum::WINDOW, 0, 1)
        .ok()?
        .reply()
        .ok()?;
    if wm_check.value32()?.next().is_none() {
        return Some((0, 0, 0, 0));
    }
    let request_atom = intern_atom_x11(connection, b"_NET_REQUEST_FRAME_EXTENTS")?;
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
            x11rb::protocol::xproto::AtomEnum::CARDINAL,
            0,
            4,
        ) && let Ok(reply) = cookie.reply()
            && let Some(mut values) = reply.value32()
            && let (Some(left), Some(right), Some(top), Some(bottom)) =
                (values.next(), values.next(), values.next(), values.next())
        {
            extents = Some((left, right, top, bottom));
            break;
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
