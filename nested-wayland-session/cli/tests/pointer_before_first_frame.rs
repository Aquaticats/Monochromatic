//! Pointer commands sent before a hosted window has drawn its first frame answer `err`.
//!
//! The test runs the real compositor headless and hosts `fixtures/late_first_frame_client.py`,
//!  which creates its window and draws only when told to.
//!  It needs `python3` and a software EGL renderer,
//!  and reaches no desktop:
//!  the runtime directory is its own.

use monochromatic_empty_home as _;

/// Failure messages carry what was being done.
use anyhow::{
    Context,
    Result,
    ensure,
};
/// The control socket is line based;
/// the compositor and its client are child processes.
use std::{
    fs,
    io::{
        BufRead,
        BufReader,
        Write,
    },
    os::unix::net::UnixStream,
    path::{
        Path,
        PathBuf,
    },
    process::{
        Child,
        Command,
        Stdio,
    },
    time::{
        Duration,
        Instant,
    },
};

/// How long any one wait for the session may take before the test gives up.
/// It bounds a hang only:
/// every wait ends on the condition itself.
const WAIT_BOUND: Duration = Duration::from_secs(60);

/// The pause between two looks at a condition.
const LOOK_AGAIN: Duration = Duration::from_millis(10);

/// Every verb that sends the pointer somewhere,
/// with the point inside the window.
const POINTER_REQUESTS: &[&str] = &[
    "click 100 100",
    "click 100 100 count=2",
    "click 100 100 mods=ctrl",
    "move 100 100",
    "button down",
    "button up",
    "drag 100 100 200 100 steps=2",
    "wheel 100 100 0 1",
    "wheel 100 100 0 1 mods=ctrl",
    "scroll 100 100 0 20",
];

/// One headless compositor with its private directory,
/// killed when the test ends.
struct Session {
    /// The compositor process.
    compositor: Child,
    /// The runtime directory,
    /// the control socket and the client's log.
    directory: PathBuf,
}

/// Ends the compositor and removes the directory also when an assertion failed.
impl Drop for Session {
    fn drop(&mut self) {
        // The process may have ended already; neither failure changes the verdict.
        let _ = self.compositor.kill();
        let _ = self.compositor.wait();
        let _ = fs::remove_dir_all(&self.directory);
    }
}

/// Start the compositor hosting the late client.
fn start() -> Result<Session> {
    // The per-user runtime directory is short enough for a socket path, which the build directory is not.
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").context("XDG_RUNTIME_DIR is not set")?;
    let directory = PathBuf::from(runtime).join(format!("nws-first-frame-{}", std::process::id()));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).context("making the private directory")?;
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/late_first_frame_client.py");
    let log =
        fs::File::create(directory.join("session.log")).context("creating the session log")?;
    let compositor = Command::new(env!("CARGO_BIN_EXE_monochromatic-nested-wayland-session"))
        .args(["--headless", "--gpu", "software", "--socket"])
        .arg(directory.join("control"))
        .args(["--", "python3"])
        .arg(fixture)
        .arg(&directory)
        .env("XDG_RUNTIME_DIR", &directory)
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(log)
        .spawn()
        .context("starting the compositor")?;
    return Ok(Session {
        compositor,
        directory,
    });
}

/// Send one request line and read the one reply line.
fn ask(
    session: &Session,
    request: &str,
) -> Result<String> {
    let mut stream = UnixStream::connect(session.directory.join("control"))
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

/// What the client has logged so far.
fn client_log(session: &Session) -> String {
    return fs::read_to_string(session.directory.join("events.log")).unwrap_or_default();
}

/// Wait until the client has logged a line.
fn wait_for_line(
    session: &Session,
    wanted: &str,
) -> Result<()> {
    let deadline = Instant::now() + WAIT_BOUND;
    while !client_log(session)
        .lines()
        .any(|line| return line == wanted)
    {
        ensure!(
            Instant::now() < deadline,
            "the client never logged {wanted:?}; its log: {:?}; the session log: {}",
            client_log(session),
            fs::read_to_string(session.directory.join("session.log")).unwrap_or_default()
        );
        std::thread::sleep(LOOK_AGAIN);
    }
    return Ok(());
}

/// Before the first frame every pointer verb is refused and nothing reaches the client;
/// after it each is delivered.
#[test]
fn pointer_requests_before_the_first_frame_are_refused() -> Result<()> {
    let session = start()?;
    // The client's line proves that its window exists, unmapped, and that the compositor serves it.
    wait_for_line(&session, "waiting")?;
    assert_eq!(ask(&session, "windows")?, "ok 0");
    let mut not_refused: Vec<String> = Vec::new();
    for request in POINTER_REQUESTS {
        let reply = ask(&session, request)?;
        if !(reply.starts_with("err no nested client surface at ")
            && reply.contains("nothing was sent to the client"))
        {
            not_refused.push(format!("{request} -> {reply}"));
        }
    }
    assert!(
        not_refused.is_empty(),
        "not refused before the first frame: {not_refused:#?}"
    );

    fs::write(session.directory.join("draw"), "").context("telling the client to draw")?;
    wait_for_line(&session, "drawn")?;
    let log = client_log(&session);
    let (before, _after) = log
        .split_once("drawing\n")
        .context("the client logs when it starts to draw")?;
    assert_eq!(
        before, "waiting\n",
        "input reached the client before its first frame"
    );
    assert!(ask(&session, "windows")?.starts_with("ok 1 "));

    for request in POINTER_REQUESTS {
        // `button up` answers for the press that `button down` made just before it.
        assert_eq!(ask(&session, request)?, "ok", "{request}");
    }
    // The last request is a touchpad scroll, so its axis event follows everything else.
    wait_for_line(&session, "axis")?;
    // Left button, evdev code 272: click 1, double click 2, modified click 1, button 1, drag 1.
    let presses = client_log(&session)
        .lines()
        .filter(|line| return *line == "button 272 1")
        .count();
    assert_eq!(presses, 6, "{}", client_log(&session));

    // Beside every window, while one is mapped, the pointer may leave it: these answer as before.
    for request in [
        "click 5000 5000",
        "move 5000 5000",
        "button down",
        "button up",
        "drag 5000 5000 5100 5000 steps=1",
    ] {
        assert_eq!(ask(&session, request)?, "ok", "{request}");
    }
    assert!(ask(&session, "wheel 5000 5000 0 1")?.starts_with("err no nested client surface at "));
    assert_eq!(ask(&session, "quit")?, "ok");
    return Ok(());
}
