//! What:
//!     Turning the service's progress frames into what the console writes:
//!     one line updated in place on a terminal,
//!     or plain milestone lines without one.
//! Why:
//!     The console and its tests decide from plain values which line appears and how often.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type ShownProgress = { how: 'in_place' | 'plain'; screen: Screen };
//! export class TakeoverProgressView { ... }
//! ```

/// What:
///     `wfwc_rule_core::screen::{ Screen, SetupStep, setup_step_progress_screen, takeover_put_back_starting_screen, takeover_starting_screen }`
///     are the screen builders and setup step values this view paints.
/// Why:
///     Every word a person reads comes from rule-core and the view only chooses when to show it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen, SetupStep, setupStepProgressScreen, takeoverPutBackStartingScreen, takeoverStartingScreen } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    Screen,
    SetupStep,
    setup_step_progress_screen,
    takeover_put_back_starting_screen,
    takeover_starting_screen,
};
/// What:
///     `wfwc_rule_core::{ TakeoverProgressLine, TakeoverProgressState }` remember progress and map each line.
/// Why:
///     The view reuses the tested state so rollback words and the last line stay in rule-core.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverProgressLine, TakeoverProgressState } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    TakeoverProgressLine,
    TakeoverProgressState,
};

/// What:
///     `PLAIN_PROGRESS_STEP` is how many rule counts pass before a plain line is printed again.
///     Its sibling is every line on a terminal,
///     which updates one line in place instead.
/// Why:
///     A script gets a few readable milestone lines instead of one for every hundred rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLAIN_PROGRESS_STEP = 500;
/// ```
const PLAIN_PROGRESS_STEP: usize = 500;

/// What:
///     `ShownProgress` says whether one screen updates the line in place or is written as a plain line.
///     Its sibling is a bare `Screen`,
///     which would leave the console guessing the drawing mode.
/// Why:
///     A terminal must not scroll while one line counts on,
///     while a script needs ordinary complete lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShownProgress = { how: 'in_place' | 'plain'; screen: Screen };
/// ```
pub enum ShownProgress {
    /// One line written over the previous progress line.
    InPlace(
        /// The screen whose single line counts on.
        Screen,
    ),
    /// One complete line written with a newline.
    Plain(
        /// The screen written as its own line.
        Screen,
    ),
}

/// What:
///     `TakeoverProgressView` decides which progress lines appear and how.
///     Its sibling is `TakeoverProgressState`,
///     which only remembers lines and maps their words.
/// Why:
///     Terminal and non-terminal runs share one state while printing different numbers of lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TakeoverProgressView {
///   terminal: boolean; state: TakeoverProgressState; lastPlain?: [string, number, number];
///   line(line: TakeoverProgressLine): ShownProgress | undefined
///   heartbeat(): ShownProgress | undefined
///   setupStep(step: SetupStep, position: number, total: number): ShownProgress
/// }
/// ```
pub struct TakeoverProgressView {
    /// Whether the console has a real terminal and can update one line.
    terminal: bool,
    /// Whether this run puts the older version back from its first line.
    putting_back: bool,
    /// Whether this run sets up a PC with no older version.
    setup_only: bool,
    /// The shared progress state that maps words and remembers rollback.
    state: TakeoverProgressState,
    /// The last plain rule line printed,
    /// so the same count is not written twice.
    last_plain: Option<(String, usize, usize)>,
}

/// What:
///     `TakeoverProgressView::new` starts a view for a terminal or a plain script.
/// Why:
///     One view lives from the first progress frame until the end screen clears the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// static new(terminal: boolean): TakeoverProgressView { ... }
/// ```
impl TakeoverProgressView {
    /// What:
    ///     `new` builds a view that remembers no progress yet.
    /// Why:
    ///     Each setup run starts with its own progress history.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new(terminal: boolean): TakeoverProgressView {
    ///   return { terminal, state: TakeoverProgressState.new(), lastPlain: undefined };
    /// }
    /// ```
    pub fn new(terminal: bool) -> Self {
        // `Self { ... }` builds a fresh view with no printed milestone yet.
        return Self {
            terminal,
            putting_back: false,
            setup_only: false,
            state: TakeoverProgressState::new(),
            last_plain: None,
        };
    }

