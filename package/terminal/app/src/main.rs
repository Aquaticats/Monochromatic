//! Thin Slint binary for the libghostty-vt terminal prototype.

/// What:
///      `mod stderr_filter;` declares a binary-local Rust module from `src/stderr_filter.rs`.
/// Why:
///       Process stderr filtering is an app-shell concern,
///  not terminal library API.
mod stderr_filter;

/// What:
///      `mod render_refresh;` declares the sibling module that renders snapshots into Slint.
/// Why:
///      the refresh path is split out so the binary root stays under the max-lines budget.
mod render_refresh;

/// What:
///      `use render_refresh::{...};` brings the refresh entry points into the binary root.
/// Why:
///      main wires callbacks and tests call the same refresh functions.
use render_refresh::{
    RefreshClock,
    apply_snapshot,
    refresh_from_pty_events,
    refresh_from_resize,
    refresh_from_scroll,
};

/// What:
///      `mod slint_generated { ... }` creates a private namespace around Rust emitted by Slint.
///  The lint attribute applies only inside that namespace,
///  while package-owned Rust remains under the manifest's denied `implicit_return` and shadow lints.
/// Why:
///       Slint 1.17 emits tail-expression returns and rebinds generated helpers (`self_rc`,
///  `_self`,
///  `the_struct`,
///  ...) over each other.
///  Its generated header already exempts several Clippy groups but not these restriction lints,
///  so this boundary carries the exemption until Slint includes them itself.
/// Gotcha:
///    The direct attribute on `slint::include_modules!()` is ignored by rustc;
///  a module boundary is required for the lint level to apply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace SlintGenerated {
///   export * from './app.slint.generated';
/// }
/// ```
#[allow(
    clippy::implicit_return,
    clippy::shadow_reuse,
    clippy::shadow_same,
    clippy::shadow_unrelated
)]
mod slint_generated {
    // What:     `slint::include_modules!()` includes build-time generated Rust.
    // Why:      `AppWindow` and `TerminalCell` come from the Slint markup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // export * from './app.slint.generated';
    // ```
    slint::include_modules!();
}

/// Imports every public Slint binding from the generated-only lint boundary.
use slint_generated::*;

/// What:
///      `use anyhow::Result;` imports `anyhow`'s one-parameter application error result alias.
///  Sibling typed results name their exact error type,
///  for example `Result<T, slint::PlatformError>`.
/// Why:
///       The binary and callbacks propagate several unrelated error types through one user-facing error channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Result<T> = T; // thrown Error objects carry failure details
/// ```
use anyhow::Result;

/// What:
///      `use std::cell::RefCell;` imports a runtime-borrow-checked mutable cell.
///  Sibling `Cell` handles `Copy` values only;
///  `Mutex` is for cross-thread mutation.
/// Why:
///       Slint callbacks share one terminal engine behind this cell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const engineRef = { current: engine };
/// ```
use std::cell::RefCell;

/// What:
///      `use std::rc::Rc;` imports single-thread reference counting.
///  Sibling `Arc` is atomic and thread-safe but unnecessary on the UI thread.
/// Why:
///       Multiple Slint callbacks need to share the same `RefCell` engine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sharedEngine = engine;
/// ```
use std::rc::Rc;

/// What:
///      `use std::sync::mpsc` imports Rust's multi-producer single-consumer channel module.
///  The sibling `sync_channel` variant adds backpressure.
/// Why:
///       The PTY reader thread sends byte events to the Slint UI thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { sender, receiver } = channel();
/// ```
use std::sync::mpsc;

/// What:
///      `use std::time::Duration;` imports a time-span type.
///  Sibling integer milliseconds would be less explicit at timer call sites.
/// Why:
///       The Slint timer needs a typed polling interval.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const duration = Duration.fromMillis(16);
/// ```
use std::time::Duration;

/// What:
///      `use i_slint_backend_winit::Backend;` imports Slint's winit backend builder type.
/// Why:
///       The app installs a window-attributes hook for the Wayland app id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Backend } from "slint-winit";
/// ```
use i_slint_backend_winit::Backend;

/// What:
///      `use slint::{Color, ComponentHandle, SharedString, VecModel};` imports Slint runtime helpers.
///  `Color` maps to `.slint color`;
///  `VecModel` backs array properties.
/// Why:
///       Rust converts engine snapshots into Slint properties.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Color, VecModel } from "slint";
/// ```
use slint::{
    ComponentHandle,
    SharedString,
    Timer,
    TimerMode,
};

/// What:
///      `use terminal_app::{...};` imports this package's library modules.
///           Cargo package `terminal` exposes the lib crate as `terminal_app`.
/// Why:
///       The binary stays thin and delegates VT/render logic to the library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { encodeTerminalKey, TerminalEngine, PtySession, ViewportGeometry } from "terminal-app";
/// ```
use terminal_app::{
    engine::{
        TerminalEngine,
        ViewportGeometry,
    },
    input::encode_terminal_key,
    launcher,
    pty::PtySession,
};

