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

/// Import the click-source classification and device kind.
/// What:
///     `crate::input_source::ClickSource` says whether Windows called the input HARDWARE,
///     and `InputDevice` says whether it was mouse,
/// touchpad,
/// touch or pen.
/// Why:
///     Only hardware pointer movement may count toward the pointer rest rule,
///     while touch and pen skip the rest and touchpad stays like the mouse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ClickSource, InputDevice } from './input_source';
/// ```
use crate::input_source::{
    ClickSource,
    InputDevice,
};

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
        // What: Check the hardware origin on the wrapped source.
        // Why: Only Windows' HARDWARE origin may start a pointer rest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (source.hardware) return 'hardware';
        // ```
        if source.hardware {
            // What: Return the hardware arrival.
            // Why: A hardware pointer movement may satisfy the arrival rule.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'hardware';
            // ```
            return Arrival::Hardware;
        }
        // What: Return the other arrival for every non-hardware source.
        // Why: Injected movement and window messages must not satisfy the rule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'other';
        // ```
        return Arrival::Other;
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
///     `struct PressState` is the recorded press-down of one action button.
/// Why:
///     A touch or pen click counts from the moment the contact comes down,
///     so its device,
///     origin and down-time must be remembered until release.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PressState = { device: InputDevice; hardware: boolean; from_touch_event: boolean; down_window_age: Duration };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PressState {
    /// What:
    ///     `device: InputDevice` is the device kind the press reported.
    /// Why:
    ///     Touch and pen use the direct-contact rule.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // device: InputDevice
    /// ```
    pub device: InputDevice,
    /// What:
    ///     `hardware: bool` says whether the press came from Windows HARDWARE.
    /// Why:
    ///     Only hardware contact may count as a person's answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // hardware: boolean
    /// ```
    pub hardware: bool,
    /// What:
    ///     `from_touch_event: bool` says whether Slint delivered the press as a touch event.
    /// Why:
    ///     Winit reports touch and pen through Touch events,
    ///     which mark direct contact even if the device kind is unavailable.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // from_touch_event: boolean
    /// ```
    pub from_touch_event: bool,
    /// What:
    ///     `down_window_age: Duration` is how long the window had been shown when the press came down.
    /// Why:
    ///     A finger or pen must come down on the button after the one-second settle,
    ///     not before.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // down_window_age: Duration
    /// ```
    pub down_window_age: Duration,
}

/// What:
///     `enum ClickVerdict` is the guard's decision for one action click.
/// Why:
///     The callbacks need to know whether to ignore the click and,
///     when answering,
///     whether the author is a person or needs permission.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClickVerdict = 'ignore' | { answer: { hardware: boolean } };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClickVerdict {
    /// What:
    ///     `ClickVerdict::Ignore` means the click must not answer at all.
    /// Why:
    ///     A click before the settle or without a proven pointer arrival must leave the window open.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'ignore'
    /// ```
    Ignore,
    /// What:
    ///     `ClickVerdict::Answer { hardware }` means the click answers with the given author origin.
    /// Why:
    ///     Hardware becomes a person's answer and any other origin needs permission.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // { answer: { hardware: boolean } }
    /// ```
    Answer {
        /// Whether the click came from hardware.
        hardware: bool,
    },
}

