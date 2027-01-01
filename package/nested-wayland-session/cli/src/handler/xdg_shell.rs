//! xdg-shell handler:
//!  map the one hosted toplevel fullscreen and focus it.
//!
//! A general compositor lets windows float,
//!  move,
//!  and resize.
//!  This fixture hosts exactly one app and keeps it filling the whole nested screen,
//!  so `new_toplevel` configures the window fullscreen and gives it keyboard focus
//!  once its initial configure has been sent,
//!  move/resize requests are deliberately ignored,
//!  and a popup's `grab` request installs Smithay's keyboard and pointer popup grabs.

/// What:
///      Grouped `use` of the xdg-shell types,
///  popup helpers,
///  the toplevel state enum,
///  focus/serial utilities,
///  and the delegate macro.
/// Why:
///       Everything the handler and the two free functions below reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { XdgShellHandler, ToplevelSurface, ... } from "smithay";
/// ```
use smithay::{
    delegate_xdg_shell,
    desktop::{
        PopupKind,
        Window,
        find_popup_root_surface,
        get_popup_toplevel_coords,
    },
    reexports::{
        wayland_protocols::xdg::shell::server::xdg_toplevel,
        wayland_server::protocol::{
            wl_seat,
            wl_surface::WlSurface,
        },
    },
    utils::{
        SERIAL_COUNTER,
        Serial,
    },
    wayland::{
        compositor::{
            SurfaceData,
            with_states,
        },
        shell::xdg::{
            PopupSurface,
            PositionerState,
            ToplevelSurface,
            XdgShellHandler,
            XdgShellState,
            XdgToplevelSurfaceData,
        },
    },
};

/// What:
///      Grouped `use` of Smithay's popup grab helpers and the pointer focus selector.
///  `PopupKeyboardGrab` and `PopupPointerGrab` implement the protocol's keyboard and
///  owner-events pointer grabs for a popup,
///  `PopupUngrabStrategy` chooses how many nested grabs to dismiss,
///  `Seat` retrieves the seat from its wl_seat resource,
///  and `Focus` says whether a pointer grab keeps the current focus.
/// Why:
///       The `grab` handler installs these Smithay implementations on the seat instead of
///  reimplementing the xdg-shell grab state machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PopupKeyboardGrab, PopupPointerGrab, PopupUngrabStrategy, Seat } from "smithay";
/// import { Focus } from "smithay/input/pointer";
/// ```
use smithay::{
    desktop::{
        PopupKeyboardGrab,
        PopupPointerGrab,
        PopupUngrabStrategy,
    },
    input::{
        Seat,
        pointer::Focus,
    },
};

/// What:
///      `use tracing::{debug, warn};`.
///  Structured logging macros.
/// Why:
///       A refused grab and its reason are logged so a client's missing input can be diagnosed.
use tracing::{
    debug,
    warn,
};

/// What:
///      `use crate::state::Compositor;`.
///  Our state type.
/// Why:
///       The handler is `impl XdgShellHandler for Compositor`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Compositor } from "../state";
/// ```
use crate::state::Compositor;

/// The logical screen size the toplevel is configured with.
use crate::screen_geometry::ScreenGeometry;

