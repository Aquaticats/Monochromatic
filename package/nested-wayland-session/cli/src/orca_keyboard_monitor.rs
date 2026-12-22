//! `org.freedesktop.a11y.KeyboardMonitor` on the private session bus.
//!
//! Orca 51's `libatspi` device connects to this interface to watch keys,
//!  grab its own shortcuts,
//!  and receive the `KeyEvent` signal.
//! The session serves it only during a `--screen-reader orca` session,
//!  and accepts only the sandboxed Orca it started,
//!  checked by the caller owning `org.gnome.Orca.KeyboardMonitor` and its process tree.
//! Grabbed keys are consumed before the hosted app's seat sees them;
//!  watched keys are reported and still forwarded.

/// Imports the shared owner and lock types.
use std::sync::{
    Arc,
    Mutex,
    PoisonError,
};

/// Imports error context and the result channel.
use anyhow::{
    Context,
    Result,
};

/// Imports the diagnostic log macros.
use tracing::{
    error,
    info,
};

/// Imports the D-Bus connection and proxy types.
use zbus::{
    Connection,
    connection::Builder,
    fdo,
    message::Header,
    names::BusName,
    object_server::SignalEmitter,
};

/// The grab rules and per-caller state in a sibling module.
#[path = "orca_keyboard_monitor_state.rs"]
mod state;

/// Re-exports the allowed sandbox roots and key event record.
pub use state::{
    AllowedOrcaRoots,
    KeyEventData,
};
/// Imports the shared monitor state and its lock helper.
use state::{
    MonitorState,
    lock_monitor_state,
};

/// Imports the bounded D-Bus helpers and the compositor state.
use crate::{
    bus_step_bound::{
        block_on_bounded,
        build_bounded,
    },
    state::Compositor,
};

/// Well-known bus name of the accessibility manager on the private session bus.
///
/// What:
///      `pub const MANAGER_NAME: &str = "org.freedesktop.a11y.Manager"`.
/// Why:
///       `libatspi` builds its `GDBusProxy` against this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MANAGER_NAME = "org.freedesktop.a11y.Manager";
/// ```
pub const MANAGER_NAME: &str = "org.freedesktop.a11y.Manager";

/// Object path of the accessibility manager.
///
/// What:
///      `pub const MANAGER_PATH: &str = "/org/freedesktop/a11y/Manager"`.
/// Why:
///       `libatspi` and the compositor specification both use this path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MANAGER_PATH = "/org/freedesktop/a11y/Manager";
/// ```
pub const MANAGER_PATH: &str = "/org/freedesktop/a11y/Manager";

/// Interface name of the keyboard monitor.
///
/// What:
///      `pub const INTERFACE: &str = "org.freedesktop.a11y.KeyboardMonitor"`.
/// Why:
///       Clients call methods and listen for `KeyEvent` on this interface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INTERFACE = "org.freedesktop.a11y.KeyboardMonitor";
/// ```
pub const INTERFACE: &str = "org.freedesktop.a11y.KeyboardMonitor";

/// Well-known name `libatspi` asks its caller to own.
///
/// What:
///      `pub const ORCA_NAME: &str = "org.gnome.Orca.KeyboardMonitor"`.
/// Why:
///       `libatspi` requests this name with the app ID `org.gnome.Orca`,
///  and the session requires the caller to own it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ORCA_NAME = "org.gnome.Orca.KeyboardMonitor";
/// ```
pub const ORCA_NAME: &str = "org.gnome.Orca.KeyboardMonitor";

/// The D-Bus object serving `org.freedesktop.a11y.KeyboardMonitor`.
///
/// What:
///      `struct KeyboardMonitorInterface { state: Arc<Mutex<MonitorState>>, allowed_roots: Arc<Mutex<AllowedOrcaRoots>> }`.
/// Why:
///       Its methods authorize the caller before changing the grabs the compositor thread reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class KeyboardMonitorInterface { state; allowedRoots; }
/// ```
struct KeyboardMonitorInterface {
    /// Grabs and watch flags by caller.
    state: Arc<Mutex<MonitorState>>,
    /// Processes allowed to call the interface.
    allowed_roots: Arc<Mutex<AllowedOrcaRoots>>,
}

