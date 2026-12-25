//! Library entry point for the sticky-band variant of the Monochromatic file manager.
//!
//! Same product model as `package/file-manager/app` (whose public `model`/`fs`/`types`
//! modules this crate reuses verbatim),
//!  with the original's 400-plus-line lane engine and collision solver replaced by the pure `band` module:
//!  one stateless clamp per pane,
//!  the rule CSS `position: sticky` applies.
//!  The derivation and behavioral deltas are recorded in `doc/audit/file-manager-sticky-flow.md`.

/// What:
///  the pure sticky-band math:
///  bands,
///  positions,
///  pinning,
///  overlap counting.
/// Why:
///  the whole layout policy,
///  public so it unit-tests and the audit doc can cite it.
pub mod band;
/// What:
///  the shared-constants module (application id,
///  geometry,
///  env var names).
/// Why:
///  one source of truth for magic values used across the shell modules.
mod constants;
/// What:
///  loading directory pane widget filled when its worker read returns.
/// Why:
///  directory reads run off the GTK main thread.
mod directory_pane;
/// What:
///  worker-thread directory reads delivered to the GTK main context.
/// Why:
///  pane builds must not block the GTK main thread on a directory read.
mod directory_read;
/// What:
///  finds the focusable widget inside one pane.
/// Why:
///  pane containers are not focusable themselves;
///  Left/Right must land on the listing list or preview body.
mod focus_target;
/// What:
///  keyboard navigation for the strip.
/// Why:
///  Left/Right column focus and Backspace close,
///  matching the Electron prototype.
mod keys;
/// What:
///  the stateless GTK layout adapter over the band math.
/// Why:
///  owns GTK plumbing only;
///  every position decision is a pure `band` call.
mod layout;
/// What:
///  the directory-listing and preview pane widgets.
/// Why:
///  renders the shared model's snapshots;
///  trimmed from the original (no thumbs,
///  no DnD).
mod pane;
/// What:
///  observed-state output for boundary tests.
/// Why:
///  mirrors the same shallow JSON schema the Electron prototype writes.
mod state_out;
/// What:
///  the pane-strip controller over the shared model.
/// Why:
///  mutates spawn/dedup/close state and delegates GTK placement to `layout`.
mod strip;
/// What:
///  the application stylesheet (black background,
///  debug rails).
/// Why:
///  applies a low-glare theme override and the opt-in rail tint once at startup.
mod style;
/// What:
///  the top-level window construction module.
/// Why:
///  keeps window assembly out of `run`.
mod window;

/// What:
///  unit tests for the pure band math.
/// Why:
///  compiled only under test;
///  kept in an exempt `_tests.rs` sibling.
#[cfg(test)]
mod band_tests;

/// What:
///  imports the GTK application-extension traits (`connect_activate`,
///  `run`,
///  `quit`).
/// Why:
///  `run` drives an `Application` through those trait methods,
///  which live in the prelude.
use gtk4::prelude::*;
/// What:
///  imports the GTK `Application` and `ApplicationWindow` types and the `glib` module,
///  which supplies `ExitCode`,
///  timers,
///  and propagation.
/// Why:
///  `run` constructs an `Application`,
///  the activation wrapper raises an existing `ApplicationWindow`,
///  and returns the `glib::ExitCode` GTK yields.
use gtk4::{
    Application,
    ApplicationWindow,
    glib,
};

/// What:
///  imports the tracing subscriber's env-filter type.
/// Why:
///  log verbosity is driven by `RUST_LOG`,
///  defaulting to `info` when it is unset.
use tracing_subscriber::EnvFilter;

/// What:
///  imports the application-id constant and the self-quit env var name.
/// Why:
///  the `Application` is identified by `APP_ID`;
///  `FM_STICKY_QUIT_MS` drives unattended runs.
use crate::constants::{
    APP_ID,
    QUIT_MS_ENV,
};

/// What:
///  imports the single-window activation slot shared with the original app crate.
/// Why:
///  repeated activations must reuse an open window and drop its controller on close,
///  instead of keeping every activation's controller alive forever.
use file_manager::window_slot::WindowSlot;

/// What:
///  imports the strip controller kept alive by the activation slot.
/// Why:
///  the slot owns the window and its controller together so closing the window drops the controller.
use crate::strip::StripController;

/// What:
///  unit tests for the activation policy.
/// Why:
///  compiled only under test and kept in an exempt `_tests.rs` sibling.
#[cfg(test)]
mod lib_tests;

