//! Reports that the window lost the front so the listening state is written.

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

/// Register the window event filter that reports a lost front.
/// Why:
/// the extra state is a window event,
/// not a UI callback.
pub(crate) fn wire_lost_front(
    app: &AppWindow,
    engine: &std::rc::Rc<Engine>,
) {
    let sender = engine.sender();
    app.window().on_winit_window_event(move |_window, event| {
        if let winit::event::WindowEvent::Focused(false) = event {
            sender.send(Command::WindowLostFront);
        }
        return EventResult::Propagate;
    });
}
