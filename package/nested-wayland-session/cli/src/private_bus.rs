//! The private message buses that keep features off the host desktop.
//!
//! One `dbus-daemon` serves the appearance portal (`--color-scheme`,
//! `--accent-color`),
//!  the taskbar progress log (`--launcher-log`),
//!  and the recording notification and Plasma job services (`--notifications`).
//! A second one,
//! when `--accessibility` is given,
//!  carries only the private accessibility bus.
//! Each daemon reads a configuration with no service directories,
//!  so no host service can be started through it.
//! The hosted client receives the session bus address as `DBUS_SESSION_BUS_ADDRESS`,
//!  and the accessibility bus address as `AT_SPI_BUS_ADDRESS`;
//!  the compositor's own session-bus environment is never used.

/// Imports buffered address read from `dbus-daemon` stdout.
use std::io::{
    BufRead,
    BufReader,
};

/// Imports the owned OS-native string that carries the configuration path to `dbus-daemon`.
use std::ffi::OsString;

/// Imports owned scratch paths for the private bus socket and cleanup.
use std::path::{
    Path,
    PathBuf,
};

/// Imports private-bus process and pipe construction.
use std::process::{
    Child,
    ChildStdout,
    Command,
    Stdio,
};

/// What:
///      `use std::sync::{atomic::{AtomicU64, Ordering}, mpsc};`.
///  `AtomicU64` is an integer cell several threads may bump without a lock;
///  `mpsc` is a channel between threads.
/// Why:
///       The sequence counter keeps fixture paths unique,
///  and the channel bounds the private-bus address read.
use std::sync::{
    atomic::{
        AtomicU64,
        Ordering,
    },
    mpsc,
};

/// Imports bounded startup duration for private daemon address.
use std::time::Duration;

/// Imports shared error context and result channel.
use anyhow::{
    Context,
    Result,
};

/// Imports the error text helper and the child lifetime hook.
use crate::{
    helper_process_lifetime::end_with_the_parent,
    lazy_error_text::with_message,
};

/// Bounds time spent waiting for private bus startup address.
const PRIVATE_BUS_ADDRESS_TIMEOUT: Duration = Duration::from_secs(2);

/// Produces collision-free paths when tests start more than one private bus.
static PRIVATE_BUS_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// Configuration of the private bus:
///  the stock session bus minus every service directory.
///
/// What:
///      `const PRIVATE_BUS_CONFIG: &str = r#"..."#;`.
///  A string baked into the binary.
///           `r#"..."#` is a raw string literal:
///  backslashes and quotes inside it are literal text,
///  so the XML needs no escaping.
///  It keeps the stock `session.conf` elements that make this a session bus (`<type>`,
///  `<keep_umask/>`,
///  `<auth>`,
///  the allow-all policy,
///  the `<limit>` values,
///  without which the daemon's built-in limits apply and Orca runs out of pending replies) and omits `<standard_session_servicedirs/>`,
///  every `<servicedir>`,
///  and every `<include>`/`<includedir>`,
///  which could add service directories back.
/// Why:
///       Without a service directory the daemon has no `.service` file to read,
///  so a hosted client asking it to start a name (as `slint-viewer` did for `org.a11y.Bus`)
///           gets `org.freedesktop.DBus.Error.ServiceUnknown` at once,
///  and no host program is ever executed for it.
///  `dbus-daemon` refuses a configuration without `<listen>`,
///           so the element names a path that cannot be bound;
///  the `--address` option,
///  which the daemon documents as overriding `<listen>`,
///  supplies the real socket.
/// Gotcha:
///    No path is interpolated into this text,
///  so no XML escaping is needed.
///  Adding one later would make the text a syntax boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRIVATE_BUS_CONFIG = `<busconfig>...</busconfig>`;
/// ```
const PRIVATE_BUS_CONFIG: &str = r#"<!DOCTYPE busconfig PUBLIC "-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN"
 "http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd">