    /// What:
    ///     `for_setup` starts a view for a setup that has no older version to take over.
    /// Why:
    ///     Its quiet wait says setup is still setting wfwc up,
    ///     never that it is taking a version's place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static forSetup(terminal: boolean): TakeoverProgressView {
    ///   const view = new TakeoverProgressView(terminal);
    ///   view.setupOnly = true;
    ///   return view;
    /// }
    /// ```
    pub fn for_setup(terminal: bool) -> Self {
        return Self {
            terminal,
            putting_back: false,
            setup_only: true,
            state: TakeoverProgressState::new(),
            last_plain: None,
        };
    }

    /// What:
    ///     `for_put_back` starts a view for finishing putting the older version back.
    /// Why:
    ///     The starting and still-working lines and rule words name the put-back from the first frame.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static forPutBack(terminal: boolean): TakeoverProgressView {
    ///   const view = new TakeoverProgressView(terminal);
    ///   view.puttingBack = true;
    ///   view.state.beginRollback();
    ///   return view;
    /// }
    /// ```
    pub fn for_put_back(terminal: bool) -> Self {
        // `TakeoverProgressState::new` starts the state before the put-back begins.
        let mut state: TakeoverProgressState = TakeoverProgressState::new();
        state.begin_rollback();
        return Self {
            terminal,
            putting_back: true,
            setup_only: false,
            state,
            last_plain: None,
        };
    }

    /// What:
    ///     `start` gives the first line shown as soon as the raised part begins.
    /// Why:
    ///     The screen says what is being done before the service prints its first progress line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// start(): ShownProgress {
    ///   const screen = takeoverStartingScreen();
    ///   return this.terminal ? { how: 'in_place', screen } : { how: 'plain', screen };
    /// }
    /// ```
    pub fn start(&self) -> ShownProgress {
        // `takeover_put_back_starting_screen` names the put-back while other runs start a take-over.
        let screen: Screen = if self.putting_back {
            takeover_put_back_starting_screen()
        } else {
            takeover_starting_screen()
        };
        if self.terminal {
            // `ShownProgress::InPlace` updates the one progress line on a terminal.
            return ShownProgress::InPlace(screen);
        }
        // `ShownProgress::Plain` writes one complete line without a terminal.
        return ShownProgress::Plain(screen);
    }

    /// What:
    ///     `line` shows one service progress line when it is due in this mode.
    /// Why:
    ///     A terminal shows every update in place,
    ///     while a script gets milestones and every change of step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// line(line: TakeoverProgressLine): ShownProgress | undefined {
    ///   const screen = this.state.observe(line);
    ///   if (!screen) return undefined;
    ///   if (this.terminal) return { how: 'in_place', screen };
    ///   if (!plainDue(line, this.lastPlain)) return undefined;
    ///   this.lastPlain = [line.what, line.count, line.of];
    ///   return { how: 'plain', screen };
    /// }
    /// ```
    pub fn line(
        &mut self,
        line: TakeoverProgressLine,
    ) -> Option<ShownProgress> {
        // `.clone()` keeps the values for the plain milestone check below.
        let line_for_plain: TakeoverProgressLine = line.clone();
        // `.observe(...)` returns the mapped screen or `None` for a word this build ignores.
        let screen: Screen = self.state.observe(line)?;
        if self.terminal {
            // `ShownProgress::InPlace` replaces the line currently shown.
            return Some(ShownProgress::InPlace(screen));
        }
        if !plain_progress_due(&line_for_plain, self.last_plain.as_ref()) {
            // `None` skips a rule count between the plain milestones.
            return None;
        }
        // `Some((what, count, of))` remembers the milestone just printed.
        self.last_plain = Some((
            line_for_plain.what.clone(),
            line_for_plain.count,
            line_for_plain.of,
        ));
        // `Some(ShownProgress::Plain(screen))` hands one complete line to the console.
        return Some(ShownProgress::Plain(screen));
    }