/// Configure one toplevel to fill the screen:
///  set fullscreen + activated + the logical screen size as its pending size.
///
/// What:
///      `fn set_fullscreen(surface: &ToplevelSurface, geometry: ScreenGeometry)`.
///           Private helper borrowing the toplevel;
///  the geometry is a small copied value.
/// Why:
///       Both the initial map and every resize need the same "fill the screen" configuration,
///  so it lives in one place.
///  The size is the logical one:
///  the output mode is physical,
///  which at scale 2 would configure the client twice too large and put every logical click in the wrong place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setFullscreen(surface, geometry) { ... }
/// ```
fn set_fullscreen(
    surface: &ToplevelSurface,
    geometry: ScreenGeometry,
) {
    // What:     `surface.with_pending_state(|state| { ... });`. Runs the closure with a
    //           mutable borrow of the toplevel's not-yet-sent configure state.
    // Why:      Stage the fullscreen flags and size so the next `send_configure` carries
    //           them to the client.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // surface.withPendingState((state) => { ... });
    // ```
    #[cfg_attr(
        dylint_lib = "monochromatic_lint_closure",
        expect(
            avoidable_closure,
            reason = "smithay's with_pending_state takes a FnOnce callable that must carry the screen geometry; see doc/closure-lint-suppressions.md"
        )
    )]
    surface.with_pending_state(|state| {
        // What:     `state.states.set(xdg_toplevel::State::Fullscreen);`. Adds the
        //           fullscreen flag to the toplevel's state set.
        // Why:      Tell the client it is fullscreen so it draws edge-to-edge.
        state.states.set(xdg_toplevel::State::Fullscreen);

        // What:     The activated flag is not set here; `crate::focus` sets and clears it
        //           for the window that has keyboard focus.
        // Why:      Only the focused window is active, and a dialog takes that from its parent.

        // What:     `state.size = Some((w, h).into());`. Sets the pending size. The
        //           `(i32, i32)` tuple `.into()` converts into `Size<i32, Logical>` (the
        //           type `state.size` expects). `Some(...)` marks the size as specified.
        // Why:      Ask the client for the logical screen size; the client multiplies
        //           it by the fractional scale to size its buffer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // state.size = { w: geometry.logicalWidth, h: geometry.logicalHeight };
        // ```
        state.size = Some((geometry.logical_width, geometry.logical_height).into());
    });
}

/// Reconfigure every mapped toplevel to fill the (possibly resized) output.
///
/// What:
///      `pub fn reconfigure_fullscreen(state: &mut Compositor)`.
///  Iterates the space's windows,
///  re-applies `set_fullscreen`,
///  and sends a fresh configure.
/// Why:
///       When the nested screen is resized,
///  the hosted app must be told the new size so it redraws to fill it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reconfigureFullscreen(state) { ... }
/// ```
pub fn reconfigure_fullscreen(state: &mut Compositor) {
    // What:     `let toplevels: Vec<ToplevelSurface> = state.space.elements()
    //           .filter_map(|w| w.toplevel().cloned()).collect();`. `filter_map` keeps
    //           only windows that have a toplevel, cloning each; `.collect()` gathers
    //           them into an owned `Vec`.
    // Why:      Collect first so we no longer borrow `state.space` while sending
    //           configures, avoiding an overlapping-borrow error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const toplevels = [...state.space.elements()].map((w) => w.toplevel()).filter(Boolean);
    // ```
    let mut toplevels: Vec<ToplevelSurface> = Vec::new();
    for window in state.space.elements() {
        if let Some(toplevel) = window.toplevel() {
            toplevels.push(toplevel.clone());
        }
    }

    // What:     `for toplevel in &toplevels { ... }`. Borrow each collected toplevel in
    //           turn (`&toplevels` iterates references).
    // Why:      Reconfigure and notify each window.
    for toplevel in &toplevels {
        // What:     `set_fullscreen(toplevel, state.screen.geometry);`. Stage the new size.
        // Why:      Update the pending configure to the new logical screen size.
        set_fullscreen(toplevel, state.screen.geometry);

        // What:     `toplevel.send_configure();`. Send the staged configure to the client.
        // Why:      Deliver the new size so the app redraws.
        toplevel.send_configure();
    }
}

/// Implement the xdg-shell handler.
///
/// What:
///      `impl XdgShellHandler for Compositor`.
///  Provides the shell state accessor
///           and the toplevel/popup lifecycle hooks.
/// Why:
///       This is where a new app window becomes a fullscreen,
///  focused window.
impl XdgShellHandler for Compositor {
    /// What:
    ///      `fn xdg_shell_state(&mut self) -> &mut XdgShellState`.
    ///  Mutable accessor.
    /// Why:
    ///       Smithay mutates shell bookkeeping through it.
    fn xdg_shell_state(&mut self) -> &mut XdgShellState {
        // What:     `&mut self.xdg_shell_state`. Mutable borrow (tail expression).
        // Why:      Return the shell state.
        return &mut self.xdg_shell_state;
    }

