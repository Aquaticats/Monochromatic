//! The window and the front:
//! reports that the window lost it so the listening state is written,
//! tells whoever asks that it came back,
//! and brings it there after a click on a notification.

/// Imports the Slint window type.
use crate::AppWindow;
/// Imports the winit accessor on Slint windows.
use i_slint_backend_winit::{
    EventResult,
    WinitWindowAccessor,
    winit,
};
/// Imports the command enum sent to the engine.
use music_player::command::Command;
/// Imports the engine handle used to queue the command.
use music_player::engine::Engine;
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

/// The place,
/// in the window's own units,
/// of a press,
/// a touch or a turn of the wheel that `event` reports,
/// else `None`.
/// `cursor` is where the pointer was last seen:
/// a press and a wheel turn carry no place of their own,
/// so every move is noted in it.
///
/// Slint's own markup cannot see a press and let it go on to what it hits,
/// so the round button's open deck learns of one here (D162,
/// "Close and act").
/// The window has one `on_winit_window_event` slot,
/// which `wire_front` takes,
/// so this hangs in it.
pub(crate) fn pointer_seen(
    event: &winit::event::WindowEvent,
    cursor: &mut (f32, f32),
    scale: f32,
) -> Option<(f32, f32)> {
    // What:     `match` with struct patterns picks a branch by the event's kind and takes fields out of it.
    // Why:      Only a few kinds of event say where a pointer acts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (event.type) { case 'move': ...; case 'press': ...; }
    // ```
    match event {
        winit::event::WindowEvent::CursorMoved { position, .. } => {
            // What:     `as f32` narrows the window system's `f64` to Slint's `f32`; `*cursor` writes through the reference.
            // Why:      Slint places things in `f32`; a screen coordinate fits it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // cursor = [position.x / scale, position.y / scale];
            // ```
            *cursor = (position.x as f32 / scale, position.y as f32 / scale);
            return None;
        }
        winit::event::WindowEvent::MouseInput {
            state: winit::event::ElementState::Pressed,
            ..
        }
        | winit::event::WindowEvent::MouseWheel { .. } => return Some(*cursor),
        winit::event::WindowEvent::Touch(touch)
            if touch.phase == winit::event::TouchPhase::Started =>
        {
            return Some((
                touch.location.x as f32 / scale,
                touch.location.y as f32 / scale,
            ));
        }
        _ => return None,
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
    // What:     `as_weak` is a handle that does not keep the window alive; `cursor` lives inside the closure.
    // Why:      The window owns the closure, so a strong handle in it would keep the window for ever. The handle
    //           reaches both the round button's open deck (D162) and the notification message (D170).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const heard = new WeakRef(app); let cursor = [0, 0];
    // ```
    let heard = app.as_weak();
    let mut cursor: (f32, f32) = (0.0, 0.0);
    app.window().on_winit_window_event(move |window, event| {
        // This runs before Slint handles the event. Slint's Windows backend asks for less motion while it handles a
        // gain of focus, so it is put back before the next event, a press among them, starts an animation (D172).
        crate::system_motion::let_small_animations_run();
        // Read before the window is asked for, because every move has to be noted in `cursor`.
        let pointer: Option<(f32, f32)> = pointer_seen(event, &mut cursor, window.scale_factor());
        // The one place where a press is heard and both are told.
        if let Some(front) = heard.upgrade() {
            if let Some((x, y)) = pointer {
                front.invoke_deck_pointer(x, y);
            }
            if crate::ui_notification_reason::is_press(event) {
                crate::ui_notification_reason::take_away(&front);
            }
            if front_change(event) == Some(Front::Came) {
                crate::ui_notification_reason::window_came(&front);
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
