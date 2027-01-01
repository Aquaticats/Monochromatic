#![cfg(target_os = "linux")]
//! The player reads the installed fonts on a thread of its own while its start waits for the display.
//!
//! What:
//! starts the real player with a private session bus and a display socket that accepts the connection and then says nothing,
//! so the player stays at its window-system setup,
//! and counts the threads of the player process.
//! Why:
//! Slint's collection is built during platform setup unless a prefetch started it earlier;
//! with the prefetch the `slint-font-collection` thread exists beside the main thread's wait for the display,
//! and without it the main thread does the font work and that thread never appears.
//! A thread count is the same on a loaded machine and an idle one,
//! so the test judges a count instead of a time.

/// Owned paths of the test's folder and its files.
use std::path::{
    Path,
    PathBuf,
};
/// File handles for the bus's pipe and the player's log.
use std::fs::File;
/// Reading the bus daemon's address line and writing its configuration.
use std::io::{
    BufRead,
    BufReader,
};
/// The pair of sockets of the stand-in display.
use std::os::unix::net::{
    UnixListener,
    UnixStream,
};
/// Starting the bus daemon and the player.
use std::process::{
    Child,
    Command,
    Stdio,
};
/// Lengths of time and the clock the test's waits run on.
use std::time::{
    Duration,
    Instant,
};

/// Pause between two looks at the process state.
/// What:
/// a short sleep between two reads of the process's threads and the display socket.
/// Why:
/// the test fails quickly by counting a thread,
/// and a short pause keeps the count loop from taking the processor the font thread needs.
const LOOK_EVERY: Duration = Duration::from_millis(1);

/// Longest the test waits for the player to reach the display setup and show the font thread.
/// What:
/// the deadline for the player's start and the font thread,
/// in seconds.
/// Why:
/// the measured start reaches the font work within a few hundred milliseconds even with thousands of fonts;
/// ten seconds leaves room for a loaded or rented machine while a missing thread still fails quickly.
const START_LIMIT: Duration = Duration::from_secs(10);

/// The name Slint gives the thread that builds its system font collection.
/// What:
/// the exact thread name the fork uses in `font_collection::prefetch()`.
/// Why:
/// the test counts this thread in the real player process by that name.
const FONT_THREAD_NAME: &str = "slint-font-collection";

/// What:
/// a private `dbus-daemon` on a socket inside the test's folder,
/// killed and reaped when the test ends.
/// Why:
/// the player's first start asks the session bus for its application name before it decides to open a window,
/// and the test must not touch the person's own bus.
struct PrivateBus {
    /// The daemon process.
    daemon: Child,
    /// The address the daemon printed for clients.
    address: String,
    /// The listening socket file to remove when done.
    socket_path: PathBuf,
}

impl PrivateBus {
    /// What:
    /// starts a session bus on `socket_path` with a configuration that allows its own name and signals.
    /// Why:
    /// the player needs a bus that answers its name request so it reaches the window-system step.
    fn start(
        folder: &Path,
        socket_path: &Path,
    ) -> PrivateBus {
        let configuration_path: PathBuf = folder.join("bus.conf");
        let configuration: String = format!(
            "<!DOCTYPE busconfig PUBLIC \"-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN\"\n \"http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd\">\n<busconfig>\n  <type>session</type>\n  <listen>unix:path={}</listen>\n  <auth>EXTERNAL</auth>\n  <policy context=\"default\">\n    <allow send_destination=\"*\" eavesdrop=\"true\"/>\n    <allow eavesdrop=\"true\"/>\n    <allow own=\"*\"/>\n  </policy>\n</busconfig>\n",
            socket_path.display()
        );
        std::fs::write(&configuration_path, configuration)
            .expect("the bus configuration is written");
        let mut daemon: Child = Command::new("dbus-daemon")
            .arg(format!("--config-file={}", configuration_path.display()))
            .args(["--nofork", "--print-address=1"])
            .stdout(Stdio::piped())
            .spawn()
            .expect("dbus-daemon starts for the test");
        let stdout = daemon.stdout.take().expect("the daemon's address pipe is open");
        let mut address: String = String::new();
        BufReader::new(stdout)
            .read_line(&mut address)
            .expect("the daemon prints its address");
        return PrivateBus {
            daemon,
            address: address.trim().to_owned(),
            socket_path: socket_path.to_path_buf(),
        };
    }
}

impl Drop for PrivateBus {
    fn drop(
        &mut self,
    ) {
        let _ = self.daemon.kill();
        let _ = self.daemon.wait();
        let _ = std::fs::remove_file(&self.socket_path);
    }
}

/// What:
/// kills and reaps the player if the test fails before it ends it.
/// Why:
/// a failing test must leave no process of its own behind.
struct PlayerChild {
    /// The started player process.
    child: Child,
}

