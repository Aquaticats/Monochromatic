//! Desktop-shell integration:
//!  the Wayland app id and the KDE taskbar progress.
//!
//! Two small concerns share one identifier (`APP_ID`),
//!  so they live together:
//!
//! - `set_window_app_id` is a winit window-attributes hook that stamps the Wayland app id onto the window at creation.
//!    KDE matches a running window to a `.desktop` file by that id,
//!    which is how the progress badge finds the window.
//!    app id can only be set at creation (it is an `xdg_toplevel` property),
//!    so this must run via the backend hook,
//!    not after the fact.
//! - `Launcher` emits the `com.canonical.Unity.LauncherEntry` `Update` signal on the session bus,
//!    the de-facto Linux protocol for taskbar progress (KDE Plasma supports it natively;
//!    GNOME needs Dash-to-Dock).
//!    The `appUri` names the same `.desktop` file,
//!    and the body carries `progress` (0..1) and `progress-visible`.
//!
//! Everything is best-effort:
//!  with no session bus (or a shell that ignores the
//! protocol) the signal is dropped and playback is unaffected;
//!  a missing session bus is logged at debug so the disabled badge has a trail.

/// What:
/// `pub mod taskbar_state;` the pure state machine that decides what the taskbar bar shows.
/// Why:
/// the decision (one meaning at a time,
/// whole percents,
/// a rate limit,
/// a clean reset on a track change) is separate from the D-Bus emit below,
/// so it can be tested without a bus or a window.
pub mod taskbar_state;

/// What:
///      `use std::collections::HashMap;`.
///  The owned hash-map type.
///  Sibling:
///           `BTreeMap` (sorted by key).
///  Used for the signal's `a{sv}` property dict.
/// Why:
///       zvariant serializes `HashMap<&str, Variant>` as the D-Bus `a{sv}` the
///           LauncherEntry `Update` body needs (key order does not matter,
///  so a hash map,
///  not the sorted `BTreeMap`).
/// What:
///      `#[cfg(target_os = "linux")]` is a conditional-compilation attribute:
///  the line right below it is compiled into the program ONLY on Linux builds and
///           skipped on every other target (macOS here).
/// Why:
///       The D-Bus signal that uses this map is Linux-only,
///  and `zbus` is not even a dependency on macOS,
///  so its whole import chain must be gated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no equivalent: this import is physically absent from non-Linux builds
/// ```
#[cfg(target_os = "linux")]
use std::collections::HashMap;

/// What:
///      `use i_slint_backend_winit::winit::platform::wayland::WindowAttributesExtWayland;`.
///           The extension trait adding `with_name` to `WindowAttributes`.
///  Pulled from Slint's RE-EXPORTED winit (`i_slint_backend_winit::winit`),
///  not a separate `winit` crate,
///  so the type matches the hook's parameter.
/// Why:
///       `with_name(general, instance)` sets the Wayland app id (`general`);
///  the same field also becomes the X11 `WM_CLASS`,
///  so one call covers both.
/// What:
///      `#[cfg(target_os = "linux")]`:
///  compile this Wayland-only import on Linux builds only (see the first gated import for the full explanation of the
///           attribute).
/// Why:
///       `with_name` (Wayland app id) exists only on the Linux winit backend;
///  on macOS the trait is absent,
///  so the import would not resolve.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no equivalent: a Wayland-only mixin, absent on macOS
/// ```
#[cfg(target_os = "linux")]
use i_slint_backend_winit::winit::platform::wayland::WindowAttributesExtWayland;

/// What:
///      `use i_slint_backend_winit::winit::window::WindowAttributes;`.
///  The winit window-creation settings struct the hook receives and returns.
/// Why:
///       `set_window_app_id`'s signature names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WindowAttributes } from "winit";
/// ```
use i_slint_backend_winit::winit::window::WindowAttributes;

/// What:
///      `use zbus::Connection;`.
///  The D-Bus connection.
///  It is `Clone` (it shares one underlying socket),
///  `Send`,
///  `Sync`.
/// Why:
///       The UI thread emits the signal inline through `crate::dbus_step_bound::step`,
///  which drives the async API with `zbus::block_on` and bounds the wait,
///  so no async runtime of the player's own enters the property edge.
///  `Clone` lets each update tick carry its own handle into the event-loop closure.
/// What:
///      `#[cfg(target_os = "linux")]`:
///  Linux-only import (see the first gated import for the attribute's full explanation).
/// Why:
///       `zbus` is a Linux-only dependency (gated in Cargo.toml);
///  macOS has no D-Bus session bus,
///  so the connection type does not exist there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Connection } from "dbus"; // Linux only
/// ```
#[cfg(target_os = "linux")]
use zbus::Connection;

