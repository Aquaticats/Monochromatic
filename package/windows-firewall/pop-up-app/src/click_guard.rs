//! What:
//!     The pure decision of whether an Allow or Block click is ready to count.
//! Why:
//!     A click meant for something that was under the pointer before the pop-up appeared must not answer,
//!     and a pointer placed on a button by another program must not satisfy the rest rule.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Arrival = 'hardware' | 'other';
//! function buttonReady(windowAge: Duration, hover: HoverState | undefined): boolean;
//! ```

/// Import `Duration` for the settle and rest thresholds.
/// What:
///     `std::time::Duration` is a span of time used by both thresholds and tests.
/// Why:
///     The guard compares measured ages without touching any Windows API.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Duration } from 'node:timers';
/// ```
use std::time::Duration;

/// Import the click-source classification.
/// What:
///     `crate::input_source::ClickSource` says whether Windows called the pointer input HARDWARE.
/// Why:
///     Only hardware pointer movement may count toward the pointer rest rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ClickSource } from './input_source';
/// ```
use crate::input_source::ClickSource;

/// What:
///     `const WINDOW_SETTLE: Duration` is the second a pop-up must be on screen before its actions count.
/// Why:
///     A click meant for what was in the corner a moment ago must not answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOW_SETTLE = Duration.fromMillis(1000);
/// ```
pub const WINDOW_SETTLE: Duration = Duration::from_secs(1);

/// What:
///     `const POINTER_REST: Duration` is how long the pointer must rest on one button before a click counts.
/// Why:
///     A pointer merely passing over the button on its way somewhere else must not answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POINTER_REST = Duration.fromMillis(400);
/// ```
pub const POINTER_REST: Duration = Duration::from_millis(400);

/// What:
///     `enum Arrival` records what kind of pointer movement last brought the pointer onto a button.
/// Why:
///     A program can call `SetCursorPos` to put the pointer on Allow before a real click elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Arrival = 'hardware' | 'other';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrival {
    /// What:
    ///     `Arrival::Hardware` means Windows called the movement HARDWARE.
    /// Why:
    ///     Only hardware movement proves the person moved the pointer there.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'hardware'
    /// ```
    Hardware,
    /// What:
    ///     `Arrival::Other` means the movement came from any other source.
    /// Why:
    ///     A program's `SetCursorPos` or an injected movement must not make a button ready.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'other'
    /// ```
    Other,
}

/// What:
///     `impl Arrival` maps a click-source reading to the pointer-arrival value.
/// Why:
///     The Windows pointer callback and the pure tests share one hardware-only rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Arrival { function fromSource(source: ClickSource): Arrival; }
/// ```
impl Arrival {
    /// What:
    ///     `fn from_source(source: ClickSource) -> Arrival` keeps Hardware and turns anything else into Other.
    /// Why:
    ///     The window treats only Windows' HARDWARE source as a person's pointer movement.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function fromSource(source: ClickSource): Arrival
    /// ```
    pub fn from_source(source: ClickSource) -> Arrival {
        // What: Return the arrival kind for the given source.
        // Why: Stub until the guard is implemented.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return source === 'hardware' ? 'hardware' : 'other';
        // ```
        match source {
            ClickSource::Hardware => return Arrival::Hardware,
            ClickSource::Other => return Arrival::Other,
        }
    }
}

/// What:
///     `struct HoverState` is the measured pointer rest on one button.
/// Why:
///     The readiness check only needs the rest duration and how the pointer arrived.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HoverState = { rested: Duration; arrival: Arrival };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HoverState {
    /// How long the pointer has stayed on the button.
    pub rested: Duration,
    /// What kind of movement brought the pointer onto the button.
    pub arrival: Arrival,
}