    /// What:
    ///      `fn new_toplevel(&mut self, surface: ToplevelSurface)`.
    ///  Called when the app creates its main window.
    ///  Consumes the `surface` by value.
    /// Why:
    ///       Configure it fullscreen and map it at the origin;
    ///  `handle_commit` gives it keyboard focus after sending its initial configure.
    fn new_toplevel(
        &mut self,
        surface: ToplevelSurface,
    ) {
        // What:     `set_fullscreen(&surface, self.screen.geometry);`. Stage the fullscreen
        //           configure on the new toplevel.
        // Why:      The first configure (sent on first commit) will carry the logical size.
        set_fullscreen(&surface, self.screen.geometry);

        // What:     `let window = Window::new_wayland_window(surface);`. Wrap the
        //           toplevel in a desktop `Window`, consuming `surface`.
        // Why:      The `Space` maps and renders `Window`s, not raw toplevels.
        let window = Window::new_wayland_window(surface);

        // What:     `self.space.map_element(window, (0, 0), true);`. Place the window at
        //           the origin `(0, 0)`; the `true` activates it.
        // Why:      Put the one window on screen, filling the output from the top-left.
        self.space.map_element(window, (0, 0), true);
    }

    /// What:
    ///      `fn toplevel_destroyed(&mut self, surface: ToplevelSurface)`.
    ///  Called when a toplevel is destroyed or its client disconnects.
    /// Why:
    ///       Keyboard focus returns to the most recently focused remaining window,
    ///  as a desktop does when a dialog closes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// toplevelDestroyed(surface: ToplevelSurface): void { focus.toplevelGone(this, surface.wlSurface); }
    /// ```
    fn toplevel_destroyed(
        &mut self,
        surface: ToplevelSurface,
    ) {
        crate::focus::toplevel_gone(self, surface.wl_surface());
    }

    /// What:
    ///      `fn new_popup(&mut self, surface: PopupSurface, _positioner: PositionerState)`.
    ///  Called when the app opens a popup (menu/tooltip).
    /// Why:
    ///       Track and position it so it renders correctly.
    fn new_popup(
        &mut self,
        surface: PopupSurface,
        _positioner: PositionerState,
    ) {
        // What:     `self.unconstrain_popup(&surface);`. Adjust the popup so it stays on
        //           screen relative to its parent.
        // Why:      A popup positioned off the edge would be clipped.
        self.unconstrain_popup(&surface);

        // What:     `let _ = self.popups.track_popup(PopupKind::Xdg(surface));`.
        //           `track_popup` returns a `Result`; `let _ =` discards it (a popup we
        //           fail to track simply is not managed). `PopupKind::Xdg(surface)` wraps
        //           the popup in the popup-kind enum.
        // Why:      Register the popup so `handle_commit` configures it.
        let _ = self.popups.track_popup(PopupKind::Xdg(surface));
    }

