//! Calls the installed Orca 51 D-Bus interface from the control command.
//!
//! Orca 51 publishes the top-level service `org.gnome.Orca1.Service` at
//!  `/org/gnome/Orca1/Service`,
//!  with `SpeakMessage`,
//!  `PresentMessage`,
//!  `DisplayMessage`,
//!  `ShowPreferences`,
//!  `GetVersion`,
//!  `GetAtspiVersion`,
//!  and `Quit`.
//! Each registered module also publishes `org.gnome.Orca1.<Module>` at
//!  `/org/gnome/Orca1/Service/<Module>`,
//!  whose command methods take one `notify_user` boolean.
//! Every call is bounded and every failure names the part that could not be reached.

/// Imports error context and the result channel.
use anyhow::{
    Context,
    Result,
    bail,
};

/// Imports the enabled connection builder and shared D-Bus step bound.
use crate::bus_step_bound::{
    BUS_STEP_BOUND,
    block_on_within,
    build_bounded,
};
/// Imports the parsed command type.
use crate::protocol::OrcaCommand;
/// Imports the one-line percent encoder for version answers.
use crate::wire_text::encode_text;

/// Imports the D-Bus connection and proxy types.
use zbus::{
    Connection,
    Proxy,
    connection::Builder,
};

/// Well-known name of Orca 51's remote controller service.
///
/// What:
///      `const SERVICE_NAME: &str = "org.gnome.Orca1.Service"`.
/// Why:
///       `OrcaRemoteController.SERVICE_NAME` in the installed `dbus_service.py` is this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_NAME = "org.gnome.Orca1.Service";
/// ```
const SERVICE_NAME: &str = "org.gnome.Orca1.Service";

/// Object path of Orca 51's top-level remote controller service.
///
/// What:
///      `const SERVICE_PATH: &str = "/org/gnome/Orca1/Service"`.
/// Why:
///       `OrcaRemoteController.OBJECT_PATH` in the installed `dbus_service.py` is this path,
///  and module objects append `/<Module>` to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_PATH = "/org/gnome/Orca1/Service";
/// ```
const SERVICE_PATH: &str = "/org/gnome/Orca1/Service";

/// Interface name of Orca 51's top-level remote controller service.
///
/// What:
///      `const SERVICE_INTERFACE: &str = "org.gnome.Orca1.Service"`.
/// Why:
///       `OrcaDBusServiceInterface` is decorated with this interface name in the installed source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_INTERFACE = "org.gnome.Orca1.Service";
/// ```
const SERVICE_INTERFACE: &str = "org.gnome.Orca1.Service";

/// A connected client for Orca's D-Bus command interface.
///
/// What:
///      `pub struct OrcaControl { connection: Connection }`.
/// Why:
///       Keeping one private session-bus connection lets the control commands call Orca without
///  touching the host session bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class OrcaControl { call(command: OrcaCommand): string; }
/// ```
pub struct OrcaControl {
    /// Connection to the session's private session bus.
    connection: Connection,
}

/// Connecting to the private session bus and calling Orca.
impl OrcaControl {
    /// Opens a connection to the private session bus for Orca commands.
    ///
    /// What:
    ///      `pub fn connect(session_bus_address: &str) -> Result<Self>`.
    /// Why:
    ///       This connection is built once with the startup phase's bounded D-Bus step.
    ///
    /// # Errors
    ///
    /// Fails when the private session bus cannot be reached within the bus step bound.
    pub fn connect(session_bus_address: &str) -> Result<Self> {
        let connection = build_bounded(
            Builder::address(session_bus_address),
            "connecting the Orca command client to the private session bus",
        )
        .context("starting the Orca command client")?;
        return Ok(Self {
            connection,
        });
    }

    /// Runs one parsed Orca command and returns its answer payload.
    ///
    /// What:
    ///      `pub fn call(&self, command: &OrcaCommand) -> Result<String>`.
    ///  Returns an empty string for `ok` commands,
    ///  `version=...` or `atspi-version=...` for the read commands.
    /// Why:
    ///       A missing service,
    ///  a timed-out call,
    ///  or a false answer must surface as an error naming Orca and the call.
    ///
    /// # Errors
    ///
    /// Fails when the call does not finish within `BUS_STEP_BOUND`,
    ///  D-Bus refuses it,
    ///  or Orca answers `false`.
    pub fn call(
        &self,
        command: &OrcaCommand,
    ) -> Result<String> {
        let connection = self.connection.clone();
        let owned_command = command.clone();
        let work = call_orca_command(connection, owned_command);
        return block_on_within(
            BUS_STEP_BOUND,
            "calling Orca through its D-Bus interface",
            work,
        );
    }

