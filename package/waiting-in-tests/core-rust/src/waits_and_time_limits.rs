//! What:
//!  Holds the hang limit every test waits under,
//!  the waits that give up at it,
//!  and the one place that holds a measured time to a limit.
//! Why:
//!  A test that waits for something another thread does gives up only after `A_HANG`:
//!  on two processors with eight tests at once,
//!  waits of five and of sixty seconds ended before the work they waited for did.
//!  A test that checks that nothing comes has a short wait of its own.
//!  A measured time prints in the ordinary suite and fails only in an optimized build,
//!  where speed is what the test is for (D184 in `package/music-player/design/decisions.md`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const A_HANG = 300_000;
//! export function waitUntil(what: string, holds: () => boolean): void;
//! export function waitFor<T>(what: string, look: () => T | undefined): T;
//! export function returnsWithinAHang<T>(what: string, action: () => T): T;
//! export function returnsWhileHeld<T>(what: string, release: () => void, action: () => T): T;
//! export function holdToTheLimit(took: number, limit: number, what: string): void;
//! ```

/// The clock,
/// the spans it gives,
/// and the shared flag of the guard thread.
use std::sync::{
    Arc,
    atomic::{
        AtomicBool,
        Ordering,
    },
    mpsc,
};
/// The threads that run an action or guard a held stand-in.
use std::thread;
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
use std::time::{
    Duration,
    Instant,
};

/// What:
/// `A_HANG` is how long a test waits for something that has to come before it says that it never came.
/// Why:
/// it only ends a test that would wait for ever,
/// so it is far beyond the sixty seconds that were once too short and says nothing about how fast a crate is.
/// A test that checks that nothing comes has a short wait of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const A_HANG = 300_000; // milliseconds
/// ```
pub const A_HANG: Duration = Duration::from_secs(300);

/// How long one wait sleeps between two looks.
/// Why:
/// short enough that a test notices the state it waits for without busy spinning,
/// and small beside `A_HANG`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOOK_EVERY = 2; // milliseconds
/// ```
const LOOK_EVERY: Duration = Duration::from_millis(2);

/// What:
/// `wait_until` waits until `holds` answers true,
/// giving up after `A_HANG`,
/// and fails with `what` when it never does.
/// Why:
/// every test that waits on another thread shares one limit and one sentence that names what it waited for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitUntil(what: string, holds: () => boolean): void {
///   const started = performance.now();
///   while (!holds()) {
///     if (performance.now() - started >= A_HANG) throw new Error(`waited too long for ${what}`);
///     sleep(LOOK_EVERY);
///   }
/// }
/// ```
pub fn wait_until(
    what: &str,
    holds: impl FnMut() -> bool,
) {
    wait_until_within(A_HANG, what, holds);
    return;
}

/// What:
/// `wait_until_within` is `wait_until` with the limit given,
/// so a test of the wait can hand in a short one.
/// Why:
/// the failing side is tested in milliseconds instead of five minutes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitUntilWithin(limit: number, what: string, holds: () => boolean): void
/// ```
pub(crate) fn wait_until_within(
    limit: Duration,
    what: &str,
    mut holds: impl FnMut() -> bool,
) {
    let started: Instant = Instant::now();
    while !holds() {
        assert!(
            started.elapsed() < limit,
            "waited too long for {what}"
        );
        thread::sleep(LOOK_EVERY);
    }
}

/// What:
/// `wait_for` waits until `look` answers a value,
/// giving up after `A_HANG`,
/// and fails with `what` when it never does.
/// Why:
/// a look that answers an answer rather than a truth shares the same limit and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitFor<T>(what: string, look: () => T | undefined): T {
///   const started = performance.now();
///   for (;;) {
///     const found = look();
///     if (found !== undefined) return found;
///     if (performance.now() - started >= A_HANG) throw new Error(`never saw ${what}`);
///     sleep(LOOK_EVERY);
///   }
/// }
/// ```
pub fn wait_for<T>(
    what: &str,
    look: impl FnMut() -> Option<T>,
) -> T {
    return wait_for_within(A_HANG, what, look);
}

