//! What:
//!  The monotonic clock seam of the concurrent image runner.
//! Why:
//!  the `base` action prints elapsed seconds,
//!  and measured output must not vary between test runs or depend on wall-clock jumps.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // performance.now()
//! ```

/// Import monotonic time for the production clock.
///
/// What:
///     `Instant` reads a monotonic clock that cannot move backward;
///     its sibling `SystemTime` follows the wall clock and can jump.
/// Why:
///     elapsed seconds must be non-negative and stable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// performance.now()
/// ```
use std::time::Instant;

/// One clock reading in milliseconds.
///
/// What:
///  `ConcurrentImageClock` returns the current monotonic reading in whole milliseconds;
///  its sibling `Instant` would leave tests unable to inject a value.
/// Why:
///  the runner measures the base image duration through this trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Clock = { now: () => number };
/// ```
pub trait ConcurrentImageClock {
    /// Read the current monotonic time in milliseconds.
    fn now_milliseconds(&self) -> u64;
}

/// The production monotonic clock anchored at one start instant.
///
/// What:
///  `SystemClock` remembers one `Instant` and reports elapsed milliseconds;
///  its sibling `Instant::now` alone would need a start parameter at every call.
/// Why:
///  the CLI creates one clock and the runner reads its readings before and after.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startedAt = performance.now();
/// performance.now() - startedAt;
/// ```
#[derive(Debug)]
pub struct SystemClock {
    /// Instant the clock started measuring from.
    started: Instant,
}

/// What:
///  `impl SystemClock` builds the clock and answers its elapsed milliseconds;
///  its sibling `Instant::elapsed` alone would make every caller hold the start time itself.
/// Why:
///  the CLI creates one clock and the runner reads its readings before and after an action.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startedAt = performance.now(); performance.now() - startedAt;
/// ```
impl SystemClock {
    /// Start one monotonic clock at this instant.
    ///
    /// What:
    ///  records `Instant::now()` as the zero reading.
    /// Why:
    ///  the runner measures a duration as a difference of two readings.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const startedAt = performance.now();
    /// ```
    pub fn new() -> Self {
        return Self {
            started: Instant::now(),
        };
    }
}

/// Default to a clock started now.
impl Default for SystemClock {
    /// Start a fresh monotonic clock.
    fn default() -> Self {
        return Self::new();
    }
}

/// Read elapsed milliseconds from the production clock.
impl ConcurrentImageClock for SystemClock {
    /// Return milliseconds since this clock was created.
    fn now_milliseconds(&self) -> u64 {
        return u64::try_from(self.started.elapsed().as_millis()).unwrap_or(u64::MAX);
    }
}
