//! When a rate of answers is taken,
//! and what the search for the number of folders asked at once then does with it

/// Import the walk's shared part and its states.
/// What:
///     `super` is the file that declares this one,
/// `folders_read_ahead.rs`.
///     `Shared` is what the walk and its asking threads hold together,
///     `Questions` the states behind its lock.
/// Why:
///     The rate is a method of `Shared` and counts into `Questions`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shared, type Questions } from './folders_read_ahead.ts';
/// ```
use super::{Questions, Shared};
/// Import a length of time.
/// What:
///     `Duration` is the standard library's span of time;
///     `Instant`,
/// its sibling,
/// is a moment.
/// Why:
///     A rate is taken over at least so long.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;
/// Import the moment a count begins.
/// What:
///     `Instant` is a moment of a clock that never goes back.
/// Why:
///     A count of answers is timed from its beginning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now().
/// ```
use std::time::Instant;

/// How long a rate is taken over at least.
const WINDOW: Duration = Duration::from_millis(200);

/// Answers for each question in flight before a rate is worth reading:
/// each asker's second answer has been asked while all of them were busy.
const ANSWERS_FOR_A_RATE: usize = 2;

/// Methods of `Shared` that only the rate has.
impl Shared {
    /// Begin a new rate.
    /// `&self` lends the shared part,
    /// `&mut` lends the states to be changed.
    fn new_window(&self, questions: &mut Questions) {
        questions.window_start = Instant::now();
        questions.answers = 0;
        questions.raised_before = self.how.heard.times_raised();
    }

    /// Count one answer and,
    /// when enough came with all askers busy,
    /// let the search take the rate.
    /// `pub(super)` lets the declaring file call it.
    pub(super) fn judge_rate(&self, questions: &mut Questions, was_full: bool) {
        // A rate with idle askers says nothing about the drive.
        if !was_full {
            self.new_window(questions);
            return;
        }
        questions.answers += 1;
        let elapsed: Duration = questions.window_start.elapsed();
        let needed: usize = questions.count.allowed() * ANSWERS_FOR_A_RATE;
        if elapsed < WINDOW || questions.answers < needed {
            return;
        }
        let undisturbed: bool = !self.how.heard.is_raised() && self.how.heard.times_raised() == questions.raised_before;
        if undisturbed {
            // `as f64` turns the whole number into a floating one.
            let rate: f64 = questions.answers as f64 / elapsed.as_secs_f64();
            let next: usize = questions.count.next(rate);
            // `tracing::debug!` is a log line with named values; the `!` marks a macro.
            tracing::debug!(at_once = next, rate, "folders asked at once");
        }
        self.new_window(questions);
    }
}
