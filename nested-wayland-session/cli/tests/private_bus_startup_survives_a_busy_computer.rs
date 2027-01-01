//! A private bus that answers late still starts the session.
//!
//! The session runs the real headless compositor with `--color-scheme dark`,
//!  which makes it
//!  start its private `dbus-daemon`.
//! A stand-in `dbus-daemon` on `PATH` waits before running the real daemon,
//!  the delay a busy computer can make real.
//! The test then requires the session to answer on its control socket.

use monochromatic_empty_home as _;

/// Failure messages carry what was being done.
use anyhow::{
    Context,
    Result,
    bail,
};
/// The compositor and its log are files and child processes.
use std::{
    fs,
    io::{
        BufRead,
        BufReader,
        Write,
    },
    os::unix::{
        fs::PermissionsExt,
        net::UnixStream,
    },
    path::{
        Path,
        PathBuf,
    },
    process::{
        Child,
        Command,
        Stdio,
    },
    sync::atomic::{
        AtomicU64,
        Ordering,
    },
    time::{
        Duration,
        Instant,
    },
};

/// How long one wait for the session may take.
const WAIT_BOUND: Duration = Duration::from_secs(60);

/// Pause between looks at a condition.
const LOOK_AGAIN: Duration = Duration::from_millis(25);

/// How long the stand-in bus waits before answering.
/// It is longer than the two-second limit that failed a busy computer and short enough for one test.
const SLOW_BUS_ANSWER: Duration = Duration::from_secs(3);

/// Environment variable carrying the stand-in's delay in seconds.
const SLOW_BUS_SECONDS: &str = "MONOCHROMATIC_SLOW_DBUS_SECONDS";

/// Environment variable carrying the real `dbus-daemon` path.
const SLOW_DBUS_REAL: &str = "MONOCHROMATIC_SLOW_DBUS_REAL";

/// Sequence number keeping test folders apart.
static TEST_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// One running headless session,
/// its folders and its log.
struct Session {
    /// The compositor process.
    compositor: Child,
    /// The session's runtime directory.
    runtime: PathBuf,
    /// The session's private HOME and XDG folders.
    home: PathBuf,
    /// The session's log,
    /// holding the compositor's own error.
    log_path: PathBuf,
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.compositor.kill();
        let _ = self.compositor.wait();
        let _ = fs::remove_dir_all(&self.runtime);
        let _ = fs::remove_dir_all(&self.home);
    }
}

/// Finds one program on the caller's PATH.
fn find_program(name: &str) -> Result<PathBuf> {
    let path = std::env::var_os("PATH").context("PATH is not set")?;
    for folder in std::env::split_paths(&path) {
        let candidate = folder.join(name);
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    bail!("{name} is not on PATH");
}

/// Makes a folder holding an executable copy of the Python stand-in named `dbus-daemon`.
fn write_slow_daemon(directory: &Path) -> Result<()> {
    fs::create_dir_all(directory).context("making the stand-in folder")?;
    let fixture =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/slow_dbus_daemon.py");
    let wrapper = directory.join("dbus-daemon");
    fs::copy(&fixture, &wrapper).context("copying the slow dbus-daemon stand-in")?;
    fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o755))
        .context("making the slow dbus-daemon stand-in executable")?;
    return Ok(());
}

/// Picks the shortest available per-user runtime folder,
/// where the private bus socket fits.
fn short_runtime_base() -> Result<PathBuf> {
    let uid = unsafe { libc::getuid() };
    let desktop_runtime = PathBuf::from(format!("/run/user/{uid}"));
    if desktop_runtime.is_dir() {
        return Ok(desktop_runtime);
    }
    let configured = std::env::var_os("XDG_RUNTIME_DIR").context("XDG_RUNTIME_DIR is not set")?;
    return Ok(PathBuf::from(configured));
}

