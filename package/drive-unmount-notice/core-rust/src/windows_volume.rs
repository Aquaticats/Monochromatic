//! The volume behind the hidden window:
//! its names,
//! the handle and registrations,
//! and looking where it is.

/// Import the record of the watched drive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Watched } from './state.ts';
/// ```
use crate::state::Watched;
/// Import conversion between paths and Windows text.
/// What:
///     `OsStrExt` gives a path as 16-bit units,
/// the text Windows takes.
/// Why:
///     Every call here has the 16-bit form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from(text, 'utf16le');
/// ```
use std::os::windows::ffi::OsStrExt;
/// Import the owned path type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;
/// Import the Windows types and calls for volumes and device registrations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import koffi from 'koffi';
/// ```
use windows_sys::Win32::{
    Foundation::{
        CloseHandle,
        HANDLE,
        HWND,
        INVALID_HANDLE_VALUE,
    },
    Storage::FileSystem::{
        CreateFileW,
        FILE_SHARE_DELETE,
        FILE_SHARE_READ,
        FILE_SHARE_WRITE,
        GetVolumePathNamesForVolumeNameW,
        OPEN_EXISTING,
    },
    System::Ioctl::GUID_DEVINTERFACE_VOLUME,
    UI::WindowsAndMessaging::{
        DBT_DEVTYP_DEVICEINTERFACE,
        DBT_DEVTYP_HANDLE,
        DEV_BROADCAST_DEVICEINTERFACE_W,
        DEV_BROADCAST_HANDLE,
        DEVICE_NOTIFY_WINDOW_HANDLE,
        HDEVNOTIFY,
        KillTimer,
        RegisterDeviceNotificationW,
        UnregisterDeviceNotification,
    },
};

/// Room for a path or a volume name,
/// in 16-bit units;
/// Windows' classic `MAX_PATH` is 260 and a volume name 49.
pub(crate) const NAME_ROOM: usize = 1024;

/// The one timer of the window.
pub(crate) const TIMER: usize = 1;
/// How often,
/// after a volume arrived,
/// to look again whether the watched one has its mount point back:
/// Windows announces the volume before the mount manager has put it at its folder,
/// and a folder mount is not announced by itself.
pub(crate) const LOOK_AGAIN_MILLISECONDS: u32 = 500;
/// How many such looks follow one arrival,
/// which makes ten seconds.
/// The trial on a virtual disk had the mount point back within the four seconds it waits after attaching;
/// ten leaves room for a slow drive.
/// An arrival of another volume starts the count again.
pub(crate) const LOOKS: u32 = 20;

/// What the window thread knows.
pub(crate) struct State {
    /// The record of the drive.
    pub(crate) watched: Watched,
    /// The volume's lasting name,
    /// `\\?\Volume{..}\`,
    /// ending in a zero.
    pub(crate) volume: Vec<u16>,
    /// The open volume handle,
    /// while one is held.
    pub(crate) handle: Option<HANDLE>,
    /// The registration for that handle;
    /// it outlives the handle so that "called off" still arrives.
    pub(crate) registration: Option<HDEVNOTIFY>,
    /// The window.
    pub(crate) window: HWND,
    /// Looks still to come after an arrival.
    pub(crate) looks_left: u32,
}

/// Windows text:
/// 16-bit units ending in a zero.
pub(crate) fn wide(text: &std::ffi::OsStr) -> Vec<u16> {
    return text.encode_wide().chain(Some(0)).collect();
}

/// The text before the first zero.
pub(crate) fn from_wide(units: &[u16]) -> PathBuf {
    // What: the `while` loop stops at the first zero; `end` is how many units stand before it.
    // Why: Windows ends its text with a zero.
    let mut end: usize = 0;
    while end < units.len() && units[end] != 0 {
        end += 1;
    }
    // What: `from_wide` of the extension trait turns 16-bit units back into OS text.
    // Why: a path is kept as a path.
    let text = <std::ffi::OsString as std::os::windows::ffi::OsStringExt>::from_wide(&units[..end]);
    return PathBuf::from(text);
}

/// The first folder or drive letter the volume is mounted at,
/// or nothing when it is mounted nowhere.
pub(crate) fn mounted_at(volume: &[u16]) -> Option<PathBuf> {
    let mut names = [0u16; NAME_ROOM];
    let mut used = 0u32;
    // What: `unsafe` marks a call the compiler cannot check; the buffer and its length are given together.
    // Why: this is how Windows is called.
    let found = unsafe {
        GetVolumePathNamesForVolumeNameW(
            volume.as_ptr(),
            names.as_mut_ptr(),
            names.len() as u32,
            &mut used,
        )
    };
    if found == 0 || names[0] == 0 {
        return None;
    }
    return Some(from_wide(&names));
}