/// Authorizing callers and checking their granted process.
impl KeyboardMonitorInterface {
    /// Refuses a caller that is not the sandboxed Orca of this session.
    ///
    /// What:
    ///      `async fn authorize(&self, header: &Header<'_>, connection: &Connection) -> fdo::Result<String>`.
    ///  Requires the caller to own `org.gnome.Orca.KeyboardMonitor` and its process to belong to
    ///  the session's Orca sandbox,
    ///  returning its unique bus name.
    /// Why:
    ///       Only the Orca this session started may watch or grab keys,
    ///  unlike desktop compositors that trust the well-known name alone.
    async fn authorize(
        &self,
        header: &Header<'_>,
        connection: &Connection,
    ) -> fdo::Result<String> {
        let Some(sender) = header.sender() else {
            return Err(fdo::Error::AccessDenied(
                "the keyboard monitor call carries no sender".to_string(),
            ));
        };
        let sender_name = sender.as_str().to_owned();
        let dbus = match fdo::DBusProxy::new(connection).await {
            Ok(proxy) => proxy,
            Err(error) => {
                return Err(fdo::Error::Failed(format!(
                    "opening the private session bus driver: {error}"
                )));
            }
        };
        let orca_bus_name = match BusName::from_static_str(ORCA_NAME) {
            Ok(name) => name,
            Err(error) => {
                return Err(fdo::Error::Failed(format!(
                    "validating the Orca keyboard monitor bus name: {error}"
                )));
            }
        };
        let owner = match dbus.get_name_owner(orca_bus_name).await {
            Ok(owner) => owner,
            Err(error) => {
                return Err(fdo::Error::AccessDenied(format!(
                    "the caller does not own {ORCA_NAME}: {error}"
                )));
            }
        };
        if owner.as_str() != sender_name {
            return Err(fdo::Error::AccessDenied(format!(
                "caller {sender_name} is not the owner of {ORCA_NAME}"
            )));
        }
        let pid = match dbus
            .get_connection_unix_process_id(BusName::from(sender))
            .await
        {
            Ok(pid) => pid,
            Err(error) => {
                return Err(fdo::Error::Failed(format!(
                    "reading the caller process of {sender_name}: {error}"
                )));
            }
        };
        let allowed = {
            let roots = self
                .allowed_roots
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            roots.allows(pid)
        };
        if !allowed {
            return Err(fdo::Error::AccessDenied(format!(
                "caller {sender_name} (pid {pid}) is not the Orca this session started"
            )));
        }
        return Ok(sender_name);
    }
}

// The zbus::interface expansion below calls Result::unwrap, which the repository clippy.toml bans;
// the allow covers only this block. The reason is in
// doc/troubleshooting/zbus-interface-macro-clippy-disallowed-unwrap.md.
/// The scope holding the `org.freedesktop.a11y.KeyboardMonitor` interface implementation,
/// so the lint allow below covers only the code the `zbus::interface` macro expands.
#[allow(
    clippy::disallowed_methods,
    reason = "zbus::interface expands to writeln!(..).unwrap() in its generated introspection method"
)]
const _: () = {
    /// The methods and signal of `org.freedesktop.a11y.KeyboardMonitor`.
    #[zbus::interface(name = "org.freedesktop.a11y.KeyboardMonitor")]
    impl KeyboardMonitorInterface {
        /// Starts sending every key event to the caller.
        async fn watch_keyboard(
            &self,
            #[zbus(header)] header: Header<'_>,
            #[zbus(connection)] connection: &Connection,
        ) -> fdo::Result<()> {
            let caller = self.authorize(&header, connection).await?;
            let mut state = lock_monitor_state(&self.state);
            let client = state.clients.entry(caller).or_default();
            client.watched = true;
            return Ok(());
        }

        /// Stops sending ungrabbed key events to the caller.
        async fn unwatch_keyboard(
            &self,
            #[zbus(header)] header: Header<'_>,
            #[zbus(connection)] connection: &Connection,
        ) -> fdo::Result<()> {
            let caller = self.authorize(&header, connection).await?;
            let mut state = lock_monitor_state(&self.state);
            let client = state.clients.entry(caller).or_default();
            client.watched = false;
            return Ok(());
        }

        /// Grabs every key for the caller.
        async fn grab_keyboard(
            &self,
            #[zbus(header)] header: Header<'_>,
            #[zbus(connection)] connection: &Connection,
        ) -> fdo::Result<()> {
            let caller = self.authorize(&header, connection).await?;
            let mut state = lock_monitor_state(&self.state);
            let client = state.clients.entry(caller).or_default();
            client.grabbed = true;
            return Ok(());
        }

        /// Releases the caller's full keyboard grab.
        async fn ungrab_keyboard(
            &self,
            #[zbus(header)] header: Header<'_>,
            #[zbus(connection)] connection: &Connection,
        ) -> fdo::Result<()> {
            let caller = self.authorize(&header, connection).await?;
            let mut state = lock_monitor_state(&self.state);
            let client = state.clients.entry(caller).or_default();
            client.grabbed = false;
            return Ok(());
        }

        /// Replaces the caller's grabbed modifier keysyms and keystrokes.
        async fn set_key_grabs(
            &self,
            modifiers: Vec<u32>,
            keystrokes: Vec<(u32, u32)>,
            #[zbus(header)] header: Header<'_>,
            #[zbus(connection)] connection: &Connection,
        ) -> fdo::Result<()> {
            let caller = self.authorize(&header, connection).await?;
            let mut state = lock_monitor_state(&self.state);
            let client = state.clients.entry(caller).or_default();
            client.set_key_grabs(modifiers, keystrokes);
            return Ok(());
        }

        /// Announces one key press or release to the watching caller.
        #[zbus(signal)]
        pub async fn key_event(
            emitter: &SignalEmitter<'_>,
            released: bool,
            state: u32,
            keysym: u32,
            unichar: u32,
            keycode: u16,
        ) -> zbus::Result<()>;
    }
};