/// What:
///      `const MAX_SCROLLBACK_ROWS: usize = 10_000;` declares a row-count constant.
///  `usize` is chosen over `u32` because Ghostty returns `usize`.
/// Why:
///       Demo content can keep history while avoiding unbounded scrollback.
const MAX_SCROLLBACK_ROWS: usize = 10_000;

/// What:
///      `const OUTPUT_POLL_INTERVAL_MS: u64 = 16;` declares the PTY output polling interval.
///  `u64` is what `Duration::from_millis` expects.
/// Why:
///       Around 60Hz keeps prompt/output latency low without busy waiting.
const OUTPUT_POLL_INTERVAL_MS: u64 = 16;

/// What:
///      `fn install_backend() -> Result<()>` builds and installs the explicit Slint platform backend,
///  returning `anyhow::Error` on failure.
/// Why:
///       The Wayland app id must be stamped before the window is created.
fn install_backend() -> Result<()> {
    // What:     `if std::env::var_os("SLINT_MCP_PORT").is_some() { return Ok(()); }`
    //           bail out WITHOUT installing an explicit platform.
    // Why:      Slint 1.17's embedded MCP server (the `slint/mcp` feature activated by
    //           SLINT_MCP_PORT, used by the `mcp` mise task for agent-driven UI
    //           testing) only starts when Slint creates the backend itself through its
    //           selector. Calling `set_platform` here would bypass that and leave the
    //           server unbound (and ignore SLINT_BACKEND=headless). Skipping lets Slint
    //           pick the backend, honoring SLINT_BACKEND; only the app-id hook is
    //           dropped, and only for that test-only run. Production runs (port unset)
    //           are unaffected.
    if std::env::var_os("SLINT_MCP_PORT").is_some() {
        return Ok(());
    }
    // What:     `let mut builder = Backend::builder().with_window_attributes_hook(...)`
    //           creates a mutable backend builder with the app-id hook installed.
    // Why:      The hook runs at native window creation time.
    let mut builder = Backend::builder().with_window_attributes_hook(launcher::set_window_app_id);
    // What:     `std::env::var("SLINT_BACKEND")` reads an environment variable and
    //           returns `Result<String, VarError>`. The `match` turns a missing or
    //           non-Unicode value into `false`.
    // Why:      Preserve the sibling app's software-renderer escape hatch.
    let force_software = match std::env::var("SLINT_BACKEND") {
        Ok(value) => value.contains("software"),
        Err(_) => false,
    };
    // What:     `if force_software { ... }` conditionally changes the builder.
    // Why:      Headless or no-GPU sessions can force Slint's software renderer;
    //           winit expects the renderer token `software`, not Cargo's
    //           `renderer-software` feature name.
    if force_software {
        builder = builder.with_renderer_name("software");
    }
    // What:     `let backend = builder.build()?` finishes backend construction and
    //           propagates platform errors with `?`.
    // Why:      Backend creation can fail without a display server.
    let backend = builder.build()?;
    // What:     `slint::platform::set_platform(Box::new(backend)).expect(...)`
    //           boxes the backend trait object and installs it globally.
    // Why:      The next `AppWindow::new()` must use this backend and hook.
    slint::platform::set_platform(Box::new(backend))
        .expect("no Slint platform should already be set");
    // What:     `Ok(())` returns success from a unit-returning `Result`.
    // Why:      The platform is installed.
    return Ok(());
}

/// What:
///      `fn write_terminal_key(...) -> Result<()>` converts one Slint key
///           callback into PTY bytes through the `anyhow` error channel.
/// Why:
///       Keyboard input should reach the spawned shell.
fn write_terminal_key(
    pty: &Rc<RefCell<PtySession>>,
    key_text: SharedString,
    control: bool,
    alt: bool,
    shift: bool,
) -> Result<()> {
    // What:     `encode_terminal_key(...)` returns bytes or `None` for ignored keys.
    // Why:      Modifier-only and unknown non-printable events should not hit the shell.
    if let Some(bytes) = encode_terminal_key(key_text.as_str(), control, alt, shift) {
        // What:     `pty.borrow_mut().write_bytes(bytes.as_slice())?` mutably borrows the
        //           PTY writer and writes the encoded bytes.
        // Why:      The shell receives keyboard input through the PTY master.
        pty.borrow_mut().write_bytes(bytes.as_slice())?;
    }
    // What:     `Ok(())` returns success.
    // Why:      The key was either written or intentionally ignored.
    return Ok(());
}

/// What:
///      `fn log_callback_error(context: &str, error: anyhow::Error)` logs fallible callback work to stderr.
/// Why:
///       Slint callbacks cannot return errors to the event loop.
fn log_callback_error(
    context: &str,
    error: anyhow::Error,
) {
    // What:     `tracing::error!(...)` emits a structured error event to the subscriber.
    // Why:      Prototype failures should be visible when launched from a terminal.
    tracing::error!(context, error = %error, "callback error");
}

