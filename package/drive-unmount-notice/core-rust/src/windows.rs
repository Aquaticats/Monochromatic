//! Windows:
//! a hidden window registers a handle to the volume and is asked before an eject.
//! The handle is let go when the question comes,
//! before anything else.
//! A pulled cable brings no question,
//! only the news afterwards.
//! The window is a top-level one that is never shown:
//! a "message-only" window would not receive the announcements of volumes coming and going.
//! One thread owns the window,
//! its handles and the record.

/// Import what a caller is told.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Notice } from './notice.ts';
/// ```
use crate::notice::Notice;
/// Import the record of the watched drive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Watched } from './state.ts';
/// ```
use crate::state::Watched;
/// Import the meaning of device messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { changeOf, Change } from './windows_change.ts';
/// ```
use crate::windows_change::{
    Change,
    change_of,
};
/// Import a slot that can be changed through a shared reference.
/// What:
///     `RefCell<T>` checks at run time that only one place changes the value at a time.
/// Why:
///     The window function gets no argument of ours,
/// so the record lives in a per-thread slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let state: State | undefined;
/// ```
use std::cell::RefCell;
/// Import conversion to Windows text.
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
/// Import paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the queue between threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new MessageChannel();
/// ```
use std::sync::mpsc::{
    self,
    Sender,
};
/// Import lengths of time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number;
/// ```
use std::time::Duration;
/// Import the Windows types and calls.
/// What:
///     `windows-sys` is Microsoft's own declaration of the Windows API,
/// with nothing added.
/// Why:
///     The window,
/// the registration and the volume names are all plain system calls.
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
        LPARAM,
        LRESULT,
        WPARAM,
    },
    Storage::FileSystem::{
        CreateFileW,
        FILE_SHARE_DELETE,
        FILE_SHARE_READ,
        FILE_SHARE_WRITE,
        GetVolumeNameForVolumeMountPointW,
        GetVolumePathNameW,
        GetVolumePathNamesForVolumeNameW,
        OPEN_EXISTING,
    },
    System::{
        Ioctl::GUID_DEVINTERFACE_VOLUME,
        LibraryLoader::GetModuleHandleW,
    },
    UI::WindowsAndMessaging::{
        CreateWindowExW,
        DBT_DEVTYP_DEVICEINTERFACE,
        DBT_DEVTYP_HANDLE,
        DEV_BROADCAST_DEVICEINTERFACE_W,
        DEV_BROADCAST_HANDLE,
        DEV_BROADCAST_HDR,
        DEVICE_NOTIFY_WINDOW_HANDLE,
        DefWindowProcW,
        DestroyWindow,
        DispatchMessageW,
        GetMessageW,
        HDEVNOTIFY,
        KillTimer,
        MSG,
        PostMessageW,
        PostQuitMessage,
        RegisterClassW,
        RegisterDeviceNotificationW,
        SetTimer,
        UnregisterDeviceNotification,
        WM_CLOSE,
        WM_DESTROY,
        WM_DEVICECHANGE,
        WM_TIMER,
        WNDCLASSW,
    },
};

/// Room for a path or a volume name,
/// in 16-bit units;
/// Windows' classic `MAX_PATH` is 260 and a volume name 49.
const NAME_ROOM: usize = 1024;

/// The one timer of the window.
const TIMER: usize = 1;
/// How often,
/// after a volume arrived,
/// to look again whether the watched one has its mount point back:
/// Windows announces the volume before the mount manager has put it at its folder,
/// and a folder mount
/// is not announced by itself.
const LOOK_AGAIN_MILLISECONDS: u32 = 500;
/// How many such looks follow one arrival,
/// which makes ten seconds.
/// The trial on a virtual disk had the mount point back within the four seconds it waits after attaching;
/// ten leaves room for a slow drive.
/// An arrival of another volume starts the count again.
const LOOKS: u32 = 20;

/// What the window thread knows.
struct State {
    /// The record of the drive.
    watched: Watched,
    /// The volume's lasting name,
    /// `\\?\Volume{..}\`,
    /// ending in a zero.
    volume: Vec<u16>,
    /// The open volume handle,
    /// while one is held.
    handle: Option<HANDLE>,
    /// The registration for that handle;
    /// it outlives the handle so that "called off" still arrives.
    registration: Option<HDEVNOTIFY>,
    /// The window.
    window: HWND,
    /// Looks still to come after an arrival.
    looks_left: u32,
}