    /// What:
    ///      `fn reposition_request(&mut self, surface: PopupSurface, positioner: PositionerState, token: u32)`.
    ///  The app asks to move an existing popup.
    /// Why:
    ///       Recompute and acknowledge the new popup geometry.
    /// What:
    ///      `fn popup_destroyed(&mut self, surface: PopupSurface)`.
    ///  Called when the client destroys an xdg_popup.
    /// Why:
    ///       When the last popup of a grab chain is destroyed by a keyboard action (Escape or
    ///  choosing a row),
    ///  Smithay 0.7.0's popup pointer grab stays installed until the next pointer event and
    ///  drops that event while restoring the old pointer position.
    ///  Clearing the pointer grab here makes the very next pointer event reach its real surface
    ///  at its real position,
    ///  while a nested parent popup keeps its grab until it too is destroyed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// popupDestroyed(surface) {
    ///   remove surface from grabbedPopups;
    ///   if (grabbedPopups.length === 0 && pointer.isGrabbed()) pointer.unsetGrab();
    /// }
    /// ```
    fn popup_destroyed(
        &mut self,
        surface: PopupSurface,
    ) {
        // What:     `let destroyed = surface.wl_surface().clone();` keeps the surface handle
        //           that identifies the popup this callback names.
        // Why:      The tracked list stores handles to compare against it.
        let destroyed = surface.wl_surface().clone();
        // What:     `let before = self.grabbed_popups.len();` records the chain length before removal.
        // Why:      An ungrabbed popup's destruction must leave the seat's grabs untouched.
        let before = self.grabbed_popups.len();
        // What:     `self.grabbed_popups.retain(|tracked| tracked != &destroyed);` drops the
        //           destroyed popup's entry, keeping the remaining outer popups.
        // Why:      A nested popup's parent still holds its own grab.
        self.grabbed_popups
            .retain(|tracked| return tracked != &destroyed);
        // What:     `if self.grabbed_popups.len() == before || !self.grabbed_popups.is_empty() { return; }`
        //           returns when this popup was not a grabbed one or an outer grabbed popup remains.
        // Why:      Only the end of the whole grab chain clears the seat's pointer grab.
        if self.grabbed_popups.len() == before || !self.grabbed_popups.is_empty() {
            return;
        }
        // What:     `let Some(pointer) = self.seat.get_pointer() else { return; };` fetches the
        //           seat's pointer handle or returns when there is none.
        // Why:      `unset_grab` lives on the pointer handle and restores its focus.
        let Some(pointer) = self.seat.get_pointer() else {
            return;
        };
        // What:     `if pointer.is_grabbed() { pointer.unset_grab(self, SERIAL_COUNTER.next_serial(), time); }`
        //           clears the stale popup pointer grab and its matching keyboard grab.
        // Why:      The next motion arrives at its new position instead of being replaced by a
        //           restored motion at the old one.
        if pointer.is_grabbed() {
            let time = self.start_time.elapsed().as_millis() as u32;
            pointer.unset_grab(self, SERIAL_COUNTER.next_serial(), time);
        }
    }

