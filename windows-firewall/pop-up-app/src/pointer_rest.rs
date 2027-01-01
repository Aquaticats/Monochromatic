//! What:
//!     One action button's pointer-rest record and the rules that change it.
//! Why:
//!     Linux tests prove pointer arrival,
//!     leaving,
//!     lists,
//!     touch,
//!     pen and program moves before the Windows window uses them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type PointerEntry = { started: Instant; arrival: Arrival };
//! function recordPointerActivity(existing, inside, moving, source, now): PointerEntry | undefined;
//! function reconcilePointer(existing, present, now): PointerEntry | undefined;
//! function pointerRestAfterPress(existing, source, fromTouchEvent): PointerEntry | undefined;
//! ```

/// Import `Instant` for when a pointer arrival started.
/// What:
///     `std::time::Instant` is a monotonic moment used for rests and window ages.
/// Why:
///     Readiness subtracts the stored start from the decision moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Instant } from 'node:timers';
/// ```
use std::time::Instant;

/// Import the arrival kind stored on one pointer rest.
/// What:
///     `crate::click_guard::Arrival` says hardware or other movement;
///     `HoverState` is the measured rested duration the guard takes.
/// Why:
///     The stored entry converts to the guard's hover state at decision time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Arrival, HoverState } from './click_guard';
/// ```
use crate::click_guard::{
    Arrival,
    HoverState,
    pointer_hover_applies,
};

/// Import the click source used to decide arrival and direct contact.
/// What:
///     `crate::input_source::ClickSource` pairs the device kind with the hardware origin.
/// Why:
///     Hardware mouse movement sets the arrival,
///     while touch and pen skip the pointer rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ClickSource } from './input_source';
/// ```
use crate::input_source::ClickSource;

/// What:
///     `struct PointerEntry` is when the pointer arrived on one button and how.
/// Why:
///     Both buttons need the same two values to decide readiness.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PointerEntry = { started: Instant; arrival: Arrival };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PointerEntry {
    /// What:
    ///     `started: Instant` is when the pointer last moved onto the button.
    /// Why:
    ///     The rest duration is measured from this moment.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // started: Instant
    /// ```
    pub started: Instant,
    /// What:
    ///     `arrival: Arrival` says whether that movement came from Windows HARDWARE.
    /// Why:
    ///     A pointer placed by another program must not satisfy the rest rule.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // arrival: Arrival
    /// ```
    pub arrival: Arrival,
}

/// What:
///     `impl PointerEntry` measures one stored rest at a decision moment.
/// Why:
///     The shared record and the click guard both ask the same hover shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace PointerEntry { function hoverState(entry: PointerEntry, now: Instant): HoverState; }
/// ```
impl PointerEntry {
    /// What:
    ///     `fn hover_state(&self, now) -> HoverState` reports the rested time and arrival.
    /// Why:
    ///     Both the look and the click check take this measured value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function hoverState(now: Instant): HoverState
    /// ```
    pub fn hover_state(
        &self,
        now: Instant,
    ) -> HoverState {
        // What: Measure how long the pointer has rested since this entry started.
        // Why: The guard compares this duration with its rest threshold.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rested = now.minus(this.started);
        // ```
        let rested = now.saturating_duration_since(self.started);
        // What: Pair the measured rest with the stored arrival kind.
        // Why: The guard needs both to decide readiness.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { rested, arrival: this.arrival };
        // ```
        return HoverState {
            rested,
            arrival: self.arrival,
        };
    }
}

/// What:
///     `fn pointer_position_changed(previous, current) -> bool` says whether the real pointer moved to a new position.
/// Why:
///     Slint sends a synthetic move after a click release at the same position;
///     only a position change may count as the person's movement onto the button.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pointerPositionChanged(previous: { x: number; y: number } | undefined, current: { x: number; y: number }): boolean
/// ```
pub fn pointer_position_changed(
    previous: Option<(i32, i32)>,
    current: (i32, i32),
) -> bool {
    // What: Read the previous position or none.
    // Why: A missing baseline proves no movement yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const old = previous;
    // ```
    let old = match previous {
        // What: Use the previously measured position.
        // Why: A different current position is a real movement.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some(value) => value
        // ```
        Some(value) => value,
        // What: Treat a missing baseline as unchanged.
        // Why: Without a known earlier position no movement is proved.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // None => return false
        // ```
        None => return false,
    };
    // What: Compare the previous and current coordinates.
    // Why: Only a different coordinate pair is a real pointer move.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return old.x !== current.x || old.y !== current.y;
    // ```
    return old != current;
}

