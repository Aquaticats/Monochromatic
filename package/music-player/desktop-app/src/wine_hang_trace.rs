//! Temporary trace for locating the Wine hang.
//! Removed before the last commit.

use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};

static LAST_PTR: AtomicUsize = AtomicUsize::new(0);
static LAST_LEN: AtomicUsize = AtomicUsize::new(0);

/// Record the step and print it with the thread name.
pub(crate) fn trace(step: &'static str) {
    LAST_PTR.store(step.as_ptr() as usize, Ordering::SeqCst);
    LAST_LEN.store(step.len(), Ordering::SeqCst);
    eprintln!("[trace] {:?} {step}", std::thread::current().name().unwrap_or("?"));
}

/// Read the last step recorded.
pub(crate) fn last_step() -> &'static str {
    let pointer = LAST_PTR.load(Ordering::SeqCst) as *const u8;
    let length = LAST_LEN.load(Ordering::SeqCst);
    if pointer.is_null() || length == 0 {
        return "none";
    }
    return unsafe { std::str::from_utf8_unchecked(std::slice::from_raw_parts(pointer, length)) };
}

/// Start a thread that prints the last step after `seconds` and every `seconds` again.
pub(crate) fn watchdog(seconds: u64) {
    let _spawned = std::thread::Builder::new().name("trace-watchdog".to_owned()).spawn(move || {
        loop {
            std::thread::sleep(std::time::Duration::from_secs(seconds));
            eprintln!("[trace-watchdog] last step: {}", last_step());
        }
    });
}
