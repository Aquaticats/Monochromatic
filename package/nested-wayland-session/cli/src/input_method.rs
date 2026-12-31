//! Starting fcitx beside the hosted program in its own private environment.
//!
//! Two launch methods exist:
//!  the plain `Fcitx 5` desktop entry starts fcitx directly on the nested Wayland socket,
//!  and fcitx's Wayland launcher is given a Wayland connection of its own through
//!  `WAYLAND_SOCKET` and hands it to fcitx over D-Bus.
//! Both use a private session bus and private HOME and XDG directories.

/// Child process handles and pipe descriptors for the started helpers.
use std::{
    os::fd::{
        AsRawFd,
        OwnedFd,
    },
    os::unix::net::UnixStream,
    process::{
        Child,
        Command,
    },
    sync::Arc,
};

/// The display handle used to admit the launcher's own Wayland connection.
use smithay::reexports::wayland_server::DisplayHandle;

/// Context wraps startup failures with the step that failed.
use anyhow::{
    Context,
    Result,
};

/// The input method choice and program paths this session starts.
use crate::{
    input_method_choice::{
        InputMethodChoice,
        InputMethodLaunch,
        launch_label,
    },
    input_method_environment::{
        InputMethodEnvironment,
        InputMethodPrograms,
    },
    private_bus::PrivateBus,
    state::ClientState,
};

/// The running fcitx or launcher of one input method session.
///
/// What:
///      `pub struct InputMethodSession { pub choice, environment, fcitx, launcher }`.
///  `fcitx` is our child only in the direct launch mode;
///  in launcher mode the private bus activates fcitx and `launcher` is our child.
/// Why:
///       Keeping the child handles alive stops and reaps what this session started;
///  dropping the session also removes its private HOME and XDG directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InputMethodSession = { choice: InputMethodChoice; environment: InputMethodEnvironment; fcitx?: Child; launcher?: Child };
/// ```
pub struct InputMethodSession {
    /// Which launch method and profile this session was asked for.
    pub choice: InputMethodChoice,
    /// The private HOME and XDG directories fcitx reads and writes.
    pub environment: InputMethodEnvironment,
    /// The direct fcitx child in `Fcitx5` mode.
    fcitx: Option<Child>,
    /// The launcher child in `Launcher` mode.
    launcher: Option<Child>,
}

/// Build the service `Exec=` line that starts fcitx on the private bus.
///
/// What:
///      `pub fn fcitx_service_exec(environment: &InputMethodEnvironment, programs: &InputMethodPrograms) -> String`.
///  Runs `/usr/bin/env` with the private HOME and XDG directories,
///  removes host display and IM variables,
///  and starts the fcitx executable from the desktop entry.
/// Why:
///       A D-Bus activated service inherits the bus daemon's environment;
///  this line gives fcitx only the session's private folders and no host display or IM module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fcitxServiceExec(env, programs) { return ["/usr/bin/env", "-u", "DISPLAY", ...assignments, programs.fcitx].map(quote).join(" "); }
/// ```
#[must_use]
pub fn fcitx_service_exec(
    environment: &InputMethodEnvironment,
    programs: &InputMethodPrograms,
) -> String {
    let mut arguments: Vec<String> = Vec::new();
    arguments.push("/usr/bin/env".to_string());
    for name in [
        "DISPLAY",
        "XAUTHORITY",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XMODIFIERS",
        "GTK_IM_MODULE",
        "QT_IM_MODULE",
        "QT_IM_MODULES",
        "SDL_IM_MODULE",
    ] {
        arguments.push("-u".to_string());
        arguments.push(name.to_string());
    }
    for (name, value) in environment_assignments(environment) {
        arguments.push(format!("{name}={value}"));
    }
    arguments.push(programs.fcitx.clone());
    let mut line = String::new();
    for (index, argument) in arguments.iter().enumerate() {
        if index > 0 {
            line.push(' ');
        }
        line.push_str(&quote_service_argument(argument));
    }
    return line;
}

