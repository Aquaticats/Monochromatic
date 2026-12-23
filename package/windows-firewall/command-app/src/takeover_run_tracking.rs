//! What:
//!     Remembering which forward take-over step failed while rollback lines arrive after it.
//! Why:
//!     The putting back prints its own rule counts,
//!     so the named step must stay the last forward one and never become a rollback line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class TakeoverRunTracking {
//!   observe(line: TakeoverProgressLine): void
//!   failureLine(): TakeoverProgressLine | undefined
//!   lastLine(): TakeoverProgressLine | undefined
//! }
//! ```

/// What:
///     `TakeoverProgressLine` is one parsed progress line the service printed.
/// Why:
///     The tracker stores the last forward line and the last line overall from these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverProgressLine } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::TakeoverProgressLine;

/// What:
///     `TakeoverRunTracking` remembers the forward step that failed and the last progress line.
///     Its sibling is one bare `Option`,
///     which could not tell forward lines from rollback lines.
/// Why:
///     A failure screen names the forward step even after rollback printed its counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TakeoverRunTracking = {
///   failureLine?: TakeoverProgressLine;
///   lastLine?: TakeoverProgressLine;
///   rollbackStarted: boolean;
/// };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TakeoverRunTracking {
    /// The last forward progress line before rollback started.
    failure_line: Option<TakeoverProgressLine>,
    /// The last progress line of either direction.
    last_line: Option<TakeoverProgressLine>,
    /// Whether a rollback line has been seen.
    rollback_started: bool,
}

/// What:
///     `TakeoverRunTracking` observes lines and hands back the step names.
/// Why:
///     The Windows runner forwards lines into this tested decision and reads only these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TakeoverRunTracking {
///   observe(line: TakeoverProgressLine): void {
///     if (line.what === 'rolling_back') this.rollbackStarted = true;
///     if (!this.rollbackStarted && line.what !== 'rolled_back') this.failureLine = line;
///     this.lastLine = line;
///   }
/// }
/// ```
impl TakeoverRunTracking {
    /// What:
    ///     `new` starts with no lines and no rollback seen.
    /// Why:
    ///     Each service run starts its own tracking.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(): TakeoverRunTracking { return new TakeoverRunTracking(); }
    /// ```
    pub fn new() -> Self {
        return Self::default();
    }

    /// What:
    ///     `observe` records one line and stops updating the failed step once rollback began.
    /// Why:
    ///     Rollback's own adding and removed lines must never replace the forward step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// observe(line: TakeoverProgressLine): void
    /// ```
    pub fn observe(
        &mut self,
        line: TakeoverProgressLine,
    ) {
        if line.what == "rolling_back" {
            // `rollback_started` marks the boundary so no later rollback line replaces the step.
            self.rollback_started = true;
        }
        if !self.rollback_started && line.what != "rolled_back" {
            // `.clone()` keeps the forward step before the line moves into `last_line`.
            self.failure_line = Some(line.clone());
        }
        // `Some(line)` stores the last line of either direction for the fallback phrase.
        self.last_line = Some(line);
    }

    /// What:
    ///     `failure_line` borrows the last forward line before rollback started.
    /// Why:
    ///     This line names the step that failed on the way forward.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// failureLine(): TakeoverProgressLine | undefined { return this.failureLine; }
    /// ```
    pub fn failure_line(&self) -> Option<&TakeoverProgressLine> {
        // `.as_ref()` borrows the stored line without moving it out.
        return self.failure_line.as_ref();
    }

    /// What:
    ///     `last_line` borrows the last progress line of either direction.
    /// Why:
    ///     When no forward line arrived,
    ///     the fallback phrase reads this one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lastLine(): TakeoverProgressLine | undefined { return this.lastLine; }
    /// ```
    pub fn last_line(&self) -> Option<&TakeoverProgressLine> {
        // `.as_ref()` borrows the stored line without moving it out.
        return self.last_line.as_ref();
    }
}

/// What:
///     `mod tests` declares the failure step tracking controls.
/// Why:
///     Which step is named after rollback lines arrive is pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `takeover_run_tracking_tests.rs` beside `takeover_run_tracking.rs`.
/// ```
#[cfg(test)]
#[path = "takeover_run_tracking_tests.rs"]
mod tests;