<busconfig>
  <type>session</type>
  <keep_umask/>
  <listen>unix:path=/dev/null/replaced-by-the-address-option</listen>
  <auth>EXTERNAL</auth>
  <policy context="default">
    <allow send_destination="*" eavesdrop="true"/>
    <allow eavesdrop="true"/>
    <allow own="*"/>
  </policy>
  <limit name="max_incoming_bytes">1000000000</limit>
  <limit name="max_incoming_unix_fds">250000000</limit>
  <limit name="max_outgoing_bytes">1000000000</limit>
  <limit name="max_outgoing_unix_fds">250000000</limit>
  <limit name="max_message_size">1000000000</limit>
  <limit name="service_start_timeout">120000</limit>
  <limit name="auth_timeout">240000</limit>
  <limit name="pending_fd_timeout">150000</limit>
  <limit name="max_completed_connections">100000</limit>
  <limit name="max_incomplete_connections">10000</limit>
  <limit name="max_connections_per_user">100000</limit>
  <limit name="max_pending_service_starts">10000</limit>
  <limit name="max_names_per_connection">50000</limit>
  <limit name="max_match_rules_per_connection">50000</limit>
  <limit name="max_replies_per_connection">50000</limit>
</busconfig>
"#;

/// Escape a path for use inside one XML element.
///
/// What:
///      `fn xml_escape(text: &str) -> String`.
/// Why:
///       The service directory path is interpolated into the D-Bus XML configuration
///  and must not break its syntax when a runtime path holds an ampersand or angle bracket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const xmlEscape = (s: string) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;").replace(/'/g, "&apos;");
/// ```
fn xml_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            other => out.push(other),
        }
    }
    return out;
}

/// Reads one printed private-bus address from daemon stdout.
fn read_bus_address(stdout: ChildStdout) -> std::io::Result<String> {
    let mut address = String::new();
    BufReader::new(stdout).read_line(&mut address)?;
    return Ok(address);
}

/// Owns private message-bus daemon and scratch directory.
#[derive(Debug)]
pub struct PrivateBus {
    /// Running `dbus-daemon --config-file=... --nofork` process with no service directories.
    ///  The lock is held only to inspect or stop the child from a shared bus reference.
    daemon: std::sync::Mutex<Child>,
    /// Scratch directory containing bus socket.
    directory: PathBuf,
    /// Address inherited by hosted client.
    address: String,
}

/// Starts the isolated message bus that hosted clients use.
impl PrivateBus {
    /// Starts isolated session bus and reads its printed address.
    ///
    /// What:
    ///      `pub fn start() -> Result<Self>`.
    ///  Spawns the daemon and waits up to two seconds for its address line.
    /// Why:
    ///       The appearance portal,
    /// the launcher listener,
    /// and the notification services share this one bus,
    ///  so the compositor starts the daemon once.
    pub fn start() -> Result<Self> {
        return Self::start_labelled("", "starting private dbus-daemon for the nested session");
    }

    /// Starts a private session bus whose only service entry starts fcitx.
    ///
    /// What:
    ///      `pub fn start_with_fcitx_service(exec_line: &str) -> Result<Self>`.
    ///  Adds a private service directory holding one `org.fcitx.Fcitx5.service`
    ///  whose `Exec=` line starts fcitx with the session's private HOME and XDG folders.
    /// Why:
    ///       fcitx's Wayland launcher asks the session bus to start `org.fcitx.Fcitx5`
    ///  when no fcitx owns that name yet;
    ///  the service entry must point at the isolated environment and never at the owner's bus.
    pub fn start_with_fcitx_service(exec_line: &str) -> Result<Self> {
        return Self::start_labelled_with_service(
            "ime-",
            "starting private dbus-daemon for the input method",
            Some(("org.fcitx.Fcitx5", exec_line)),
        );
    }

    /// Starts the private bus that carries only the accessibility registry daemon.
    ///
    /// What:
    ///      `pub(crate) fn start_for_accessibility() -> Result<Self>`.
    /// Why:
    ///       The accessibility bus is separate from the session bus so no other private-bus
    ///  service shares its socket or its unprivileged service set.
    pub(crate) fn start_for_accessibility() -> Result<Self> {
        return Self::start_labelled("a11y-", "starting private accessibility dbus-daemon");
    }