/// What:
///  install non-blocking tracing,
///  build the GTK application,
///  and run its event loop.
/// Why:
///  the `Application` owns the GDK backend;
///  `run` blocks until the last window closes.
///  The tracing writer guard is held for the whole run so a slow stderr never blocks the UI thread.
///  Returns GTK's process exit code for `main` to propagate.
/// What:
///  install the stylesheet on the application's startup signal.
/// Why:
///  a named handler runs the install once instead of on every activation.
fn on_startup(_app: &Application) {
    style::install();
}

/// What:
///  present the window held by the activation slot.
/// Why:
///  a repeated activation raises the window that already exists.
fn present_activation_window(window_and_controller: &(ApplicationWindow, StripController)) {
    window_and_controller.0.present();
}

/// What:
///  the window and controller pair held by one activation slot.
/// Why:
///  naming the pair keeps the weak-slot state passed to activation building readable.
type ActivationWindow = (ApplicationWindow, StripController);

/// What:
///  the weak slot handle an activation builder keeps for the window's close signal.
/// Why:
///  the close handler clears the slot without keeping the slot alive itself.
type WeakWindowSlot = std::rc::Weak<WindowSlot<ActivationWindow>>;

/// What:
///  build a window and controller and connect the close signal that clears the slot.
/// Why:
///  a named function with its inputs as parameters avoids a capturing closure.
fn build_activation_window(
    (activated, close_slot): (Application, WeakWindowSlot)
) -> ActivationWindow {
    let (window, controller) = window::build_window(&activated);
    window.connect_close_request(move |_| {
        if let Some(slot) = close_slot.upgrade() {
            slot.close();
        }
        return glib::Propagation::Proceed;
    });
    schedule_self_quit(&activated);
    return (window, controller);
}

/// What:
///  present the open window when one exists,
///  otherwise build it from the context and store it.
/// Why:
///  keeps the one-window policy out of the GTK callback so a unit test can
///  exercise repeated activation without a display.
fn activate_window<Context, T>(
    slot: &WindowSlot<T>,
    context: Context,
    build: fn(Context) -> T,
    present: fn(&T),
) {
    if slot.present_open(present) {
        return;
    }
    slot.store(build(context));
}

/// What:
///  install non-blocking tracing,
///  build the GTK application,
///  and run its event loop.
/// Why:
///  the `Application` owns the GDK backend;
///  `run` blocks until the last window closes.
///  The tracing writer guard is held for the whole run so a slow stderr never blocks the UI thread.
///  Returns GTK's process exit code for `main` to propagate.
pub fn run() -> glib::ExitCode {
    let (writer, _guard) = tracing_appender::non_blocking(std::io::stderr());
    let env_filter = match EnvFilter::try_from_default_env() {
        Ok(filter) => filter,
        Err(_) => EnvFilter::new("info"),
    };
    tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .with_writer(writer)
        .init();
    tracing::info!("monochromatic file manager (sticky variant) starting");

    let app = Application::builder().application_id(APP_ID).build();
    app.connect_startup(on_startup);
    let window_slot = std::rc::Rc::new(WindowSlot::new());
    app.connect_activate(move |activated| {
        let close_slot = std::rc::Rc::downgrade(&window_slot);
        activate_window(
            &window_slot,
            (activated.clone(), close_slot),
            build_activation_window,
            present_activation_window,
        );
    });
    return app.run();
}

/// What:
///  parse a millisecond count,
///  or nothing when the text is not a `u64`.
/// Why:
///  a named function lets `and_then` take it by path instead of through a closure.
fn parse_milliseconds(value: &str) -> Option<u64> {
    return value.parse::<u64>().ok();
}

/// What:
///  if `FM_STICKY_QUIT_MS` holds a millisecond count,
///  quit `app` after that delay.
/// Why:
///  an unattended verification run opens the window,
///  proves it renders,
///  then exits itself.
///      An absent or unparsable value leaves the app running normally until the window closes.
fn schedule_self_quit(app: &Application) {
    let Some(raw) = std::env::var_os(QUIT_MS_ENV) else {
        return;
    };
    let Some(ms) = raw.to_str().and_then(parse_milliseconds) else {
        return;
    };
    let owned_app = app.clone();
    glib::timeout_add_local_once(std::time::Duration::from_millis(ms), move || {
        tracing::info!(ms, "self-quit timer elapsed, quitting");
        owned_app.quit();
    });
}