    /// Reads the installed Orca version string.
    ///
    /// What:
    ///      `pub fn version(&self) -> Result<String>`.
    /// Why:
    ///       The AT Driver endpoint reports it as the session's `atVersion` capability.
    ///
    /// # Errors
    ///
    /// Fails when the D-Bus call cannot finish within `BUS_STEP_BOUND` or is refused.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async function version(): Promise<string> { return proxy.call("GetVersion", []); }
    /// ```
    pub fn version(&self) -> Result<String> {
        let connection = self.connection.clone();
        let work = call_service_string(&connection, "GetVersion");
        return block_on_within(
            BUS_STEP_BOUND,
            "reading Orca's version through its D-Bus interface",
            work,
        );
    }

    /// Reads Orca's `SpeechPresenter.VerbosityLevel` property.
    ///
    /// What:
    ///      `pub fn speech_verbosity(&self) -> Result<String>`.
    /// Why:
    ///       The AT Driver `speech.verbosityLevel` setting reflects Orca's live value.
    ///
    /// # Errors
    ///
    /// Fails when the property cannot be read within `BUS_STEP_BOUND` or is refused.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async function speechVerbosity(): Promise<string> {
    ///   return await proxy.getProperty("VerbosityLevel");
    /// }
    /// ```
    pub fn speech_verbosity(&self) -> Result<String> {
        let connection = self.connection.clone();
        let work = read_speech_verbosity(&connection);
        return block_on_within(
            BUS_STEP_BOUND,
            "reading Orca's speech verbosity through its D-Bus interface",
            work,
        );
    }

    /// Sets Orca's `SpeechPresenter.VerbosityLevel` property.
    ///
    /// What:
    ///      `pub fn set_speech_verbosity(&self, value: &str) -> Result<()>`.
    /// Why:
    ///       The AT Driver `settings.setSettings` command changes Orca's live verbosity.
    ///
    /// # Errors
    ///
    /// Fails when the property cannot be written within `BUS_STEP_BOUND` or is refused.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async function setSpeechVerbosity(value: string): Promise<void> {
    ///   await proxy.setProperty("VerbosityLevel", value);
    /// }
    /// ```
    pub fn set_speech_verbosity(
        &self,
        value: &str,
    ) -> Result<()> {
        let connection = self.connection.clone();
        let owned_value = value.to_string();
        let work = write_speech_verbosity(&connection, owned_value);
        return block_on_within(
            BUS_STEP_BOUND,
            "setting Orca's speech verbosity through its D-Bus interface",
            work,
        );
    }
}

/// Reads Orca's speech verbosity property asynchronously.
///
/// What:
///      `async fn read_speech_verbosity(connection: &Connection) -> Result<String>`.
/// Why:
///       `OrcaControl::speech_verbosity` bounds this future with one D-Bus step limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readSpeechVerbosity(connection): Promise<string> {
///   const proxy = await Proxy.new(connection, SERVICE_NAME, SERVICE_PATH + "/SpeechPresenter", "org.gnome.Orca1.SpeechPresenter");
///   return await proxy.getProperty("VerbosityLevel");
/// }
/// ```
async fn read_speech_verbosity(connection: &Connection) -> Result<String> {
    let proxy = Proxy::new(
        connection,
        SERVICE_NAME,
        "/org/gnome/Orca1/Service/SpeechPresenter",
        "org.gnome.Orca1.SpeechPresenter",
    )
    .await
    .context("opening Orca's SpeechPresenter interface for VerbosityLevel")?;
    let value: String = proxy
        .get_property("VerbosityLevel")
        .await
        .context("reading Orca SpeechPresenter VerbosityLevel")?;
    return Ok(value);
}

/// Writes Orca's speech verbosity property asynchronously.
///
/// What:
///      `async fn write_speech_verbosity(connection: &Connection, value: String) -> Result<()>`.
/// Why:
///       `OrcaControl::set_speech_verbosity` bounds this future with one D-Bus step limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeSpeechVerbosity(connection, value): Promise<void> {
///   const proxy = await Proxy.new(connection, SERVICE_NAME, SERVICE_PATH + "/SpeechPresenter", "org.gnome.Orca1.SpeechPresenter");
///   await proxy.setProperty("VerbosityLevel", value);
/// }
/// ```
async fn write_speech_verbosity(
    connection: &Connection,
    value: String,
) -> Result<()> {
    let proxy = Proxy::new(
        connection,
        SERVICE_NAME,
        "/org/gnome/Orca1/Service/SpeechPresenter",
        "org.gnome.Orca1.SpeechPresenter",
    )
    .await
    .context("opening Orca's SpeechPresenter interface for VerbosityLevel")?;
    proxy
        .set_property("VerbosityLevel", value)
        .await
        .context("setting Orca SpeechPresenter VerbosityLevel")?;
    return Ok(());
}