    fn reposition_request(
        &mut self,
        surface: PopupSurface,
        positioner: PositionerState,
        token: u32,
    ) {
        // What:     `surface.with_pending_state(|state| { state.geometry =
        //           positioner.get_geometry(); state.positioner = positioner; });`. Stage
        //           the new geometry and positioner on the popup.
        // Why:      Prepare the popup's new placement before re-sending it.
        #[cfg_attr(
            dylint_lib = "monochromatic_lint_closure",
            expect(
                avoidable_closure,
                reason = "smithay's with_pending_state takes a FnOnce callable that must carry the moved positioner; see doc/closure-lint-suppressions.md"
            )
        )]
        surface.with_pending_state(|state| {
            state.geometry = positioner.get_geometry();
            state.positioner = positioner;
        });

        // What:     `self.unconstrain_popup(&surface);`. Re-clamp onto the screen.
        // Why:      The requested position might fall off the edge.
        self.unconstrain_popup(&surface);

        // What:     `surface.send_repositioned(token);`. Acknowledge the reposition with
        //           the client's token.
        // Why:      The protocol requires echoing the token so the client matches it up.
        surface.send_repositioned(token);
    }

    /// What:
    ///      `fn move_request(&mut self, _surface: ToplevelSurface, _seat: wl_seat::WlSeat, _serial: Serial) {}`.
    ///  The app asks to be dragged.
    /// Why:
    ///       A single fullscreen fixture window never moves;
    ///  ignore the request.
    fn move_request(
        &mut self,
        _surface: ToplevelSurface,
        _seat: wl_seat::WlSeat,
        _serial: Serial,
    ) {
    }

    /// What:
    ///      `fn resize_request(&mut self, _surface: ToplevelSurface, _seat:
    ///           wl_seat::WlSeat, _serial: Serial, _edges: xdg_toplevel::ResizeEdge) {}`.
    ///           The app asks to be interactively resized.
    /// Why:
    ///       The fixture controls the size (via the control API),
    ///  not the client;
    ///           ignore.
    fn resize_request(
        &mut self,
        _surface: ToplevelSurface,
        _seat: wl_seat::WlSeat,
        _serial: Serial,
        _edges: xdg_toplevel::ResizeEdge,
    ) {
    }

    /// What:
    ///      `fn grab(&mut self, surface: PopupSurface, seat: wl_seat::WlSeat, serial: Serial)`.
    ///  The app asks for an explicit xdg_popup keyboard grab.
    /// Why:
    ///       The topmost grabbing popup must receive the keyboard while it stands,
    ///  nested grabbing popups stack on top of their parent popup,
    ///  and the keyboard returns to the toplevel when the grab ends.
    ///  Smithay's `PopupManager::grab_popup` tracks the nesting and its keyboard
    ///  and pointer grab types implement the xdg-shell dismissal rules.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// grab(surface, seatResource, serial) {
    ///   const seat = Seat.fromResource(seatResource);
    ///   const grab = this.popups.grabPopup(root, PopupKind.Xdg(surface), seat, serial);
    ///   keyboard.setFocus(grab.currentGrab()); keyboard.setGrab(new PopupKeyboardGrab(grab));
    ///   pointer.setGrab(new PopupPointerGrab(grab), serial, Focus.Keep);
    /// }
    /// ```
    fn grab(
        &mut self,
        surface: PopupSurface,
        seat_resource: wl_seat::WlSeat,
        serial: Serial,
    ) {
        // What:     `let Some(seat) = Seat::<Compositor>::from_resource(&seat_resource) else { ... };`
        //           finds this display's seat behind the client's wl_seat resource;
        //           the `let ... else` returns early when the resource belongs to no seat.
        // Why:      The grab must be installed on the seat that owns the keyboard and pointer.
        let Some(seat) = Seat::<Compositor>::from_resource(&seat_resource) else {
            warn!("a popup grab named a seat this compositor does not own");
            return;
        };

        // What:     `let kind = PopupKind::Xdg(surface);` wraps the popup surface in the
        //           popup-kind enum the popup manager takes.
        // Why:      `find_popup_root_surface` and `grab_popup` work on managed popup kinds.
        let kind = PopupKind::Xdg(surface);
        // What:     `let tracked = kind.wl_surface().clone();` keeps the popup's surface handle
        //           for the tracking list before `kind` is consumed by `grab_popup`.
        // Why:      `popup_destroyed` compares the destroyed popup's surface against the tracked chain.
        let tracked = kind.wl_surface().clone();

        // What:     `let root = match find_popup_root_surface(&kind) { ... };` walks the
        //           popup's parent chain to its toplevel surface, logging and returning on error.
        // Why:      The grab records the toplevel surface to restore keyboard focus to when it ends.
        let root = match find_popup_root_surface(&kind) {
            Ok(root) => root,
            Err(error) => {
                warn!(?error, "a popup grab had no living root toplevel");
                return;
            }
        };

        // What:     `let mut grab = match self.popups.grab_popup(root, kind, &seat, serial) { ... };`
        //           registers the grab on the popup manager, getting a `PopupGrab` that carries
        //           the dismissal state and chains nested popups.
        // Why:      `PopupManager::grab_popup` enforces the protocol's nesting and serial rules;
        //           a refusal (dead resource, already mapped, dismissed parent) logs and stops.
        let mut grab = match self.popups.grab_popup(root, kind, &seat, serial) {
            Ok(grab) => grab,
            Err(error) => {
                warn!(?error, "a popup grab was refused");
                return;
            }
        };

        // What:     `if let Some(keyboard) = seat.get_keyboard() { ... }` installs the keyboard grab
        //           when this seat has a keyboard.
        // Why:      A seat without a keyboard has no key focus to move.
        if let Some(keyboard) = seat.get_keyboard() {
            // What:     `if keyboard.is_grabbed() && !(keyboard.has_grab(serial) ||
            //           keyboard.has_grab(grab.previous_serial().unwrap_or(serial))) { ... };`
            //           checks whether another grab already owns the keyboard; the serial from this
            //           request or the parent popup's grab serial proves this grab nests under it.
            // Why:      An unrelated grab (such as the input method's keyboard grab) must not be
            //           replaced; `grab.ungrab(All)` dismisses the popup as the protocol requires.
            if keyboard.is_grabbed()
                && !(keyboard.has_grab(serial)
                    || keyboard.has_grab(grab.previous_serial().unwrap_or(serial)))
            {
                // What:     `let _ = grab.ungrab(PopupUngrabStrategy::All);` dismisses every
                //           popup of this grab chain; a dead-resource error is deliberately ignored.
                // Why:      The popup must be dismissed at once when its grab is denied.
                let _ = grab.ungrab(PopupUngrabStrategy::All);
                debug!("a popup keyboard grab was refused because another grab holds the keyboard");
                return;
            }
            // What:     `keyboard.set_focus(self, grab.current_grab(), serial);` moves focus to
            //           the topmost grabbing popup (or the root while the grab has ended).
            // Why:      The protocol requires the topmost grabbing popup to always have keyboard focus.
            keyboard.set_focus(self, grab.current_grab(), serial);
            // What:     `keyboard.set_grab(self, PopupKeyboardGrab::new(&grab), serial);` installs
            //           Smithay's popup keyboard grab, which updates focus on every key and unsets
            //           itself when the grab has ended.
            // Why:      The keyboard then follows nested popup dismissal and returns to the toplevel.
            keyboard.set_grab(self, PopupKeyboardGrab::new(&grab), serial);
        }

        // What:     `if let Some(pointer) = seat.get_pointer() { ... }` installs the pointer grab
        //           when this seat has a pointer.
        // Why:      An owner-events pointer grab keeps pointer focus on the popup client and dismisses
        //           the popup on a press outside it.
        if let Some(pointer) = seat.get_pointer() {
            // What:     `if pointer.is_grabbed() && !(pointer.has_grab(serial) ||
            //           pointer.has_grab(grab.previous_serial().unwrap_or_else(|| grab.serial()))) { ... };`
            //           refuses to replace an unrelated pointer grab, accepting a nested popup grab.
            // Why:      Another active pointer grab must keep its pointer unless this popup nests in it.
            if pointer.is_grabbed()
                && !(pointer.has_grab(serial)
                    || pointer.has_grab(grab.previous_serial().unwrap_or(grab.serial())))
            {
                // What:     `let _ = grab.ungrab(PopupUngrabStrategy::All);` dismisses the popup chain.
                // Why:      The popup is denied its grab and must be dismissed.
                let _ = grab.ungrab(PopupUngrabStrategy::All);
                debug!("a popup pointer grab was refused because another grab holds the pointer");
                return;
            }
            // What:     `pointer.set_grab(self, PopupPointerGrab::new(&grab), serial, Focus::Keep);`
            //           installs Smithay's popup pointer grab and keeps the current pointer focus.
            // Why:      The popup's client receives pointer events over its own surfaces and a press
            //           outside dismisses the popup with `popup_done`.
            pointer.set_grab(self, PopupPointerGrab::new(&grab), serial, Focus::Keep);
        }
        // What:     `self.grabbed_popups.push(tracked);` remembers this popup in the successful
        //           grab chain after both seat grabs are installed.
        // Why:      `popup_destroyed` uses the list to know when the last grabbed popup went away.
        self.grabbed_popups.push(tracked);
    }
}