/// What:
///      `fn main() -> Result<()>` is the binary entry point using `anyhow`.
///           Returning `Result` lets failures become process errors.
/// Why:
///       No manual `process.exit` style path is needed.
fn main() -> Result<()> {
    // Install the stderr tracing subscriber (RUST_LOG, default info) before backend setup.
    let log_filter = match tracing_subscriber::EnvFilter::try_from_default_env() {
        Ok(filter) => filter,
        Err(_) => tracing_subscriber::EnvFilter::new("info"),
    };
    tracing_subscriber::fmt()
        .with_env_filter(log_filter)
        .with_writer(std::io::stderr)
        .init();
    install_backend()?;
    let app = AppWindow::new()?;
    // What:     `app.get_effective_cell_width()` reads the cell width measured by
    //           Slint from the current system monospace font.
    // Why:      The initial Ghostty geometry must match the UI's actual cell placement.
    let initial_cell_width_px = app.get_effective_cell_width();
    // What:     `app.get_effective_cell_height()` reads the Slint cell height.
    // Why:      Initial resize and scrolling should use one shared metric source.
    let initial_cell_height_px = app.get_effective_cell_height();
    let initial_geometry = ViewportGeometry {
        cols: 80,
        rows: 24,
        cell_width_px: initial_cell_width_px,
        cell_height_px: initial_cell_height_px,
    };
    let mut engine = TerminalEngine::new(initial_geometry, MAX_SCROLLBACK_ROWS)?;
    let (pty_sender, pty_receiver) = mpsc::channel();
    let pty = PtySession::spawn_shell(initial_geometry, pty_sender)?;
    // What:     `stderr_filter::install_ghostty_stderr_filter()?` redirects process
    //           stderr through a line filter after the child shell is already spawned.
    // Why:      Ghostty's debug-only `unimplemented OSC callback` lines should vanish,
    //           while the child shell should not inherit the filter's backup fd.
    stderr_filter::install_ghostty_stderr_filter()?;
    let initial_mapping = engine.set_pixel_scroll(0.0)?;
    let initial_snapshot = engine.snapshot(initial_mapping)?;
    apply_snapshot(&app, initial_snapshot);
    app.set_scroll_y(0.0);
    // The shared cells get their own names so the wrapped values keep the plain
    // names up to the move and the per-callback clones below never shadow them.
    let shared_engine = Rc::new(RefCell::new(engine));
    let shared_pty = Rc::new(RefCell::new(pty));
    // What:     `let refresh_clock = Rc::new(RefreshClock::new());` shares one rendered-offset record,
    //           used across scroll, resize, and PTY callbacks.
    // Why:      a programmatic scroll update from a PTY tick is already rendered,
    //           so the clock stops a second rebuild.
    let refresh_clock = Rc::new(RefreshClock::new());
    refresh_clock.record(0.0);

    // Each callback below is a `move` closure passed directly to its setter, because Slint keeps the callback
    // (`'static`) and the closure owns the state it needs: the clones are named first so the shared cells stay here.
    let weak_for_scroll = app.as_weak();
    let scroll_engine = Rc::clone(&shared_engine);
    let scroll_clock = Rc::clone(&refresh_clock);
    app.on_scroll_changed(move |pixel_scroll| {
        if let Some(window) = weak_for_scroll.upgrade()
            && let Err(error) = refresh_from_scroll(
                &window,
                &scroll_engine,
                pixel_scroll,
                &scroll_clock,
            )
        {
            log_callback_error("scroll refresh failed", error);
        }
    });

    let weak_for_resize = app.as_weak();
    let resize_engine = Rc::clone(&shared_engine);
    let resize_pty = Rc::clone(&shared_pty);
    let resize_clock = Rc::clone(&refresh_clock);
    app.on_viewport_resized(move |width_px, height_px, cell_width_px, cell_height_px| {
        if let Some(window) = weak_for_resize.upgrade()
            && let Err(error) = refresh_from_resize(
                &window,
                &resize_engine,
                &resize_pty,
                width_px,
                height_px,
                cell_width_px,
                cell_height_px,
                &resize_clock,
            )
        {
            log_callback_error("resize refresh failed", error);
        }
    });

    let key_pty = Rc::clone(&shared_pty);
    app.on_terminal_key(move |key_text, control, alt, shift| {
        if let Err(error) = write_terminal_key(&key_pty, key_text, control, alt, shift) {
            log_callback_error("terminal input write failed", error);
        }
    });

    let output_timer = Timer::default();
    let weak_for_output = app.as_weak();
    let output_engine = Rc::clone(&shared_engine);
    let output_clock = Rc::clone(&refresh_clock);
    output_timer.start(
        TimerMode::Repeated,
        Duration::from_millis(OUTPUT_POLL_INTERVAL_MS),
        move || {
            if let Some(window) = weak_for_output.upgrade()
                && let Err(error) = refresh_from_pty_events(
                    &window,
                    &output_engine,
                    &pty_receiver,
                    &output_clock,
                )
            {
                log_callback_error("PTY output refresh failed", error);
            }
        },
    );

    app.run()?;
    output_timer.stop();
    return Ok(());
}

/// What:
///      `#[cfg(test)] #[path = "main_tests.rs"] mod tests;` declares the test-only sibling module for this binary.
/// Why:
///       The Slint wiring test lives beside `main.rs` and compiles only under tests.
#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
