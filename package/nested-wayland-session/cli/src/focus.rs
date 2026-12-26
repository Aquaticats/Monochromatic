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
        calloop::timer::{
            TimeoutAction,
            Timer,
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
        compositor::{
            SurfaceData,
            with_states,
        },
        shell::xdg::{
            ToplevelState,
            XdgToplevelSurfaceData,
        },
    },
};
/// Imports the duration type of the first-focus readiness bounds,
///  and the lock recovery for reading the toplevel title.
use std::{
    sync::PoisonError,
    time::{
        Duration,
        Instant,
    },
};
/// Structured logging.
use tracing::{
    debug,
    info,
    warn,
};

/// Sibling modules of this crate.
use crate::{
    state::Compositor,
    toplevel_accessibility_readiness::{
        ToplevelAccessibilityProbe,
        ToplevelAccessibilityProbeStart,
    },
};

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

/// Marks a surface whose one first focus has been claimed.
struct FirstMappedFocusClaimed;

/// Claims a surface's one first focus,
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

/// How long a newly mapped toplevel of a screen-reader session waits at most for its
/// named accessible object before first keyboard focus.
///
/// Sessions without a screen reader focus right after the first configure.
///
/// What:
///      `pub const WINDOW_READINESS_BOUND: Duration = Duration::from_secs(1)`.
/// Why:
///       A fixed 100 ms delay failed once under concurrent test load,
///  because the toolkit can expose its dialog accessible object later than that;
///  this bound lets an application that never registers on the accessibility bus still
///  receive keyboard focus within a short wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOW_READINESS_BOUND_MS = 1000;
/// ```
pub const WINDOW_READINESS_BOUND: Duration = Duration::from_secs(1);

/// How often the compositor timer checks the accessibility readiness probe.
///
/// What:
///      `const FIRST_FOCUS_POLL_INTERVAL: Duration = Duration::from_millis(20)`.
/// Why:
///       The timer only reads an in-memory flag,
///  so it can check often enough that focus follows the accessible object promptly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_FOCUS_POLL_INTERVAL_MS = 20;
/// ```
const FIRST_FOCUS_POLL_INTERVAL: Duration = Duration::from_millis(20);

/// Whether a pending first focus should be given now.
///
/// What:
///      `pub fn first_focus_is_due(now: Instant, deadline: Instant, probe: Option<&ToplevelAccessibilityProbe>) -> bool`.
///  Due when the probe observed the named toplevel,
///  or when the readiness deadline has passed so an unregistered app still receives focus.
/// Why:
///       Keeping the decision a pure function lets a test hold a real delayed accessibility
///       object against the same rule the timer runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstFocusIsDue(now: Instant, deadline: Instant, probe?: Probe): boolean {
///   return (probe?.isReady() ?? false) || now >= deadline;
/// }
/// ```
pub fn first_focus_is_due(
    now: Instant,
    deadline: Instant,
    probe: Option<&ToplevelAccessibilityProbe>,
) -> bool {
    let accessible_ready = probe.is_some_and(|observed| return observed.is_ready());
    return accessible_ready || now >= deadline;
}

/// One mapped toplevel waiting for its readiness-gated first keyboard focus.
///
/// What:
///      `pub struct PendingMappedFocus { surface, probe, deadline }`.
///  Holds the Wayland surface,
///  its running accessibility probe,
///  and the instant after which focus is given even without an accessible object.
/// Why:
///       The calloop timer needs all three across polls without running D-Bus work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PendingMappedFocus = { surface: Surface; probe?: Probe; deadline: Instant };
/// ```
pub struct PendingMappedFocus {
    /// The mapped toplevel waiting for its first keyboard focus.
    surface: WlSurface,
    /// The worker observing the accessibility bus when one started.
    probe: Option<ToplevelAccessibilityProbe>,
    /// Instant after which focus is given regardless of the accessibility observation.
    deadline: Instant,
}

/// Reads a toplevel's Wayland title from its surface state.
///
/// What:
///      `fn read_surface_title(surface: &WlSurface) -> Option<String>`.
///  Returns the title the client set on its xdg toplevel or `None` when absent.
/// Why:
///       The accessibility probe matches the new window's accessible name to this title
///       so an older window with another title cannot satisfy the wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readSurfaceTitle(surface: Surface): string | undefined { ... }
/// ```
fn read_surface_title(surface: &WlSurface) -> Option<String> {
    return with_states(surface, read_title_from_states);
}

/// Reads the title out of one surface's stored xdg toplevel state.
///
/// What:
///      `fn read_title_from_states(states: &SurfaceData) -> Option<String>`.
///  Locks the surface's toplevel data and clones its title.
/// Why:
///       `with_states` takes it by path instead of a closure that captured nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTitleFromStates(states: SurfaceData): string | undefined {
///   return states.get(XdgToplevelSurfaceData)?.title ?? undefined;
/// }
/// ```
fn read_title_from_states(states: &SurfaceData) -> Option<String> {
    let data = states.data_map.get::<XdgToplevelSurfaceData>()?;
    let attributes = data.lock().unwrap_or_else(PoisonError::into_inner);
    return attributes.title.clone();
}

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

