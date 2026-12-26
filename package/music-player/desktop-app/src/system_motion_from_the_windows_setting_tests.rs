//! The answer is a stand-in's and the message is sent by the test to the module's window alone,
//! so no setting of the machine is changed and no other window hears anything.

/// The stand-in's answer,
/// shared with the listening thread.
use std::sync::Arc;
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// Where the told answers are collected.
use std::sync::mpsc;
/// How long an answer may take before the test gives up.
use std::time::Duration;

/// The parts of a message.
use windows::Win32::Foundation::{
    HWND,
    LPARAM,
    WPARAM,
};
/// Sending a message and the message for a changed setting.
use windows::Win32::UI::WindowsAndMessaging::{
    SendMessageW,
    WM_SETTINGCHANGE,
};

/// What is under test.
use super::listen_on_a_thread;

#[test]
fn what_windows_answers_is_told_at_once_and_at_every_change() {
    // Wine creates no window without an X11 display, and the headless Wine test container has none.
    if crate::wine_for_tests::runs_under_wine() {
        eprintln!(
            "skipped: under Wine a hidden window needs an X11 display, which the headless test container has none of"
        );
        return;
    }
    let system = Arc::new(AtomicBool::new(true));
    let answered = Arc::clone(&system);
    let (told, heard) = mpsc::channel::<bool>();
    let wait = Duration::from_secs(10);
    let number = listen_on_a_thread(
        move || return answered.load(Ordering::SeqCst),
        move |less| {
            let _ = told.send(less);
        },
    )
    .recv_timeout(wait)
    .expect("the hidden window");
    let window = HWND(number as *mut core::ffi::c_void);
    let changed = || {
        // Returns once the window's procedure has run.
        unsafe { SendMessageW(window, WM_SETTINGCHANGE, Some(WPARAM(0)), Some(LPARAM(0))) };
    };
    assert_eq!(heard.try_recv(), Ok(true), "read at the start");
    changed();
    assert!(
        heard.try_recv().is_err(),
        "another setting's change tells nothing"
    );
    for now in [false, true] {
        system.store(now, Ordering::SeqCst);
        changed();
        assert_eq!(heard.try_recv(), Ok(now), "told after the message");
    }
}
