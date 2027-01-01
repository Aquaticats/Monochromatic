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
/// Imports Slint's one-shot timer for the focus wait.
use slint::Timer;
/// Imports a thread-local changeable flag and the timer type.
/// What:
///     `Cell<bool>` is a changeable boolean that needs no lock on this thread;
///     `Duration` is a length of time.
///     `Timer` is Slint's timer that runs on the window's thread.
/// Why:
///     Focus is a window-thread fact,
/// and the wait for a focus event after an activation needs a timer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a module-level `let focused = false` and `setTimeout`.
/// ```
use std::cell::Cell;
/// Imports the length of time the non-Windows focus wait uses.
#[cfg(not(windows))]
use std::time::Duration;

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
/// a wheel turn carries no place of its own,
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
        winit::event::WindowEvent::PointerMoved {
            position,
            source,
            ..
        } => {
            // What:     `as f32` narrows the window system's `f64` to Slint's `f32`; `*cursor` writes through the reference.
            // Why:      Slint places things in `f32`; a screen coordinate fits it. A touch move is not the mouse cursor's place.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!(source.kind === 'touch')) cursor = [position.x / scale, position.y / scale];
            // ```
            if !matches!(*source, winit::event::PointerSource::Touch { .. }) {
                *cursor = (position.x as f32 / scale, position.y as f32 / scale);
            }
            return None;
        }
        winit::event::WindowEvent::PointerButton {
            state: winit::event::ElementState::Pressed,
            position,
            ..
        } => {
            return Some((position.x as f32 / scale, position.y as f32 / scale));
        }
        winit::event::WindowEvent::MouseWheel {
            ..
        } => return Some(*cursor),
        _ => return None,
    }
}

/// The two ways a later start's open asks for the window to come forward.
///
/// What:
///     `Way::WithToken` carries the activation token wanted;
///     `Way::Attention` asks for user attention when no token is usable.
/// Why:
///     The choice is pure so a test names which way a token,
///     an empty token and no token take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Way = { kind: 'withToken'; token: string } | { kind: 'attention' };
/// ```
#[cfg(any(not(windows), test))]
pub(crate) enum Way {
    /// A usable token asks the compositor to activate the surface.
    WithToken(
        /// The activation token text sent to the compositor.
        String,
    ),
    /// No usable token asks for user attention instead.
    Attention,
}

/// Which way a later start's open takes for `token`.
/// What:
///     `way_for_token` answers `Way::WithToken` for a non-empty token after trimming,
///     and `Way::Attention` for an empty,
/// whitespace-only or absent token.
/// Why:
///     The trial showed an empty token does nothing on GNOME and Plasma,
///     so only a non-empty token is worth sending to the compositor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wayForToken(token?: string): Way {
///   return token !== undefined && token.trim() !== '' ? { kind: 'withToken', token } : { kind: 'attention' };
/// }
/// ```
#[cfg(any(not(windows), test))]
pub(crate) fn way_for_token(token: Option<&str>) -> Way {
    // `match` picks the arm by the shape of the option and whether the text is blank.
    return match token {
        // A token with any visible character goes to the compositor unchanged.
        Some(text) if !text.trim().is_empty() => Way::WithToken(text.to_string()),
        // Missing, empty and blank tokens cannot activate the window.
        _ => Way::Attention,
    };
}

/// How long the window waits for a focus event before asking for attention on non-Windows systems.
/// A choice,
/// not a measurement:
/// long enough for a compositor to deliver focus after an activation request,
/// and short against the time a person notices that nothing moved.
#[cfg(not(windows))]
const FRONT_WAIT: Duration = Duration::from_secs(1);
/// Windows raises the window directly and asks for attention as soon as Windows refuses.
#[cfg(windows)]
#[path = "ui_window_focus_windows.rs"]
mod windows_front;

thread_local! {
    /// Whether the window last heard that it has the front.
    static FOCUSED: Cell<bool> = const { Cell::new(false) };
    /// Runs out when an activation did not bring a focus event within `FRONT_WAIT`.
    static FRONT_FALLBACK: &'static Timer = Box::leak(Box::new(Timer::default()));
}