/// The private environment assignments shared by fcitx,
/// its launcher and the service line.
///
/// What:
///      `fn environment_assignments(environment: &InputMethodEnvironment) -> Vec<(&'static str, String)>`.
/// Why:
///       One list keeps every started helper on the same disposable directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const assignments = (env) => [["HOME", env.home], ["XDG_CONFIG_HOME", env.config], ...];
/// ```
fn environment_assignments(environment: &InputMethodEnvironment) -> Vec<(&'static str, String)> {
    return vec![
        ("HOME", environment.home.display().to_string()),
        ("XDG_CONFIG_HOME", environment.config.display().to_string()),
        ("XDG_DATA_HOME", environment.data.display().to_string()),
        ("XDG_CACHE_HOME", environment.cache.display().to_string()),
        ("XDG_RUNTIME_DIR", environment.runtime.display().to_string()),
    ];
}

/// Quote one service Exec word so dbus-daemon reads it back whole.
///
/// What:
///      `fn quote_service_argument(argument: &str) -> String`.
///  Leaves plain words bare and wraps anything else in double quotes with escapes.
/// Why:
///       Paths and assignments must survive dbus-daemon's command-line parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const quote = (s: string) => /^[A-Za-z0-9_=@%+.,:/-]+$/.test(s) ? s : '"' + s.replace(/[\\"]/g, '\\$&') + '"';
/// ```
fn quote_service_argument(argument: &str) -> String {
    let plain = !argument.is_empty() && argument.chars().all(is_plain_service_character);
    if plain {
        return argument.to_string();
    }
    let mut quoted = String::with_capacity(argument.len() + 2);
    quoted.push('"');
    for character in argument.chars() {
        if character == '"' || character == '\\' {
            quoted.push('\\');
        }
        quoted.push(character);
    }
    quoted.push('"');
    return quoted;
}

/// Tell whether a character may stand bare in a service `Exec=` word.
///
/// What:
///      `fn is_plain_service_character(character: char) -> bool`.
///  True for letters,
///      digits and the punctuation named here.
/// Why:
///       Quoting is reserved for words that need it,
///      such as paths with spaces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isPlainServiceCharacter = (c: string) => /[A-Za-z0-9_=@%+.,:\/-]/.test(c);
/// ```
fn is_plain_service_character(character: char) -> bool {
    return character.is_ascii_alphanumeric()
        || matches!(
            character,
            '_' | '=' | '@' | '%' | '+' | '.' | ',' | ':' | '/' | '-'
        );
}

/// Apply the private environment and remove host display and IM variables.
///
/// What:
///      `fn configure_private_environment(command: &mut Command, environment: &InputMethodEnvironment, bus_address: Option<&str>)`.
/// Why:
///       A helper must not inherit the owner's display,
///      IM modules or session bus address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configurePrivateEnvironment(cmd, env, busAddress) { for (const [k,v] of assignments(env)) cmd.env(k, v); if (busAddress) cmd.env("DBUS_SESSION_BUS_ADDRESS", busAddress); for (const k of ["DISPLAY", ...]) cmd.envRemove(k); }
/// ```
fn configure_private_environment(
    command: &mut Command,
    environment: &InputMethodEnvironment,
    bus_address: Option<&str>,
) {
    for (name, value) in environment_assignments(environment) {
        command.env(name, value);
    }
    if let Some(address) = bus_address {
        command.env("DBUS_SESSION_BUS_ADDRESS", address);
    }
    for name in [
        "DISPLAY",
        "XAUTHORITY",
        "WAYLAND_SOCKET",
        "XMODIFIERS",
        "GTK_IM_MODULE",
        "QT_IM_MODULE",
        "QT_IM_MODULES",
        "SDL_IM_MODULE",
    ] {
        command.env_remove(name);
    }
}

