//! Library entry point for the Monochromatic file manager.
//!
//! The product is a Niri-like infinite horizontal strip of columns,
//!  each column stacking panes vertically (see doc/planning/file-manager.md for the full interaction model,
//!  and doc/handover/file-manager-gtk-build.md for build state).
//!  `run` installs non-blocking logging,
//!  creates the GTK `Application`,
//!  and drives its event loop;
//!  `main.rs` is a thin bin over it so the plain-Rust domain modules stay unit-testable without spinning up GTK.

/// What:
///  the shared-constants module (application id,
///  default geometry,
///  env var names).
/// Why:
///  one source of truth for magic values used across the shell modules.
mod constants;
/// What:
///  debug-only tint labels and overlay wrappers.
/// Why:
///  layout screenshots need stable three-character codes naming each visible region.
mod debug_tint;
/// What:
///  loading directory pane widget and its worker-read completion.
/// Why:
///  directory reads run off the GTK main thread and fill a placeholder when they return.
mod directory_pane;
/// What:
///  worker-thread directory reads delivered to the GTK main context.
/// Why:
///  pane builds must not block the GTK main thread on a directory read.
mod directory_read;
/// What:
///  the file drag-and-drop wiring (inbound drop target,
///  outbound drag source/shims).
/// Why:
///  native inbound over `GdkFileList`;
///  outbound native on Wayland,
///  shims on Windows/macOS.
mod dnd;
/// What:
///  keyboard column navigation for the strip.
/// Why:
///  Left/Right move focus between columns;
///  split out to keep `strip.rs` under max-lines.
mod keys;
/// What:
///  deep GTK layout adapter for the detached-column pane strip.
/// Why:
///  centralizes horizontal scroll,
///  static canvases,
///  app vertical scroll,
///  lane sticky offsets,
///      and reveal behind one interface.
mod layout;
/// What:
///  the macOS-only native AppKit outbound-drag shim.
/// Why:
///  GDK's Quartz drag source cannot deliver files to Finder.
#[cfg(target_os = "macos")]
mod mac_drag;
/// What:
///  owns the shell item-id lists (PIDLs) allocated for one outbound drag.
/// Why:
///  frees every PIDL on all return paths,
///  including shell-call errors that leave the drag before its successful end.
#[cfg(any(windows, test))]
mod owned_pidl_list;
/// What:
///  the directory-listing pane widget.
/// Why:
///  renders a `DirectorySnapshot` as a virtualized icon+name list.
mod pane;
/// What:
///  the pane-strip controller.
/// Why:
///  mutates the pane model and delegates GTK placement/scrolling to `layout`.
mod strip;
/// What:
///  the application stylesheet (black background).
/// Why:
///  applies a low-glare theme override once at startup.
mod style;
/// What:
///  the off-thread thumbnail decoder and bounded texture cache.
/// Why:
///  preview panes decode images on a worker thread and cache them with LRU eviction.
mod thumbs;
/// What:
///  the Windows-only native OLE outbound-drag shim.
/// Why:
///  GDK's Win32 drag source cannot deliver files to Explorer.
#[cfg(windows)]
mod win_drag;
/// What:
///  the top-level window construction module.
/// Why:
///  keeps window assembly out of `run`,
///  each file under the max-lines budget.
mod window;
/// What:
///  the one-window activation slot for the GTK application.
/// Why:
///  repeated activations must reuse or drop the window's strip controller rather than pile up,
///  and sibling variants share this tested slot.
pub mod window_slot;

/// What:
///  filesystem reads producing sorted directory snapshots.
/// Why:
///  isolates I/O so it is testable against throwaway directories.
pub mod fs;
/// What:
///  the pane-strip state machine (spawn/dedup/focus/close).
/// Why:
///  the Niri interaction rules live here,
///  tested independently of GTK.
pub mod model;
/// What:
///  the core domain types (ids,
///  entries,
///  locations,
///  snapshots).
/// Why:
///  plain-Rust model shared across the shell;
///  public so it unit-tests without GTK.
pub mod types;

/// What:
///  unit tests for the filesystem reads.
/// Why:
///  compiled only under test;
///  kept in an exempt `_tests.rs` sibling.
#[cfg(test)]
mod fs_tests;
/// What:
///  unit tests for the pane-strip state machine.
/// Why:
///  compiled only under test;
///  kept in an exempt `_tests.rs` sibling.
#[cfg(test)]
mod model_tests;

/// What:
///  imports the GTK application-extension traits (`connect_activate`,
///  `run`,
///  `quit`).
/// Why:
///  `run` drives an `Application` through those trait methods,
///  which live in the prelude.
use gtk4::prelude::*;
/// What:
///  imports the GTK `Application` type and the `glib` module (`ExitCode`,
///  timers).
/// Why:
///  `run` constructs an `Application` and returns the `glib::ExitCode` GTK yields.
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
///  `QUIT_MS_ENV` drives unattended runs.
use crate::constants::{
    APP_ID,
    QUIT_MS_ENV,
};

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
    enable_windows_gpu_rendering();
    tracing::info!("monochromatic file manager starting");

    let app = Application::builder().application_id(APP_ID).build();
    app.connect_startup(on_startup);
    let window_slot = std::rc::Rc::new(crate::window_slot::WindowSlot::new());
    app.connect_activate(move |activated| {
        if window_slot.present_open(present_activation_window) {
            return;
        }
        let close_slot = std::rc::Rc::downgrade(&window_slot);
        let (window, controller) = window::build_window(activated);
        window.connect_close_request(move |_| {
            if let Some(slot) = close_slot.upgrade() {
                slot.close();
            }
            return glib::Propagation::Proceed;
        });
        schedule_self_quit(activated);
        window_slot.store((window, controller));
    });
    return app.run();
}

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
fn present_activation_window(
    window_and_controller: &(ApplicationWindow, crate::strip::StripController)
) {
    window_and_controller.0.present();
}

/// What:
///  on Windows,
///  opt into DirectComposition so GTK's GL renderer runs on the GPU.
/// Why:
///  gvsbuild patches DirectComposition to opt-in and GTK's GL renderer hard-requires a DComp device;
///  without it GTK falls back to the Cairo software renderer at 3-6 fps (see
///      doc/troubleshooting/gtk4-windows-gvsbuild-directcomposition.md).
///  Set before GDK init,
///      and only when unset so an explicit `GDK_DEBUG` from the environment still wins.
#[cfg(windows)]
fn enable_windows_gpu_rendering() {
    if std::env::var_os("GDK_DEBUG").is_none() {
        // SAFETY: called at startup before GTK/GDK initialization while still single-threaded,
        // so no other thread can be reading the environment concurrently.
        unsafe {
            std::env::set_var("GDK_DEBUG", "dcomp");
        }
        tracing::info!("set GDK_DEBUG=dcomp for GPU rendering on Windows");
    }
}

/// What:
///  no-op stand-in for the Windows GPU-rendering opt-in on other platforms.
/// Why:
///  keeps `run` platform-agnostic;
///  the Wayland and Quartz backends need no such flag.
#[cfg(not(windows))]
fn enable_windows_gpu_rendering() {}

/// What:
///  parse a millisecond count,
///  or nothing when the text is not a `u64`.
/// Why:
///  a named function lets `and_then` take it by path instead of through a closure.
fn parse_milliseconds(value: &str) -> Option<u64> {
    return value.parse::<u64>().ok();
}

/// What:
///  if `FM_QUIT_MS` holds a millisecond count,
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

/// Registers the unit-test scratch root,
/// placed in the build directory instead of `/tmp`.
#[cfg(test)]
mod test_scratch;