/// Open the volume with no rights to its contents,
/// sharing everything,
/// and register it.
/// Holding this does not refuse an eject by itself,
/// and it is let go when the eject is asked about.
pub(crate) fn hold(state: &mut State) -> Result<(), String> {
    let_go(state);
    // The name without its final backslash is the volume itself; with it, the root folder.
    // What: `into_os_string` and `encode_wide` turn the name back into 16-bit units, without the zero.
    // Why: the last unit, the backslash, is then taken off and the zero put back.
    let mut device: Vec<u16> = from_wide(&state.volume)
        .into_os_string()
        .encode_wide()
        .collect();
    device.pop();
    device.push(0);
    let handle = unsafe {
        CreateFileW(
            device.as_ptr(),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            std::ptr::null(),
            OPEN_EXISTING,
            0,
            std::ptr::null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return Err(format!(
            "cannot open the volume: {}",
            std::io::Error::last_os_error()
        ));
    }
    state.handle = Some(handle);
    // What: `zeroed` makes the C record all zero; its size, kind and handle are then filled in.
    // Why: that is the filter for "tell me about this handle's device".
    let mut filter: DEV_BROADCAST_HANDLE = unsafe { std::mem::zeroed() };
    filter.dbch_size = std::mem::size_of::<DEV_BROADCAST_HANDLE>() as u32;
    filter.dbch_devicetype = DBT_DEVTYP_HANDLE;
    filter.dbch_handle = handle;
    let registration = unsafe {
        RegisterDeviceNotificationW(
            state.window,
            std::ptr::from_ref(&filter).cast(),
            DEVICE_NOTIFY_WINDOW_HANDLE,
        )
    };
    if registration.is_null() {
        return Err(format!(
            "cannot ask to be told: {}",
            std::io::Error::last_os_error()
        ));
    }
    state.registration = Some(registration);
    return Ok(());
}

/// Close the handle,
/// keeping the registration.
pub(crate) fn close(state: &mut State) {
    // What: `take` moves the value out and leaves `None`.
    // Why: a handle must be closed once.
    if let Some(handle) = state.handle.take()
        && unsafe { CloseHandle(handle) } == 0
    {
        tracing::warn!(
            tag = "driveUnmountNotice",
            "closing the volume handle failed"
        );
    }
}

/// Close the handle and end the registration.
pub(crate) fn let_go(state: &mut State) {
    close(state);
    if let Some(registration) = state.registration.take()
        && unsafe { UnregisterDeviceNotification(registration) } == 0
    {
        tracing::warn!(
            tag = "driveUnmountNotice",
            "ending the device registration failed"
        );
    }
}

/// See where the watched volume is mounted now,
/// and take the handle again when it came back.
pub(crate) fn look(state: &mut State) {
    let now = mounted_at(&state.volume);
    let back = now.is_some() && state.watched.mounted_at().is_none();
    if now.is_none() {
        let_go(state);
    }
    if back && let Err(reason) = hold(state) {
        tracing::warn!(
            tag = "driveUnmountNotice",
            reason,
            "cannot watch the volume again"
        );
    }
    state.watched.seen_at(now);
}

/// One tick after an arrival.
pub(crate) fn tick(state: &mut State) {
    if state.watched.mounted_at().is_none() {
        look(state);
    }
    state.looks_left = state.looks_left.saturating_sub(1);
    if (state.looks_left == 0 || state.watched.mounted_at().is_some())
        && unsafe { KillTimer(state.window, TIMER) } == 0
    {
        tracing::debug!(tag = "driveUnmountNotice", "the timer was already gone");
    }
}

/// Ask to be told whenever any volume comes or goes,
/// with or without a drive letter.
/// The plain announcement every window gets speaks only of drive letters.
pub(crate) fn hear_of_volumes(window: HWND) -> Result<HDEVNOTIFY, String> {
    let mut filter: DEV_BROADCAST_DEVICEINTERFACE_W = unsafe { std::mem::zeroed() };
    filter.dbcc_size = std::mem::size_of::<DEV_BROADCAST_DEVICEINTERFACE_W>() as u32;
    filter.dbcc_devicetype = DBT_DEVTYP_DEVICEINTERFACE;
    filter.dbcc_classguid = GUID_DEVINTERFACE_VOLUME;
    let registration = unsafe {
        RegisterDeviceNotificationW(
            window,
            std::ptr::from_ref(&filter).cast(),
            DEVICE_NOTIFY_WINDOW_HANDLE,
        )
    };
    if registration.is_null() {
        return Err(format!(
            "cannot ask about volumes: {}",
            std::io::Error::last_os_error()
        ));
    }
    return Ok(registration);
}