/// Asks for user attention on winit's window;
/// a named function because `with_winit_window` keeps no closure.
fn ask_for_attention(window: &dyn winit::window::Window) {
    window.request_user_attention(Some(winit::window::UserAttentionType::Informational));
}

/// Gives focus to winit's window on the systems where winit's `focus_window` raises it.
/// Wayland has no such call,
/// so its window is not asked here.
#[cfg(all(not(windows), not(target_os = "linux")))]
fn focus_window_now(window: &dyn winit::window::Window) {
    window.focus_window();
}

/// This thread's focus-fallback timer.
fn front_fallback() -> &'static Timer {
    return FRONT_FALLBACK.with(Clone::clone);
}

/// Stops waiting for a focus event after the window came to the front.
pub(crate) fn front_came() {
    FOCUSED.set(true);
    front_fallback().stop();
}

/// Records that the window lost the front.
pub(crate) fn front_lost() {
    FOCUSED.set(false);
}

/// Asks for attention when no focus event arrived within `FRONT_WAIT`.
#[cfg(not(windows))]
fn wait_for_focus_then_ask_attention(app: &AppWindow) {
    let weak = app.as_weak();
    front_fallback().start(slint::TimerMode::SingleShot, FRONT_WAIT, move || {
        if FOCUSED.get() {
            return;
        }
        // `if let Some` runs only while the window still exists.
        if let Some(window) = weak.upgrade() {
            let _ = window.window().with_winit_window(ask_for_attention);
        }
    });
}

/// Asks the Wayland compositor to bring the window forward with `token`,
/// and answers whether the request was sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function raisedOnWayland(app: AppWindow, token: string): boolean
/// ```
#[cfg(target_os = "linux")]
fn raised_on_wayland(
    app: &AppWindow,
    token: String,
) -> bool {
    // `with_winit_window` lends winit's window and answers `None` when Slint has none.
    #[cfg_attr(
        dylint_lib = "monochromatic_lint_closure",
        expect(
            avoidable_closure,
            reason = "with_winit_window passes only the window; the token is this open's state and no parameter carries it"
        )
    )]
    let attempt = app.window().with_winit_window(move |window| {
        return crate::wayland_activation::activate_standing_window(window, &token);
    });
    return match attempt {
        Some(Ok(())) => true,
        // A window whose compositor refused activation is told here too, so this is no warning.
        Some(Err(reason)) => {
            tracing::debug!(%reason, "the window was not raised through Wayland");
            false
        }
        None => false,
    };
}

/// The other systems have no Wayland and take the window's own call.
#[cfg(all(not(target_os = "linux"), not(windows)))]
fn raised_on_wayland(
    _app: &AppWindow,
    _token: String,
) -> bool {
    return false;
}