/// What:
///      `use zbus::Variant;`.
///  The D-Bus dynamic-value enum (`v`):
///           `Variant::F64(f64)`,
///  `Variant::Bool(bool)`,
///  and so on.
///  `zvariant` is merged into `zbus` by zbus 6,
/// which also renamed `Value` to `Variant`.
/// Why:
///       The `a{sv}` dict's values are variants;
///  `Variant` is each entry's value.
/// What:
///      `#[cfg(target_os = "linux")]`:
///  Linux-only import (see the first gated import for the attribute's full explanation).
/// Why:
///       `zbus`/`zvariant` are Linux-only here,
///  so this dynamic-value type is absent on macOS.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Variant = number | boolean | string; // Linux only
/// ```
#[cfg(target_os = "linux")]
use zbus::Variant;

/// What:
///      `use crate::identity::app_id;` imports the Wayland app id (the `.desktop`
///           basename `<APP_ID>.desktop` and the X11 `WM_CLASS` are the same string) from the shared identity module,
///  instead of defining a local constant here.
///  `crate::` roots the path at this crate.
/// Why:
///       KDE links the window to the launcher entry only when the id stamped on the
///           window matches the `.desktop` file;
///  sourcing it from one place keeps the window,
///  the desktop file,
///  and the launcher URI equal.
/// What:
///      `#[cfg(target_os = "linux")]`:
///  import this on Linux only.
/// Why:
///       Its only readers (the Wayland `with_name` hook and the launcher URI) are Linux-only,
///  so importing it on macOS would be an unused import and trip the dead-code/unused-import warning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appId } from "./identity"; // Linux only
/// ```
#[cfg(target_os = "linux")]
use crate::identity::app_id;

/// What:
///      `const SIGNAL_PATH: &str = "/org/monochromatic/MusicPlayer";`.
///  The object path the `Update` signal is emitted from.
///  `&str` is a borrowed slice
///           (sibling:
///  owned `String`) baked into the binary.
/// Why:
///       KDE matches the signal by interface + member,
///  not path,
///  so any valid object path works;
///  this one names the app.
/// What:
///      `#[cfg(target_os = "linux")]`:
///  Linux-only constant (used only by the Linux `set_progress` D-Bus emit below).
/// Why:
///       Avoid an unused-constant warning on macOS where no signal is emitted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIGNAL_PATH = "/org/monochromatic/MusicPlayer"; // Linux only
/// ```
#[cfg(target_os = "linux")]
const SIGNAL_PATH: &str = "/org/monochromatic/MusicPlayer";

/// What:
///      `const LAUNCHER_INTERFACE: &str = "com.canonical.Unity.LauncherEntry";`.
///           The D-Bus interface the taskbar-progress signal lives on.
/// Why:
///       The well-known LauncherEntry interface KDE (and Unity-style docks) listen on.
/// What:
///      `#[cfg(target_os = "linux")]`:
///  Linux-only constant (see SIGNAL_PATH).
/// Why:
///       Avoid an unused-constant warning on macOS.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LAUNCHER_INTERFACE = "com.canonical.Unity.LauncherEntry"; // Linux only
/// ```
#[cfg(target_os = "linux")]
const LAUNCHER_INTERFACE: &str = "com.canonical.Unity.LauncherEntry";

/// What:
///      `const UPDATE_MEMBER: &str = "Update";`.
///  The signal name.
/// Why:
///       LauncherEntry carries progress/count/urgency via one `Update` signal.
/// What:
///      `#[cfg(target_os = "linux")]`:
///  Linux-only constant (see SIGNAL_PATH).
/// Why:
///       Avoid an unused-constant warning on macOS.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UPDATE_MEMBER = "Update"; // Linux only
/// ```
#[cfg(target_os = "linux")]
const UPDATE_MEMBER: &str = "Update";

