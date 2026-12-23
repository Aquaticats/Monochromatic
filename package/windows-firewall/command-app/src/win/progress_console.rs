//! What:
//!     Drawing the take-over progress view on the Windows console:
//!     one line updated in place on a terminal,
//!     or complete plain lines without one.
//! Why:
//!     The console rendering of progress lives in one place used by raised and direct setup runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function paintShown(shown: ShownProgress): void
//! export function paintEvent(view: TakeoverProgressView, event: SetupProgressEvent): void
//! export function paintStart(view: TakeoverProgressView): void
//! export function paintHeartbeat(view: TakeoverProgressView): void
//! ```

/// What:
///     `crate::setup_run::SetupProgressEvent` is one progress event the setup run reports.
/// Why:
///     The painter chooses the progress line for each event through the view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupProgressEvent } from '../setup_run.ts';
/// ```
use crate::setup_run::SetupProgressEvent;
/// What:
///     `crate::takeover_progress_view::{ ShownProgress, TakeoverProgressView }` decide in-place versus plain lines.
/// Why:
///     The painter only renders and writes what the tested view chooses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ShownProgress, TakeoverProgressView } from '../takeover_progress_view.ts';
/// ```
use crate::takeover_progress_view::{
    ShownProgress,
    TakeoverProgressView,
};
/// What:
///     `wfwc_rule_core::screen::{ RenderOptions, Screen, render_screen }` render one screen for the console.
/// Why:
///     Progress lines use the same wrapping and colour rules as every screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RenderOptions, Screen, renderScreen } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    RenderOptions,
    Screen,
    render_screen,
};

/// What:
///     `render_for_console` renders one screen with the console's width and colour.
/// Why:
///     Terminal and plain progress lines follow the same layout as other screens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderForConsole(screen: Screen): string
/// ```
fn render_for_console(screen: &Screen) -> String {
    // `console::terminal_width` reads the visible window width or the default.
    let width: usize = crate::win::console::terminal_width();
    // `console::color_enabled` is true only on a terminal that supports colour.
    let color: bool = crate::win::console::color_enabled();
    // `render_screen` lays out the screen for that width and colour setting.
    return render_screen(screen, RenderOptions::new(width, color));
}

/// What:
///     `paint_shown` writes one view result either in place or as a complete line.
/// Why:
///     A terminal keeps one line counting on while a script gets readable complete lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function paintShown(shown: ShownProgress): void {
///   const text = renderForConsole(shown.screen);
///   if (shown.how === 'in_place') console.writeProgressLine(text.trimEnd());
///   else console.writeText(text);
/// }
/// ```
pub fn paint_shown(shown: ShownProgress) {
    // `match` chooses the line update rule for this view result.
    match shown {
        ShownProgress::InPlace(screen) => {
            // `render_for_console` lays the progress line out for the current console.
            let text: String = render_for_console(&screen);
            // `trim_end_matches` drops the renderer's newline before an in-place write.
            let line: &str = text.trim_end_matches('\n');
            crate::win::console::write_progress_line(line);
        }
        ShownProgress::Plain(screen) => {
            // `render_for_console` renders the complete line with its trailing newline.
            let text: String = render_for_console(&screen);
            crate::win::console::write_text(text.as_str());
        }
    }
}

/// What:
///     `paint_start` draws the starting line through the view.
/// Why:
///     The person sees what starts before the service prints its first progress line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function paintStart(view: TakeoverProgressView): void { paintShown(view.start()); }
/// ```
pub fn paint_start(view: &TakeoverProgressView) {
    // `view.start()` returns the starting screen in this view's drawing mode.
    paint_shown(view.start());
}

/// What:
///     `paint_event` shows one setup progress event when the view accepts it.
/// Why:
///     Service lines and setup step lines share this one console path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function paintEvent(view: TakeoverProgressView, event: SetupProgressEvent): void {
///   if (event.kind === 'takeover_line') { const shown = view.line(event.line); if (shown) paintShown(shown); }
///   else paintShown(view.setupStep(event.step, event.position, event.total));
/// }
/// ```
pub fn paint_event(
    view: &mut TakeoverProgressView,
    event: &SetupProgressEvent,
) {
    // `match` picks the line builder for a service progress line or a setup step.
    match event {
        SetupProgressEvent::TakeoverLine(line) => {
            if let Some(shown) = view.line(line.clone()) {
                // `paint_shown` writes the accepted progress line.
                paint_shown(shown);
            }
        }
        SetupProgressEvent::SetupStep {
            step,
            position,
            total,
        } => {
            // `view.setup_step` returns the line naming this other setup step.
            let shown: ShownProgress = view.setup_step(step, *position, *total);
            paint_shown(shown);
        }
    }
}

/// What:
///     `paint_heartbeat` draws the still-working line when no progress arrived for a while.
/// Why:
///     The progress line never stands still for more than a few seconds without saying what is being done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function paintHeartbeat(view: TakeoverProgressView): void {
///   const shown = view.heartbeat(); if (shown) paintShown(shown);
/// }
/// ```
pub fn paint_heartbeat(view: &mut TakeoverProgressView) {
    if let Some(shown) = view.heartbeat() {
        // `paint_shown` updates the line with the still-working words.
        paint_shown(shown);
    }
}
