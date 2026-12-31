//! Handling events from the nested window:
//!  parent resize,
//!  redraw,
//! and close requests.

/// What:
///      `use smithay::backend::winit::WinitEvent;`.
///  The parent window's event enum from the winit backend.
/// Why:
///       The winit event source hands one of these to the event-loop callback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WinitEvent } from "smithay";
/// ```
use smithay::backend::winit::WinitEvent;

/// What:
///      `use crate::{render::redraw, state::Compositor};`.
///  The frame redraw entry and the compositor state the event loop carries.
/// Why:
///       A redraw tick calls `redraw` on the state,
///  and the other branches read or stop the same state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { redraw } from "./render";
/// import { Compositor } from "./state";
/// ```
use crate::{
    render::redraw,
    state::Compositor,
};

/// Dispatch one winit event:
///  resize the output,
///  redraw,
///  or stop on close.
///
/// What:
///      `pub(crate) fn on_winit_event(event: WinitEvent, _metadata: &mut (), state: &mut Compositor)`.
///  The event-loop callback of the winit source.
///  The unit-typed `_metadata` is the source's per-event metadata slot,
///  which the winit source leaves empty.
/// Why:
///       The loop takes a callable with this signature;
///  naming the function replaces a closure that only forwarded to `handle_winit_event`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function onWinitEvent(event, _metadata, state) { handleWinitEvent(event, state); }
/// ```
pub(crate) fn on_winit_event(
    event: WinitEvent,
    _metadata: &mut (),
    state: &mut Compositor,
) {
    handle_winit_event(event, state);
}

/// What:
///      `fn handle_winit_event(event: WinitEvent, state: &mut Compositor)`.
///  Private per-event handler.
/// Why:
///       Keep the event match out of `run` so `run` reads as pure orchestration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleWinitEvent(event, state) { ... }
/// ```
fn handle_winit_event(
    event: WinitEvent,
    state: &mut Compositor,
) {
    // What:     `match event { ... }`. Match the winit event enum. Only the variants the
    //           fixture cares about are handled; `_ => {}` ignores the rest (including
    //           `Input`, since the fixture injects its own input via the control API).
    // Why:      React to the parent window being resized or closed, and to redraw ticks.
    match event {
        WinitEvent::Resized {
            size,
            ..
        } => {
            // What:     `WinitEvent::Resized { size, .. }` binds the new framebuffer size and
            //           ignores the other field (`..`), the parent output's scale.
            // Why:      The parent changed the nested window's size. `parent_resized` keeps
            //           the logical size through the parent's rounding and follows a real
            //           change at the current nested scale. The parent's own scale is never
            //           adopted, so the nested scale stays what `--scale` and `scale` set.
            crate::screen::parent_resized(state, size);
        }
        WinitEvent::Redraw => {
            // What:     `redraw(state)`. Composite and present one frame; a failure ends the session.
            // Why:      A redraw was requested (by us or the parent).
            if let Err(error) = redraw(state) {
                state.fail(error);
            }
        }
        WinitEvent::CloseRequested => {
            // What:     Ask the child module what closing the window should do and follow
            //           the answer: request graceful client shutdown while a child lives,
            //           otherwise stop the loop.
            // Why:      Stopping the loop with a live child dropped its handle without
            //           killing it, leaving the hosted app and its wrapper running.
            match crate::child::window_close_action(state.child.is_some()) {
                crate::child::WindowCloseAction::RequestShutdown => {
                    crate::child::request_hosted_client_shutdown(state);
                }
                crate::child::WindowCloseAction::StopLoop => {
                    state.loop_signal.stop();
                }
            }
        }
        _ => {}
    }
}
