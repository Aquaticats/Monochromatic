//! Which render backend a session uses:
//!  the nested winit window (default) or the surfaceless headless backend (opt-in).
//!
//! The choice is a pure function of the `--headless` flag so a test can pin it down without a display.
//! The parent display environment only explains the choice (a log line) and the failure message;
//! it never changes which backend is chosen.
//! The nested window stays the default everywhere,
//!  including scripts and machines with no display,
//!  because a person can restore that window and inspect what the hosted app is doing.

/// Environment values are raw OS strings,
/// not necessarily UTF-8.
use std::ffi::OsStr;

/// Record the selected backend in the log.
use tracing::info;

/// Which backend renders and paces the nested screen.
///
/// What:
///      `pub enum BackendKind { NestedWinit, Headless }`.
///  A plain two-variant tag,
/// `Copy` so it passes by value.
/// Why:
///       `run` matches on it once to build the winit window or the surfaceless renderer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BackendKind = 'nested-winit' | 'headless';
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackendKind {
    /// A winit window inside the parent Wayland session,
    /// minimized on launch.
    NestedWinit,
    /// Surfaceless EGL on the DRM render node;
    /// no window,
    /// no parent display.
    Headless,
}

/// Which parent Wayland display variables the process was started with.
///
/// What:
///      `pub struct ParentEnvironment { ... }`.
///  Two booleans,
/// true only for a variable that is set and not empty.
/// Why:
///       Selection and the failure message take it as input,
///  so tests cover "parent present" and "parent absent" without touching the real environment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ParentEnvironment {
    /// `WAYLAND_DISPLAY` names a parent Wayland socket.
    pub wayland_display: bool,
    /// `WAYLAND_SOCKET` hands over an already connected parent socket.
    pub wayland_socket: bool,
}

/// Whether a parent display variable is set to a non-empty value.
///
/// What:
///      `fn is_present(value: Option<&OsStr>) -> bool`.
///  `true` for `Some` text that is not empty.
/// Why:
///       A set but empty variable names no parent display.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isPresent = (value?: string): boolean => value !== undefined && value !== "";
/// ```
fn is_present(value: Option<&OsStr>) -> bool {
    return matches!(value, Some(text) if !text.is_empty());
}

/// Reading and querying the parent display variables.
impl ParentEnvironment {
    /// Read the two Wayland variables from this process's environment.
    ///
    /// What:
    ///      `pub fn from_process() -> Self`.
    ///  `var_os` returns the raw value without requiring UTF-8.
    /// Why:
    ///       The only place that touches the real environment,
    /// so everything else stays testable.
    pub fn from_process() -> Self {
        return Self::from_values(
            std::env::var_os("WAYLAND_DISPLAY").as_deref(),
            std::env::var_os("WAYLAND_SOCKET").as_deref(),
        );
    }

    /// Build the record from the two raw values.
    ///
    /// What:
    ///      `pub fn from_values(wayland_display: Option<&OsStr>, wayland_socket: Option<&OsStr>) -> Self`.
    ///  An empty value counts as absent,
    /// as it does for libwayland.
    /// Why:
    ///       Lets tests pass literals instead of mutating the process environment.
    pub fn from_values(
        wayland_display: Option<&OsStr>,
        wayland_socket: Option<&OsStr>,
    ) -> Self {
        return Self {
            wayland_display: is_present(wayland_display),
            wayland_socket: is_present(wayland_socket),
        };
    }

    /// Whether any parent Wayland display variable is present.
    ///
    /// What:
    ///      `pub fn any_display(&self) -> bool`.
    /// Why:
    ///       The nested window needs one of them;
    /// a headless session logs when one is left unused.
    pub fn any_display(&self) -> bool {
        return self.wayland_display || self.wayland_socket;
    }
}

/// The selected backend and whether a present parent display is deliberately left unused.
///
/// What:
///      `pub struct BackendChoice { ... }`.
/// Why:
///       `run` logs `ignored_parent_display` so a person who passed `--headless` inside a desktop session
///  sees that no window will appear there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BackendChoice {
    /// The backend to build.
    pub kind: BackendKind,
    /// True when `--headless` was given although a parent display variable is set.
    pub ignored_parent_display: bool,
}

/// Choose the backend:
/// the nested window unless `--headless` was given.
///
/// What:
///      `pub fn select_backend(headless: bool, parent: ParentEnvironment) -> BackendChoice`.
///  Only the flag picks the kind.
/// Why:
///       Headless is opt-in.
///  A missing parent display never selects it silently:
///  the nested window then fails with a message that names the flag,
///  because the nested window is what a person restores to inspect the running app.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kind = headless ? 'headless' : 'nested-winit';
/// ```
///
/// @example
/// ```ts
/// selectBackend(false, { waylandDisplay: false }); // => nested-winit, then a clear failure
/// selectBackend(true, { waylandDisplay: true });   // => headless, parent ignored
/// ```
pub fn select_backend(
    headless: bool,
    parent: ParentEnvironment,
) -> BackendChoice {
    let kind = if headless {
        BackendKind::Headless
    } else {
        BackendKind::NestedWinit
    };
    let choice = BackendChoice {
        kind,
        ignored_parent_display: kind == BackendKind::Headless && parent.any_display(),
    };
    info!(?choice, ?parent, "selected the render backend");
    return choice;
}

/// Text for a nested window start with no Wayland session.
///
/// What:
///      `pub fn missing_wayland_message() -> &'static str`.
///  Returns two plain sentences:
///      the nested window needs a Wayland desktop,
///  and `--headless` renders without one.
/// Why:
///       A start with only `DISPLAY` set is not offered to an X11 server;
///  winit is built with X11,
///      so the program refuses before winit runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const missingWaylandMessage = (): string =>
///   "This session needs a Wayland desktop ... pass --headless ...";
/// ```
pub fn missing_wayland_message() -> &'static str {
    return "This session needs a Wayland desktop to open its window, and there is none: \
            neither WAYLAND_DISPLAY nor WAYLAND_SOCKET is set. \
            Start it from a Wayland desktop, or pass --headless to render without any display.";
}

/// Text for a failed nested window start.
///
/// What:
///      `pub fn nested_failure_message(cause: &str, parent: ParentEnvironment) -> String`.
///  Returns the cause plus the `--headless` option whether or not a parent Wayland display variable is present,
///  explaining the stale-display case when one is.
/// Why:
///       A machine with no Wayland display (CI,
/// SSH) or a stale Wayland display variable otherwise sees only a winit connection error and no way forward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return parent.anyDisplay()
///   ? `${cause}; the parent display could not open, pass --headless`
///   : `${cause}; no parent display ... pass --headless`;
/// ```
pub fn nested_failure_message(
    cause: &str,
    parent: ParentEnvironment,
) -> String {
    if parent.any_display() {
        return format!(
            "winit backend init failed: {cause}. \
             A parent Wayland display variable is set, but the display it names may be stale or unreachable. \
             If so, pass --headless to render without any display, \
             which hosts the app on the GPU through EGL without opening a window \
             (see \"Headless mode\" in the README)"
        );
    }
    return format!(
        "winit backend init failed: {cause}. \
         No parent Wayland display is set (WAYLAND_DISPLAY and WAYLAND_SOCKET are both empty or unset), \
         so the nested window has nothing to open on. \
         Either start the session from a Wayland desktop, \
         or pass --headless to render without any display, \
         which hosts the app on the GPU through EGL without opening a window \
         (see \"Headless mode\" in the README)"
    );
}

/// Verifies the default choice for every parent display combination and the failure message.
#[cfg(test)]
#[path = "backend_select_tests.rs"]
mod tests;
