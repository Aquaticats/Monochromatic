//! Keyboard focus across several toplevels:
//!  a new window takes focus,
//!  and focus returns to the most recently focused remaining window when one goes away.
//!
//! A hosted app opens native dialogs (a folder chooser from `zenity`,
//!  `kdialog`,
//!  or a desktop portal) as further toplevels of other client processes.
//!  A desktop compositor hands focus back to the window underneath when the dialog closes;
//!  without this module the app would keep no keyboard focus.

/// Smithay compositor types.
use smithay::{
    reexports::{
        calloop::{
            timer::{
                TimeoutAction,
                Timer,
            },
        },
        wayland_protocols::xdg::shell::server::xdg_toplevel,
        wayland_server::{
            Resource,
            protocol::wl_surface::WlSurface,
        },
    },
    utils::{
        SERIAL_COUNTER,
        user_data::UserDataMap,
    },
    wayland::{
        compositor::SurfaceData,
        shell::xdg::ToplevelState,
    },
};
/// Structured logging.
use tracing::{
    debug,
    info,
    warn,
};
/// Imports the duration type of the initial-focus delay.
use std::time::{
    Duration,
    Instant,
};

/// Sibling modules of this crate.
use crate::state::Compositor;

/// Put a surface first in the focus order,
///  dropping any earlier entry for it.
///
/// What:
///      `pub fn promote<T: PartialEq>(order: &mut Vec<T>, item: T)`.
///  Generic over the entry type so the order logic is tested without a display.
/// Why:
///       The order is most recently focused first,
///  and it is the list focus returns through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function promote(order: Surface[], surface: Surface): void { order.splice(order.indexOf(surface), 1); order.unshift(surface); }
/// ```
pub fn promote<T: PartialEq>(
    order: &mut Vec<T>,
    item: T,
) {
    let mut index = 0;
    while index < order.len() {
        if order[index] == item {
            order.remove(index);
        } else {
            index += 1;
        }
    }
    order.insert(0, item);
}

/// Whether a toplevel's pending state has the activated flag.
///
/// What:
///      `fn is_activated(pending: &mut ToplevelState) -> bool`.
/// Why:
///       `with_pending_state` takes it by path instead of a closure that captured nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isActivated = (pending: ToplevelState): boolean => pending.states.has("activated");
/// ```
fn is_activated(pending: &mut ToplevelState) -> bool {
    return pending.states.contains(xdg_toplevel::State::Activated);
}

/// Sets the activated flag on a toplevel's pending state.
///
/// What:
///      `fn mark_activated(pending: &mut ToplevelState)`.
/// Why:
///       `with_pending_state` takes it by path instead of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const markActivated = (pending: ToplevelState): void => { pending.states.add("activated"); };
/// ```
fn mark_activated(pending: &mut ToplevelState) {
    pending.states.set(xdg_toplevel::State::Activated);
}

/// Clears the activated flag on a toplevel's pending state.
///
/// What:
///      `fn mark_deactivated(pending: &mut ToplevelState)`.
/// Why:
///       `with_pending_state` takes it by path instead of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const markDeactivated = (pending: ToplevelState): void => { pending.states.delete("activated"); };
/// ```
fn mark_deactivated(pending: &mut ToplevelState) {
    pending.states.unset(xdg_toplevel::State::Activated);
}

/// Mark exactly one toplevel as activated,
///  configuring the ones whose state changed.
///
/// What:
///      `fn apply_activation(state: &mut Compositor, active: Option<&WlSurface>)`.
/// Why:
///       Toolkits draw focus styling and pause or resume work from the activated state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyActivation(state: Compositor, active?: Surface): void { ... }
/// ```
fn apply_activation(
    state: &mut Compositor,
    active: Option<&WlSurface>,
) {
    for window in state.space.elements() {
        let Some(toplevel) = window.toplevel() else {
            continue;
        };
        let wanted = active == Some(toplevel.wl_surface());
        let current = toplevel.with_pending_state(is_activated);
        if wanted {
            toplevel.with_pending_state(mark_activated);
        } else {
            toplevel.with_pending_state(mark_deactivated);
        }
        let changed = current != wanted;
        if changed && toplevel.is_initial_configure_sent() {
            toplevel.send_pending_configure();
        }
    }
}