/// What:
///     `fn button_ready(window_age: Duration, hover: Option<HoverState>) -> bool` says whether an action click may count.
/// Why:
///     Both requirements,
///     one second on screen and a hardware-moved resting pointer,
///     must hold together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buttonReady(windowAge: Duration, hover: HoverState | undefined): boolean
/// ```
pub fn button_ready(
    window_age: Duration,
    hover: Option<HoverState>,
) -> bool {
    // What: Refuse the click until the window has been on screen for the full settle time.
    // Why: A click meant for what was in the corner a moment ago must not answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (windowAge < WINDOW_SETTLE) return false;
    // ```
    if window_age < WINDOW_SETTLE {
        // What: Report not ready while the window is still settling.
        // Why: The pop-up may have appeared under an in-progress click.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return false;
        // ```
        return false;
    }
    // What: Read the hover state or refuse when the pointer is not on the button.
    // Why: A click without a resting hover has no proven dwell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!hover) return false;
    // ```
    let state = match hover {
        // What: Use the measured hover state.
        // Why: Its arrival and rest decide the remaining checks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some(value) => value
        // ```
        Some(value) => value,
        // What: Report not ready when there is no hover.
        // Why: The pointer never rested on this button.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // None => return false
        // ```
        None => return false,
    };
    // What: Require hardware movement to have brought the pointer onto the button.
    // Why: Another program can set the pointer there just before a real click elsewhere.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (state.arrival !== 'hardware') return false;
    // ```
    if state.arrival != Arrival::Hardware {
        // What: Report not ready for a non-hardware arrival.
        // Why: SetCursorPos and injected movement must not satisfy the rest rule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return false;
        // ```
        return false;
    }
    // What: Require the pointer to have rested on the button for the dwell time.
    // Why: A pointer passing over on its way elsewhere must not answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return state.rested >= POINTER_REST;
    // ```
    return state.rested >= POINTER_REST;
}

/// What:
///     `fn button_looks_ready(window_age: Duration, hover: Option<HoverState>) -> bool`
///     decides whether a button is painted at full strength.
/// Why:
///     The quiet look must dim the buttons while the window settles,
///     and dim one button while its pointer is still arriving or resting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buttonLooksReady(windowAge: Duration, hover: HoverState | undefined): boolean
/// ```
pub fn button_looks_ready(
    window_age: Duration,
    hover: Option<HoverState>,
) -> bool {
    // What: Keep both buttons dim until the window settles.
    // Why: The first second is the moment a stray click could land.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (windowAge < WINDOW_SETTLE) return false;
    // ```
    if window_age < WINDOW_SETTLE {
        // What: Report a dim look while settling.
        // Why: Quietly shows actions are not ready yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return false;
        // ```
        return false;
    }
    // What: Look normal when the pointer is not on this button.
    // Why: A settled button only shows the waiting look while its pointer waits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!hover) return true;
    // ```
    let state = match hover {
        // What: Use the hover state when the pointer is on the button.
        // Why: Its rest and arrival decide the look.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some(value) => value
        // ```
        Some(value) => value,
        // What: Look ready when no hover is recorded.
        // Why: The button is settled and the pointer is elsewhere.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // None => return true
        // ```
        None => return true,
    };
    // What: While hovered, look ready only when a click would count.
    // Why: A pointer still moving, resting or placed by another program stays dim.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return buttonReady(window_age, Some(state));
    // ```
    return button_ready(window_age, Some(state));
}

/// What:
///     `enum ActionButton` names the two action buttons that have a readiness gate.
/// Why:
///     Each button tracks its own pointer rest and publishes its own ready state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ActionButton = 'allow' | 'block';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionButton {
    /// What:
    ///     `ActionButton::Allow` is the Allow button.
    /// Why:
    ///     Its gate and ready state stay separate from Block's.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'allow'
    /// ```
    Allow,
    /// What:
    ///     `ActionButton::Block` is the Block button.
    /// Why:
    ///     Its countdown and label change independently of Allow.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'block'
    /// ```
    Block,
}

/// What:
///     `mod tests;` pulls in the sidecar tests for the click guard.
/// Why:
///     The repository keeps unit tests in `*_tests.rs` records beside the code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './click_guard.test';
/// ```
#[cfg(test)]
#[path = "click_guard_tests.rs"]
mod tests;