/// What:
///     `fn record_pointer_activity(existing, inside, moving, source, now)` updates one button's pointer rest.
/// Why:
///     The hover change,
///     pointer move,
///     leaving and touch cases all pass through one rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordPointerActivity(existing: PointerEntry | undefined, inside: boolean, moving: boolean, source: ClickSource, now: Instant): PointerEntry | undefined
/// ```
pub fn record_pointer_activity(
    existing: Option<PointerEntry>,
    inside: bool,
    moving: bool,
    source: ClickSource,
    now: Instant,
) -> Option<PointerEntry> {
    // What: Clear the entry as soon as the pointer is outside the button.
    // Why: A pointer that left has not rested on this button,
    //      whatever source the leave message carries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!inside) return undefined;
    // ```
    if !inside {
        // What: Return no hover entry for a pointer outside the button.
        // Why: Leaving must clear even an old hardware rest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What: Leave touch and pen contacts out of the hover rest.
    // Why: Direct contact answers without a resting pointer and must not dim the button.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!pointerHoverApplies(source)) return existing;
    // ```
    if !pointer_hover_applies(source) {
        // What: Keep whatever mouse rest was already stored.
        // Why: A finger or pen does not move the mouse pointer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return existing;
        // ```
        return existing;
    }
    // What: Handle a hover change that is not a pointer movement.
    // Why: Slint reports entering through a hover change with no current mouse message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!moving) { ... }
    // ```
    if !moving {
        // What: Keep an entry that already exists.
        // Why: A hover change must not reset a rest the pointer is already keeping.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (existing) return existing;
        // ```
        if existing.is_some() {
            // What: Return the existing rest unchanged.
            // Why: The pointer was already on the button.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return existing;
            // ```
            return existing;
        }
        // What: Start an unproven entry for a pointer that is already there.
        // Why: It keeps the button dim and its click ignored until a hardware move happens.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { started: now, arrival: 'other' };
        // ```
        return Some(PointerEntry {
            started: now,
            arrival: Arrival::Other,
        });
    }
    // What: Read the arrival kind from the movement source.
    // Why: Only movement Windows calls HARDWARE may start a ready rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arrival = Arrival.fromSource(source);
    // ```
    let arrival = Arrival::from_source(source);
    // What: Start a fresh hardware rest for a hardware movement.
    // Why: The rest measures from the latest movement on the button.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (arrival === 'hardware') return { started: now, arrival: 'hardware' };
    // ```
    if arrival == Arrival::Hardware {
        // What: Return the fresh hardware rest.
        // Why: A real hand move resets the 400 ms rest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { started: now, arrival: 'hardware' };
        // ```
        return Some(PointerEntry {
            started: now,
            arrival: Arrival::Hardware,
        });
    }
    // What: Check whether a real hardware rest already exists.
    // Why: A posted or synthetic move must not erase the person's arrival while the pointer stays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (existing?.arrival === 'hardware') return existing;
    // ```
    let keep_hardware = existing.is_some_and(|value| return value.arrival == Arrival::Hardware);
    if keep_hardware {
        // What: Return the existing hardware rest unchanged.
        // Why: The person's pointer is still resting on the button.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return existing;
        // ```
        return existing;
    }
    // What: Record a fresh unproven rest for a non-hardware move.
    // Why: A program moving the pointer keeps the button unready.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { started: now, arrival: 'other' };
    // ```
    return Some(PointerEntry {
        started: now,
        arrival: Arrival::Other,
    });
}

/// What:
///     `fn reconcile_pointer(existing, present, now)` aligns one button's entry with where the pointer really is.
/// Why:
///     Window open,
///     a list covering the button,
///     a list closing and a program moving the pointer can change presence without a pointer callback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reconcilePointer(existing: PointerEntry | undefined, present: boolean, now: Instant): PointerEntry | undefined
/// ```
pub fn reconcile_pointer(
    existing: Option<PointerEntry>,
    present: bool,
    now: Instant,
) -> Option<PointerEntry> {
    // What: Clear the entry when the pointer is not over this button.
    // Why: A covered or departed button must not keep a ready rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!present) return undefined;
    // ```
    if !present {
        // What: Return no entry for an absent pointer.
        // Why: Reconciliation found the button uncovered by the pointer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What: Keep an existing entry when the pointer is present.
    // Why: Polling must not restart a valid hardware rest or upgrade an unproven one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (existing) return existing;
    // ```
    if existing.is_some() {
        // What: Return the existing entry unchanged.
        // Why: Presence alone proves no new arrival.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return existing;
        // ```
        return existing;
    }
    // What: Create an unproven entry for a pointer found over the button.
    // Why: The button stays dim and its click ignored until a hardware move.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { started: now, arrival: 'other' };
    // ```
    return Some(PointerEntry {
        started: now,
        arrival: Arrival::Other,
    });
}

/// What:
///     `fn pointer_rest_after_press(existing, source, from_touch_event)` clears a mouse rest for direct contact.
/// Why:
///     A finger or pen on the button must not leave a stale mouse rest dimming it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pointerRestAfterPress(existing: PointerEntry | undefined, source: ClickSource, fromTouchEvent: boolean): PointerEntry | undefined
/// ```
pub fn pointer_rest_after_press(
    existing: Option<PointerEntry>,
    source: ClickSource,
    from_touch_event: bool,
) -> Option<PointerEntry> {
    // What: Check whether the press is direct contact from touch or pen.
    // Why: Those devices answer without a pointer rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (source.device.isDirectContact() || fromTouchEvent) return undefined;
    // ```
    if source.device.is_direct_contact() || from_touch_event {
        // What: Clear the mouse hover rest.
        // Why: A direct contact should not leave the button dimmed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What: Keep the mouse rest for a pointer press.
    // Why: A mouse press still follows the pointer rest rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return existing;
    // ```
    return existing;
}

/// What:
///     `mod tests;` pulls in the sidecar test file `pointer_rest_tests.rs`,
///     which covers pointer arrival,
///     rest,
///     leaving and return,
///     list cover and touch and pen contact.
/// Why:
///     The pointer-rest rules must be pinned on Linux without a real pointer or timer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './pointer_rest.test';
/// ```
#[cfg(test)]
#[path = "pointer_rest_tests.rs"]
mod tests;
