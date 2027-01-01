//! The bound a pass of a cleaning program ends on.

/// What:
/// `use std::time::{Duration, Instant};` imports the span of time and the point on the clock that only moves forward.
/// Why:
/// A deadline is a point,
/// made from a span.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() and a number of milliseconds
/// ```
use std::time::{
    Duration,
    Instant,
};

/// A point in time after which a walk stops.
#[derive(Clone, Copy, Debug)]
pub struct Deadline {
    /// The instant the walk must be over by.
    at: Instant,
    /// What:
    ///     `Option<&'static AtomicBool>` is "nothing,
    ///     or a borrowed flag that lives as long as the program";
    ///     an `AtomicBool` may be set by one thread and read by another.
    /// Why:
    ///     A control says when the deadline passes,
    ///     at the event it waits for,
    ///     instead of hoping a time span is long enough on a loaded machine.
    ///     It exists in test builds only.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// passedWhenTold?: { value: boolean }
    /// ```
    #[cfg(any(test, feature = "test-only-switches"))]
    told: Option<&'static std::sync::atomic::AtomicBool>,
}

/// Construction and tests of a deadline.
impl Deadline {
    /// A deadline `limit` from now.
    pub fn after(limit: Duration) -> Deadline {
        return Deadline {
            at: Instant::now() + limit,
            #[cfg(any(test, feature = "test-only-switches"))]
            told: None,
        };
    }

    /// A deadline that also passes once `flag` is set,
    /// for a control that says itself when the run's time is up.
    #[cfg(any(test, feature = "test-only-switches"))]
    pub fn passing_when(flag: &'static std::sync::atomic::AtomicBool) -> Deadline {
        return Deadline {
            told: Some(flag),
            ..Deadline::after(Duration::from_secs(600))
        };
    }

    /// Whether the deadline has passed.
    pub fn passed(&self) -> bool {
        #[cfg(any(test, feature = "test-only-switches"))]
        if self
            .told
            .is_some_and(|flag| return flag.load(std::sync::atomic::Ordering::SeqCst))
        {
            return true;
        }
        return Instant::now() >= self.at;
    }

    /// The time left,
    /// zero when it has passed.
    pub fn remaining(&self) -> Duration {
        return self.at.saturating_duration_since(Instant::now());
    }
}

/// The tests of the deadline.
#[cfg(test)]
#[path = "deadline_tests.rs"]
mod deadline_tests;
