//! Holds the limit a test waits for something another thread does,
//! so a missing answer ends only a test that would wait for ever.

/// Imports the shared flag the guard thread sets on timeout.
use std::sync::{
    Arc,
    atomic::{
        AtomicBool,
        Ordering,
    },
    mpsc,
};
/// Imports the thread that guards a held stand-in.
use std::thread;
/// Imports the length of time.
use std::time::Duration;

/// How long a test waits for something that has to come before it says that it never came.
/// Why:
/// it only ends a test that would wait for ever;
/// it is far beyond any real wait and says nothing about speed.
pub(crate) const A_HANG: Duration = Duration::from_secs(300);

/// What:
///     `returns_while_held` runs `action` on this thread while a stand-in stays held,
///     calls `release` only after `action` returned,
///     and calls `release` at `A_HANG` and fails with `what` when `action` has not returned by then.
/// Why:
///     the held stand-in stays closed until the call under test returns,
///     so the test proves the order and not the machine's speed.
pub(crate) fn returns_while_held<T>(
    what: &str,
    release: impl FnOnce() + Send + 'static,
    action: impl FnOnce() -> T,
) -> T {
    let timed_out = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&timed_out);
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    let guard = thread::spawn(move || {
        if stop_rx.recv_timeout(A_HANG).is_err() {
            flag.store(true, Ordering::SeqCst);
            release();
        }
    });
    let answer: T = action();
    let _ = stop_tx.send(());
    guard.join().expect("the guard thread finishes");
    assert!(!timed_out.load(Ordering::SeqCst), "{what}");
    return answer;
}