/// What:
///      `pub fn set_window_app_id(attributes: WindowAttributes) -> WindowAttributes`.
///           A winit window-attributes hook:
///  stamp the app id onto the window being created and return the adjusted attributes (taken and returned BY VALUE).
/// Why:
///       Passed to `Backend::builder().with_window_attributes_hook(...)`.
///  KDE needs the app id at creation to associate the window with the launcher entry;
///           nothing can set it afterward.
/// What:
///      `#[cfg(target_os = "linux")]`:
///  this is the LINUX version of the hook,
///           compiled only on Linux.
///  The non-Linux pass-through version follows.
/// Why:
///       `with_name` (the Wayland app id) exists only on the Linux winit backend;
///           the macOS build gets the stub below instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setWindowAppId(attributes: WindowAttributes): WindowAttributes {
///   return attributes.withName(appId(), appId()); // Linux build
/// }
/// ```
#[cfg(target_os = "linux")]
pub fn set_window_app_id(attributes: WindowAttributes) -> WindowAttributes {
    // What:     `attributes.with_name(app_id(), app_id())`. Set the name pair (Wayland app
    //           id = first arg; the same field feeds the X11 `WM_CLASS`). Tail
    //           expression -> return value.
    // Why:      One call sets the id under whichever display server is in use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return attributes.withName(appId(), appId());
    // ```
    return attributes.with_name(app_id(), app_id());
}

/// What:
///      `pub fn set_window_app_id(attributes: WindowAttributes) -> WindowAttributes`
///           guarded by `#[cfg(not(target_os = "linux"))]`:
///  the NON-Linux version of the hook (macOS here),
///  compiled on every target except Linux.
///  It returns the window attributes unchanged.
/// Why:
///       The Wayland app id is a Linux display-server concept with no macOS analogue,
///  so the hook is a pass-through;
///  the caller in main.rs registers it identically on both platforms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setWindowAppId(attributes: WindowAttributes): WindowAttributes {
///   return attributes; // non-Linux: no-op
/// }
/// ```
#[cfg(not(target_os = "linux"))]
pub fn set_window_app_id(attributes: WindowAttributes) -> WindowAttributes {
    // What:     `return attributes;` returns the input untouched.
    // Why:      Nothing to stamp on a non-Wayland platform.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return attributes;
    // ```
    return attributes;
}

/// What:
///      `#[derive(Clone)] pub struct Launcher { ... }`.
///  A cheap-to-clone handle
///           that emits taskbar-progress signals.
///  `Clone` shares the one underlying socket;
///  `Send`/`Sync` come for free from the fields.
/// Why:
///       The engine's update callback clones one per tick into the event-loop closure,
///  mirroring how the window weak handle is cloned.
/// What:
///      `#[cfg(target_os = "linux")]`:
///  this is the LINUX `Launcher`,
///  the real D-Bus emitter,
///  compiled only on Linux.
///  The macOS stub struct follows the impl block below.
/// Why:
///       Its `connection` field is a `zbus` type that does not exist on macOS.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Launcher { connection: Connection | null; appUri: string } // Linux build
/// ```
#[cfg(target_os = "linux")]
#[derive(Clone)]
pub struct Launcher {
    /// What:
    ///      `connection: Option<Connection>`.
    ///  The session-bus connection,
    ///  or `None`
    ///           when no bus is reachable (`Option<T>` is Rust's no-`null` "maybe").
    /// Why:
    ///       Best-effort:
    ///  a missing bus disables progress instead of failing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// connection: Connection | null;
    /// ```
    connection: Option<Connection>,
    /// What:
    ///      `app_uri: String`.
    ///  The `application://<APP_ID>.desktop` URI naming
    ///           which launcher entry the progress applies to.
    ///  `String` is owned
    ///           (sibling `&str`) since it is built at runtime via `format!`.
    /// Why:
    ///       The first argument of every `Update` signal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// appUri: string;
    /// ```
    app_uri: String,
}