/// Brings the window forward for songs a later start handed over,
/// using `token` on Wayland and winit's `focus_window` on the systems where that raises it.
/// When no focus event arrives shortly after,
/// the window asks for attention.
/// `Option<String>` is the caller's token,
/// owned because it arrives on the bus thread.
pub(crate) fn front_for_a_later_start(
    app: AppWindow,
    token: Option<String>,
) {
    // What:     Windows brings the window forward without a token.
    // Why:      The parameter is kept for the other systems' activation call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Windows ignores the activation token.
    // ```
    #[cfg(windows)]
    let _ = token;
    // A window already in front needs no activation and must not show an attention notice.
    // What:     On Windows a minimized window still counts as focused here, so it must be raised anyway.
    // Why:      The trial saw a minimized window keep the focus flag and never come back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const alreadyInFront = focused && !(isWindows && window.isMinimized());
    // ```
    #[cfg(windows)]
    let already_in_front: bool = FOCUSED.get() && !app.window().is_minimized();
    #[cfg(not(windows))]
    let already_in_front: bool = FOCUSED.get();
    if already_in_front {
        return;
    }
    // `if let Err` warns only when showing failed.
    if let Err(error) = app.window().show() {
        tracing::warn!(%error, "the window could not be shown for songs from a later start");
    }
    // What:     On Windows the later start gave this process the foreground right.
    // Why:      Restore a minimized window, call `SetForegroundWindow` directly,
    //           and flash in the taskbar immediately when Windows refuses.
    #[cfg(windows)]
    {
        // What:     Restores the window if it was minimized before raising it.
        // Why:      `SetForegroundWindow` cannot bring a minimized window forward.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // app.window().setMinimized(false);
        // ```
        app.window().set_minimized(false);
        // What:     `raised` is true when Windows brought the window to the foreground.
        // Why:      A refusal is answered with the taskbar flash.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const raised = app.window().withWinitWindow(windowsFront.raiseStandingWindow);
        // ```
        let raised: bool = app
            .window()
            .with_winit_window(windows_front::raise_standing_window)
            .unwrap_or(false);
        // What:     `if !raised` asks Windows for attention in the taskbar.
        // Why:      Windows refused the foreground change, so the person still sees the window flash.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!raised) app.window().withWinitWindow(askForAttention);
        // ```
        tracing::debug!(raised, "a later start asked the window to come forward");
        if !raised {
            tracing::info!(
                "the running window could not be brought forward; asked for taskbar attention"
            );
            let _ = app.window().with_winit_window(ask_for_attention);
        }
        // What:     Ends the Windows bring-forward after its immediate outcome.
        // Why:      The Windows path does not use the Wayland token logic or the focus timer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return;
    }
    // What:     The pure rule picks activation only for a non-empty token.
    // Why:      An empty or missing token would do nothing, so attention is asked after the wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const way = wayForToken(token);
    // ```
    #[cfg(not(windows))]
    let way = way_for_token(token.as_deref());
    // What:     On Linux the window asks its Wayland compositor to activate it with the token when there is one.
    // Why:      Wayland has no `focus_window` call; when activation does not arrive, the attention wait asks for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (way.kind === 'withToken') raisedOnWayland(app, way.token);
    // ```
    #[cfg(target_os = "linux")]
    if let Way::WithToken(text) = way {
        let raised = raised_on_wayland(&app, text);
        tracing::debug!(
            raised,
            "the standing window asked the compositor to activate it"
        );
    }
    // What:     Other non-Windows systems use winit's `focus_window` when Wayland activation was not sent.
    // Why:      Windows and macOS raise a standing window through their own calls; Wayland has no such call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (wasWaylandActivated) { /* Wayland handles it */ } else { app.setMinimized(false); focusWindow(); }
    // ```
    #[cfg(all(not(windows), not(target_os = "linux")))]
    let wayland_raised: bool = match way {
        Way::WithToken(text) => raised_on_wayland(&app, text),
        Way::Attention => false,
    };
    // Windows and macOS use winit's focus_window; Wayland has no such call.
    #[cfg(all(not(windows), not(target_os = "linux")))]
    if !wayland_raised {
        // On those systems an iconic window must be restored before it can take focus.
        app.window().set_minimized(false);
        let _ = app.window().with_winit_window(focus_window_now);
    }
    // Wait one short while for the focus event, then ask for attention if none came.
    #[cfg(not(windows))]
    wait_for_focus_then_ask_attention(&app);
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
                front_came();
            }
            if front_change(event) == Some(Front::Lost) {
                front_lost();
            }
        }
        // `match` picks what each change calls.
        match front_change(event) {
            Some(Front::Lost) => sender.send(Command::WindowLostFront),
            Some(Front::Came) => {
                // A refused folder watch has no events, so the engine looks at the folder again when the window comes back.
                sender.send(Command::WindowCameFront);
                came();
            }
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
    #[cfg(not(target_os = "linux"))]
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
fn ask_for_the_front(window: &dyn winit::window::Window) {
    #[cfg(not(target_os = "linux"))]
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
