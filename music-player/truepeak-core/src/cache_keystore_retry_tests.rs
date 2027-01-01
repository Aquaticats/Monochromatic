//! What:
//!     Unit tests for the shared quiet keystore retry schedule and its moved test clock.
//! Why:
//!     Both apps use the schedule,
//!     so its spacing,
//!     five-second window and single in-flight attempt must hold independently of either actor.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // deno test file for cache_keystore_retry.ts
//! ```

/// Import everything the schedule module exposes to its tests.
/// What:
///     `super::*` brings the schedule,
///     its step result,
///     constants and clock into this child test module.
/// Why:
///     Tests drive the same public surface a caller uses while sitting beside the module it tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as retry from "./cache_keystore_retry.ts";
/// ```
use super::*;

/// The first call is due one spacing after the window starts and the window ends at five seconds.
/// What:
///     `first_call_is_spaced_and_window_exhausts_at_five_seconds` steps the schedule at named times.
/// Why:
///     The shared window and spacing constants are the schedule both apps run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(schedule.step(999ms)).toBe("wait");
/// expect(schedule.step(1s)).toEqual({ call: 1 });
/// ```
#[test]
fn first_call_is_spaced_and_window_exhausts_at_five_seconds() {
    let mut retry = KeystoreRetry::start(Duration::ZERO);
    assert!(matches!(
        retry.step(Duration::from_millis(999)),
        KeystoreRetryStep::Wait
    ));
    let first = retry.step(KEYSTORE_RETRY_SPACING);
    assert!(matches!(first, KeystoreRetryStep::Call(1)));
    assert!(retry.accepts(1));
    assert!(!retry.accepts(2));
    assert!(retry.wake_at().is_none());
    retry.finish_attempt(KEYSTORE_RETRY_SPACING);
    assert!(matches!(
        retry.step(KEYSTORE_RETRY_WINDOW),
        KeystoreRetryStep::Exhausted
    ));
}

/// A manual clock reads the time another thread sets and never returns a production instant.
/// What:
///     `manual_clock_reads_the_moved_cell` uses `set_manual` and checks `now` and `instant_at`.
/// Why:
///     Tests in both apps move time without sleeping through this clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clock = KeystoreRetryClock.manual();
/// clock.setManual(1500ms);
/// expect(clock.now()).toBe(1500ms);
/// expect(clock.instantAt(1s)).toBeNull();
/// ```
#[test]
fn manual_clock_reads_the_moved_cell() {
    let clock = KeystoreRetryClock::manual();
    clock.set_manual(Duration::from_millis(1500));
    assert_eq!(clock.now(), Duration::from_millis(1500));
    assert!(clock.instant_at(Duration::from_secs(1)).is_none());
}