/// What:
///      `impl Launcher { ... }`.
///  Construction and the one emit method.
/// Why:
///       Bundle the connection with the URI it always sends.
/// What:
///      `#[cfg(target_os = "linux")]`:
///  the LINUX impl,
///  matching the Linux struct above;
///  compiled only on Linux.
/// Why:
///       Its body calls `zbus`,
///  which is Linux-only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Launcher { /* methods */ } // Linux build
/// ```
#[cfg(target_os = "linux")]
impl Launcher {
    /// What:
    ///      `pub fn new() -> Launcher`.
    ///  Connect to the session bus (best-effort) and precompute the launcher URI.
    /// Why:
    ///       One connection reused for the app's lifetime.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static connect(): Launcher { ... }
    /// ```
    pub fn new() -> Launcher {
        // What:     `let connection = match crate::dbus_step_bound::connect(...) { ... }`.
        //           Open the session bus. `connect` returns a `Result`: `Ok` holds the
        //           connection, `Err` holds the reason it could not be opened.
        // Why:      A headless or bus-less environment must not crash the player, and a
        //           person whose taskbar badge never appears needs a line saying why.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let connection: Connection | null;
        // try { connection = connectSessionBus(); }
        // catch (error) { console.debug("no session bus, so no KDE taskbar progress", { error }); connection = null; }
        // ```
        let connection: Option<Connection> = match crate::dbus_step_bound::connect(
            zbus::connection::Builder::session(),
            crate::dbus_step_bound::DBUS_STEP_BOUND,
        ) {
            // What:     `Ok(connection)`. The session bus answered.
            // Why:      Emit taskbar progress over this connection.
            Ok(connection) => Some(connection),
            // What:     `Err(error)`. The session bus could not be opened.
            // Why:      Log it at debug as the sibling portal probe does, and disable
            //           the launcher rather than fail the start.
            Err(error) => {
                tracing::debug!(%error, "no session bus, so no KDE taskbar progress");
                None
            }
        };
        // What:     `Launcher { connection, app_uri: format!("application://{}.desktop", app_id()) }`.
        //           Build the handle (field shorthand for `connection`); `format!`
        //           builds the URI string. Tail expression -> return value.
        // Why:      The URI never changes, so format it once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { connection, appUri: `application://${appId()}.desktop` };
        // ```
        return Launcher {
            connection,
            app_uri: format!("application://{}.desktop", app_id()),
        };
    }

    /// What:
    ///      `pub fn set_progress(&self, fraction: f64, visible: bool)`.
    ///  Emit one `Update` carrying the progress fraction and whether the bar is shown.
    ///           `&self` is a read-only borrow.
    ///  A no-op when there is no connection.
    /// Why:
    ///       Called whenever position/play-state changes;
    ///  KDE moves the bar.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setProgress(fraction: number, visible: boolean): void { ... }
    /// ```
    pub fn set_progress(
        &self,
        fraction: f64,
        visible: bool,
    ) {
        // What:     `if let Some(connection) = self.connection.as_ref() { ... }`.
        //           `.as_ref()` borrows the inner connection without moving it out of
        //           `self`; the `if let Some(...)` runs the body only when present.
        // Why:      Best-effort emission; skip entirely when there is no bus.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.connection) return;
        // ```
        if let Some(connection) = self.connection.as_ref() {
            // What:     `let clamped = fraction.clamp(0.0, 1.0);`. `f64::clamp` bounds
            //           the fraction to 0..=1 (a stray duration/position could
            //           overshoot).
            // Why:      The protocol expects a 0..1 progress value.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const clamped = Math.min(1, Math.max(0, fraction));
            // ```
            let clamped = fraction.clamp(0.0, 1.0);
            // What:     `let properties: HashMap<&str, Variant> = HashMap::from([...]);`.
            //           `HashMap::from([...])` builds the map from key/value pairs; the
            //           values are `Variant` variants (`Variant::F64`, `Variant::Bool`). This
            //           is the `a{sv}` body: `progress` (double) and `progress-visible`
            //           (bool).
            // Why:      These two keys drive the taskbar bar; others (count, urgent) are
            //           unused here.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const properties = { progress: clamped, "progress-visible": visible };
            // ```
            let properties: HashMap<&str, Variant> = HashMap::from([
                ("progress", Variant::F64(clamped)),
                ("progress-visible", Variant::Bool(visible)),
            ]);
            // What:     `let emitted = connection.emit_signal(None::<&str>, SIGNAL_PATH, LAUNCHER_INTERFACE, UPDATE_MEMBER, &(self.app_uri.as_str(), properties));`.
            //           Broadcast the signal and keep the returned `Result`. `None::<&str>` is the destination (a
            //           turbofish-typed `None` so the generic resolves); the body is the
            //           borrowed tuple `&(appUri, properties)` -> `(sa{sv})`.
            // Why:      The caller now sends only when the whole percent or the visibility changes, so logging
            //           each send is cheap and shows exactly what the taskbar was told.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const emitted = tryEmit(this.connection, SIGNAL_PATH, LAUNCHER_INTERFACE, "Update", [this.appUri, properties]);
            // ```
            let emitted = crate::dbus_step_bound::step(connection.emit_signal(
                None::<&str>,
                SIGNAL_PATH,
                LAUNCHER_INTERFACE,
                UPDATE_MEMBER,
                &(self.app_uri.as_str(), properties),
            ));
            // What:     `if let Err(error) = emitted { ... } else { ... }`. Log the failure, or the value sent.
            // Why:      A failed emit (bus dropped) must not interrupt playback, but it should leave a trace.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (emitted.error) log.warn(emitted.error); else log.debug(clamped, visible);
            // ```
            if let Err(error) = emitted {
                tracing::warn!(%error, progress = clamped, visible, "launcher entry update failed");
            } else {
                tracing::debug!(progress = clamped, visible, "launcher entry update sent");
            }
        }
    }
}

