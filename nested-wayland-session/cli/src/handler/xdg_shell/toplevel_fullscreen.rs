//! Configures hosted toplevels to fill the nested screen.
//!
//! What:
//! `set_fullscreen` stages fullscreen and the logical screen size on one toplevel,
//! and `reconfigure_fullscreen` re-applies it on every mapped toplevel after the output resizes.
//! Why:
//! the one hosted app fills the nested screen,
//! so its initial map and every resize need the same configure.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // toplevel fullscreen configuration helpers
//! ```

/// What:
/// `use crate::state::Compositor;` imports the compositor state.
/// Why:
/// `reconfigure_fullscreen` reads the space and screen geometry from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Compositor } from '../state';
/// ```
use crate::state::Compositor;

/// What:
/// `use smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel;` imports the xdg-toplevel protocol types.
/// Why:
/// `set_fullscreen` sets the Fullscreen state flag on the toplevel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { xdg_toplevel } from 'smithay';
/// ```
use smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel;

/// What:
/// `use smithay::wayland::shell::xdg::ToplevelSurface;` imports one xdg toplevel's surface handle.
/// Why:
/// both helpers configure and send fresh configures to a toplevel surface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ToplevelSurface } from 'smithay';
/// ```
use smithay::wayland::shell::xdg::ToplevelSurface;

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
pub(super) fn set_fullscreen(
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