impl Drop for PlayerChild {
    fn drop(
        &mut self,
    ) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// What:
/// the names of the threads in the process `pid`,
/// read from `/proc`.
/// Why:
/// the thread's own name is the count the test checks,
/// and it is read from the running program rather than from a comment.
fn thread_names(pid: u32) -> Vec<String> {
    let task_folder: PathBuf = PathBuf::from(format!("/proc/{pid}/task"));
    let Ok(entries) = std::fs::read_dir(task_folder) else {
        return Vec::new();
    };
    let mut names: Vec<String> = Vec::new();
    for entry in entries.flatten() {
        let comm: PathBuf = entry.path().join("comm");
        if let Ok(text) = std::fs::read_to_string(comm) {
            names.push(text.trim().to_owned());
        }
    }
    return names;
}

/// What:
/// makes a fresh folder for one test under the build's test temporary folder.
/// Why:
/// the bus socket and the player's log belong to this test alone and expire with the build's target folder.
fn test_folder() -> PathBuf {
    let folder: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "fonts-beside-start-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("the clock is after the Unix epoch")
            .as_nanos()
    ));
    std::fs::create_dir_all(&folder).expect("the test folder is made");
    return folder;
}

/// What:
/// starts the player in `folder` with a private bus,
/// a fresh home and a stand-in display socket.
/// Why:
/// this is the same start a person makes,
/// with the display held still at the first connection so the test can look at the threads.
fn start_player(
    folder: &Path,
    bus_address: &str,
    wayland_socket: &Path,
) -> PlayerChild {
    let home: PathBuf = folder.join("home");
    let runtime: PathBuf = folder.join("runtime");
    for path in [
        &home,
        &runtime,
        &home.join(".config"),
        &home.join(".cache"),
        &home.join(".local/share"),
        &home.join(".local/state"),
    ] {
        std::fs::create_dir_all(path).expect("the test's session folder is made");
    }
    let log: File = File::create(folder.join("player.log")).expect("the player's log is made");
    let child: Child = Command::new(env!("CARGO_BIN_EXE_music-player"))
        .env_clear()
        .env(
            "PATH",
            std::env::var_os("PATH").expect("the test runner has PATH"),
        )
        .env("HOME", &home)
        .env("XDG_RUNTIME_DIR", &runtime)
        .env("XDG_CONFIG_HOME", home.join(".config"))
        .env("XDG_CACHE_HOME", home.join(".cache"))
        .env("XDG_DATA_HOME", home.join(".local/share"))
        .env("XDG_STATE_HOME", home.join(".local/state"))
        .env("LANG", "C.UTF-8")
        .env("WAYLAND_DISPLAY", wayland_socket)
        .env("DBUS_SESSION_BUS_ADDRESS", bus_address)
        .env("SLINT_BACKEND", "software")
        .env("RUST_LOG", "info")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(log))
        .spawn()
        .expect("the music player starts");
    return PlayerChild {
        child,
    };
}

/// What:
/// counts the player's threads while its start waits for the display.
/// Why:
/// a person gets the window sooner when Slint's font discovery runs on a thread of its own;
/// the thread's presence during the display wait is what this test can count without any timing.
#[test]
fn the_font_collection_is_read_on_a_thread_beside_the_window_start() {
    let folder: PathBuf = test_folder();
    let bus_socket: PathBuf = folder.join("bus.sock");
    let bus: PrivateBus = PrivateBus::start(&folder, &bus_socket);
    let wayland_socket: PathBuf = folder.join("wayland-test");
    let display: UnixListener = UnixListener::bind(&wayland_socket).expect("the display socket is bound");
    display
        .set_nonblocking(true)
        .expect("the display socket can be looked at without waiting");
    let mut player: PlayerChild = start_player(&folder, &bus.address, &wayland_socket);
    let pid: u32 = player.child.id();
    let deadline: Instant = Instant::now() + START_LIMIT;
    let mut connection: Option<UnixStream> = None;
    let mut saw_font_thread: bool = false;
    loop {
        if connection.is_none()
            && let Ok((stream, _)) = display.accept()
        {
            connection = Some(stream);
        }
        if thread_names(pid)
            .iter()
            .any(|name| return name == FONT_THREAD_NAME)
        {
            saw_font_thread = true;
            break;
        }
        if let Some(status) = player.child.try_wait().expect("the player can be asked") {
            let log: String = std::fs::read_to_string(folder.join("player.log")).unwrap_or_default();
            panic!("the player ended ({status:?}) before the font thread appeared; it wrote:\n{log}");
        }
        if Instant::now() >= deadline {
            break;
        }
        std::thread::sleep(LOOK_EVERY);
    }
    assert!(
        saw_font_thread,
        "the player read its fonts without a `{FONT_THREAD_NAME}` thread within {START_LIMIT:?}; it wrote:\n{}",
        std::fs::read_to_string(folder.join("player.log")).unwrap_or_default()
    );
    drop(connection);
}