/// Starts the session with the slow `dbus-daemon` first on PATH.
fn start(real_daemon: &Path) -> Result<Session> {
    let runtime_base = short_runtime_base()?;
    let sequence = TEST_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let runtime = runtime_base.join(format!("nws-sb{sequence}"));
    let _ = fs::remove_dir_all(&runtime);
    fs::create_dir_all(&runtime).context("making the test runtime directory")?;
    let wrapper_directory = runtime.join("bin");
    write_slow_daemon(&wrapper_directory)?;
    let home = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "nws-slow-bus-home-{}-{sequence}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&home);
    for sub in ["home", "config", "data", "cache"] {
        fs::create_dir_all(home.join(sub)).context("making the test home")?;
    }
    let log_path = runtime.join("session.log");
    let log = fs::File::create(&log_path).context("creating the session log")?;
    let original_path = std::env::var_os("PATH").context("PATH is not set")?;
    let mut search_path = std::ffi::OsString::from(format!("{}:", wrapper_directory.display()));
    search_path.push(original_path);
    let mut command = Command::new(env!("CARGO_BIN_EXE_monochromatic-nested-wayland-session"));
    command
        .arg("--headless")
        .arg("--gpu")
        .arg("software")
        .arg("--size")
        .arg("640x360")
        .arg("--socket")
        .arg(runtime.join("c"))
        .arg("--color-scheme")
        .arg("dark")
        .arg("--")
        .arg("/bin/sleep")
        .arg("60");
    let compositor = command
        .env("PATH", search_path)
        .env("XDG_RUNTIME_DIR", &runtime)
        .env("HOME", home.join("home"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_CACHE_HOME", home.join("cache"))
        .env("LC_ALL", "C.UTF-8")
        .env("LANG", "C.UTF-8")
        .env(SLOW_BUS_SECONDS, SLOW_BUS_ANSWER.as_secs().to_string())
        .env(SLOW_DBUS_REAL, real_daemon.as_os_str())
        .env_remove("DISPLAY")
        .env_remove("XAUTHORITY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .env_remove("DBUS_STARTER_ADDRESS")
        .env_remove("DBUS_STARTER_BUS_TYPE")
        .stdin(Stdio::null())
        .stdout(log.try_clone().context("duplicating the session log")?)
        .stderr(log)
        .spawn()
        .context("starting the compositor")?;
    return Ok(Session {
        compositor,
        runtime,
        home,
        log_path,
    });
}

/// Sends one request line and reads the one reply line.
fn ask(
    session: &Session,
    request: &str,
) -> Result<String> {
    let mut stream = UnixStream::connect(session.runtime.join("c"))
        .context("connecting to the control socket")?;
    stream
        .set_read_timeout(Some(WAIT_BOUND))
        .context("bounding the reply wait")?;
    writeln!(stream, "{request}").context("writing the request")?;
    let mut reply = String::new();
    BufReader::new(stream)
        .read_line(&mut reply)
        .context("reading the reply")?;
    return Ok(reply.trim_end().to_string());
}

/// Reads the session log for a failure message.
fn session_log(session: &Session) -> String {
    return fs::read_to_string(&session.log_path).unwrap_or_default();
}

/// A private bus that answers several seconds late still lets the session start and answer.
#[test]
fn a_private_bus_that_answers_late_still_starts_the_session() -> Result<()> {
    let real_daemon = find_program("dbus-daemon")?;
    let mut session = start(&real_daemon)?;
    let started = Instant::now();
    let deadline = Instant::now() + WAIT_BOUND;
    loop {
        if let Ok(reply) = ask(&session, "ping")
            && reply == "ok"
        {
            break;
        }
        if let Some(status) = session
            .compositor
            .try_wait()
            .context("asking whether the session still runs")?
        {
            let log = session_log(&session);
            bail!(
                "the session ended ({status}) after {:?} before its private bus answered; session log:\n{log}",
                started.elapsed()
            );
        }
        if Instant::now() >= deadline {
            let log = session_log(&session);
            bail!("timed out waiting for the session's private bus; session log:\n{log}");
        }
        std::thread::sleep(LOOK_AGAIN);
    }
    let elapsed = started.elapsed();
    assert!(
        elapsed >= SLOW_BUS_ANSWER,
        "the session answered after {elapsed:?}, before the stand-in bus's {SLOW_BUS_ANSWER:?} delay"
    );
    return Ok(());
}