/// Marks a surface whose one delayed first focus has been scheduled.
struct FirstMappedFocusClaimed;

/// Claims a surface's one delayed first focus,
///  answering `true` only the first time.
///
/// What:
///      `pub fn claim_first_mapped_focus(data: &UserDataMap) -> bool`.
///  Stores a marker in the surface's own data map.
/// Why:
///       Every commit of a mapped window passes the same code;
///  without the marker each commit of an unfocused window would focus it again.
pub fn claim_first_mapped_focus(data: &UserDataMap) -> bool {
    return data.insert_if_missing(first_mapped_focus_claimed);
}

/// Claims the first mapped focus from the states `with_states` hands out.
pub fn claim_first_mapped_focus_of(states: &SurfaceData) -> bool {
    return claim_first_mapped_focus(&states.data_map);
}

/// Builds the marker that [`claim_first_mapped_focus`] stores.
fn first_mapped_focus_claimed() -> FirstMappedFocusClaimed {
    return FirstMappedFocusClaimed;
}

/// How long a newly mapped toplevel of a screen-reader session waits before first keyboard focus.
///
/// Sessions without a screen reader focus right after the first configure.
///
/// What:
///      `pub const INITIAL_FOCUS_DELAY: Duration = Duration::from_millis(100)`.
/// Why:
///       Measured on 2026-12-22 with zenity 4.2.2 under GTK 4.24.2 and Orca 51.2:
///  with immediate keyboard focus at the first buffer commit,
///  Orca queried the dialog's active-state event source before GTK had exposed that
///  object on the accessibility bus,
///  marked the object dead,
///  and did not announce the dialog title;
///  with this delay every one of four consecutive runs announced the title.
///  The delay lets GTK finish mapping and exposing its accessibility tree,
///  while staying short enough that a person does not notice it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INITIAL_FOCUS_DELAY_MS = 100;
/// ```
pub const INITIAL_FOCUS_DELAY: Duration = Duration::from_millis(100);

/// Give a surface keyboard focus and make it the most recently focused window.
///
/// What:
///      `pub fn focus_surface(state: &mut Compositor, surface: WlSurface)`.
/// Why:
///       Used when a window is mapped and when focus returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function focusSurface(state: Compositor, surface: Surface): void { ... }
/// ```
pub fn focus_surface(
    state: &mut Compositor,
    surface: WlSurface,
) {
    promote(&mut state.focus_order, surface.clone());
    apply_activation(state, Some(&surface));
    let Some(keyboard) = state.seat.get_keyboard() else {
        return;
    };
    keyboard.set_focus(state, Some(surface), SERIAL_COUNTER.next_serial());
    info!(
        "keyboard focus moved to a toplevel; {} toplevels in the focus order",
        state.focus_order.len()
    );
}

/// Schedules first keyboard focus for a newly mapped toplevel after a short delay.
///
/// What:
///      `pub fn schedule_mapped_focus(state: &mut Compositor, surface: WlSurface)`.
///  Remembers `surface` as the pending focus target and inserts one delayed timer if none is
///  scheduled.
///  The timer callback focuses the pending surface when it has not been destroyed or focused
///  meanwhile.
/// Why:
///       Sending keyboard enter after the toolkit has mapped the window and exposed its
///  accessibility tree let GTK and Orca announce the window title reliably.
///  Keeping the wait on a timer leaves the compositor event loop free in the meantime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scheduleMappedFocus(state: Compositor, surface: Surface): void {
///   state.pendingFocus = surface;
///   if (state.pendingFocusTimerScheduled) return;
///   state.pendingFocusTimerScheduled = true;
///   state.loopHandle.insertSource(Timer.fromDuration(100), onInitialFocusTimer);
/// }
/// ```
pub fn schedule_mapped_focus(
    state: &mut Compositor,
    surface: WlSurface,
) {
    state.pending_focus = Some(surface);
    if state.pending_focus_timer_scheduled {
        return;
    }
    state.pending_focus_timer_scheduled = true;
    let inserted = state.loop_handle.insert_source(
        Timer::from_duration(INITIAL_FOCUS_DELAY),
        on_initial_focus_timer,
    );
    if inserted.is_err() {
        state.pending_focus_timer_scheduled = false;
        warn!("failed to register the initial keyboard focus timer");
        if let Some(pending) = state.pending_focus.take() {
            focus_surface(state, pending);
        }
    }
}

