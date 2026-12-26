//! One stretch without an output:
//! when to try,
//! how long to wait,
//! and when a person is told.

/// What:
///     `use std::time::{Duration, Instant};`.
///     A length of time,
///     and a point on a clock that never goes back.
/// Why:
///     The next attempt is set at a point in time,
///     and a test hands in points of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // performance.now() and plain numbers of milliseconds
/// ```
use std::time::{
    Duration,
    Instant,
};

/// How long after an output was lost a track that plays stays silent before the output is opened again.
///
/// Pulled headphones lose the output,
/// and Android also sends a broadcast on which the app pauses.
/// The two arrive in no fixed order;
/// opening only after this time leaves the pause room to arrive first.
/// The value is a choice,
/// not a measurement.
pub const SETTLE_AFTER_LOSS: Duration = Duration::from_millis(1000);

/// The wait after the first refused attempt;
/// each further wait doubles.
/// A choice,
/// not a measurement.
pub const FIRST_RETRY_WAIT: Duration = Duration::from_millis(100);

/// The longest wait between two attempts.
/// A choice,
/// not a measurement.
pub const LONGEST_RETRY_WAIT: Duration = Duration::from_secs(5);

/// The longest wait between two attempts while nothing is to play,
/// for a player that keeps trying then:
/// nobody waits for the sound,
/// so it asks seldom.
/// The owner's wish;
/// the value is a choice,
/// not a measurement.
pub const PAUSED_LONGEST_RETRY_WAIT: Duration = Duration::from_secs(60);

/// How long the output has to stay away,
/// while the track is to play,
/// before a person is told.
/// A choice,
/// not a measurement.
pub const TELL_AFTER: Duration = Duration::from_secs(5);

/// What:
///     A record of one stretch without an output.
///     `u32` is a 32-bit count that cannot be negative.
/// Why:
///     A player keeps trying across many turns of its loop and has to remember how far it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Recovery = { since: number; nextTry: number; wait: number; refusals: number; told: boolean };
/// ```
#[derive(Debug)]
pub struct Recovery {
    /// When the current stretch of trying began.
    since: Instant,
    /// The earliest point for the next attempt.
    next_try: Instant,
    /// The wait that follows the next refusal.
    wait: Duration,
    /// How many attempts in a row were refused.
    refusals: u32,
    /// Whether a person has been told about this stretch.
    told: bool,
    /// Whether a play,
    /// a seek or a load asked for the output during this stretch.
    /// A failure nobody asked for is told by the system,
    /// any other in the app.
    asked: bool,
}

/// The life of one stretch without an output.
impl Recovery {
    /// What:
    ///     A record whose first attempt is due after `delay`.
    ///     `now + delay` adds a length of time to a point in time.
    /// Why:
    ///     A lost output waits for [`SETTLE_AFTER_LOSS`];
    ///     a seek that needs an output does not wait.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static startingAt(now: number, delay: number): Recovery
    /// ```
    #[must_use]
    pub fn starting_at(
        now: Instant,
        delay: Duration,
    ) -> Recovery {
        return Recovery {
            since: now,
            next_try: now + delay,
            wait: FIRST_RETRY_WAIT,
            refusals: 0,
            told: false,
            asked: false,
        };
    }

    /// What:
    ///     A record whose first attempt is due now,
    ///     without the settle wait.
    /// Why:
    ///     When the system reports that the default output moved and the old device is still there,
    ///     the new default is known and ready,
    ///     so the first try goes at once;
    ///     the waits begin only when that try is refused.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static startingReady(now: number): Recovery
    /// ```
    #[must_use]
    pub fn starting_ready(now: Instant) -> Recovery {
        return Recovery::starting_at(now, Duration::ZERO);
    }

    /// A person or the player asked for something:
    /// count and waits start over.
    /// An output that is still settling keeps its point in time.
    pub fn ask_again(
        &mut self,
        now: Instant,
    ) {
        self.since = now;
        self.wait = FIRST_RETRY_WAIT;
        self.told = false;
        self.asked = true;
        if self.refusals > 0 {
            self.next_try = now;
        }
    }

    /// Whether no attempt was made yet and the first one still waits for its time.
    #[must_use]
    pub fn is_settling(
        &self,
        now: Instant,
    ) -> bool {
        return self.refusals == 0 && now < self.next_try;
    }

    /// Whether the next attempt of a player that keeps trying is due.
    #[must_use]
    pub fn is_due(
        &self,
        now: Instant,
    ) -> bool {
        return now >= self.next_try;
    }

    /// How many attempts in a row were refused.
    #[must_use]
    pub fn refusals(&self) -> u32 {
        return self.refusals;
    }

    /// An attempt was refused:
    /// the next one waits,
    /// and the wait after it is twice as long.
    pub fn refused(
        &mut self,
        now: Instant,
    ) {
        self.refused_up_to(now, LONGEST_RETRY_WAIT);
    }

    /// The same for an attempt refused while the player is paused:
    /// the waits grow on to [`PAUSED_LONGEST_RETRY_WAIT`].
    /// A press starts them over,
    /// as at any time.
    pub fn refused_while_paused(
        &mut self,
        now: Instant,
    ) {
        self.refused_up_to(now, PAUSED_LONGEST_RETRY_WAIT);
    }

    /// Note a refusal and double the wait up to the given longest one.
    fn refused_up_to(
        &mut self,
        now: Instant,
        longest: Duration,
    ) {
        self.refusals += 1;
        self.next_try = now + self.wait;
        // `.min(...)` keeps the smaller of the two.
        self.wait = (self.wait * 2).min(longest);
    }

    /// A person already knows about this stretch,
    /// so it is not told again until something is asked.
    pub fn mark_told(&mut self) {
        self.told = true;
    }

    /// What:
    ///     `Option<bool>` is "nothing",
    ///     or "tell now" carrying whether a person had asked for the output.
    ///     It answers "tell now" once for each stretch.
    /// Why:
    ///     The player words the two cases differently.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takeDueTelling(now: number): { asked: boolean } | undefined
    /// ```
    pub fn take_due_telling(
        &mut self,
        now: Instant,
    ) -> Option<bool> {
        if self.told || now.duration_since(self.since) < TELL_AFTER {
            return None;
        }
        self.told = true;
        return Some(self.asked);
    }
}

/// The waits and the telling,
/// with points in time handed in.
#[cfg(test)]
#[path = "recovery_tests.rs"]
mod tests;