    /// What:
    ///     `heartbeat` shows the still-working line on a terminal when progress is quiet.
    /// Why:
    ///     The line never stands still for more than a few seconds without saying what is being done.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// heartbeat(): ShownProgress | undefined {
    ///   if (!this.terminal) return undefined;
    ///   return { how: 'in_place', screen: this.state.heartbeat() };
    /// }
    /// ```
    pub fn heartbeat(&mut self) -> Option<ShownProgress> {
        if !self.terminal {
            // `None` keeps a plain script free of repeated heartbeat lines.
            return None;
        }
        if self.setup_only {
            // `setup_still_working_screen` says setup is running when no older version exists.
            return Some(ShownProgress::InPlace(
                wfwc_rule_core::screen::setup_still_working_screen(),
            ));
        }
        // `Some(ShownProgress::InPlace(...))` updates the line with the still-working words.
        return Some(ShownProgress::InPlace(self.state.heartbeat()));
    }

    /// What:
    ///     `setup_step` shows which other setup step runs beside the take-over.
    /// Why:
    ///     Steps after the take-over also tell the person what is being done.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setupStep(step: SetupStep, position: number, total: number): ShownProgress {
    ///   const screen = setupStepProgressScreen(step, position, total);
    ///   return this.terminal ? { how: 'in_place', screen } : { how: 'plain', screen };
    /// }
    /// ```
    pub fn setup_step(
        &mut self,
        step: &SetupStep,
        position: usize,
        total: usize,
    ) -> ShownProgress {
        // `setup_step_progress_screen` writes the step label from rule-core.
        let screen: Screen = setup_step_progress_screen(step, position, total);
        if self.terminal {
            // `ShownProgress::InPlace` replaces the line currently shown.
            return ShownProgress::InPlace(screen);
        }
        // `ShownProgress::Plain` gives scripts one complete line.
        return ShownProgress::Plain(screen);
    }

    /// What:
    ///     `last_line` gives the last service progress line the view accepted.
    /// Why:
    ///     A failed takeover reports what failed from the last progress line it reached.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lastLine(): TakeoverProgressLine | undefined { return this.state.last(); }
    /// ```
    pub fn last_line(&self) -> Option<&TakeoverProgressLine> {
        return self.state.last();
    }
}

/// What:
///     `plain_progress_due` says whether one progress line is written in a script without a terminal.
/// Why:
///     Phase changes and every hundredth rule count give readable milestones without a thousand lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plainProgressDue(line: TakeoverProgressLine, last: [string, number, number] | undefined): boolean {
///   if (last && last[0] === line.what && last[1] === line.count && last[2] === line.of) return false;
///   if (line.what === 'adding' || line.what === 'added' || line.what === 'removing' || line.what === 'removed') {
///     return line.count === 0 || line.count === line.of || line.count % PLAIN_PROGRESS_STEP === 0;
///   }
///   return true;
/// }
/// ```
fn plain_progress_due(
    line: &TakeoverProgressLine,
    last: Option<&(String, usize, usize)>,
) -> bool {
    // `match` compares the candidate milestone with the last plain line printed.
    match last {
        Some((what, count, of)) if *what == line.what && *count == line.count && *of == line.of => {
            // `false` skips a line that was already printed.
            return false;
        }
        _ => {}
    }
    let is_rule_count: bool = matches!(
        line.what.as_str(),
        "adding" | "added" | "removing" | "removed"
    );
    if !is_rule_count {
        // `true` always prints a phase line in plain mode.
        return true;
    }
    // `count == 0` or the total prints the first and last rule counts, and each hundredth prints one.
    return line.count == 0
        || line.count == line.of
        || line.count.is_multiple_of(PLAIN_PROGRESS_STEP);
}

/// What:
///     `mod tests` declares the progress view controls.
/// Why:
///     Which lines appear in terminal and plain mode is pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `takeover_progress_view_tests.rs` beside `takeover_progress_view.rs`.
/// ```
#[cfg(test)]
#[path = "takeover_progress_view_tests.rs"]
mod tests;