// What:     `delegate_xdg_shell!(Compositor);`. Generate the xdg-shell dispatch glue.
// Why:      Wire xdg_wm_base / xdg_toplevel / xdg_popup requests to the handler.
delegate_xdg_shell!(Compositor);

/// Whether the first configure of a toplevel was already sent.
///
/// What:
///      `fn read_initial_configure_sent(states: &SurfaceData) -> bool`.
///  Locks the surface's xdg toplevel data and reads the flag;
///  it panics when the surface has no such data or the mutex is poisoned.
/// Why:
///       `with_states` takes it by path instead of a closure that captured nothing.
fn read_initial_configure_sent(states: &SurfaceData) -> bool {
    return states
        .data_map
        .get::<XdgToplevelSurfaceData>()
        .unwrap()
        .lock()
        .expect(
            "XdgToplevelSurfaceData mutex is poisoned: a thread panicked while it held the lock",
        )
        .initial_configure_sent;
}

/// Send the initial configure for a toplevel or popup on its first commit.
///
/// What:
///      `pub fn handle_commit(popups: &mut PopupManager, space: &Space<Window>, surface: &WlSurface)`.
///  Free function called from the compositor commit hook.
///  Mutably borrows the compositor state and reads the committed surface.
/// Why:
///       A client cannot draw until it receives its first configure;
///  this sends it exactly once for whichever kind of surface committed,
///  then gives the new toplevel keyboard focus so the configure reaches the client first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleCommit(state, surface) { ... }
/// ```
pub fn handle_commit(
    state: &mut Compositor,
    surface: &WlSurface,
) {
    // What:     `if let Some(window) = space.elements().find(|w|
    //           w.toplevel().unwrap().wl_surface() == surface).cloned() { ... }`. Find the
    //           window whose toplevel surface is the one that committed, cloning it out of
    //           the borrow so we can inspect its state.
    // Why:      Toplevel-specific: send the first configure if not yet sent.
    let mut mapped = None;
    for window in state.space.elements() {
        if window.toplevel().unwrap().wl_surface() == surface {
            mapped = Some(window.clone());
            break;
        }
    }
    if let Some(window) = mapped {
        // What:     `let initial_configure_sent = with_states(surface, |states| { states
        //           .data_map.get::<XdgToplevelSurfaceData>().unwrap().lock().expect(..)
        //           .initial_configure_sent });`. `with_states` runs the closure with the
        //           surface's stored state maps. `data_map.get::<T>()` fetches the
        //           per-surface xdg data; `.lock().expect(...)` locks its mutex (it fails only
        //           when another thread panicked while holding it); we read the boolean flag.
        // Why:      Decide whether the first configure still needs sending.
        let initial_configure_sent = with_states(surface, read_initial_configure_sent);

        // What:     `if !initial_configure_sent { ... }`. Send the staged (fullscreen) configure
        //           once. Without a screen reader the new toplevel gets keyboard focus right
        //           after it.
        // Why:      A toolkit that receives wl_keyboard.enter before its initial configure
        //           can drop the focus-in event while its surface is unmapped, leaving the
        //           window active but with no focused widget.
        let waits_for_mapping = state.screen_reader.is_some();
        if !initial_configure_sent {
            if waits_for_mapping {
                window.toplevel().unwrap().send_configure();
            } else {
                crate::focus::configure_then_focus(
                    || {
                        window.toplevel().unwrap().send_configure();
                    },
                    || crate::focus::focus_surface(state, surface.clone()),
                );
            }
        }
        // What:     With a screen reader, the first commit that carries a buffer schedules the
        //           window's one readiness-gated first focus.
        // Why:      A screen reader must find the window's accessible object when the focus
        //           event arrives. Claiming the first focus once per surface keeps a later
        //           commit of an unfocused window from taking the keyboard back.
        if waits_for_mapping
            && !window.bbox().is_empty()
            && with_states(surface, crate::focus::claim_first_mapped_focus_of)
        {
            crate::first_focus_when_accessible::schedule_mapped_focus(state, surface.clone());
        }
    }

    // What:     `state.popups.commit(surface);`. Advance popup bookkeeping for this surface.
    // Why:      Keep popup state consistent on every commit.
    state.popups.commit(surface);

    // What:     `if let Some(popup) = state.popups.find_popup(surface) { ... }`. Look up
    //           whether the committed surface is a tracked popup.
    // Why:      Popups also need their initial configure or a new placement after a size change.
    if let Some(popup) = state.popups.find_popup(surface) {
        match popup {
            PopupKind::Xdg(ref xdg) => {
                // What:     `if !xdg.is_initial_configure_sent() { xdg.send_configure()
                //           .expect("initial configure failed"); }`. Send the popup's first
                //           configure; `.expect(msg)` panics with `msg` if it errors (the initial
                //           configure is always allowed, so this should never fire).
                // Why:      Let the popup start drawing.
                if !xdg.is_initial_configure_sent() {
                    xdg.send_configure().expect("initial configure failed");
                }
            }
            PopupKind::InputMethod(_) => {
                // What:     `state.reposition_ime_popup();`. Recompute the candidate
                //           location from its committed surface size and the caret.
                // Why:      The candidate list changes width as candidates arrive, and it must
                //           stay below the caret and inside the screen after every change.
                state.reposition_ime_popup();
            }
        }
    }
}

