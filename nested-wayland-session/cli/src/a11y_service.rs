//! The private accessibility bus a hosted toolkit and a screen reader can share.
//!
//! Toolkits look up the accessibility bus through `org.a11y.Bus.GetAddress` on the session bus,
//!  watch `IsEnabled` on `org.a11y.Status`,
//!  connect to the address,
//!  and register their application root with the real `org.a11y.atspi.Registry` daemon on that bus.
//! The session serves `org.a11y.Bus` and `org.a11y.Status` on its private session bus,
//!  and starts a separate private `dbus-daemon` for accessibility with the system's `at-spi2-registryd` on it.
//! The registry daemon routes no events to a screen reader this session has not started;
//!  it is the real registry so the control command can read the tree through it.

/// Imports `Arc` so the portal-style service and control command can share one bus.
use std::sync::Arc;

/// Imports the owned path type used to pass the helper program to the test seam.
use std::path::Path;

/// Imports shared error context and the result channel.
use anyhow::{
    Context,
    Result,
};

/// Imports the zbus connection and connection builder.
use zbus::{
    Connection,
    connection::Builder,
};

/// Imports structured logging.
use tracing::info;

/// Imports the time-bounded bus connection builder.
use crate::bus_step_bound::build_bounded;

/// Imports the private message-bus daemon.
use crate::private_bus::PrivateBus;

/// Imports the supervised system registry daemon and its finder.
use crate::registry_daemon::{
    RegistryDaemon,
    find_registryd,
};

/// Well-known name of the accessibility bus launcher on the private session bus.
///
/// What:
///      `pub const BUS_NAME: &str = "org.a11y.Bus";`.
/// Why:
///       Toolkits ask this name for the accessibility bus address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUS_NAME = "org.a11y.Bus";
/// ```
pub const BUS_NAME: &str = "org.a11y.Bus";

/// Object path of `org.a11y.Bus` and `org.a11y.Status`.
///
/// What:
///      `const BUS_PATH: &str = "/org/a11y/bus";`.
/// Why:
///       Toolkits read the address and the enabled properties at this path on the session bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUS_PATH = "/org/a11y/bus";
/// ```
const BUS_PATH: &str = "/org/a11y/bus";

/// Well-known name of the real AT-SPI registry on the accessibility bus.
///
/// What:
///      `pub use crate::registry_daemon::REGISTRY_NAME;`.
/// Why:
///       The tree reader asks this name for registered applications and tests verify the
///  retired session stub no longer owns it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const REGISTRY_NAME = "org.a11y.atspi.Registry";
/// ```
pub use crate::registry_daemon::REGISTRY_NAME;

/// Object path of the accessibility registry's desktop root.
///
/// What:
///      `pub const ROOT_PATH: &str = "/org/a11y/atspi/accessible/root";`.
/// Why:
///       Applications register at this path with `Embed`,
///  and the desktop root answers `GetChildren` with their references.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROOT_PATH = "/org/a11y/atspi/accessible/root";
/// ```
pub const ROOT_PATH: &str = "/org/a11y/atspi/accessible/root";

/// `org.a11y.Bus`:
///  tells a toolkit where the private accessibility bus is.
///
/// What:
///      `struct BusLauncher { address: String }`.
/// Why:
///       The address is the separate accessibility bus,
///  not the session bus carrying this service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class BusLauncher { getAddress() { return this.address; } }
/// ```
struct BusLauncher {
    /// Address of the private accessibility bus.
    address: String,
}

// The zbus::interface expansion below calls Result::unwrap, which the repository clippy.toml bans;
// the allow covers only this block. The reason is in
// doc/troubleshooting/zbus-interface-macro-clippy-disallowed-unwrap.md.
/// The scope holding the `org.a11y.Bus` interface implementation,
/// so the lint allow below covers only the code the `zbus::interface` macro expands.
#[allow(
    clippy::disallowed_methods,
    reason = "zbus::interface expands to writeln!(..).unwrap() in its generated introspection method"
)]
const _: () = {
    /// The `GetAddress` method toolkits call.
    #[zbus::interface(name = "org.a11y.Bus")]
    impl BusLauncher {
        /// Return the accessibility bus address.
        fn get_address(&self) -> String {
            return self.address.clone();
        }
    }
};

/// `org.a11y.Status`:
///  reports that accessibility is wanted.
///
/// What:
///      `struct Status;`.
///  Both properties are always true.
/// Why:
///       Toolkits publish their tree only while a screen reader is said to run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Status { isEnabled = true; screenReaderEnabled = true; }
/// ```
struct Status;

// The zbus::interface expansion below calls Result::unwrap, which the repository clippy.toml bans;
// the allow covers only this block. The reason is in
// doc/troubleshooting/zbus-interface-macro-clippy-disallowed-unwrap.md.
/// The scope holding the `org.a11y.Status` interface implementation,
/// so the lint allow below covers only the code the `zbus::interface` macro expands.
#[allow(
    clippy::disallowed_methods,
    reason = "zbus::interface expands to writeln!(..).unwrap() in its generated introspection method"
)]
const _: () = {
    /// The two properties toolkits read.
    #[zbus::interface(name = "org.a11y.Status")]
    impl Status {
        /// Accessibility is enabled.
        #[zbus(property)]
        fn is_enabled(&self) -> bool {
            return true;
        }

        /// A screen reader is running.
        #[zbus(property)]
        fn screen_reader_enabled(&self) -> bool {
            return true;
        }
    }
};

