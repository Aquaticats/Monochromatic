//! The window and the front:
//! reports that the window lost it so the listening state is written,
//! tells whoever asks that it came back,
//! and brings it there after a click on a notification.

/// Imports the command enum sent to the engine.
use music_player::command::Command;
/// Imports the engine handle used to queue the command.
use music_player::engine::Engine;
/// Imports the Slint window type.
use crate::AppWindow;
/// Imports the winit accessor on Slint windows.
use i_slint_backend_winit::{
    EventResult,
    WinitWindowAccessor,
    winit,
};
/// Imports Slint's component handle trait.
use slint::ComponentHandle;

/// Calls `lost` or `came` when the event says the window lost or took the front.
/// `&dyn Fn()` lends a function without arguments.
pub(crate) fn heard_window_event(
    event: &winit::event::WindowEvent,
    lost: &dyn Fn(),
    came: &dyn Fn(),
) {
    // `if let` takes the `bool` out of the one event that carries it.
    if let winit::event::WindowEvent::Focused(focused) = event {
        if *focused {
            came();
        } else {
            lost();
        }
    }
}

/// Register the window event filter.
/// Why:
/// the extra state is a window event,
/// not a UI callback,
/// and a window takes one filter.
pub(crate) fn wire_front(
    app: &AppWindow,
    engine: &std::rc::Rc<Engine>,
    came: impl Fn() + 'static,
) {
    let sender = engine.sender();
    app.window().on_winit_window_event(move |_window, event| {
        heard_window_event(event, &|| sender.send(Command::WindowLostFront), &came);
        return EventResult::Propagate;
    });
}

/// Brings the window to the front,
/// as far as the system lets an app do that to itself.
/// Wayland gives no focus without a token winit cannot use on a window that exists,
/// so there the compositor is asked for attention,
/// which Plasma shows in the task bar.
pub(crate) fn bring_to_front(app: &AppWindow) {
    app.window().set_minimized(false);
    // `if let Err` runs only when showing failed.
    if let Err(error) = app.window().show() {
        tracing::warn!(%error, "the window could not be shown after a click on a notification");
    }
    app.window().with_winit_window(|window| {
        window.focus_window();
        if cfg!(target_os = "linux") {
            // `Some` names the kind of attention asked for.
            window.request_user_attention(Some(winit::window::UserAttentionType::Informational));
        }
    });
}

/// Tests of which event calls what.
#[cfg(test)]
#[path = "ui_window_focus_tests.rs"]
mod tests;
