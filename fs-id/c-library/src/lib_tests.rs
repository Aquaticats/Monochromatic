//! Controls for the functions another language calls,
//! called the way it calls them.

/// Everything in the file under test.
use super::*;
/// A length of time,
/// for the pause between two questions.
use std::time::Duration;

/// Starts work on a path and asks until the answer comes.
pub(super) fn answer_for(path: &CStr) -> String {
    // SAFETY: `path` ends with a zero byte, which its type guarantees.
    let ticket: *mut Ticket = unsafe { fs_id_start(path.as_ptr(), 0) };
    loop {
        // SAFETY: the ticket has given no answer yet, or this loop would have ended.
        let text: *mut c_char = unsafe { fs_id_take(ticket) };
        if !text.is_null() {
            // SAFETY: the text is whole until the next line but one frees it.
            let answer: String = unsafe { text_at(text) };
            // SAFETY: nothing uses the address after this.
            unsafe { fs_id_free_text(text) };
            return answer;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// The folder of this package has an identity,
/// and the library itself takes it for one.
#[test]
fn a_real_folder_is_named() {
    let folder: CString = c_text(env!("CARGO_MANIFEST_DIR"));
    let answer: String = answer_for(&folder);
    // `nth(2)` is the third line.
    let value: &str = answer.lines().nth(2).expect("the identity");
    assert!(
        answer.starts_with("stable\n") || answer.starts_with("runtime\n"),
        "{answer}"
    );
    // SAFETY: `c_text` ends the text with a zero byte.
    assert_eq!(unsafe { fs_id_is_valid(c_text(value).as_ptr()) }, 1);
}

/// A missing path is a failure in words.
#[test]
fn a_missing_path_is_a_failure() {
    let answer: String = answer_for(c"/no/such/path");
    assert!(
        answer.starts_with("failed\ncannot read the path "),
        "{answer}"
    );
}

/// Null is an empty text,
/// no ticket and nothing to free,
/// and never a crash.
#[test]
fn null_does_no_harm() {
    // SAFETY: every function allows null.
    unsafe {
        assert_eq!(fs_id_is_valid(std::ptr::null()), 0);
        assert!(fs_id_take(std::ptr::null_mut()).is_null());
        fs_id_free_text(std::ptr::null_mut());
    }
}

/// A zero byte inside a text does not cut it short.
#[test]
fn a_zero_byte_becomes_a_mark() {
    assert_eq!(c_text("a\0b").to_string_lossy(), "a\u{fffd}b");
}