/// Schedules readiness-gated first keyboard focus for a newly mapped toplevel.
///
/// What:
///      `pub fn schedule_mapped_focus(state: &mut Compositor, surface: WlSurface)`.
///  Starts a background accessibility probe for the window's title,
///  remembers `surface` as the pending focus target with a fallback deadline,
///  and inserts one polling timer if none is scheduled.
///  The timer callback focuses the pending surface once the probe sees the named
///  accessible toplevel,
///  or at the deadline when the application never registers,
///  unless the surface was destroyed or already focused meanwhile.
/// Why:
///       Waiting for the toolkit to expose its accessibility object removes the race where
///  Orca marks the active event's source dead;
///  the deadline still gives an app that never registers on the accessibility bus keyboard
///  focus,
///  and the timer keeps the event loop free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scheduleMappedFocus(state: Compositor, surface: Surface): void {
///   const probe = ToplevelAccessibilityProbe.start(...);
///   state.pendingFocus = { surface, probe, deadline: Instant.now() + 1s };
///   if (state.pendingFocusTimerScheduled) return;
///   state.pendingFocusTimerScheduled = true;
///   state.loopHandle.insertSource(Timer.fromDuration(20), onInitialFocusTimer);
/// }
/// ```
pub fn schedule_mapped_focus(
    state: &mut Compositor,
    surface: WlSurface,
) {
    let expected_title = read_surface_title(&surface);
    let excluded_bus_name = state
        .screen_reader
        .as_ref()
        .and_then(|reader| return reader.orca_bus_name())
        .map(str::to_owned);
    let probe = match state.accessibility_bus_address.as_deref() {
        Some(address) => match ToplevelAccessibilityProbe::start(ToplevelAccessibilityProbeStart {
            accessibility_address: address,
            expected_name: expected_title.as_deref(),
            excluded_bus_name: excluded_bus_name.as_deref(),
        }) {
            Ok(probe) => Some(probe),
            Err(error) => {
                warn!(%error, "failed to start the toplevel accessibility readiness probe; first focus waits for its fallback bound");
                None
            }
        },
        None => {
            warn!(
                "no accessibility bus address is available; first focus waits for its fallback bound"
            );
            None
        }
    };
    let deadline = Instant::now() + WINDOW_READINESS_BOUND;
    state.pending_focus = Some(PendingMappedFocus {
        surface,
        probe,
        deadline,
    });
    if state.pending_focus_timer_scheduled {
        return;
    }
    state.pending_focus_timer_scheduled = true;
    let inserted = state.loop_handle.insert_source(
        Timer::from_duration(FIRST_FOCUS_POLL_INTERVAL),
        on_initial_focus_timer,
    );
    if inserted.is_err() {
        state.pending_focus_timer_scheduled = false;
        warn!("failed to register the initial keyboard focus timer");
        if let Some(pending) = state.pending_focus.take() {
            focus_surface(state, pending.surface);
        }
    }
}

/// The first-focus readiness timer callback.
///
/// What:
///      `fn on_initial_focus_timer(_deadline: Instant, _metadata: &mut (), state: &mut Compositor) -> TimeoutAction`.
///  Polls the pending probe without blocking;
///  when the named accessible toplevel is seen or the fallback deadline passes,
///  takes the pending surface,
///  skips it when it was destroyed or already focused,
///  and otherwise calls [`focus_surface`].
/// Why:
///       A named function fills calloop's callback signature without a closure,
///  and all bus waiting stays on the probe's worker thread.
fn on_initial_focus_timer(
    _deadline: Instant,
    _metadata: &mut (),
    state: &mut Compositor,
) -> TimeoutAction {
    let due = match state.pending_focus.as_ref() {
        Some(pending) => {
            first_focus_is_due(Instant::now(), pending.deadline, pending.probe.as_ref())
        }
        None => {
            state.pending_focus_timer_scheduled = false;
            return TimeoutAction::Drop;
        }
    };
    if !due {
        return TimeoutAction::ToDuration(FIRST_FOCUS_POLL_INTERVAL);
    }
    state.pending_focus_timer_scheduled = false;
    let Some(pending) = state.pending_focus.take() else {
        return TimeoutAction::Drop;
    };
    let accessible_ready = pending
        .probe
        .as_ref()
        .is_some_and(|probe| return probe.is_ready());
    if !accessible_ready {
        let probe_error = pending
            .probe
            .as_ref()
            .and_then(|probe| return probe.error());
        debug!(
            ?probe_error,
            "giving first keyboard focus at the readiness bound before the named accessible toplevel appeared"
        );
    }
    let surface = pending.surface;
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
) where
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
