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

/// What a window event says of the front.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Front {
    /// The window lost it.
    Lost,
    /// The window took it.
    Came,
}

/// The change of the front that `event` reports,
/// or nothing for every other event.
pub(crate) fn front_change(event: &winit::event::WindowEvent) -> Option<Front> {
    // `if let` takes the `bool` out of the one event that carries it.
    if let winit::event::WindowEvent::Focused(focused) = event {
        // `Some` marks a change as present, `None` as absent.
        return Some(if *focused { Front::Came } else { Front::Lost });
    }
    return None;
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
    // A weak handle does not keep the window alive; the press and the front reach the notification message (D170).
    let heard = app.as_weak();
    app.window().on_winit_window_event(move |_window, event| {
        if let Some(window) = heard.upgrade() {
            if crate::ui_notification_reason::is_press(event) {
                crate::ui_notification_reason::take_away(&window);
            }
            if front_change(event) == Some(Front::Came) {
                crate::ui_notification_reason::window_came(&window);
            }
        }
        // `match` picks what each change calls.
        match front_change(event) {
            Some(Front::Lost) => sender.send(Command::WindowLostFront),
            Some(Front::Came) => came(),
            None => {}
        }
        return EventResult::Propagate;
    });
}

/// Makes a click on a notification itself bring this window to the front.
/// Call it before the first notification is posted,
/// because only then can one be clicked on Linux.
pub(crate) fn wire_notification_clicks(app: &AppWindow) {
    let clicked = app.as_weak();
    // The click arrives on a thread of the crate's; `let _` ignores a closed event loop.
    monochromatic_desktop_notification::hear_body_clicks(move || {
        let _ = clicked.upgrade_in_event_loop(bring_to_front);
    });
}

/// Brings the window to the front,
/// as far as the system lets an app do that to itself.
/// The window comes by value because the event loop hands it over that way.
pub(crate) fn bring_to_front(app: AppWindow) {
    app.window().set_minimized(false);
    // `if let Err` runs only when showing failed.
    if let Err(error) = app.window().show() {
        tracing::warn!(%error, "the window could not be shown after a click on a notification");
    }
    app.window().with_winit_window(ask_for_the_front);
}

/// Wayland gives no focus without a token winit cannot use on a window that exists,
/// so there the compositor is asked for attention,
/// which Plasma shows in the task bar.
fn ask_for_the_front(window: &winit::window::Window) {
    window.focus_window();
    if cfg!(target_os = "linux") {
        // `Some` names the kind of attention asked for.
        window.request_user_attention(Some(winit::window::UserAttentionType::Informational));
    }
}

/// Tests of which event calls what.
#[cfg(test)]
#[path = "ui_window_focus_tests.rs"]
mod tests;