/// What:
///      `#[cfg(not(target_os = "linux"))] #[derive(Clone)] pub struct Launcher;`.
///           The NON-Linux `Launcher`:
///  a UNIT STRUCT (no fields,
///  note the trailing `;`),
///           compiled on every target except Linux.
///  `Clone` so the engine's per-tick clone compiles.
/// Why:
///       macOS has no D-Bus LauncherEntry protocol,
///  so there is nothing to hold;
///  the type exists only to keep callers (main.rs,
///  ui_progress.rs) identical across platforms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Launcher {} // non-Linux placeholder
/// ```
#[cfg(not(target_os = "linux"))]
#[derive(Clone)]
pub struct Launcher;

/// What:
///      `#[cfg(not(target_os = "linux"))] impl Launcher { ... }`.
///  The no-op construction + emit methods matching the Linux API.
/// Why:
///       `Launcher::new()` and `set_progress(..)` are called unconditionally;
///  the stubs make those compile and do nothing on macOS.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Launcher { /* no-op methods */ } // non-Linux
/// ```
#[cfg(not(target_os = "linux"))]
impl Launcher {
    /// What:
    ///      `pub fn new() -> Launcher`.
    ///  Build the empty placeholder.
    /// Why:
    ///       Mirror the Linux constructor's signature.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static connect(): Launcher { return new Launcher(); }
    /// ```
    pub fn new() -> Launcher {
        // What:     `return Launcher;` constructs the unit struct (no fields) and returns it.
        // Why:      Nothing to initialise off Linux.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Launcher();
        // ```
        return Launcher;
    }

    /// What:
    ///      `pub fn set_progress(&self, _fraction: f64, _visible: bool)`.
    ///  A no-op.
    ///           The leading `_` on each parameter name tells the compiler the argument
    ///           is intentionally unused (no "unused variable" warning).
    ///  Empty body `{}`.
    /// Why:
    ///       No taskbar-progress protocol on macOS;
    ///  accept the call and do nothing so ui_progress.rs stays platform-agnostic.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setProgress(_fraction: number, _visible: boolean): void {}
    /// ```
    pub fn set_progress(
        &self,
        _fraction: f64,
        _visible: bool,
    ) {
    }
}

/// What:
///      `impl Default for Launcher { ... }`.
///  Delegates to `new()`.
/// Why:
///       Clippy's `new_without_default`:
///  a public argument-less `new` should have a matching `Default`.
///  On Linux this is the best-effort session-bus connect;
///           off Linux it builds the unit placeholder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no equivalent: Default is a Rust trait with no TS analogue
/// ```
impl Default for Launcher {
    /// What:
    ///      `fn default() -> Self { Self::new() }`.
    ///  Build via `new`.
    ///  `Self` is `Launcher`.
    ///  Tail expression -> return value.
    /// Why:
    ///       One construction path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static default() { return Launcher.connect(); }
    /// ```
    fn default() -> Self {
        return Self::new();
    }
}

/// Unit tests of the launcher,
/// in the sidecar file `launcher_tests.rs`.
#[cfg(test)]
#[path = "launcher_tests.rs"]
mod tests;