/// The delayed first-focus timer callback.
///
/// What:
///      `fn on_initial_focus_timer(_deadline: Instant, _metadata: &mut (), state: &mut Compositor) -> TimeoutAction`.
///  Takes the pending surface,
///  skips it when it was destroyed or already focused,
///  and otherwise calls [`focus_surface`],
///      then drops the timer.
/// Why:
///       A named function fills calloop's callback signature without a closure.
fn on_initial_focus_timer(
    _deadline: Instant,
    _metadata: &mut (),
    state: &mut Compositor,
) -> TimeoutAction {
    state.pending_focus_timer_scheduled = false;
    let Some(surface) = state.pending_focus.take() else {
        return TimeoutAction::Drop;
    };
    if !surface.is_alive() {
        return TimeoutAction::Drop;
    }
    let already_focused = state
        .seat
        .get_keyboard()
        .and_then(|keyboard| return keyboard.current_focus())
        .is_some_and(|focused| return focused == surface);
    if !already_focused {
        focus_surface(state, surface);
    }
    return TimeoutAction::Drop;
}

/// Send a new toplevel's first configure and then give it keyboard focus.
///
/// What:
///      `pub fn configure_then_focus<C, F>(send_configure: C, give_focus: F)`.
///  Calls `send_configure`,
///  then `give_focus`,
///  so the client receives its configured state before `wl_keyboard.enter`.
///  `C` and `F` are closure types that each run once.
/// Why:
///       GTK 4 drops a focus-in event delivered before the surface's initial configure,
///  which leaves the window active with no focused widget;
///  passing both steps here keeps them in that order and lets a unit test check it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configureThenFocus(sendConfigure: () => void, giveFocus: () => void): void { sendConfigure(); giveFocus(); }
/// ```
pub fn configure_then_focus<C, F>(
    send_configure: C,
    give_focus: F,
)
where
    C: FnOnce(),
    F: FnOnce(),
{
    send_configure();
    give_focus();
}

/// Handle a toplevel that was destroyed or whose client disconnected.
///
/// What:
///      `pub fn toplevel_gone(state: &mut Compositor, gone: &WlSurface)`.
///  Removes it from the focus order and from the space;
///  when it had keyboard focus the most recently focused remaining toplevel gets focus,
///  and with none left the keyboard focus is cleared.
/// Why:
///       Closing a dialog must return the keyboard to the window underneath.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function toplevelGone(state: Compositor, gone: Surface): void { ... }
/// ```
pub fn toplevel_gone(
    state: &mut Compositor,
    gone: &WlSurface,
) {
    let mut index = 0;
    while index < state.focus_order.len() {
        let entry = &state.focus_order[index];
        if entry != gone && entry.is_alive() {
            index += 1;
        } else {
            state.focus_order.remove(index);
        }
    }
    let mut doomed = None;
    for window in state.space.elements() {
        if let Some(toplevel) = window.toplevel()
            && toplevel.wl_surface() == gone
        {
            doomed = Some(window.clone());
            break;
        }
    }
    if let Some(window) = doomed {
        state.space.unmap_elem(&window);
    }
    let Some(keyboard) = state.seat.get_keyboard() else {
        return;
    };
    let had_focus = match keyboard.current_focus() {
        Some(focused) => focused == *gone,
        None => true,
    };
    if !had_focus {
        debug!("a toplevel went away without keyboard focus; focus stays");
        return;
    }
    match state.focus_order.first().cloned() {
        Some(next) => {
            info!(
                "the focused toplevel went away; focus returns to the most recently focused remaining toplevel"
            );
            focus_surface(state, next);
        }
        None => {
            info!(
                "the focused toplevel went away and no toplevel remains; clearing keyboard focus"
            );
            keyboard.set_focus(state, None, SERIAL_COUNTER.next_serial());
        }
    }
}

/// What:
///      `#[cfg(test)] #[path = "focus_tests.rs"] mod tests;`.
/// Why:
///       Keep the focus-order tests beside the order logic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import "./focus_tests";
/// ```
#[cfg(test)]
#[path = "focus_tests.rs"]
mod tests;
