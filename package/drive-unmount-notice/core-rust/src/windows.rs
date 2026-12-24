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
/// Import the volume behind the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as volume from './windows_volume.ts';
/// ```
use crate::windows_volume::{
    LOOK_AGAIN_MILLISECONDS,
    LOOKS,
    NAME_ROOM,
    State,
    TIMER,
    close,
    from_wide,
    hear_of_volumes,
    hold,
    let_go,
    look,
    tick,
    wide,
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
/// Import the borrowed path type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as path from 'node:path';
/// ```
use std::path::Path;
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
        HWND,
        LPARAM,
        LRESULT,
        WPARAM,
    },
    Storage::FileSystem::{
        GetVolumeNameForVolumeMountPointW,
        GetVolumePathNameW,
    },
    System::LibraryLoader::GetModuleHandleW,
    UI::WindowsAndMessaging::{
        CreateWindowExW,
        DBT_DEVTYP_DEVICEINTERFACE,
        DBT_DEVTYP_HANDLE,
        DEV_BROADCAST_HANDLE,
        DEV_BROADCAST_HDR,
        DefWindowProcW,
        DestroyWindow,
        DispatchMessageW,
        GetMessageW,
        MSG,
        PostMessageW,
        PostQuitMessage,
        RegisterClassW,
        SetTimer,
        WM_CLOSE,
        WM_DESTROY,
        WM_DEVICECHANGE,
        WM_TIMER,
        WNDCLASSW,
    },
};

thread_local! {
    /// The window thread's record.
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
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
        let held = match hear_of_volumes(window) {
            Ok(_volumes) => hold(&mut state),
            Err(reason) => Err(reason),
        };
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
    // What: `?` returns the failure text the thread reported.
    // Why: otherwise the value is the window.
    let window = match started.recv() {
        Ok(report) => report?,
        Err(_) => return Err(String::from("the window thread ended")),
    };
    return Ok(Session {
        window,
        thread: Some(thread),
    });
}
