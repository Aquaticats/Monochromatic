//! What:
//!  A scripted monotonic clock for deterministic elapsed-time controls.
//! Why:
//!  The base action prints rounded seconds,
//!  so a real clock would make the line vary between runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const clock = { readings: [0, 1500], now() { return readings.shift(); } };
//! ```

/// Import interior mutability for the reading queue.
use std::cell::RefCell;
/// Import the reading queue type.
use std::collections::VecDeque;

/// Import the clock trait under test.
use git_policy_cli_container_tests::concurrent_image_clock::ConcurrentImageClock;

/// A clock that answers scripted millisecond readings in order.
///
/// What:
///  `FixedClock` returns each queued reading once;
///  its sibling `SystemClock` reads the real monotonic clock.
/// Why:
///  tests assert rounded elapsed seconds deterministically.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FixedClock = { readings: number[]; now(): number };
/// ```
pub struct FixedClock {
    /// Readings returned by successive `now_milliseconds` calls.
    readings: RefCell<VecDeque<u64>>,
}

impl FixedClock {
    /// Build a clock from the readings in order.
    ///
    /// What:
    ///  moves the readings into the interior-mutable queue.
    /// Why:
    ///  the trait method takes `&self` while tests own the scripted sequence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new FixedClock([0, 1500]);
    /// ```
    pub fn new(readings: &[u64]) -> Self {
        return Self {
            readings: RefCell::new(VecDeque::from(readings.to_vec())),
        };
    }
}

/// Return the next scripted reading.
impl ConcurrentImageClock for FixedClock {
    /// Pop and return the next reading.
    fn now_milliseconds(&self) -> u64 {
        return match self.readings.borrow_mut().pop_front() {
            Some(reading) => reading,
            None => panic!("no fixed clock reading left"),
        };
    }
}