/// What:
/// `wait_for_within` is `wait_for` with the limit given,
/// so its failing side is tested in milliseconds.
/// Why:
/// no test of the wait waits five minutes for its failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForWithin<T>(limit: number, what: string, look: () => T | undefined): T
/// ```
pub(crate) fn wait_for_within<T>(
    limit: Duration,
    what: &str,
    mut look: impl FnMut() -> Option<T>,
) -> T {
    let started: Instant = Instant::now();
    loop {
        if let Some(found) = look() {
            return found;
        }
        assert!(started.elapsed() < limit, "never saw {what}");
        thread::sleep(LOOK_EVERY);
    }
}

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
pub fn returns_within_a_hang<T: Send + 'static>(
    what: &str,
    action: impl FnOnce() -> T + Send + 'static,
) -> T {
    return returns_within_a_hang_within(A_HANG, what, action);
}

/// What:
/// `returns_within_a_hang_within` is `returns_within_a_hang` with the limit given,
/// so its failing side is tested in milliseconds.
/// Why:
/// no test of this wait waits five minutes for its failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function returnsWithinAHangWithin<T>(limit: number, what: string, action: () => T): T
/// ```
pub(crate) fn returns_within_a_hang_within<T: Send + 'static>(
    limit: Duration,
    what: &str,
    action: impl FnOnce() -> T + Send + 'static,
) -> T {
    let (done_tx, done_rx) = mpsc::channel::<T>();
    let worker = thread::spawn(
        #[cfg_attr(
            dylint_lib = "monochromatic_lint_closure",
            expect(
                avoidable_closure,
                reason = "thread::spawn keeps the action and the result channel past the call"
            )
        )]
        move || {
            let answer: T = action();
            let _ = done_tx.send(answer);
        },
    );
    let Ok(answer) = done_rx.recv_timeout(limit) else {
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
pub fn returns_while_held<T>(
    what: &str,
    release: impl FnOnce() + Send + 'static,
    action: impl FnOnce() -> T,
) -> T {
    return returns_while_held_within(A_HANG, what, release, action);
}

/// What:
/// `returns_while_held_within` is `returns_while_held` with the limit given,
/// so its failing side is tested in milliseconds.
/// Why:
/// no test of this wait waits five minutes for its failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function returnsWhileHeldWithin<T>(limit: number, what: string, release: () => void, action: () => T): T
/// ```
pub(crate) fn returns_while_held_within<T>(
    limit: Duration,
    what: &str,
    release: impl FnOnce() + Send + 'static,
    action: impl FnOnce() -> T,
) -> T {
    let timed_out = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&timed_out);
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    let guard = thread::spawn(
        #[cfg_attr(
            dylint_lib = "monochromatic_lint_closure",
            expect(
                avoidable_closure,
                reason = "thread::spawn keeps the guard state and the release past the call"
            )
        )]
        move || {
            if stop_rx.recv_timeout(limit).is_err() {
                flag.store(true, Ordering::SeqCst);
                release();
            }
        },
    );
    let answer: T = action();
    let _ = stop_tx.send(());
    guard.join().expect("the guard thread finishes");
    assert!(!timed_out.load(Ordering::SeqCst), "{what}");
    return answer;
}

/// What:
/// `hold_to_the_limit` prints the time and,
/// in an optimized build,
/// fails the test when `took` reaches `limit`.
/// `cfg!(debug_assertions)` is true in the build of the ordinary suite and false in an optimized build.
/// Why:
/// one place decides where a time counts,
/// so no test needs a second,
/// guessed limit for unoptimized code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdToTheLimit(took: Duration, limit: Duration, what: string): void
/// ```
pub fn hold_to_the_limit(
    took: Duration,
    limit: Duration,
    what: &str,
) {
    hold_to_the_limit_when(!cfg!(debug_assertions), took, limit, what);
    return;
}

/// What:
/// `hold_to_the_limit_when` is `hold_to_the_limit` with whether the build is optimized given,
/// so both its failing and its passing side are tested in an ordinary build.
/// Why:
/// the failing side belongs only to an optimized build,
/// and a test of it runs in the ordinary suite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdToTheLimitWhen(optimized: boolean, took: Duration, limit: Duration, what: string): void
/// ```
pub(crate) fn hold_to_the_limit_when(
    optimized: bool,
    took: Duration,
    limit: Duration,
    what: &str,
) {
    println!("TIME {what}: {took:?}, limit {limit:?} in a release build");
    if !optimized {
        return;
    }
    assert!(
        took < limit,
        "{what} took {took:?}, over its limit of {limit:?}"
    );
}
