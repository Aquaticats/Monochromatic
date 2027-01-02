//! What:
//!     Waits for a started program and ends it when it outstays a bound.
//! Why:
//!     A limit that is missing must make its case red,
//!     not hold the whole suite.

/// What one started program answered.
use std::process::Output;
/// The clock the bound is measured with.
use std::time::Instant;

/// Wait for one started program and end it at the test's own bound.
///
/// What:
///     `wait_bounded` waits for `child` until `bound_millis` passes,
///     kills it and panics if it is still running,
///     and answers its streams and status.
/// Why:
///     A program that ignores its limit must fail the deadline case red at the test's own bound
///     instead of hanging the suite.
pub(crate) fn wait_bounded(
    mut child: std::process::Child,
    bound_millis: u128,
) -> Output {
    let deadline = Instant::now() + std::time::Duration::from_millis(bound_millis as u64);
    while Instant::now() < deadline {
        if child
            .try_wait()
            .expect("the program state must be readable")
            .is_some()
        {
            return child
                .wait_with_output()
                .expect("the program answer must be readable");
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let _ = child.kill();
    let _ = child.wait();
    panic!("the program did not end within {bound_millis} ms");
}