/// The running accessibility service.
///
/// What:
///      `pub struct A11yService { ... }`.
///  Owns the session bus connection that answers `org.a11y.Bus` and `org.a11y.Status`,
///  the separate private accessibility bus and its `at-spi2-registryd`,
///  and the client connection on that bus the tree reader uses.
/// Why:
///       Keeping all three alive together means dropping the service stops every helper and both daemons.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class A11yService {
///   registryd; accessibilityConnection; sessionConnection; accessibilityBus; sessionBus;
/// }
/// ```
pub struct A11yService {
    /// Running `at-spi2-registryd` and its supervisor;
    ///  declared first so it stops while its bus still runs.
    registryd: RegistryDaemon,
    /// Connection on the private accessibility bus used to ask the registry and read trees.
    accessibility_connection: Connection,
    /// Connection that owns `org.a11y.Bus` on the private session bus;
    ///  held only to keep the service alive.
    _session_connection: Connection,
    /// Private accessibility bus daemon and its socket directory.
    accessibility_bus: Arc<PrivateBus>,
    /// Private session bus that carries `org.a11y.Bus`;
    ///  held only to keep the bus alive.
    _session_bus: Arc<PrivateBus>,
}

/// Starting the service and reading what it owns.
impl A11yService {
    /// Starts the private accessibility bus and its registry daemon,
    /// and serves their address.
    ///
    /// What:
    ///      `pub fn start(bus: Arc<PrivateBus>) -> Result<Self>`.
    ///  Finds the system `at-spi2-registryd`,
    ///      starts a second private bus with no service directories,
    ///  runs the helper on it,
    ///  and serves `org.a11y.Bus` and `org.a11y.Status` on `bus`.
    /// Why:
    ///       Called once at startup when `--accessibility` is given.
    ///
    /// # Errors
    ///
    /// Fails when the helper is missing,
    ///  when a daemon or the helper cannot start,
    ///  or when the helper does not register in time.
    pub fn start(bus: Arc<PrivateBus>) -> Result<Self> {
        let program = find_registryd()?;
        return Self::start_with_registryd(bus, &program);
    }

    /// Starts the service with `program` as its registry daemon.
    ///
    /// What:
    ///      `fn start_with_registryd(bus: Arc<PrivateBus>, program: &Path) -> Result<Self>`.
    /// Why:
    ///       Tests pass a missing or immediately exiting program to check the error names the helper.
    fn start_with_registryd(
        bus: Arc<PrivateBus>,
        program: &Path,
    ) -> Result<Self> {
        let accessibility_bus = Arc::new(
            PrivateBus::start_for_accessibility()
                .context("starting the private accessibility bus")?,
        );
        let accessibility_connection = build_bounded(
            Builder::address(accessibility_bus.address()),
            "connecting to the private accessibility bus",
        )?;
        let registryd = RegistryDaemon::start(
            accessibility_bus.address(),
            program,
            &accessibility_connection,
        )
        .context("starting at-spi2-registryd on the private accessibility bus")?;
        // zbus 6 defers a bad name or path to `build()`, so the setters return the builder itself.
        let builder = Builder::address(bus.address())
            .name(BUS_NAME)
            .serve_at(
                BUS_PATH,
                BusLauncher {
                    address: accessibility_bus.address().to_owned(),
                },
            )
            .serve_at(BUS_PATH, Status);
        let session_connection = build_bounded(builder, "starting the org.a11y.Bus services")?;
        info!(
            session_bus = bus.address(),
            accessibility_bus = accessibility_bus.address(),
            registryd = program.display().to_string(),
            "started the private accessibility bus and its registry daemon",
        );
        return Ok(Self {
            registryd,
            accessibility_connection,
            _session_connection: session_connection,
            accessibility_bus,
            _session_bus: bus,
        });
    }

    /// The address hosted clients receive as `AT_SPI_BUS_ADDRESS` and from `org.a11y.Bus`.
    ///
    /// What:
    ///      `pub fn accessibility_address(&self) -> &str`.
    /// Why:
    ///       The hosted client's environment and the bus launcher answer must name the same bus.
    #[must_use]
    pub fn accessibility_address(&self) -> &str {
        return self.accessibility_bus.address();
    }

    /// The directory holding the private accessibility bus socket and its configuration.
    ///
    /// What:
    ///      `pub fn accessibility_bus_directory(&self) -> &std::path::Path`.
    /// Why:
    ///       The Orca sandbox binds only this directory of the accessibility bus,
    ///  not the host runtime directory around it.
    #[must_use]
    pub fn accessibility_bus_directory(&self) -> &std::path::Path {
        return self.accessibility_bus.directory();
    }

    /// The connection to query applications on the private accessibility bus with.
    ///
    /// What:
    ///      `pub fn accessibility_connection(&self) -> &Connection`.
    /// Why:
    ///       The tree reader asks the registry and each application over this bus.
    pub fn accessibility_connection(&self) -> &Connection {
        return &self.accessibility_connection;
    }

    /// Fails when either daemon or the registry daemon has exited.
    ///
    /// What:
    ///      `pub fn check_helpers(&mut self) -> Result<()>`.
    /// Why:
    ///       A missing or exiting helper is an error that names it,
    ///  both at startup and while the session runs.
    ///
    /// # Errors
    ///
    /// Fails with the exited helper's name.
    pub fn check_helpers(&mut self) -> Result<()> {
        self._session_bus.ensure_running("session dbus-daemon")?;
        self.accessibility_bus
            .ensure_running("accessibility dbus-daemon")?;
        self.registryd.ensure_running()?;
        return Ok(());
    }
}

/// What:
///      `#[cfg(test)] #[path = "a11y_service_tests.rs"] mod tests;`.
/// Why:
///       Keep the private accessibility bus tests beside the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import "./a11y_service_tests";
/// ```
#[cfg(test)]
#[path = "a11y_service_tests.rs"]
mod tests;