/// Popup-unconstraining helper attached to the compositor state.
///
/// What:
///      `impl Compositor { fn unconstrain_popup(&self, popup: &PopupSurface) { ... } }`.
///           A second `impl` block adding one private method.
/// Why:
///       Keep popup geometry clamping beside the rest of the xdg-shell code.
impl Compositor {
    /// What:
    ///      `fn unconstrain_popup(&self, popup: &PopupSurface)`.
    ///  Clamp the popup so it fits on the output relative to its parent window.
    /// Why:
    ///       Prevent popups from rendering off the edge of the nested screen.
    fn unconstrain_popup(
        &self,
        popup: &PopupSurface,
    ) {
        // What:     `let Ok(root) = find_popup_root_surface(&PopupKind::Xdg(popup.clone()))
        //           else { return; };`. `find_popup_root_surface` returns a `Result`; the
        //           `let Ok(root) = ... else { return; }` binds the success value or
        //           returns early on error.
        // Why:      We need the popup's root toplevel to position relative to it.
        let Ok(root) = find_popup_root_surface(&PopupKind::Xdg(popup.clone())) else {
            return;
        };

        // What:     `let Some(window) = self.space.elements().find(|w|
        //           w.toplevel().unwrap().wl_surface() == &root) else { return; };`. Find
        //           the window for that root surface, or bail if none.
        // Why:      Need the window's geometry to compute the popup's target box.
        let mut root_window = None;
        for window in self.space.elements() {
            if window.toplevel().unwrap().wl_surface() == &root {
                root_window = Some(window);
                break;
            }
        }
        let Some(window) = root_window else {
            return;
        };

        // What:     `let output = self.space.outputs().next().unwrap();`. Take the first
        //           (only) mapped output.
        // Why:      The unconstraining box is the output's geometry.
        let output = self.space.outputs().next().unwrap();

        // What:     `let output_geo = self.space.output_geometry(output).unwrap();`. The
        //           output's rectangle on the plane.
        // Why:      Defines the region the popup must stay inside.
        let output_geo = self.space.output_geometry(output).unwrap();

        // What:     `let window_geo = self.space.element_geometry(window).unwrap();`. The
        //           window's rectangle on the plane.
        // Why:      The popup is positioned relative to its parent window.
        let window_geo = self.space.element_geometry(window).unwrap();

        // What:     `let mut target = output_geo;`. Copy the output rectangle to adjust.
        //           `Rectangle` is `Copy`, so this is a value copy, not a move.
        // Why:      Build the target box in the popup's parent-relative coordinate space.
        let mut target = output_geo;

        // What:     `target.loc -= get_popup_toplevel_coords(&PopupKind::Xdg(popup.clone()));`.
        //           Subtract the popup's offset within its toplevel from the box origin.
        // Why:      Convert the output box into coordinates relative to the popup's anchor.
        target.loc -= get_popup_toplevel_coords(&PopupKind::Xdg(popup.clone()));

        // What:     `target.loc -= window_geo.loc;`. Also subtract the window's position.
        // Why:      Finish converting into parent-window-relative coordinates.
        target.loc -= window_geo.loc;

        // What:     `popup.with_pending_state(|state| { state.geometry =
        //           state.positioner.get_unconstrained_geometry(target); });`. Ask the
        //           positioner for the best-fit geometry inside `target` and stage it.
        // Why:      Keep the popup fully on screen.
        #[cfg_attr(
            dylint_lib = "monochromatic_lint_closure",
            expect(
                avoidable_closure,
                reason = "smithay's with_pending_state takes a FnOnce callable that must carry the unconstrain target; see doc/closure-lint-suppressions.md"
            )
        )]
        popup.with_pending_state(|state| {
            state.geometry = state.positioner.get_unconstrained_geometry(target);
        });
    }
}
