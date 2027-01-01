//! What:
//! The controls of the line a slow copy prints and the silence of a short one.
//! Why:
//! The change's brief asks for one line when the copy takes longer than about a second,
//! and a shorter copy stays silent.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('a slow copy says what it copies and a short one stays silent', () => {});
//! ```

use super::{
    SLOW_COPY_NOTICE_AFTER,
    copy_with_its_notice,
};
use std::sync::{
    Arc,
    Mutex,
    mpsc,
};
use std::time::{
    Duration,
    Instant,
};

#[test]
fn a_slow_copy_says_what_it_copies_and_a_short_one_stays_silent() {
    let lines: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded: Arc<Mutex<Vec<String>>> = Arc::clone(&lines);
    let (release_sender, release_receiver) = mpsc::channel::<()>();
    let started: Instant = Instant::now();
    let outcome: std::thread::Result<u8> = copy_with_its_notice(
        "cargo-shadow: copying the build folder from a to b",
        &mut |line| {
            recorded.lock().expect("lines").push(line.to_string());
            let _sent = release_sender.send(());
        },
        move || {
            let _waited = release_receiver.recv_timeout(Duration::from_secs(10));
            return 7;
        },
    );
    assert_eq!(outcome.expect("the work ended"), 7);
    assert!(
        started.elapsed() >= SLOW_COPY_NOTICE_AFTER,
        "the control did not wait for the notice"
    );
    assert_eq!(
        lines.lock().expect("lines").as_slice(),
        ["cargo-shadow: copying the build folder from a to b"]
    );
    let short_lines: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let short: std::thread::Result<u8> = copy_with_its_notice(
        "cargo-shadow: copying the build folder from a to b",
        &mut |line| short_lines.lock().expect("lines").push(line.to_string()),
        || return 3,
    );
    assert_eq!(short.expect("the work ended"), 3);
    assert!(short_lines.lock().expect("lines").is_empty());
}