/// Start fcitx or its launcher in the session's private environment.
///
/// What:
///      `pub fn start(choice, programs, environment, bus, socket_name, display_handle) -> Result<InputMethodSession>`.
///  In `Fcitx5` mode it spawns fcitx directly on the nested Wayland socket.
///  In `Launcher` mode it makes a private socket pair,
///  admits one end into the display,
///  gives the other end to `fcitx5-wayland-launcher --reopen` as `WAYLAND_SOCKET`,
///  and lets the launcher hand the connection to fcitx over the private bus.
/// Why:
///       Both ways then run fcitx against the nested compositor and the private bus alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startInputMethod(...): InputMethodSession { ... }
/// ```
pub fn start(
    choice: InputMethodChoice,
    programs: &InputMethodPrograms,
    environment: InputMethodEnvironment,
    bus: &PrivateBus,
    socket_name: &str,
    display_handle: &mut DisplayHandle,
) -> Result<InputMethodSession> {
    match choice.launch {
        InputMethodLaunch::Fcitx5 => {
            // What: The private XDG_RUNTIME_DIR is fcitx's own, so the nested socket is named by
            //       its absolute path; libwayland-client accepts an absolute WAYLAND_DISPLAY.
            // Why: A relative socket name resolves under fcitx's private runtime directory and
            //      would not find the compositor's Wayland socket.
            let runtime_directory = std::env::var_os("XDG_RUNTIME_DIR")
                .map(std::path::PathBuf::from)
                .context(
                    "XDG_RUNTIME_DIR is not set; the fcitx Wayland display needs its socket path",
                )?;
            let display_path = runtime_directory.join(socket_name);
            let mut command = Command::new(&programs.fcitx);
            configure_private_environment(&mut command, &environment, Some(bus.address()));
            command.env("WAYLAND_DISPLAY", &display_path);
            let fcitx = command.spawn().with_context(|| {
                return format!(
                    "starting {} (the Fcitx 5 entry) failed",
                    launch_label(choice.launch)
                );
            })?;
            tracing::info!(
                launch = launch_label(choice.launch),
                fcitx_process = fcitx.id(),
                "started fcitx for the input method",
            );
            return Ok(InputMethodSession {
                choice,
                environment,
                fcitx: Some(fcitx),
                launcher: None,
            });
        }
        InputMethodLaunch::Launcher => {
            let launcher_argv = programs
                .launcher
                .as_ref()
                .context("the launcher command line is missing for the launcher mode")?;
            let (parent_stream, child_stream) =
                UnixStream::pair().context("creating the launcher's Wayland socket pair failed")?;
            let child_fd: OwnedFd = child_stream.into();
            let raw_fd = child_fd.as_raw_fd();
            let cleared = unsafe { libc::fcntl(raw_fd, libc::F_SETFD, 0) };
            if cleared < 0 {
                return Err(std::io::Error::last_os_error())
                    .context("clearing close-on-exec on the launcher's Wayland socket failed");
            }
            display_handle
                .insert_client(parent_stream, Arc::new(ClientState::default()))
                .context("admitting the launcher's Wayland connection failed")?;
            let mut command = Command::new(&launcher_argv[0]);
            for argument in &launcher_argv[1..] {
                command.arg(argument);
            }
            configure_private_environment(&mut command, &environment, Some(bus.address()));
            command.env("WAYLAND_DISPLAY", socket_name);
            command.env("WAYLAND_SOCKET", raw_fd.to_string());
            let launcher = command.spawn().with_context(|| {
                return format!(
                    "starting {} (the Fcitx 5 Wayland Launcher entry) failed",
                    launch_label(choice.launch)
                );
            })?;
            drop(child_fd);
            tracing::info!(
                launch = launch_label(choice.launch),
                launcher_process = launcher.id(),
                "started fcitx's Wayland launcher beside the hosted program",
            );
            return Ok(InputMethodSession {
                choice,
                environment,
                fcitx: None,
                launcher: Some(launcher),
            });
        }
    }
}

/// Stop and reap a child handle without warning when it already exited.
///
/// What:
///      `fn stop_child(child: &mut Option<Child>)`.
/// Why:
///       Both helper kinds must leave nothing behind when the session ends or fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopChild(child) { if (!child) return; if (child.exitCode === null) child.kill(); child.wait(); }
/// ```
fn stop_child(child: &mut Option<Child>) {
    let Some(process) = child.as_mut() else {
        return;
    };
    let exited = process.try_wait();
    if matches!(exited, Ok(None))
        && let Err(error) = process.kill()
    {
        tracing::warn!(%error, "failed to stop input method helper");
    }
    if let Err(error) = process.wait() {
        tracing::warn!(%error, "failed to reap input method helper");
    }
    *child = None;
}

/// Remove the started helper processes.
impl Drop for InputMethodSession {
    /// Stops our launcher or direct fcitx child and reaps it.
    fn drop(&mut self) {
        stop_child(&mut self.launcher);
        stop_child(&mut self.fcitx);
    }
}

/// Unit tests for the service command line quoting.
#[cfg(test)]
#[path = "input_method_tests.rs"]
mod tests;
