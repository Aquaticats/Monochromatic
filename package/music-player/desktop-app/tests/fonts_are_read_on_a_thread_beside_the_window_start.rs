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
/// The descriptor number of the display connection handed to the player.
use std::os::fd::{
    AsRawFd,
    OwnedFd,
};
/// The connected socket pair that stands in for the display.
use std::os::unix::net::UnixStream;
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

/// How many bytes Linux keeps of a thread's name in `/proc/<pid>/task/<tid>/comm`.
/// What:
/// the kernel's `TASK_COMM_LEN` limit,
/// one less than 16 for its null terminator.
/// Why:
/// the test reads thread names from `/proc`,
/// and Linux cuts `slint-font-collection` to these
/// bytes there,
/// so matching the full name would never see the thread.
const LINUX_COMM_BYTES: usize = 15;

/// The thread name as Linux shows it in `/proc`.
/// What:
/// the first 15 bytes of `FONT_THREAD_NAME`.
/// Why:
/// `/proc/<pid>/task/<tid>/comm` holds only that much.
const FONT_THREAD_COMM: &str = &FONT_THREAD_NAME.as_bytes()[..LINUX_COMM_BYTES];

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
}

impl PrivateBus {
    /// What:
    /// starts a session bus on an abstract socket,
    /// so no socket file has to fit a path limit.
    /// Why:
    /// the player needs a bus that answers its name request so it reaches the window-system step,
    /// and the test's build folder is longer than a socket path may be.
    fn start() -> PrivateBus {
        let mut daemon: Child = Command::new("dbus-daemon")
            .args([
                "--session",
                "--nofork",
                "--print-address",
                "--address=unix:tmpdir=/tmp",
            ])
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
        };
    }
}

impl Drop for PrivateBus {
    fn drop(
        &mut self,
    ) {
        let _ = self.daemon.kill();
        let _ = self.daemon.wait();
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
    display_fd: i32,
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
        .env("WAYLAND_SOCKET", display_fd.to_string())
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
    let bus: PrivateBus = PrivateBus::start();
    let (display, child_display): (UnixStream, UnixStream) =
        UnixStream::pair().expect("the stand-in display socket pair is made");
    let child_descriptor: OwnedFd = child_display.into();
    let display_fd: i32 = child_descriptor.as_raw_fd();
    let cleared: i32 = unsafe { libc::fcntl(display_fd, libc::F_SETFD, 0) };
    assert!(
        cleared >= 0,
        "the stand-in display descriptor lost close-on-exec: {}",
        std::io::Error::last_os_error()
    );
    let mut player: PlayerChild = start_player(&folder, &bus.address, display_fd);
    drop(child_descriptor);
    let pid: u32 = player.child.id();
    let deadline: Instant = Instant::now() + START_LIMIT;
    let mut saw_font_thread: bool = false;
    loop {
        if thread_names(pid)
            .iter()
            .any(|name| return name == FONT_THREAD_COMM)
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
    drop(display);
}
