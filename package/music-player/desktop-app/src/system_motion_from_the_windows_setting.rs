//! What Windows asks for:
//! the "Animation effects" switch under Settings,
//! Accessibility,
//! Visual effects,
//! read as `SPI_GETCLIENTAREAANIMATION` of
//! [`SystemParametersInfoW`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfow),
//! and for its changes the
//! [`WM_SETTINGCHANGE`](https://learn.microsoft.com/en-us/windows/win32/winmsg/wm-settingchange)
//! message that Windows sends to every top-level window.
//!
//! The message is heard by a window of this module's own,
//! which is never shown,
//! on a thread of its own that sleeps until a message arrives.
//! Through the player's window it would not reach the player:
//! winit keeps the message to itself,
//! and Slint reads the setting again only when a window gains focus.
//! The window is not a "message-only" window,
//! because those are sent no broadcast.

/// Where the last answer told is held,
/// behind a shared reference.
use std::cell::Cell;
/// The channel on which the new window's number is given to whoever waits for it.
use std::sync::mpsc;

/// The window,
/// message and result types of the Windows interface.
use windows::Win32::Foundation::{
    HINSTANCE,
    HWND,
    LPARAM,
    LRESULT,
    WPARAM,
};
/// The call that answers where this program is loaded.
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
/// Making a window,
/// running its messages and reading a system parameter.
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW,
    DefWindowProcW,
    DispatchMessageW,
    GWLP_USERDATA,
    GetMessageW,
    GetWindowLongPtrW,
    MSG,
    RegisterClassW,
    SPI_GETCLIENTAREAANIMATION,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    SetWindowLongPtrW,
    SystemParametersInfoW,
    WM_SETTINGCHANGE,
    WNDCLASSW,
    WS_EX_TOOLWINDOW,
    WS_OVERLAPPED,
};
/// A fixed text in Windows' 16-bit characters,
/// its truth value and the result of a call.
use windows::core::{
    BOOL,
    Result,
    w,
};

/// Nothing is kept here:
/// the listening thread holds all it needs.
pub(super) struct Followed;

/// What the window procedure needs,
/// reached through the window.
struct Listener {
    /// Asks the system,
    /// or a test's stand-in,
    /// whether less motion is wanted.
    read: Box<dyn Fn() -> bool>,
    /// Receives each answer that differs from the one before.
    tell: Box<dyn Fn(bool)>,
    /// The answer told last,
    /// so other settings' changes tell nothing.
    told: Cell<Option<bool>>,
}

/// What a listener does when it is made and at each changed setting.
impl Listener {
    /// Asks and tells when the answer is new.
    fn ask(&self) {
        let less = (self.read)();
        if self.told.replace(Some(less)) != Some(less) {
            (self.tell)(less);
        }
    }
}

/// Follows the system's setting on a thread of its own and calls `tell` with each answer.
pub(super) fn follow(tell: impl Fn(bool) + Send + 'static) -> Followed {
    drop(listen_on_a_thread(reads_the_system, tell));
    return Followed;
}

/// Whether "Animation effects" is off.
/// A setting that cannot be read leaves the motion as it is.
fn reads_the_system() -> bool {
    let mut animations = BOOL::from(true);
    // What:     `SystemParametersInfoW` writes the setting through the pointer to `animations`.
    // Why:      It is how Windows answers; `unsafe` because the compiler cannot check that the pointer's type fits
    //           the parameter asked for, which for this one is a `BOOL`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // animations = systemParameter("clientAreaAnimation");
    // ```
    let read = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&raw mut animations).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    if let Err(error) = read {
        tracing::info!(%error, "Windows does not say whether animations are on");
        return false;
    }
    return !animations.as_bool();
}

/// Starts the thread with the hidden window.
/// The returned channel gives the window's number once it listens,
/// which the tests send their messages to.
fn listen_on_a_thread(
    read: impl Fn() -> bool + Send + 'static,
    tell: impl Fn(bool) + Send + 'static,
) -> mpsc::Receiver<usize> {
    let (opened, window) = mpsc::channel();
    let started = std::thread::Builder::new()
        .name("system-motion".to_owned())
        .spawn(move || {
            let listener = Listener {
                read: Box::new(read),
                tell: Box::new(tell),
                told: Cell::new(None),
            };
            if let Err(error) = listen(listener, &opened) {
                tracing::warn!(%error, "changes of the motion setting will not be heard");
            }
        });
    if let Err(error) = started {
        tracing::warn!(%error, "the thread that follows the motion setting did not start");
    }
    return window;
}

/// Makes the window,
/// asks once and then waits for messages until the program ends.
///
/// # Errors
///
/// Windows refuses to make the window.
fn listen(
    listener: Listener,
    opened: &mpsc::Sender<usize>,
) -> Result<()> {
    let window = open_window()?;
    // What:     `Box::leak` gives up ownership and returns a reference that stays valid for the whole run.
    // Why:      Windows calls the window procedure with the window alone, so the listener hangs on the window,
    //           which lives as long as the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // listeners.set(window, listener);
    // ```
    let kept: &'static Listener = Box::leak(Box::new(listener));
    // The window is this thread's own, and the value is read back only by its procedure.
    unsafe {
        SetWindowLongPtrW(window, GWLP_USERDATA, std::ptr::from_ref(kept) as isize);
    }
    // The window listens before the first question, so a change in between is not lost.
    kept.ask();
    // Nobody but a test waits for the number.
    let _ = opened.send(window.0 as usize);
    let mut message = MSG::default();
    // `GetMessageW` sleeps until a message arrives; a message that is sent, as this one is, runs the procedure
    // from inside it.
    while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
        unsafe {
            DispatchMessageW(&message);
        }
    }
    return Ok(());
}

/// A top-level window that is never shown.
///
/// # Errors
///
/// Windows refuses to make it.
fn open_window() -> Result<HWND> {
    let class = w!("MonochromaticMusicPlayerSystemMotion");
    let program = HINSTANCE::from(unsafe { GetModuleHandleW(None) }?);
    let description = WNDCLASSW {
        lpfnWndProc: Some(on_message),
        hInstance: program,
        lpszClassName: class,
        ..WNDCLASSW::default()
    };
    // A second registration answers 0 and leaves the first in place, so its result is not needed: making the window
    // fails when there is no class.
    unsafe {
        RegisterClassW(&description);
    }
    // Without `WS_VISIBLE` it is not shown; a tool window also has no place in the task bar.
    return unsafe {
        CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class,
            w!(""),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(program),
            None,
        )
    };
}

/// The window's procedure:
/// a changed setting is asked about,
/// and everything goes on to Windows' own handling.
unsafe extern "system" fn on_message(
    window: HWND,
    message: u32,
    word: WPARAM,
    long: LPARAM,
) -> LRESULT {
    if message == WM_SETTINGCHANGE {
        // The value is 0 until `listen` stores the listener, and then a reference that is never freed.
        let stored = unsafe { GetWindowLongPtrW(window, GWLP_USERDATA) } as *const Listener;
        if let Some(listener) = unsafe { stored.as_ref() } {
            listener.ask();
        }
    }
    return unsafe { DefWindowProcW(window, message, word, long) };
}

/// Tests with a stand-in's answer and a message sent to the module's own window alone.
#[cfg(test)]
#[path = "system_motion_from_the_windows_setting_tests.rs"]
mod tests;