/// What:
///     `fn click_verdict(window_age, source, hover, press) -> ClickVerdict` applies the device rules to one action click.
/// Why:
///     Touch and pen skip pointer rest and arrival,
///     mouse and touchpad keep them,
///     and every device needs the one-second settle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clickVerdict(windowAge: Duration, source: ClickSource, hover: HoverState | undefined, press: PressState | undefined): ClickVerdict
/// ```
pub fn click_verdict(
    window_age: Duration,
    source: ClickSource,
    hover: Option<HoverState>,
    press: Option<PressState>,
) -> ClickVerdict {
    // What: Check whether this click or its recorded press is direct contact.
    // Why: Touch and pen skip the pointer rest and arrival rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const direct = source.device.isDirectContact() || press?.device.isDirectContact() || press?.from_touch_event;
    // ```
    let press_direct = match press {
        // What: Read the press's device and touch-event marker.
        // Why: Winit delivers touch and pen through Touch events.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some(p) => p.device.isDirectContact() || p.from_touch_event
        // ```
        Some(value) => value.device.is_direct_contact() || value.from_touch_event,
        // What: A missing press has no direct-contact marker.
        // Why: Mouse path does not need a recorded press.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // None => false
        // ```
        None => false,
    };
    // What: Combine the click source and the press marker.
    // Why: Either one can identify a touch or pen contact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const direct = source.device.isDirectContact() || press_direct;
    // ```
    let direct = source.device.is_direct_contact() || press_direct;
    // What: Apply the direct-contact rule for touch and pen.
    // Why: Their contact comes down at once and has no resting pointer or arrival movement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (direct) { ... }
    // ```
    if direct {
        // What: Require the recorded press to know when the contact came down.
        // Why: A touch without a down record cannot prove it came after the second.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const p = press; if (!p) return 'ignore';
        // ```
        let recorded = match press {
            // What: Use the recorded press.
            // Why: It holds the down-time and hardware origin.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Some(value) => value
            // ```
            Some(value) => value,
            // What: Ignore a direct-contact click with no down record.
            // Why: The down-time rule cannot be checked without it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // None => return 'ignore'
            // ```
            None => return ClickVerdict::Ignore,
        };
        // What: Refuse a contact that came down before the window settled.
        // Why: A finger must come down on the button after the second, not before.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (recorded.down_window_age < WINDOW_SETTLE) return 'ignore';
        // ```
        if recorded.down_window_age < WINDOW_SETTLE {
            // What: Ignore the too-early contact.
            // Why: The person must lift and touch again after the settle.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'ignore';
            // ```
            return ClickVerdict::Ignore;
        }
        // What: Refuse a click whose current window age is still under the settle.
        // Why: The second rule applies to the click moment as well.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (window_age < WINDOW_SETTLE) return 'ignore';
        // ```
        if window_age < WINDOW_SETTLE {
            // What: Ignore the click while the window is still settling.
            // Why: A click meant for what was there before must not answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'ignore';
            // ```
            return ClickVerdict::Ignore;
        }
        // What: Answer with the press origin.
        // Why: Hardware touch or pen becomes a person's answer and injected contact needs permission.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { answer: { hardware: recorded.hardware } };
        // ```
        return ClickVerdict::Answer {
            hardware: recorded.hardware,
        };
    }
    // What: Apply the mouse and touchpad pointer rule.
    // Why: Those devices move a pointer and need the settle, hardware arrival and rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!buttonReady(windowAge, hover)) return 'ignore';
    // ```
    if !button_ready(window_age, hover) {
        // What: Ignore the click when the pointer rule fails.
        // Why: The button is not ready for a pointer click.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'ignore';
        // ```
        return ClickVerdict::Ignore;
    }
    // What: Answer with the click source origin.
    // Why: Hardware becomes a person and other origins need permission.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { answer: { hardware: source.hardware } };
    // ```
    return ClickVerdict::Answer {
        hardware: source.hardware,
    };
}

/// What:
///     `fn pointer_hover_applies(source: ClickSource) -> bool` says whether pointer movement updates hover rest.
/// Why:
///     Touch and pen contacts must not leave a resting hover or dimmed button look behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pointerHoverApplies(source: ClickSource): boolean
/// ```
pub fn pointer_hover_applies(source: ClickSource) -> bool {
    // What: Accept hover updates only from devices that move a pointer.
    // Why: Mouse and touchpad hover; touch and pen do not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return source.device.movesPointer();
    // ```
    return source.device.moves_pointer();
}

/// What:
///     `fn list_choice_accepts(source: ClickSource) -> bool` says whether a choice button or list row takes this click.
/// Why:
///     Choice buttons and rows accept any hardware device and ignore injected or window-message input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listChoiceAccepts(source: ClickSource): boolean
/// ```
pub fn list_choice_accepts(source: ClickSource) -> bool {
    // What: Accept only HARDWARE origins.
    // Why: Hardware touch, pen, touchpad and mouse all count and injected input stays out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return source.hardware;
    // ```
    return source.hardware;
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
