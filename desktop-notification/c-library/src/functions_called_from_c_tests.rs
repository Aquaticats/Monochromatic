//! Controls for the functions another language calls,
//! called the way it calls them.
//! The real `desktop_notification_start` is not called here:
//! it posts on the person's session bus.
//! The TypeScript package's tests call it with a bus of their own.

/// Everything in the file under test.
use super::*;
/// A length of time,
/// for the pause between two questions.
use std::time::Duration;

/// Asks until the answer comes,
/// then frees it.
fn answer_from(ticket: *mut Ticket) -> String {
    // `loop` runs until a `return` leaves it.
    loop {
        // SAFETY: the ticket has given no answer yet, or this loop would have ended.
        let text: *mut c_char = unsafe { desktop_notification_take(ticket) };
        // `.is_null()` is true for the address that means nothing.
        if !text.is_null() {
            // SAFETY: the text is whole until the next line but one frees it.
            let answer: String = unsafe { text_at(text) };
            // SAFETY: nothing uses the address after this.
            unsafe { desktop_notification_free_text(text) };
            return answer;
        }
        // `sleep` stops this thread for the time named.
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// The answer of work on a thread comes back through the ticket.
// `#[test]` hands the function to the test runner, and a failing `assert_eq!` fails it.
#[test]
fn work_is_answered_through_its_ticket() {
    // `String::from` makes an owned copy of the built-in text.
    assert_eq!(
        answer_from(ticket_for(|| return String::from("shown"))),
        "shown"
    );
}

/// A panic on the thread is an answer in words and not the end of the process.
#[test]
fn a_panic_on_the_thread_is_answered() {
    // `|| panic!(..)` is a function without arguments that only panics.
    assert_eq!(
        answer_from(ticket_for(|| panic!("on the thread"))),
        "failed\npanic\non the thread"
    );
}

/// Null is no ticket and nothing to free,
/// and never a crash.
#[test]
fn null_does_no_harm() {
    // SAFETY: every function but `start` is asked with null, which each allows.
    unsafe {
        // `std::ptr::null_mut()` is the address that means nothing, and `.is_null()` asks for it.
        assert!(desktop_notification_take(std::ptr::null_mut()).is_null());
        desktop_notification_free_text(std::ptr::null_mut());
        assert_eq!(text_at(std::ptr::null()), "");
    }
}