/// Calls one top-level service method that answers a boolean.
///
/// What:
///      `async fn call_service_boolean(connection: &Connection, method: &str, body: &B) -> Result<()>`.
///  Opens `org.gnome.Orca1.Service` and requires a `true` answer.
/// Why:
///       Every simple top-level Orca method answers `bool`,
///  and a `false` answer means the command did not run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function callServiceBoolean(connection, method, body) {
///   const proxy = await Proxy.new(connection, SERVICE_NAME, SERVICE_PATH, SERVICE_INTERFACE);
///   const ok = await proxy.call(method, body);
///   if (!ok) throw new Error(`Orca ${method} returned false`);
/// }
/// ```
async fn call_service_boolean<B>(
    connection: &Connection,
    method: &str,
    body: &B,
) -> Result<()>
where
    B: zbus::export::serde::ser::Serialize + zbus::DynamicType,
{
    let step = format!("opening Orca's service interface for {method}");
    let proxy = Proxy::new(connection, SERVICE_NAME, SERVICE_PATH, SERVICE_INTERFACE)
        .await
        .context(step)?;
    let call_step = format!("calling Orca {method}");
    let answered: bool = proxy.call(method, body).await.context(call_step)?;
    if !answered {
        bail!("Orca {method} returned false");
    }
    return Ok(());
}

/// Calls one top-level service method that answers a string.
///
/// What:
///      `async fn call_service_string(connection: &Connection, method: &str) -> Result<String>`.
/// Why:
///       `GetVersion` and `GetAtspiVersion` are the string-returning service methods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function callServiceString(connection, method) {
///   const proxy = await Proxy.new(connection, SERVICE_NAME, SERVICE_PATH, SERVICE_INTERFACE);
///   return await proxy.call(method, null);
/// }
/// ```
async fn call_service_string(
    connection: &Connection,
    method: &str,
) -> Result<String> {
    let step = format!("opening Orca's service interface for {method}");
    let proxy = Proxy::new(connection, SERVICE_NAME, SERVICE_PATH, SERVICE_INTERFACE)
        .await
        .context(step)?;
    let call_step = format!("calling Orca {method}");
    return proxy.call(method, &()).await.context(call_step);
}

/// Performs one Orca D-Bus command asynchronously.
///
/// What:
///      `async fn call_orca_command(connection: Connection, command: OrcaCommand) -> Result<String>`.
/// Why:
///       It is the future `block_on_within` bounds with one D-Bus step limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function callOrcaCommand(connection, command): Promise<string> { ... }
/// ```
async fn call_orca_command(
    connection: Connection,
    command: OrcaCommand,
) -> Result<String> {
    match command {
        OrcaCommand::Speak {
            message,
        } => {
            call_service_boolean(&connection, "SpeakMessage", &(message,)).await?;
            return Ok(String::new());
        }
        OrcaCommand::Present {
            message,
        } => {
            call_service_boolean(&connection, "PresentMessage", &(message,)).await?;
            return Ok(String::new());
        }
        OrcaCommand::Version => {
            let version = call_service_string(&connection, "GetVersion").await?;
            return Ok(format!("version={}", encode_text(&version)));
        }
        OrcaCommand::AtspiVersion => {
            let version = call_service_string(&connection, "GetAtspiVersion").await?;
            return Ok(format!("atspi-version={}", encode_text(&version)));
        }
        OrcaCommand::Quit => {
            call_service_boolean(&connection, "Quit", &()).await?;
            return Ok(String::new());
        }
        OrcaCommand::Module {
            module,
            command: method,
            notify_user,
        } => {
            let interface = format!("org.gnome.Orca1.{module}");
            let path = format!("{SERVICE_PATH}/{module}");
            let step = format!("opening Orca's {module} interface for {method}");
            let proxy = Proxy::new(
                &connection,
                SERVICE_NAME,
                path.as_str(),
                interface.as_str(),
            )
            .await
            .context(step)?;
            let method_step = format!("calling Orca command {module}.{method}");
            let answered: bool = proxy
                .call(method.as_str(), &(notify_user,))
                .await
                .context(method_step)?;
            if !answered {
                bail!("Orca command {module}.{method} returned false");
            }
            return Ok(String::new());
        }
    }
}

/// Unit tests for the Orca command client.
#[cfg(test)]
#[path = "orca_control_tests.rs"]
mod tests;
