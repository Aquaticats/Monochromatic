//! The programs a private sound server is made of:
//! their environment,
//! their session-manager arguments,
//! and starting and stopping them with their sockets.

/// Import the path types of the server folder and files.
/// What:
///     `Path` borrows a path and `PathBuf` owns one.
/// Why:
///     the server folder is owned while its programs run,
///     and each program receives it by reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the child-program types.
/// What:
///     `Child` is a started program,
///     `Command` is the program and its arguments,
///     `Stdio` is where its streams go.
/// Why:
///     the private server starts PipeWire and its session manager as child programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn, type ChildProcess } from "node:child_process";
/// ```
use std::process::{
    Child,
    Command,
    Stdio,
};
/// Import the waits and timestamps used while stopping programs.
/// What:
///     `Duration` is a span of time and `Instant` names a moment.
/// Why:
///     each program gets a deadline to answer a stop signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now() and setTimeout.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import the parent module's environment marker,
/// patience and socket wait.
use super::{
    INSIDE,
    PATIENCE,
    wait_until,
};

/// The environment of everything that talks to the private server.
pub(super) fn private_environment(
    command: &mut Command,
    root: &Path,
) {
    command
        .env("XDG_RUNTIME_DIR", root)
        .env("HOME", root)
        .env("XDG_CONFIG_HOME", root.join("config"))
        .env("XDG_STATE_HOME", root.join("state"))
        .env("DBUS_SESSION_BUS_ADDRESS", "unix:path=/nonexistent")
        .env("DBUS_SYSTEM_BUS_ADDRESS", "unix:path=/nonexistent")
        .env(
            "PULSE_SERVER",
            format!("unix:{}/pulse/native", root.display()),
        )
        .env_remove("PIPEWIRE_REMOTE")
        .env_remove("PIPEWIRE_RUNTIME_DIR")
        .env_remove("PIPEWIRE_NODE")
        .env(INSIDE, "1");
}

/// The running server programs;
/// dropping it stops them and removes the folder.
pub(super) struct Servers {
    /// The folder that is the servers' runtime,
    /// home,
    /// settings and state.
    pub(super) root: PathBuf,
    /// The programs,
    /// in the order they were started.
    pub(super) children: Vec<Child>,
}

/// Starts the servers in their folder and waits for their sockets.
impl Servers {
    /// Starts PipeWire,
    /// WirePlumber and the PulseAudio layer,
    /// and waits for each socket.
    pub(super) fn start_all(&mut self) {
        self.children.push(start(&self.root, "pipewire", &[]));
        wait_until("the server's socket", || {
            return self.root.join("pipewire-0").exists();
        });
        let manager_arguments = session_manager_arguments(&self.root);
        let manager_argument_slices: Vec<&str> = manager_arguments
            .iter()
            .map(|argument| return argument.as_str())
            .collect();
        self.children
            .push(start(&self.root, "wireplumber", &manager_argument_slices));
        self.children.push(start(&self.root, "pipewire-pulse", &[]));
        wait_until("the PulseAudio socket", || {
            return self.root.join("pulse/native").exists();
        });
    }

    /// Stops the running server programs and waits for them,
    /// keeping the folder.
    pub(super) fn stop_all(&mut self) {
        // A stop signal lets each server unlink its own socket before it ends.
        for child in self.children.iter_mut().rev() {
            drop(
                Command::new("kill")
                    .args(["-TERM", &child.id().to_string()])
                    .status(),
            );
        }
        let deadline = Instant::now() + PATIENCE;
        for child in self.children.iter_mut().rev() {
            loop {
                match child.try_wait() {
                    Ok(Some(_)) => break,
                    Ok(None) if Instant::now() < deadline => {
                        std::thread::sleep(Duration::from_millis(10));
                    }
                    Ok(None) | Err(_) => {
                        drop(child.kill());
                        drop(child.wait());
                        break;
                    }
                }
            }
        }
        self.children.clear();
        // A server killed after its patience leaves its socket file behind;
        // the next server in the same folder needs the path.
        for socket in ["pipewire-0", "pulse/native"] {
            drop(std::fs::remove_file(self.root.join(socket)));
        }
    }
}

/// Stops the server programs when the test is over,
/// also when it failed.
impl Drop for Servers {
    /// Ends the programs and waits for them,
    /// so none outlives the test.
    fn drop(&mut self) {
        // A failed test shows what the session manager said, since the folder goes away.
        if std::thread::panicking() {
            let log =
                std::fs::read_to_string(self.root.join("wireplumber.log")).unwrap_or_default();
            for line in log.lines().rev().take(15) {
                eprintln!("wireplumber: {line}");
            }
        }
        self.stop_all();
        drop(std::fs::remove_dir_all(&self.root));
    }
}

/// The arguments that make WirePlumber link streams without opening sound hardware.
/// `--profile policy` exists from 0.5;
/// 0.4 instead turns its hardware monitors off through the Lua settings it reads from the folder.
fn session_manager_arguments(root: &Path) -> Vec<String> {
    let help = Command::new("wireplumber")
        .arg("--help")
        .output()
        .map(|answer| {
            return format!(
                "{}{}",
                String::from_utf8_lossy(&answer.stdout),
                String::from_utf8_lossy(&answer.stderr)
            );
        })
        .unwrap_or_default();
    if help.contains("--profile") {
        return vec!["--profile".to_string(), "policy".to_string()];
    }
    // 0.4 enables its monitors in 90-enable-all.lua, so this file sorts before that one.
    let main = root.join("config/wireplumber/main.lua.d");
    std::fs::create_dir_all(&main).expect("the session manager's main settings folder");
    std::fs::write(
        main.join("60-private-server.lua"),
        "alsa_monitor.enabled = false\ndefault_access.properties[\"enable-flatpak-portal\"] = false\n",
    )
    .expect("the session manager's main settings");
    let bluetooth = root.join("config/wireplumber/bluetooth.lua.d");
    std::fs::create_dir_all(&bluetooth).expect("the session manager's bluetooth settings folder");
    std::fs::write(
        bluetooth.join("60-private-server.lua"),
        "bluez_monitor.enabled = false\n",
    )
    .expect("the session manager's bluetooth settings");
    return Vec::new();
}

/// Starts one server program with its own log file.
fn start(
    root: &Path,
    program: &str,
    arguments: &[&str],
) -> Child {
    let log = std::fs::File::create(root.join(format!("{program}.log"))).expect("a log file");
    let mut command = Command::new(program);
    command
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(log);
    private_environment(&mut command, root);
    return command
        .spawn()
        .unwrap_or_else(|error| panic!("{program} did not start: {error}"));
}
