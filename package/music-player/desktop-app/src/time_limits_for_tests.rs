//! Holds the time a test took to a limit,
//! but only in the build a person runs.
//!
//! The ordinary suite runs unoptimized code beside other tests,
//! on machines that others use at the same time.
//! A time taken there says how busy the machine was and not how fast the player is
//! (three red release jobs on 2026-12-26).
//! So the ordinary suite prints the time and goes on.
//! A run of the speed tests alone,
//! in a release build,
//! fails when a limit is passed.
//! What does not depend on the machine,
//! such as how many songs were gone through,
//! is counted and checked in every build.
//!
//! A test that waits for something another thread does gives up only after `A_HANG`:
//! on two processors with eight tests at once,
//! waits of five and of sixty seconds ended before the work they waited for did.
//! Under nextest,
//! every build also checks that the test's name stands in the `limits` profile's filter,
//! so a new caller cannot miss the speed job.
//! The decision is D184 in `design/decisions.md`.

/// The length of a time.
/// What:
/// `Duration` is a span,
/// not a point on a clock (sibling:
/// `Instant`).
/// Why:
/// both what a test took and what it may take are spans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds
/// ```
use std::time::Duration;

/// What:
/// `A_HANG` is how long a test waits for something that has to come before it says that it never came.
/// Why:
/// it only ends a test that would wait for ever,
/// so it is far beyond the sixty seconds that were once too short and says nothing about how fast the player is.
/// A test that checks that nothing comes has a short wait of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const A_HANG = 300_000; // milliseconds
/// ```
pub(crate) const A_HANG: Duration = Duration::from_secs(300);

/// The shared flag and channel the guard thread of `returns_while_held` uses.
use std::sync::{
    Arc,
    atomic::{
        AtomicBool,
        Ordering,
    },
    mpsc,
};
/// The threads `returns_within_a_hang` starts and `returns_while_held` guards.
use std::thread;

/// What:
/// `returns_within_a_hang` runs `action` on a thread of its own,
/// gives `action`'s answer back,
/// and fails with `what` when `action` has not returned by `A_HANG`.
/// Why:
/// a call that must not wait for a silent stand-in returns while the stand-in is still silent;
/// a call that waits for it returns only after the stand-in's own bound,
/// which is longer than `A_HANG`,
/// so it fails there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function returnsWithinAHang<T>(what: string, action: () => T): T {
///   const done = Promise.withResolvers<T>();
///   const thread = startThread(() => done.resolve(action()));
///   return first(done.promise, timeout(A_HANG).then(() => panic(what)));
/// }
/// ```
#[allow(dead_code)]
pub(crate) fn returns_within_a_hang<T: Send + 'static>(
    what: &str,
    action: impl FnOnce() -> T + Send + 'static,
) -> T {
    let (done_tx, done_rx) = mpsc::channel::<T>();
    let worker = thread::spawn(move || {
        let answer: T = action();
        let _ = done_tx.send(answer);
    });
    let Ok(answer) = done_rx.recv_timeout(A_HANG) else {
        panic!("{what}");
    };
    worker.join().expect("the action's thread ends");
    return answer;
}

/// What:
/// `returns_while_held` runs `action` on this thread while a stand-in stays held,
/// calls `release` only after `action` returned,
/// and calls `release` at `A_HANG` and fails with `what` when `action` has not returned by then.
/// Why:
/// the held stand-in (a hung drive,
/// a held cache thread,
/// a stopped write) stays closed until the call under test returns,
/// so the test proves the order and not the machine's speed;
/// a call that waits for the stand-in is let go at `A_HANG` and fails there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function returnsWhileHeld<T>(what: string, release: () => void, action: () => T): T {
///   const guard = setTimeout(() => { timedOut = true; release(); }, A_HANG);
///   const answer = action();
///   clearTimeout(guard);
///   assert(!timedOut, what);
///   return answer;
/// }
/// ```
#[allow(dead_code)]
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

/// What:
/// `NEXTEST_CONFIG` is the committed nextest configuration of this package.
/// Why:
/// `hold_to_the_limit` reads the `limits` profile's filter from it and names it in a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEXTEST_CONFIG = readFileSync('../.config/nextest.toml', 'utf8');
/// ```
const NEXTEST_CONFIG: &str = include_str!("../.config/nextest.toml");

/// What:
/// `limits_profile_pattern` returns the names the `limits` profile's `default-filter` selects.
/// Why:
/// nextest gives each test its own `NEXTEST_TEST_NAME`,
/// so `hold_to_the_limit` compares the running test's name against this pattern.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function limitsProfilePattern(): string
/// ```
fn limits_profile_pattern() -> String {
    let mut in_limits: bool = false;
    for line in NEXTEST_CONFIG.lines() {
        let trimmed: &str = line.trim();
        if trimmed.starts_with('[') {
            in_limits = trimmed == "[profile.limits]";
            continue;
        }
        if !in_limits {
            continue;
        }
        let Some(value) = trimmed.strip_prefix("default-filter = \"") else {
            continue;
        };
        let Some(filter) = value.strip_suffix('"') else {
            continue;
        };
        let pattern: Option<&str> = filter
            .strip_prefix("test(/")
            .and_then(|rest| return rest.strip_suffix("/)"));
        if let Some(names) = pattern {
            return names.to_string();
        }
    }
    panic!(
        "the limits profile in package/music-player/desktop-app/.config/nextest.toml has no default-filter of the form test(/.../)"
    );
}

/// What:
/// `hold_to_the_limit` prints the time and,
/// in a release build,
/// fails the test when `took` reaches `limit`.
/// `cfg!(debug_assertions)` is true in the build of the ordinary suite and false in a release build.
/// Under nextest,
/// every build fails when the test's name is missing from the `limits` profile's filter.
/// Why:
/// one place decides where a time counts,
/// so no test needs a second,
/// guessed limit for unoptimized code,
/// and one place checks that the speed job runs every test that holds a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdToTheLimit(took: number, limit: number, what: string): void
/// ```
pub(crate) fn hold_to_the_limit(
    took: Duration,
    limit: Duration,
    what: &str,
) {
    println!("TIME {what}: {took:?}, limit {limit:?} in a release build");
    if let Ok(test_name) = std::env::var("NEXTEST_TEST_NAME") {
        let pattern: String = limits_profile_pattern();
        let listed: bool = pattern
            .split('|')
            .any(|name| return test_name.contains(name));
        assert!(
            listed,
            "{test_name} calls hold_to_the_limit, but the limits profile in package/music-player/desktop-app/.config/nextest.toml does not select it; add its name to default-filter there so the speed job runs it"
        );
    }
    if cfg!(debug_assertions) {
        return;
    }
    assert!(
        took < limit,
        "{what} took {took:?}, over its limit of {limit:?}"
    );
}
