//! What:
//!     Reading the one-object-per-line JSON progress that `wfwc-svc.exe takeover` prints,
//!     and the plain state the progress screens read.
//! Why:
//!     The Windows runner only forwards these lines and draws their screens;
//!     how a line is read and which phase or side it belongs to is tested on Linux.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type TakeoverProgressLine = { what: string; count: number; of: number };
//! export function parseTakeoverProgressLine(text: string): TakeoverProgressLine | undefined
//! ```

/// What:
///     `crate::screen::Screen` is the rendered unit the progress state hands back.
/// Why:
///     The state returns screens so the console draws everything through the one screen place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen } from './screen.ts';
/// ```
use crate::screen::Screen;
/// What:
///     `serde::{ Deserialize, Serialize }` turns one JSON progress line into `TakeoverProgressLine`
///     and writes one back when the raised part forwards it to the console.
///     Its sibling is a hand parser,
///     which would repeat the three field rules twice.
/// Why:
///     `serde_json` reads the service's lines and writes the console's frames with one derive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.parse` and `JSON.stringify` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///     `TakeoverProgressLine` is one JSON object `{"what":...,"count":...,"of":...}` the service prints.
///     Its sibling is the human line,
///     which has no typed fields to read or compare.
/// Why:
///     The console turns each line into one updating screen and ignores what it does not know.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TakeoverProgressLine = { what: string; count: number; of: number };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct TakeoverProgressLine {
    /// The service word for this progress step.
    pub what: String,
    /// How many items of this step are done.
    pub count: usize,
    /// How many items this step has in total.
    pub of: usize,
}

/// What:
///     `parse_takeover_progress_line` reads one line of the service's JSON progress output.
///     Its sibling is a line-by-line splitter,
///     which only cuts bytes and does not validate fields.
/// Why:
///     A broken or unrelated line becomes `None` instead of a guessed step or count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseTakeoverProgressLine(text: string): TakeoverProgressLine | undefined {
///   try { const v = JSON.parse(text.trim()); if (typeof v.what !== 'string' ...) return undefined; return v; }
///   catch { return undefined; }
/// }
/// ```
pub fn parse_takeover_progress_line(text: &str) -> Option<TakeoverProgressLine> {
    // `.trim()` drops the newline the service's println adds before parsing.
    let trimmed: &str = text.trim();
    if trimmed.is_empty() {
        // `None` says an empty line carries no progress.
        return None;
    }
    // `serde_json::from_str` returns the parsed record or a syntax or shape error.
    let parsed: Result<TakeoverProgressLine, _> = serde_json::from_str(trimmed);
    // `match` keeps a valid line and drops any error.
    return match parsed {
        // `Some(value)` wraps the parsed progress line as present.
        Ok(value) => Some(value),
        // `None` says this line is not a usable progress line.
        Err(_) => None,
    };
}

/// What:
///     `TakeoverProgressState` remembers the last progress line and whether rollback began.
///     Its sibling is the raw `TakeoverProgressLine`,
///     which has no memory between lines.
/// Why:
///     A rollback reuses the words `adding` and `removed`,
///     so the words depend on which side is running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TakeoverProgressState {
///   last: TakeoverProgressLine | undefined;
///   rollingBack = false;
///   observe(line: TakeoverProgressLine): Screen | undefined
///   heartbeat(): Screen
/// }
/// ```
pub struct TakeoverProgressState {
    /// The last line a screen was built for,
    /// used when the service goes quiet for a few seconds.
    last: Option<TakeoverProgressLine>,
    /// Whether the service started putting the older version back.
    rolling_back: bool,
}

/// What:
///     `TakeoverProgressState::new` starts before any progress line arrived.
/// Why:
///     The first heartbeat while the service prepares says it is taking the older version's place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// static new(): TakeoverProgressState { return new TakeoverProgressState(); }
/// ```
impl TakeoverProgressState {
    /// What:
    ///     `new` builds an empty progress state.
    /// Why:
    ///     Every setup run starts a fresh state with no remembered phase.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new(): TakeoverProgressState { return { last: undefined, rollingBack: false }; }
    /// ```
    pub fn new() -> Self {
        // `Self { ... }` builds the empty state before the service prints anything.
        return Self {
            last: None,
            rolling_back: false,
        };
    }

    /// What:
    ///     `begin_rollback` marks the state as putting the older version back before any line arrives.
    /// Why:
    ///     A put-back run names its starting and still-working lines and rule words from the first frame.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// beginRollback(): void { this.rollingBack = true; }
    /// ```
    pub fn begin_rollback(&mut self) {
        self.rolling_back = true;
    }

    /// What:
    ///     `rolling_back` says whether the service began putting the older version back.
    /// Why:
    ///     The final failure screen needs to know whether the attempt reached rollback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rollingBack(): boolean { return this.rollingBack; }
    /// ```
    pub fn rolling_back(&self) -> bool {
        return self.rolling_back;
    }

    /// What:
    ///     `last` borrows the last progress line that had a screen.
    /// Why:
    ///     A failed run reports what failed from the step it was in last.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// last(): TakeoverProgressLine | undefined { return this.last; }
    /// ```
    pub fn last(&self) -> Option<&TakeoverProgressLine> {
        // `.as_ref()` borrows the stored line without moving it out of the state.
        return self.last.as_ref();
    }

    /// What:
    ///     `observe` turns one progress line into a screen,
    ///     or `None` when the word is unknown.
    /// Why:
    ///     The console prints only lines with words a person should see,
    ///     and remembers the last one for the heartbeat.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// observe(line: TakeoverProgressLine): Screen | undefined {
    ///   if (line.what === 'rolling_back' || line.what === 'rolled_back') this.rollingBack = true;
    ///   const screen = takeoverProgressScreen(line, this.rollingBack);
    ///   if (screen) this.last = line;
    ///   return screen;
    /// }
    /// ```
    pub fn observe(
        &mut self,
        line: TakeoverProgressLine,
    ) -> Option<Screen> {
        if line.what == "rolling_back" || line.what == "rolled_back" {
            self.rolling_back = true;
        }
        // `takeover_progress_screen` returns `None` for a word this build does not show.
        let screen: Option<Screen> =
            crate::screen::takeover_progress_screen(&line, self.rolling_back);
        if screen.is_some() {
            // `Some(line)` stores the last line that had a screen for a later heartbeat.
            self.last = Some(line);
        }
        return screen;
    }

    /// What:
    ///     `heartbeat` builds the line shown when no progress arrived for a few seconds.
    /// Why:
    ///     The person must not see the screen stand still without saying what is being done.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// heartbeat(): Screen {
    ///   return takeoverStillWorkingScreen(this.last, this.rollingBack);
    /// }
    /// ```
    pub fn heartbeat(&self) -> Screen {
        return crate::screen::takeover_still_working_screen(self.last.as_ref(), self.rolling_back);
    }
}

/// What:
///     `Default for TakeoverProgressState` builds the empty state.
/// Why:
///     Callers that need a fresh state can use the standard default.
impl Default for TakeoverProgressState {
    /// What:
    ///     `default` calls `new`.
    /// Why:
    ///     There is one way to build an empty progress state.
    fn default() -> Self {
        return Self::new();
    }
}

/// What:
///     `mod tests` declares the sidecar progress-line parser controls.
/// Why:
///     Reading the JSON lines is pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `takeover_progress_tests.rs` beside `takeover_progress.rs`.
/// ```
#[cfg(test)]
#[path = "takeover_progress_tests.rs"]
mod tests;