/// The running keyboard monitor service of one screen reader session.
///
/// What:
///      `pub struct OrcaKeyboardMonitor { connection: Connection, state: Arc<Mutex<MonitorState>> }`.
/// Why:
///       Keeping the service connection and shared state alive serves requests from the Orca
///  process while the compositor thread filters its injected keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class OrcaKeyboardMonitor { connection; state; handleKey(event): boolean; }
/// ```
pub struct OrcaKeyboardMonitor {
    /// Connection owning `org.freedesktop.a11y.Manager` on the private session bus.
    connection: Connection,
    /// Grabs and watch flags shared with the D-Bus interface implementation.
    state: Arc<Mutex<MonitorState>>,
}

/// Starting the service and processing keys.
impl OrcaKeyboardMonitor {
    /// Registers the keyboard monitor on the private session bus.
    ///
    /// What:
    ///      `pub fn start(session_bus_address: &str, allowed_roots: Arc<Mutex<AllowedOrcaRoots>>) -> Result<Self>`.
    ///  Owns `org.freedesktop.a11y.Manager` before returning,
    ///  so an Orca started afterwards finds the interface.
    /// Why:
    ///       `libatspi` checks for the name owner while Orca starts and falls back to its
    ///  legacy device when the interface is missing.
    ///
    /// # Errors
    ///
    /// Fails when the connection or name registration does not finish within the bus step bound.
    pub fn start(
        session_bus_address: &str,
        allowed_roots: Arc<Mutex<AllowedOrcaRoots>>,
    ) -> Result<Self> {
        let state = Arc::new(Mutex::new(MonitorState::default()));
        let interface = KeyboardMonitorInterface {
            state: Arc::clone(&state),
            allowed_roots,
        };
        // zbus 6 defers a bad name or path to `build()`, so the setters return the builder itself.
        let builder = Builder::address(session_bus_address)
            .name(MANAGER_NAME)
            .serve_at(MANAGER_PATH, interface);
        let connection = build_bounded(
            builder,
            "serving org.freedesktop.a11y.KeyboardMonitor on the private session bus",
        )
        .context("starting the Orca keyboard monitor service")?;
        info!(
            name = MANAGER_NAME,
            path = MANAGER_PATH,
            interface = INTERFACE,
            "started the Orca keyboard monitor service on the private session bus",
        );
        return Ok(Self {
            connection,
            state,
        });
    }

    /// Delivers one key event and answers whether the hosted app must not see it.
    ///
    /// What:
    ///      `pub fn handle_key(&self, event: KeyEventData) -> bool`.
    /// Why:
    ///       The compositor's key filter calls this before forwarding a key to the seat;
    ///  every watching or grabbing caller receives `KeyEvent`,
    ///  and a grabbed key returns `true`.
    pub fn handle_key(
        &self,
        event: KeyEventData,
    ) -> bool {
        let mut deliveries: Vec<(String, KeyEventData)> = Vec::new();
        let mut suppress = false;
        {
            let mut state = lock_monitor_state(&self.state);
            for (caller, client) in &mut state.clients {
                let (report, grabbed) = client.note_key(event);
                if report {
                    deliveries.push((caller.clone(), event));
                }
                suppress = suppress || grabbed;
            }
        }
        for (destination, delivered) in deliveries {
            let body = (
                delivered.released,
                delivered.state,
                delivered.keysym,
                delivered.unichar,
                delivered.keycode,
            );
            let emitted = block_on_bounded(
                "emitting org.freedesktop.a11y.KeyboardMonitor.KeyEvent",
                self.connection.emit_signal(
                    Some(destination.as_str()),
                    MANAGER_PATH,
                    INTERFACE,
                    "KeyEvent",
                    &body,
                ),
            );
            if let Err(error) = emitted {
                error!(
                    %error,
                    caller = %destination,
                    "failed to deliver an Orca KeyEvent to this session's Orca",
                );
            }
        }
        return suppress;
    }
}

/// Filters one key event through the session's Orca keyboard monitor.
///
/// What:
///      `pub fn intercept_key(state: &mut Compositor, event: KeyEventData) -> bool`.
///  Returns `true` when the key was grabbed and must not reach the hosted app.
/// Why:
///       One entry point keeps the key injection path unchanged in sessions without a screen reader.
#[must_use]
pub fn intercept_key(
    state: &mut Compositor,
    event: KeyEventData,
) -> bool {
    let Some(reader) = state.screen_reader.as_mut() else {
        return false;
    };
    return reader.handle_key(event);
}

/// Unit tests for the keyboard monitor service and its grab rules.
#[cfg(test)]
#[path = "orca_keyboard_monitor_tests.rs"]
mod tests;