    /// Starts a private `dbus-daemon` whose directory name carries `label`.
    ///
    /// What:
    ///      `fn start_labelled(label: &str, spawn_context: &str) -> Result<Self>`.
    /// Why:
    ///       Both private buses share the service-free configuration and address read,
    ///  differing only in the directory tag and the error context.
    fn start_labelled(
        label: &str,
        spawn_context: &str,
    ) -> Result<Self> {
        return Self::start_labelled_with_service(label, spawn_context, None);
    }

    /// Starts a private `dbus-daemon` with an optional single D-Bus service entry.
    ///
    /// What:
    ///      `fn start_labelled_with_service(label, spawn_context, service: Option<(name, exec)>) -> Result<Self>`.
    /// Why:
    ///       The input method session's launcher needs D-Bus activation of fcitx,
    ///  while every other private bus stays service-free.
    fn start_labelled_with_service(
        label: &str,
        spawn_context: &str,
        service: Option<(&str, &str)>,
    ) -> Result<Self> {
        let runtime_directory = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).context(
            "XDG_RUNTIME_DIR is not set; the private D-Bus socket needs the per-user runtime directory",
        )?;
        // What:     `&runtime_directory` lends the path to the function that does the rest.
        // Why:      A test names a directory of its own there, without changing this process's environment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return startUnder(runtimeDirectory, label, spawnContext);
        // ```
        return Self::start_under_with_service(&runtime_directory, label, spawn_context, service);
    }

    /// Starts a private `dbus-daemon` under `runtime_directory`,
    /// the value of `XDG_RUNTIME_DIR`.
    ///
    /// What:
    ///      `fn start_under(runtime_directory: &Path, ...) -> Result<Self>`.
    ///  `&Path` is a path lent to read,
    ///  the sibling of the owned `PathBuf`.
    /// Why:
    ///       The socket's path starts with this directory,
    ///  and D-Bus refuses a path that is too long,
    ///  so the error has to be able to name it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function startUnder(runtimeDirectory: string, label: string, spawnContext: string): PrivateBus
    /// ```
    #[cfg(test)]
    fn start_under(
        runtime_directory: &Path,
        label: &str,
        spawn_context: &str,
    ) -> Result<Self> {
        return Self::start_under_with_service(runtime_directory, label, spawn_context, None);
    }

    /// Starts a private `dbus-daemon` under `runtime_directory` with an optional service.
    ///
    /// What:
    ///      `fn start_under_with_service(runtime_directory, label, spawn_context, service) -> Result<Self>`.
    /// Why:
    ///       One construction serves the service-free buses and the input method bus,
    ///  so socket,
    ///      address and cleanup logic stay identical.
    fn start_under_with_service(
        runtime_directory: &Path,
        label: &str,
        spawn_context: &str,
        service: Option<(&str, &str)>,
    ) -> Result<Self> {
        let sequence = PRIVATE_BUS_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        // What: The input method bus uses a shorter directory name because its socket sits in
        //       the same short runtime directory as the session's Wayland socket.
        // Why: Unix socket paths hold 107 bytes and a longer prefix pushes it over the limit.
        let prefix = if service.is_some() {
            "nws-im"
        } else {
            "monochromatic-nested-wayland-session"
        };
        let directory =
            runtime_directory.join(format!("{prefix}-{label}{}-{sequence}", std::process::id(),));
        let created = std::fs::create_dir(&directory);
        with_message(
            created,
            format_args!("creating private D-Bus directory: {}", directory.display()),
        )?;
        let socket_path = directory.join("bus");
        let config_path = directory.join("bus.conf");
        let mut config_text = PRIVATE_BUS_CONFIG.to_string();
        if let Some((service_name, exec_line)) = service {
            let services = directory.join("services");
            if let Err(error) = std::fs::create_dir(&services) {
                let _ = std::fs::remove_dir_all(&directory);
                return Err(anyhow::Error::new(error).context(format!(
                    "creating private D-Bus service directory: {}",
                    services.display()
                )));
            }
            let service_path = services.join(format!("{service_name}.service"));
            let service_text = format!("[D-BUS Service]\nName={service_name}\nExec={exec_line}\n");
            if let Err(error) = std::fs::write(&service_path, service_text) {
                let _ = std::fs::remove_dir_all(&directory);
                return Err(anyhow::Error::new(error).context(format!(
                    "writing private D-Bus service entry: {}",
                    service_path.display()
                )));
            }
            let escaped = xml_escape(&services.to_string_lossy());
            let with_service = format!("  <servicedir>{escaped}</servicedir>\n</busconfig>\n");
            config_text = config_text.replacen("</busconfig>\n", &with_service, 1);
        }
        // Write the configuration beside the socket; clean the directory on failure.
        if let Err(error) = std::fs::write(&config_path, config_text) {
            if let Err(cleanup_error) = std::fs::remove_dir_all(&directory) {
                tracing::warn!(
                    %cleanup_error,
                    path = %directory.display(),
                    "failed to clean private D-Bus directory after configuration write error",
                );
            }
            return Err(anyhow::Error::new(error).context(format!(
                "writing private D-Bus configuration: {}",
                config_path.display()
            )));
        }
        // What:     `OsString::from(...)` starts an owned OS-native string (sibling: UTF-8
        //           `String`); `.push(&config_path)` appends the path's raw bytes, borrowed.
        // Why:      The option is built without converting the path to UTF-8, so an unusual
        //           temporary-directory name cannot be altered on its way to the daemon.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const configArgument = "--config-file=" + configPath;
        // ```
        let mut config_argument = OsString::from("--config-file=");
        config_argument.push(&config_path);
        // `--config-file` replaces `--session`, which would load the stock service directories.
        let mut command = Command::new("dbus-daemon");
        command
            .arg(config_argument)
            .arg("--nofork")
            .arg("--nopidfile")
            .arg("--nosyslog")
            .arg("--print-address=1")
            .arg(format!("--address=unix:path={}", socket_path.display()))
            .stdout(Stdio::piped());
        // What:     `end_with_the_parent(&mut command)` installs a parent-death signal in the
        //           child before it execs dbus-daemon.
        // Why:      A session killed with SIGKILL must not leave its private daemons running.
        end_with_the_parent(&mut command);
        let spawned = command.spawn();
        // Clean the directory when the spawn failed, as the former `inspect_err` did.
        if spawned.is_err()
            && let Err(cleanup_error) = std::fs::remove_dir_all(&directory)
        {
            tracing::warn!(
                %cleanup_error,
                path = %directory.display(),
                "failed to clean private D-Bus directory after spawn error",
            );
        }
        let daemon = with_message(spawned, format_args!("{spawn_context}"))?;
        let mut bus = Self {
            daemon: std::sync::Mutex::new(daemon),
            directory,
            address: String::new(),
        };
        let stdout = bus
            .daemon
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .stdout
            .take()
            .context("private dbus-daemon did not expose address output")?;
        let (sender, receiver) = mpsc::sync_channel(1);
        let reader = std::thread::Builder::new()
            .name("nested-bus-address".to_owned())
            .spawn(move || {
                if sender.send(read_bus_address(stdout)).is_err() {
                    tracing::warn!("private D-Bus address receiver ended before reader");
                }
            })
            .context("starting private D-Bus address reader")?;
        let received = receiver.recv_timeout(PRIVATE_BUS_ADDRESS_TIMEOUT);
        if let Err(error) = &received {
            bus.stop();
            if reader.join().is_err() {
                tracing::warn!("private D-Bus address reader panicked during cleanup");
            }
            anyhow::bail!("private dbus-daemon did not provide its address in time: {error}")
        }
        let address_result = received.context("receiving private dbus-daemon address")?;
        if reader.join().is_err() {
            anyhow::bail!("private D-Bus address reader panicked")
        }
        let address = address_result.context("reading private dbus-daemon address")?;
        bus.address = address.trim().to_owned();
        if bus.address.is_empty() {
            // What:     `anyhow::bail!` returns at once with an error carrying this text. `{}` takes the next
            //           argument, `.display()` is a path's printable form and `.as_os_str().len()` its length in
            //           bytes.
            // Why:      dbus-daemon says on standard error why it stopped, such as "Socket name too long", and names
            //           no variable. D-Bus's own limit for that path is shorter than the kernel's and is not
            //           readable from any type or call, so no longest length is stated.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`... ${socketPath} (${Buffer.byteLength(socketPath)} bytes) ... XDG_RUNTIME_DIR=${runtimeDirectory} ...`);
            // ```
            anyhow::bail!(
                "private dbus-daemon printed no address, so it did not start; its own message comes before this one. \
                 Its socket would be {} ({} bytes), under XDG_RUNTIME_DIR={}. When dbus-daemon says \"Socket name too \
                 long\", set XDG_RUNTIME_DIR to a shorter directory that only you can open, such as \
                 /run/user/<your user id>",
                socket_path.display(),
                socket_path.as_os_str().len(),
                runtime_directory.display()
            )
        }
        return Ok(bus);
    }

    /// Returns the address hosted clients receive as `DBUS_SESSION_BUS_ADDRESS`.
    #[must_use]
    pub fn address(&self) -> &str {
        return self.address.as_str();
    }

    /// Returns the scratch directory holding the bus socket and configuration.
    #[must_use]
    pub fn directory(&self) -> &Path {
        return self.directory.as_path();
    }

    /// Returns the daemon's process number.
    ///
    /// What:
    ///      `pub(crate) fn process_id(&self) -> u32`.
    /// Why:
    ///       Unit tests name the daemon process the session owns when killing the session process.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn process_id(&self) -> u32 {
        let daemon = self
            .daemon
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        return daemon.id();
    }

    /// Reports an error naming `label` when the daemon has exited.
    ///
    /// What:
    ///      `pub(crate) fn ensure_running(&self, label: &str) -> Result<()>`.
    /// Why:
    ///       A lost helper bus must be reported by its name rather than as an empty answer.
    ///
    /// # Errors
    ///
    /// Fails when the daemon exited or its status cannot be read.
    pub(crate) fn ensure_running(
        &self,
        label: &str,
    ) -> Result<()> {
        let mut daemon = self
            .daemon
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let exited = with_message(daemon.try_wait(), format_args!("checking {label}"))?;
        if let Some(status) = exited {
            anyhow::bail!("{label} exited: {status}");
        }
        return Ok(());
    }

    /// Stops and reaps daemon without warning when it already exited.
    fn stop(&mut self) {
        let daemon = self
            .daemon
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let status = daemon.try_wait();
        if matches!(status, Ok(None)) {
            if let Err(error) = daemon.kill() {
                tracing::warn!(%error, "failed to stop private dbus-daemon");
            }
        } else if let Err(error) = status {
            tracing::warn!(%error, "failed to inspect private dbus-daemon status");
        }
        if let Err(error) = daemon.wait() {
            tracing::warn!(%error, "failed to reap private dbus-daemon");
        }
    }
}

/// Cleans up daemon and scratch socket even when startup fails.
impl Drop for PrivateBus {
    /// Stops private daemon and removes socket directory.
    fn drop(&mut self) {
        self.stop();
        if let Err(error) = std::fs::remove_dir_all(&self.directory) {
            tracing::warn!(%error, path = %self.directory.display(), "failed to remove private D-Bus directory");
        }
    }
}

/// What:
///      `#[cfg(test)] #[path = "private_bus_tests.rs"] mod tests;`.
/// Why:
///       Keep the configuration test beside the configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import "./private_bus_tests";
/// ```
#[cfg(test)]
#[path = "private_bus_tests.rs"]
mod tests;
