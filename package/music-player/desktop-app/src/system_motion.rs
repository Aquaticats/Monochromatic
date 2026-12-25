//! Whether the system asks for less motion,
//! and what the player does then (D172).
//!
//! The round button and its deck change places at once,
//! and the small animations stay:
//! changes of color,
//! check marks,
//! short fades,
//! a switch that slides over.
//!
//! Two things make that so:
//!
//! - One module for each system reads the system's setting,
//!   listens for its changes and tells the window,
//!   on the window's own thread.
//!   The deck's component is told whether to move and never which system it runs on.
//! - Slint is kept at "no preference",
//!   so it drops no animation of its own accord.
//!   Slint 1.19.1 compiles every `animate` block so that it is off while the preference reads "reduced"
//!   (`i-slint-compiler` `llr/lower_expression.rs`,
//!   `honor_reduced_motion`),
//!   and its winit backend sets that preference on Windows,
//!   when the platform is made and again whenever a window gains focus
//!   (`i-slint-backend-winit` `lib.rs` `bind_context`,
//!   `winitwindowadapter.rs` `WindowEvent::Focused`).
//!   The preference also makes a `Flickable` scroll without gliding (`i-slint-core` `items/flickable.rs`),
//!   so scrolling glides on Windows too,
//!   as it does on the other systems.

/// Tells Slint's kept "changed" callback apart from other code:
/// it runs a function after a value it read has changed.
use i_slint_core::properties::ChangeTracker;
/// Slint's own setting for less motion and the way to it.
use i_slint_core::{MotionPreference, context::with_existing_context};
/// A handle to the window that does not keep it alive,
/// and the trait that makes one.
use slint::{ComponentHandle, Weak};

/// The window that is told.
use crate::AppWindow;

/// Linux:
/// the desktop's settings portal.
#[cfg(target_os = "linux")]
#[path = "system_motion_from_the_linux_portal.rs"]
mod of_this_system;

/// macOS:
/// the workspace and its notification center.
#[cfg(target_os = "macos")]
#[path = "system_motion_from_the_mac_workspace.rs"]
mod of_this_system;

/// Windows:
/// the system's parameters and the message it sends when one changes.
#[cfg(windows)]
#[path = "system_motion_from_the_windows_setting.rs"]
mod of_this_system;

/// What must live as long as the window for the setting to be followed.
pub(crate) struct Following {
    /// Puts Slint back to "no preference" whenever it was set to "reduced".
    _small_animations: ChangeTracker,
    /// What the system's module keeps to go on hearing changes.
    _system: of_this_system::Followed,
}

/// Follows the system's setting for this window,
/// now and at every change,
/// until the returned value is dropped or the program ends.
/// Call it on the window's thread.
#[must_use]
pub(crate) fn follow(app: &AppWindow) -> Following {
    return Following {
        _small_animations: keep_small_animations(),
        _system: of_this_system::follow(into_the_window(app.as_weak())),
    };
}

/// What a system's module calls with each answer,
/// from whichever thread it hears it on.
fn into_the_window(window: Weak<AppWindow>) -> impl Fn(bool) + Send + 'static {
    return move |less| {
        tracing::info!(less, "the system's reduced motion setting");
        if let Err(error) = window.upgrade_in_event_loop(move |app| answered(&app, less)) {
            tracing::debug!(%error, "the window is gone, so it is not told about motion");
        }
    };
}

/// Gives the window the system's answer:
/// the deck moves,
/// or it does not.
pub(crate) fn answered(window: &AppWindow, less: bool) {
    window.set_reduced_motion(less);
}

/// Keeps Slint from dropping animations,
/// for as long as the returned tracker lives.
///
/// The tracker is told at the start of the event loop's next round;
/// `let_small_animations_run` covers the events that arrive before that.
#[must_use]
pub(crate) fn keep_small_animations() -> ChangeTracker {
    // Put back before the tracker takes its first reading: the second closure runs only when a reading differs from
    // the one before, so a first reading of "reduced" would hide the next time Slint says it.
    let_small_animations_run();
    let tracker = ChangeTracker::default();
    // The first closure reads the preference, which makes the tracker watch it; the second runs after a change.
    tracker.init((), |()| return slint_asks_for_less(), |(), _| let_small_animations_run());
    return tracker;
}

/// Whether Slint's own preference reads "reduced".
fn slint_asks_for_less() -> bool {
    // `Err` means there is no Slint platform on this thread, and then nothing drops an animation.
    return with_existing_context(|context| return context.motion_preference() == MotionPreference::Reduced)
        .unwrap_or(false);
}

/// Sets Slint's preference back to "no preference".
/// Slint does nothing when it already reads so.
pub(crate) fn let_small_animations_run() {
    if let Err(error) =
        with_existing_context(|context| context.set_motion_preference(MotionPreference::NoPreference))
    {
        tracing::debug!(%error, "Slint has no platform here, so it drops no animation");
    }
}

/// Tests of keeping the small animations.
#[cfg(test)]
#[path = "system_motion_tests.rs"]
mod tests;