thread_local! {
    /// The window thread's record.
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

/// Windows text:
/// 16-bit units ending in a zero.
fn wide(text: &std::ffi::OsStr) -> Vec<u16> {
    return text.encode_wide().chain(Some(0)).collect();
}

/// The text before the first zero.
fn from_wide(units: &[u16]) -> PathBuf {
    let end = units
        .iter()
        .position(|unit| return *unit == 0)
        .unwrap_or(units.len());
    // What: `from_wide` of the extension trait turns 16-bit units back into OS text.
    // Why: a path is kept as a path.
    let text = <std::ffi::OsString as std::os::windows::ffi::OsStringExt>::from_wide(&units[..end]);
    return PathBuf::from(text);
}

/// The first folder or drive letter the volume is mounted at,
/// or nothing when it is mounted nowhere.
fn mounted_at(volume: &[u16]) -> Option<PathBuf> {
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
fn hold(state: &mut State) -> Result<(), String> {
    let_go(state);
    // The name without its final backslash is the volume itself; with it, the root folder.
    let mut device: Vec<u16> = state
        .volume
        .iter()
        .copied()
        .take_while(|unit| return *unit != 0)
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
fn close(state: &mut State) {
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
fn let_go(state: &mut State) {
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
fn look(state: &mut State) {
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
fn tick(state: &mut State) {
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
fn hear_of_volumes(window: HWND) -> Result<HDEVNOTIFY, String> {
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

/// Act on one device message.
fn act(
    state: &mut State,
    change: Change,
) {
    match change {
        Change::Asked => {
            close(state);
            // Blocks until the caller answers or the deadline passes; the grant follows.
            state.watched.removal_asked(true);
        }
        Change::CalledOff => {
            if let Err(reason) = hold(state) {
                tracing::warn!(
                    tag = "driveUnmountNotice",
                    reason,
                    "cannot watch the volume again"
                );
            }
            state.watched.removal_cancelled();
        }
        Change::Gone => {
            let_go(state);
            state.watched.seen_at(None);
        }
        Change::Look => {
            // A volume came or went. Look now, and if the watched one is away, a few more times.
            state.looks_left = LOOKS;
            if unsafe { SetTimer(state.window, TIMER, LOOK_AGAIN_MILLISECONDS, None) } == 0 {
                tracing::warn!(
                    tag = "driveUnmountNotice",
                    "cannot set the timer that looks again"
                );
            }
            look(state);
        }
    }
}

/// What:
///     The function Windows calls for each message of the window;
///     `extern "system"` is Windows' calling form.
/// Why:
///     Device messages arrive here.
///     Returning 1 (`TRUE`) grants a removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// window.addEventListener('message', handle);
/// ```
unsafe extern "system" fn procedure(
    window: HWND,
    message: u32,
    first: WPARAM,
    second: LPARAM,
) -> LRESULT {
    if message == WM_DESTROY {
        unsafe { PostQuitMessage(0) };
        return 0;
    }
    if message == WM_TIMER {
        STATE.with_borrow_mut(|slot| {
            if let Some(state) = slot.as_mut() {
                tick(state);
            }
        });
        return 0;
    }
    if message != WM_DEVICECHANGE || second == 0 {
        return unsafe { DefWindowProcW(window, message, first, second) };
    }
    // What: `*(second as *const T)` reads the record Windows points to.
    // Why: every device message of these kinds starts with this header.
    let header = unsafe { &*(second as *const DEV_BROADCAST_HDR) };
    let kind = header.dbch_devicetype;
    STATE.with_borrow_mut(|slot| {
        let Some(state) = slot.as_mut() else {
            return;
        };
        let ours = kind == DBT_DEVTYP_HANDLE
            && state.registration
                == Some(unsafe { &*(second as *const DEV_BROADCAST_HANDLE) }.dbch_hdevnotify);
        if (ours || kind == DBT_DEVTYP_DEVICEINTERFACE)
            && let Some(change) = change_of(first, ours)
        {
            act(state, change);
        }
    });
    return 1;
}

/// Make the window and register the volume,
/// then serve messages until the window is closed.
fn serve(
    volume: Vec<u16>,
    watched: Watched,
    ready: &Sender<Result<usize, String>>,
) {
    let class_name = wide(std::ffi::OsStr::new("monochromatic-drive-unmount-notice"));
    let window = unsafe {
        let instance = GetModuleHandleW(std::ptr::null());
        let mut class: WNDCLASSW = std::mem::zeroed();
        class.lpfnWndProc = Some(procedure);
        class.hInstance = instance;
        class.lpszClassName = class_name.as_ptr();
        // A second watch finds the class already registered, which is fine; creating the window tells.
        RegisterClassW(&class);
        CreateWindowExW(
            0,
            class_name.as_ptr(),
            class_name.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            instance,
            std::ptr::null(),
        )
    };
    let started = if window.is_null() {
        Err(format!(
            "cannot make a window: {}",
            std::io::Error::last_os_error()
        ))
    } else {
        let mut state = State {
            watched,
            volume,
            handle: None,
            registration: None,
            window,
            looks_left: 0,
        };
        // The volume announcements end with the window, so their registration is not kept.
        let held = hear_of_volumes(window).and_then(|_volumes| return hold(&mut state));
        match held {
            Ok(()) => {
                STATE.set(Some(state));
                Ok(window as usize)
            }
            Err(reason) => {
                let_go(&mut state);
                unsafe { DestroyWindow(window) };
                Err(reason)
            }
        }
    };
    let failed = started.is_err();
    if ready.send(started).is_err() || failed {
        return;
    }
    let mut message: MSG = unsafe { std::mem::zeroed() };
    // What: `GetMessageW` sleeps until a message arrives; it gives 0 for "quit" and -1 for a failure.
    // Why: this loop is what delivers messages to `procedure`.
    while unsafe { GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) } > 0 {
        unsafe { DispatchMessageW(&message) };
    }
    if let Some(mut state) = STATE.take() {
        let_go(&mut state);
    }
}

/// The running window thread.
/// Dropping it closes the window.
pub(crate) struct Session {
    /// The window,
    /// as a number so that it may cross threads.
    window: usize,
    /// The thread,
    /// to wait for.
    thread: Option<std::thread::JoinHandle<()>>,
}

/// Ask the window to close and wait for its thread.
impl Drop for Session {
    /// A question being waited on is finished first,
    /// at most until its deadline.
    fn drop(&mut self) {
        if unsafe { PostMessageW(self.window as HWND, WM_CLOSE, 0, 0) } == 0 {
            tracing::warn!(tag = "driveUnmountNotice", "the window is already gone");
            return;
        }
        if let Some(thread) = self.thread.take()
            && thread.join().is_err()
        {
            tracing::error!(
                tag = "driveUnmountNotice",
                "the window thread ended with a failure"
            );
        }
    }
}

/// Start watching the volume that holds `path`.
pub(crate) fn start(
    path: &Path,
    deadline: Duration,
    notices: Sender<Notice>,
) -> Result<Session, String> {
    let named = wide(path.as_os_str());
    let mut root = [0u16; NAME_ROOM];
    let mut volume = vec![0u16; NAME_ROOM];
    // Both calls only look names up; neither keeps anything open.
    if unsafe { GetVolumePathNameW(named.as_ptr(), root.as_mut_ptr(), root.len() as u32) } == 0 {
        return Err(format!(
            "cannot look up {}: {}",
            path.display(),
            std::io::Error::last_os_error()
        ));
    }
    if unsafe {
        GetVolumeNameForVolumeMountPointW(root.as_ptr(), volume.as_mut_ptr(), volume.len() as u32)
    } == 0
    {
        return Err(format!("{} is not on a local volume", path.display()));
    }
    let watched = Watched::new(notices, deadline, from_wide(&root));
    // What: `channel` carries the thread's report of whether it could start.
    // Why: the caller learns at once that nothing can be told.
    let (ready, started) = mpsc::channel();
    let thread = std::thread::spawn(move || return serve(volume, watched, &ready));
    let window = started
        .recv()
        .map_err(|_| return String::from("the window thread ended"))??;
    return Ok(Session {
        window,
        thread: Some(thread),
    });
}
