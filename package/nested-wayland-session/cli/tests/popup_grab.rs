//! An xdg_popup that asks for the keyboard grab gets the keys,
//! and the window gets them back when the popup closes.
//!
//! Each test runs the real compositor headless with the software renderer and hosts the small
//! C client in `tests/fixtures/popup_grab_client.c`.
//! The session gets its own short runtime directory and HOME and never touches the owner's
//! display or session bus.
//! In TS you'd write (pseudocode):
//! ```ts
//! // A test that starts the compositor and checks which surface gets keys.
//! ```

/// Gives this test binary an empty home and its own runtime directory before main.
use monochromatic_empty_home as _;

/// Failure messages carry what was being done.
/// What:
///     `anyhow` supplies `Context`,
/// `Result`,
/// `ensure` and `bail`.
/// Why:
///     A failed wait or a missing log line names the step and the whole session log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import assert from 'node:assert/strict';
/// ```
use anyhow::{
    Context,
    Result,
    bail,
    ensure,
};

/// The test reads a screenshot as pixels to prove the popup is drawn on top of the window.
/// What:
///     `image` decodes the PNG the compositor writes.
/// Why:
///     A screenshot is how a person sees the popup;
/// checking a pixel proves it reached the screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in PNG decoder; an image library would be imported.
/// ```
use image::GenericImageView;

/// File and process types the test needs.
/// What:
///     `BufRead` and `BufReader` read one answer line from the Unix socket,
///     `Write` sends the request line,
///     `UnixStream` connects to the control socket,
///     `fs` creates and reads the session log,
///     `Path` and `PathBuf` name folders and files,
///     `Child`,
/// `Command` and `Stdio` run the compositor,
///     `Duration` and `Instant` bound every wait.
/// Why:
///     The test drives the real binary over its control socket and reads the client's log file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import net from 'node:net'; import fs from 'node:fs'; import { spawn } from 'node:child_process';
/// ```
use std::{
    fs,
    io::{
        BufRead,
        BufReader,
        Write,
    },
    os::unix::net::UnixStream,
    path::PathBuf,
    process::{
        Child,
        Command,
        Stdio,
    },
    sync::{
        OnceLock,
        atomic::{
            AtomicU64,
            Ordering,
        },
    },
    time::{
        Duration,
        Instant,
    },
};

/// How long any one wait for the session may take before the test gives up.
/// What:
///     `WAIT_BOUND` is a 60-second span.
/// Why:
///     It bounds a hang only;
/// every wait ends on the condition itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAIT_BOUND = 60_000;
/// ```
const WAIT_BOUND: Duration = Duration::from_secs(60);

/// Pause between two looks at a condition.
/// What:
///     `LOOK_AGAIN` is a 10-millisecond span.
/// Why:
///     The compositor and client answer in milliseconds;
/// polling faster only burns CPU.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOOK_AGAIN = 10;
/// ```
const LOOK_AGAIN: Duration = Duration::from_millis(10);

/// Sequence number for test runtime directories.
/// What:
///     `TEST_SEQUENCE` hands each session a unique short folder name.
/// Why:
///     A socket path must stay under the 107-byte Unix limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let testSequence = 0;
/// ```
static TEST_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// The colour the client paints the window.
/// What:
///     `WINDOW_COLOUR` is the RGB value of `0xFF204060` in the fixture's XRGB buffer.
/// Why:
///     The screenshot check recognises the window by these three channels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOW_COLOUR = [0x20, 0x40, 0x60];
/// ```
const WINDOW_COLOUR: [u8; 3] = [0x20, 0x40, 0x60];

/// The colour the client paints the popup.
/// What:
///     `POPUP_COLOUR` is the RGB value of `0xFFE0C040` in the fixture's XRGB buffer.
/// Why:
///     The screenshot check proves the popup is drawn over the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POPUP_COLOUR = [0xe0, 0xc0, 0x40];
/// ```
const POPUP_COLOUR: [u8; 3] = [0xe0, 0xc0, 0x40];

/// The built C client's path,
/// compiled once in each test process.
/// What:
///     `client_binary` runs `wayland-scanner` and `gcc` once and keeps the finished program's path in a
///     `OnceLock` for every test in this binary.
/// Why:
///     nextest starts a process for every test,
/// and building in a folder of its own avoids one test
///     emptying generated headers another is compiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let clientPath: string | undefined;
/// function clientBinary(): string { /* compile once */ }
/// ```
fn client_binary() -> Result<PathBuf> {
    // What:     `static CLIENT: OnceLock<PathBuf> = OnceLock::new();` holds the one built path.
    // Why:      Two tests in one process share the same finished binary.
    static CLIENT: OnceLock<PathBuf> = OnceLock::new();
    // What:     `if let Some(path) = CLIENT.get() { return Ok(path.clone()); }` is the cached path branch.
    // Why:      Compiling again would waste time and race over the shared file.
    if let Some(path) = CLIENT.get() {
        return Ok(path.clone());
    }
    // What:     `PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("nws-popup-grab-client")` names the shared build folder.
    // Why:      All test processes can move their finished binary into it.
    let shared = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("nws-popup-grab-client");
    // What:     `shared.join(std::process::id().to_string())` gives this process its own scratch build folder.
    // Why:      Another test process compiling at the same moment must not replace these headers.
    let root = shared.join(std::process::id().to_string());
    // What:     `fs::create_dir_all(&root)` makes that folder, creating parents as needed.
    // Why:      The compiler writes generated headers and the binary there.
    fs::create_dir_all(&root).context("creating the client build directory")?;
    // What:     `PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")` is the fixtures folder.
    // Why:      The xdg-shell XML and the C client live beside the tests.
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    // What:     Two `run_tool` calls run `wayland-scanner client-header` and `wayland-scanner private-code`.
    // Why:      `gcc` needs the generated client header and protocol implementation.
    run_tool(
        "wayland-scanner",
        &[
            "client-header".to_string(),
            fixtures.join("xdg-shell.xml").display().to_string(),
            root.join("xdg-shell-client-protocol.h")
                .display()
                .to_string(),
        ],
    )?;
    run_tool(
        "wayland-scanner",
        &[
            "private-code".to_string(),
            fixtures.join("xdg-shell.xml").display().to_string(),
            root.join("xdg-shell-protocol.c").display().to_string(),
        ],
    )?;
    // What:     `let built = root.join("popup-grab-client");` names the compiler's output.
    // Why:      The test runs this executable as the hosted client.
    let built = root.join("popup-grab-client");
    // What:     `Command::new("gcc")...status()?` compiles the C fixture against libwayland-client.
    // Why:      The client speaks xdg-shell through the generated protocol code.
    let status = Command::new("gcc")
        .arg("-O2")
        .arg("-I")
        .arg(&root)
        .arg(fixtures.join("popup_grab_client.c"))
        .arg(root.join("xdg-shell-protocol.c"))
        .arg("-o")
        .arg(&built)
        .arg("-lwayland-client")
        .status()
        .context("compiling the small popup-grab client")?;
    // What:     `if !status.success() { bail!(...); }` stops on a failed compile.
    // Why:      A missing compiler error must name the fixture rather than fail later with a missing binary.
    if !status.success() {
        bail!("compiling the small popup-grab client failed: {status}");
    }
    // What:     `let binary = shared.join("popup-grab-client");` is the final shared path.
    // Why:      A rename puts the finished program there atomically for other test processes.
    let binary = shared.join("popup-grab-client");
    // What:     `fs::rename(&built, &binary)?` moves the program into place.
    // Why:      No test can see a half-written executable.
    fs::rename(&built, &binary).context("moving the finished client into place")?;
    // What:     `fs::remove_dir_all(&root)?` removes this process's scratch folder.
    // Why:      Only the finished binary needs to remain.
    fs::remove_dir_all(&root).context("removing the client build directory")?;
    // What:     `let _ = CLIENT.set(binary.clone());` stores the path for later tests in this process.
    // Why:      `set` returns the value if another thread already set it, so the result is ignored.
    let _ = CLIENT.set(binary.clone());
    // What:     `return Ok(binary);` hands the path back to the test.
    // Why:      The caller passes it to the compositor as its hosted program.
    return Ok(binary);
}

/// Run one build helper and fail naming it when it does not succeed.
/// What:
///     `run_tool` starts `program` with `arguments` and checks its status.
/// Why:
///     Both `wayland-scanner` and `gcc` failures need the tool's name in the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runTool(program: string, arguments: string[]): void { execFileSync(program, arguments); }
/// ```
fn run_tool(
    program: &str,
    arguments: &[String],
) -> Result<()> {
    // What:     `let status = Command::new(program).args(arguments).status().with_context(...)?;`
    //           starts the tool and waits for it.
    // Why:      The scanner and compiler must finish before the next step reads their output.
    let status = Command::new(program)
        .args(arguments)
        .status()
        .with_context(|| format!("running {program}"))?;
    // What:     `if !status.success() { bail!("{program} failed: {status}"); }` fails on a nonzero exit.
    // Why:      A failed scanner or compiler leaves missing or broken files.
    if !status.success() {
        bail!("{program} failed: {status}");
    }
    return Ok(());
}

/// One running headless session and the disposable folder it owns.
/// What:
///     `Session` holds the compositor process and its runtime directory.
/// Why:
///     Normal test end and an assertion failure both destroy the compositor and remove its folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Session { compositor: ChildProcess; directory: string; }
/// ```
struct Session {
    /// The compositor process.
    compositor: Child,
    /// The short runtime directory that holds the control socket and the session log.
    directory: PathBuf,
}

/// Stops the compositor and removes the session folder also when an assertion failed.
/// What:
///     `impl Drop for Session` kills and waits for the child and removes its folder.
/// Why:
///     A failed red run must leave no compositor or hosted client behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.on exit cleanup
/// ```
impl Drop for Session {
    /// Kills the compositor,
    /// reaps it and deletes the temporary directory.
    /// What:
    ///     `kill()` and `wait()` stop the process,
    /// and `remove_dir_all` deletes the folder.
    /// Why:
    ///     The Wayland socket closes,
    /// which makes the hosted client's dispatch loop end.
    fn drop(&mut self) {
        // What:     `let _ = self.compositor.kill();` sends SIGKILL; the result is ignored if it already exited.
        // Why:      The test is over whatever the verdict was.
        let _ = self.compositor.kill();
        // What:     `let _ = self.compositor.wait();` reaps the child so no zombie remains.
        // Why:      The session's process must be gone.
        let _ = self.compositor.wait();
        // What:     `let _ = fs::remove_dir_all(&self.directory);` deletes the runtime folder.
        // Why:      Every test gets a fresh folder and sockets are removed.
        let _ = fs::remove_dir_all(&self.directory);
    }
}

/// Start one headless session hosting the popup client.
/// What:
///     `start(grab)` makes a short runtime folder,
/// starts the compositor with `--headless --gpu software`
///     and passes `--no-grab` to the client when `grab` is false.
/// Why:
///     The real compositor binary serves the real control socket;
/// the small client opens the popup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function start(grab: boolean): Session { /* spawn compositor */ }
/// ```
fn start(grab: bool) -> Result<Session> {
    // What:     `let client = client_binary()?;` compiles or fetches the small C client.
    // Why:      The compositor starts it as its hosted program.
    let client = client_binary()?;
    // What:     `let runtime_base = std::env::var_os("XDG_RUNTIME_DIR").context("...")?;` reads the short runtime root empty-home gave this process.
    // Why:      Wayland sockets must sit in a short path.
    let runtime_base = std::env::var_os("XDG_RUNTIME_DIR").context("XDG_RUNTIME_DIR is not set")?;
    // What:     `let sequence = TEST_SEQUENCE.fetch_add(1, Ordering::Relaxed);` reserves a number for this session.
    // Why:      Two tests starting together need different folder names.
    let sequence = TEST_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    // What:     `let runtime = PathBuf::from(runtime_base).join(format!("p{sequence}"));` is this session's runtime folder.
    // Why:      The control socket is `<runtime>/c`, short enough for `sun_path`.
    let runtime = PathBuf::from(runtime_base).join(format!("p{sequence}"));
    // What:     `let _ = fs::remove_dir_all(&runtime);` removes a folder a killed run left behind.
    // Why:      The number could be reused after a process number wraps.
    let _ = fs::remove_dir_all(&runtime);
    // What:     `fs::create_dir_all(&runtime).context("making the test directory")?;` creates it.
    // Why:      The compositor creates its Wayland socket and the test creates the control socket there.
    fs::create_dir_all(&runtime).context("making the test directory")?;
    // What:     `let home = runtime.join("h"); fs::create_dir_all(&home)?;` gives the client its own empty HOME.
    // Why:      Nothing it runs may read the owner's settings.
    let home = runtime.join("h");
    fs::create_dir_all(&home).context("making the test home")?;
    // What:     `let log_path = home.join("session.log"); let log = fs::File::create(&log_path)?;` opens the log file.
    // Why:      The compositor and the hosted client both write their lines there.
    let log_path = home.join("session.log");
    let log = fs::File::create(&log_path).context("creating the session log")?;
    // What:     `let mut command = Command::new(env!("CARGO_BIN_EXE_monochromatic-nested-wayland-session"));` names the built compositor.
    // Why:      The test runs the real binary that was just built.
    let mut command = Command::new(env!("CARGO_BIN_EXE_monochromatic-nested-wayland-session"));
    // What:     `command.arg("--headless").arg("--gpu").arg("software").arg("--size").arg("400x300").arg("--socket").arg(runtime.join("c"));`
    //           selects the headless software renderer, the 400 by 300 screen and the control socket.
    // Why:      The screen is larger than the 320 by 240 window, leaving an empty corner for an outside press.
    command
        .arg("--headless")
        .arg("--gpu")
        .arg("software")
        .arg("--size")
        .arg("400x300")
        .arg("--socket")
        .arg(runtime.join("c"));
    // What:     `command.arg("--").arg(&client);` sets the hosted program to the compiled C client.
    // Why:      Its events are the app side of what the compositor did.
    command.arg("--").arg(&client);
    // What:     `if !grab { command.arg("--no-grab"); }` tells the client not to request the popup grab.
    // Why:      The second test needs a popup that leaves the keyboard on the window.
    if !grab {
        command.arg("--no-grab");
    }
    // What:     `.env("XDG_RUNTIME_DIR", &runtime).env("HOME", &home)` gives the compositor and client disposable folders.
    // Why:      The Wayland socket lands there and no real home is read.
    command.env("XDG_RUNTIME_DIR", &runtime).env("HOME", &home);
    // What:     The chain of `env_remove` calls removes parent display and session bus variables.
    // Why:      Nothing opened a window or spoke to a service manager may use the owner's desktop.
    command
        .env_remove("DISPLAY")
        .env_remove("XAUTHORITY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .env_remove("DBUS_STARTER_ADDRESS")
        .env_remove("DBUS_STARTER_BUS_TYPE");
    // What:     `.stdin(Stdio::null()).stdout(log.try_clone()?).stderr(log)` gives the compositor a log file for both streams.
    // Why:      The hosted client inherits them, so its event lines land in the same file.
    let compositor = command
        .stdin(Stdio::null())
        .stdout(log.try_clone().context("duplicating the session log")?)
        .stderr(log)
        .spawn()
        .context("starting the compositor")?;
    // What:     `return Ok(Session { compositor, directory: runtime });` hands the running session back.
    // Why:      The test asks the control socket and reads the log through it.
    return Ok(Session {
        compositor,
        directory: runtime,
    });
}

/// Send one request line and read the one reply line.
/// What:
///     `ask` connects to the session's control socket,
/// writes `request` and reads one line.
/// Why:
///     `key`,
/// `click` and `screenshot` are the compositor's real control protocol.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function ask(session: Session, request: string): Promise<string> { /* net socket */ }
/// ```
fn ask(
    session: &Session,
    request: &str,
) -> Result<String> {
    // What:     `let mut stream = UnixStream::connect(session.directory.join("c")).context(...)?;` opens the control socket.
    // Why:      Each command is one fresh connection to the compositor's control server.
    let mut stream = UnixStream::connect(session.directory.join("c"))
        .context("connecting to the control socket")?;
    // What:     `stream.set_read_timeout(Some(WAIT_BOUND))?` bounds the reply wait.
    // Why:      A silent compositor must fail the test instead of hanging.
    stream
        .set_read_timeout(Some(WAIT_BOUND))
        .context("bounding the reply wait")?;
    // What:     `writeln!(stream, "{request}").context("writing the request")?;` sends the line with its newline.
    // Why:      The control protocol is line based.
    writeln!(stream, "{request}").context("writing the request")?;
    // What:     `let mut reply = String::new();` holds the answer.
    // Why:      `read_line` appends into it.
    let mut reply = String::new();
    // What:     `BufReader::new(stream).read_line(&mut reply).context("reading the reply")?;` reads until the newline.
    // Why:      The compositor answers exactly one line per request.
    BufReader::new(stream)
        .read_line(&mut reply)
        .context("reading the reply")?;
    // What:     `return Ok(reply.trim_end().to_string());` returns the line without its terminator.
    // Why:      Callers compare it with `ok` or a worded answer.
    return Ok(reply.trim_end().to_string());
}

/// Read the session log,
/// including the hosted client's printed lines.
/// What:
///     `session_log` reads the whole log file and returns an empty string if it is not there yet.
/// Why:
///     Both buffered lines in a wait and the whole text in a failure message come from here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sessionLog(session: Session): string { return fs.readFileSync(log, 'utf8'); }
/// ```
fn session_log(session: &Session) -> String {
    // What:     `return fs::read_to_string(session.directory.join("h").join("session.log")).unwrap_or_default();`
    //           reads the file or answers an empty string when it has no content yet.
    // Why:      A wait probing before the first line must see an empty log rather than an error.
    return fs::read_to_string(session.directory.join("h").join("session.log")).unwrap_or_default();
}

/// Read the hosted client's event log.
/// What:
///     `client_lines` returns the lines the small client printed,
/// in order.
/// Why:
///     The client's lines prove which surface its keyboard focus is on and which keys arrived.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clientLines(session: Session): string[] { return sessionLog(session).split('\n'); }
/// ```
fn client_lines(session: &Session) -> Vec<String> {
    // What:     `let text = session_log(session);` reads the combined log.
    // Why:      One file holds compositor and client lines.
    let text = session_log(session);
    // What:     `return text.lines().map(str::to_string).collect();` splits it into owned lines.
    // Why:      Membership checks are simpler over a slice of lines.
    return text.lines().map(str::to_string).collect();
}

/// Wait until the client log holds a line equal to `wanted`.
/// What:
///     `wait_for_line` polls the log until one line matches exactly or the bound ends.
/// Why:
///     The client prints one line per event,
/// and a test waits on the event rather than sleeping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function waitForLine(session: Session, wanted: string): Promise<void> { /* poll */ }
/// ```
fn wait_for_line(
    session: &Session,
    wanted: &str,
) -> Result<()> {
    // What:     `let deadline = Instant::now() + WAIT_BOUND;` sets the time limit.
    // Why:      The loop must end even if the event never comes.
    let deadline = Instant::now() + WAIT_BOUND;
    // What:     `loop { ... }` repeats until the line appears or the deadline passes.
    // Why:      Client answers are asynchronous with the control reply.
    loop {
        // What:     `if client_lines(session).iter().any(|line| line == wanted) { return Ok(()); }`
        //           succeeds when one log line is the wanted line.
        // Why:      The wanted event has happened.
        if client_lines(session)
            .iter()
            .any(|line| return line.as_str() == wanted)
        {
            return Ok(());
        }
        // What:     `ensure!(Instant::now() < deadline, "...");` fails once the bound is reached.
        // Why:      The failure message carries the whole log so the missing event is visible.
        ensure!(
            Instant::now() < deadline,
            "the client never logged {wanted:?}; its log: {:?}; the session log: {}",
            client_lines(session),
            session_log(session)
        );
        // What:     `std::thread::sleep(LOOK_AGAIN);` pauses briefly before looking again.
        // Why:      Polling every 10 ms keeps the test responsive without burning CPU.
        std::thread::sleep(LOOK_AGAIN);
    }
}

/// Wait until the compositor lists one mapped window.
/// What:
///     `wait_for_window` asks `windows` until its answer starts with `ok 1 `.
/// Why:
///     A window is mapped once its client has committed a buffer,
/// and pointer clicks need a mapped window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function waitForWindow(session: Session): Promise<void> { /* poll windows */ }
/// ```
fn wait_for_window(session: &Session) -> Result<()> {
    // What:     `let deadline = Instant::now() + WAIT_BOUND;` sets the time limit.
    // Why:      The loop must end even if no window appears.
    let deadline = Instant::now() + WAIT_BOUND;
    // What:     `loop { ... }` asks `windows` until the answer lists one window.
    // Why:      The client's first commit and the compositor's processing are asynchronous.
    loop {
        // What:     `let listing = ask(session, "windows")?;` reads the window list over the control socket.
        // Why:      The answer proves whether the window is mapped yet.
        let listing = ask(session, "windows")?;
        // What:     `if listing.starts_with("ok 1 ") { return Ok(()); }` succeeds when one window is listed.
        // Why:      The client has a mapped surface the pointer can hit.
        if listing.starts_with("ok 1 ") {
            return Ok(());
        }
        // What:     `ensure!(Instant::now() < deadline, "...");` fails once the bound is reached.
        // Why:      The failure message carries the last listing and the whole session log.
        ensure!(
            Instant::now() < deadline,
            "no window appeared; last listing {listing:?}; session log: {}",
            session_log(session)
        );
        // What:     `std::thread::sleep(LOOK_AGAIN);` pauses briefly before looking again.
        // Why:      Polling every 10 ms keeps the test responsive without burning CPU.
        std::thread::sleep(LOOK_AGAIN);
    }
}

/// Wait until a screenshot pixel has the expected colour.
/// What:
///     `wait_for_pixel` asks the compositor for a screenshot,
/// decodes it and checks one RGB pixel.
/// Why:
///     A popup is shown in a screenshot as pixels;
/// the check proves the popup is drawn above the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function waitForPixel(session: Session, x: number, y: number, colour: number[]): Promise<void> { /* screenshot and poll */ }
/// ```
fn wait_for_pixel(
    session: &Session,
    x: u32,
    y: u32,
    expected: [u8; 3],
) -> Result<()> {
    // What:     `let path = session.directory.join("shot.png");` names the screenshot file.
    // Why:      The control command takes a path and writes a PNG there.
    let path = session.directory.join("shot.png");
    // What:     `let deadline = Instant::now() + WAIT_BOUND;` sets the time limit.
    // Why:      The client's committed buffer may take a frame to appear.
    let deadline = Instant::now() + WAIT_BOUND;
    // What:     `loop { ... }` takes screenshots until the pixel matches or the bound ends.
    // Why:      Compositor frame pacing is asynchronous with the control command.
    loop {
        // What:     `let reply = ask(session, &format!("screenshot {}", path.display()))?;` asks for one screenshot.
        // Why:      The compositor renders the current committed surfaces off screen.
        let reply = ask(session, &format!("screenshot {}", path.display()))?;
        // What:     `ensure!(reply == "ok", "screenshot answered {reply:?}");` fails unless the file was written.
        // Why:      A failed capture must be reported with its answer.
        ensure!(reply == "ok", "screenshot answered {reply:?}");
        // What:     `let image = image::open(&path).context("decoding the screenshot")?;` reads the PNG.
        // Why:      The test checks the pixel a person would see.
        let image = image::open(&path).context("decoding the screenshot")?;
        // What:     `let pixel = image.get_pixel(x, y);` reads the RGBA pixel at the requested coordinate.
        // Why:      A solid-colour area shows the surface's colour there.
        let pixel = image.get_pixel(x, y);
        // What:     `let same = ...` compares the three colour channels with a small tolerance.
        // Why:      GPU colour conversion allows a few levels of rounding.
        let same = pixel[0].abs_diff(expected[0]) <= 8
            && pixel[1].abs_diff(expected[1]) <= 8
            && pixel[2].abs_diff(expected[2]) <= 8;
        // What:     `if same { return Ok(()); }` succeeds on a matching pixel.
        // Why:      The expected surface is drawn at that point.
        if same {
            return Ok(());
        }
        // What:     `ensure!(Instant::now() < deadline, "...");` fails with the seen colour once the bound ends.
        // Why:      The message says what colour was actually there.
        ensure!(
            Instant::now() < deadline,
            "pixel ({x}, {y}) stayed [{}, {}, {}], expected {expected:?}; session log: {}",
            pixel[0],
            pixel[1],
            pixel[2],
            session_log(session)
        );
        // What:     `std::thread::sleep(LOOK_AGAIN);` pauses briefly before trying again.
        // Why:      The client's commit may arrive a frame later.
        std::thread::sleep(LOOK_AGAIN);
    }
}

/// Count lines equal to `wanted` in the client log.
/// What:
///     `count_lines` counts exact matches.
/// Why:
///     A test can prove no new press arrived after a click by comparing counts before and after.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const countLines = (session: Session, wanted: string) => clientLines(session).filter(x => x === wanted).length;
/// ```
fn count_lines(
    session: &Session,
    wanted: &str,
) -> usize {
    // What:     `let mut count = 0;` accumulates the matches.
    // Why:      `filter().count()` over a temporary vector is avoided for the dum-dum reader.
    let mut count = 0;
    // What:     `for line in client_lines(session) { if line == wanted { count += 1; } }` counts matches.
    // Why:      Each occurrence is one event the client printed.
    for line in client_lines(session) {
        if line == wanted {
            count += 1;
        }
    }
    // What:     `return count;` hands the count back.
    // Why:      The caller compares two counts.
    return count;
}

/// A grabbing popup gets the keys,
/// is drawn in a screenshot,
/// and returns the keyboard to the window when it closes.
/// What:
///     `a_grabbing_popup_gets_the_keys_and_the_window_gets_them_back` starts the compositor and client,
/// opens the popup by a
///     real click,
/// proves a key reaches the popup,
/// sees the popup in a screenshot,
/// closes it with Escape and proves the
///     next key reaches the window again.
/// Why:
///     This is what a person does with the music player's track menu:
/// right-click opens it,
/// keys move in it,
/// Escape closes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a grabbing popup gets the keys and the window gets them back', async () => { ... });
/// ```
#[test]
fn a_grabbing_popup_gets_the_keys_and_the_window_gets_them_back() -> Result<()> {
    // What:     `let session = start(true)?;` starts a session whose popup asks for the keyboard grab.
    // Why:      The test's subject is the explicit grab request.
    let session = start(true)?;
    // What:     `wait_for_line(&session, "window-ready")?;` waits for the client's first window frame.
    // Why:      Input before the first frame is refused by the compositor.
    wait_for_line(&session, "window-ready")?;
    // What:     `wait_for_line(&session, "keyboard-enter window")?;` waits for the window's first keyboard focus.
    // Why:      The test's baseline is keys reaching the window.
    wait_for_line(&session, "keyboard-enter window")?;
    // What:     `wait_for_window(&session)?;` waits for `windows` to list the mapped window.
    // Why:      A mapped window is what the pointer click can hit.
    wait_for_window(&session)?;
    // What:     `assert_eq!(ask(&session, "key a")?, "ok");` sends a key to the window.
    // Why:      The test proves the window receives keys before the popup opens.
    assert_eq!(ask(&session, "key a")?, "ok");
    // What:     `wait_for_line(&session, "key window 30 1")?;` waits for the pressed `a` on the window.
    // Why:      Evdev code 30 is `a`; state 1 is pressed.
    wait_for_line(&session, "key window 30 1")?;
    // What:     `assert_eq!(ask(&session, "click 50 50")?, "ok");` clicks the window to open the popup.
    // Why:      The client requests the grab in response to this real press.
    assert_eq!(ask(&session, "click 50 50")?, "ok");
    // What:     `wait_for_line(&session, "popup-created grab")?;` waits for the popup's grab request.
    // Why:      The fixture prints this right after calling `xdg_popup_grab`.
    wait_for_line(&session, "popup-created grab")?;
    // What:     `wait_for_line(&session, "popup-ready")?;` waits for the popup's first buffer commit.
    // Why:      A popup has an extent only after its first frame.
    wait_for_line(&session, "popup-ready")?;
    // What:     `wait_for_line(&session, "keyboard-enter popup")?;` waits for keyboard focus to move to the popup.
    // Why:      The topmost grabbing popup must get the keyboard.
    wait_for_line(&session, "keyboard-enter popup")?;
    // What:     `wait_for_pixel(&session, 260, 140, POPUP_COLOUR)?;` checks the popup's yellow area in a screenshot.
    // Why:      A person sees the menu drawn above the window, not only bookkeeping.
    wait_for_pixel(&session, 260, 140, POPUP_COLOUR)?;
    // What:     `wait_for_pixel(&session, 50, 50, WINDOW_COLOUR)?;` checks the window outside the popup stays blue.
    // Why:      The popup covers only its own rectangle.
    wait_for_pixel(&session, 50, 50, WINDOW_COLOUR)?;
    // What:     `assert_eq!(ask(&session, "key b")?, "ok");` sends a key while the popup is focused.
    // Why:      This is the failing behaviour on main: the key used to reach the window instead.
    assert_eq!(ask(&session, "key b")?, "ok");
    // What:     `wait_for_line(&session, "key popup 48 1")?;` waits for the pressed `b` on the popup.
    // Why:      Evdev code 48 is `b`; the popup that asked for the grab must receive it.
    wait_for_line(&session, "key popup 48 1")?;
    // What:     `assert_eq!(ask(&session, "type a")?, "ok");` types a character while the popup is open.
    // Why:      The control command `type` goes through the keyboard and must reach the focus just as `key` does.
    assert_eq!(ask(&session, "type a")?, "ok");
    // What:     `wait_for_line(&session, "key popup 30 1")?;` waits for the typed `a` on the popup.
    // Why:      Evdev code 30 is `a`; the popup receives typed text.
    wait_for_line(&session, "key popup 30 1")?;
    // What:     `assert_eq!(ask(&session, "key f press")?, "ok");` presses a key and keeps it held.
    // Why:      The `press` action must reach the popup like a tap.
    assert_eq!(ask(&session, "key f press")?, "ok");
    // What:     `wait_for_line(&session, "key popup 33 1")?;` checks the held `f` reached the popup.
    // Why:      Evdev code 33 is `f`; the popup must receive the press action.
    wait_for_line(&session, "key popup 33 1")?;
    // What:     `assert_eq!(ask(&session, "key f release")?, "ok");` releases the held key.
    // Why:      The key must not stay pressed.
    assert_eq!(ask(&session, "key f release")?, "ok");
    // What:     `assert_eq!(ask(&session, "click 250 140")?, "ok");` clicks inside the popup card.
    // Why:      A real pointer click on the popup must reach the popup while it holds the pointer grab.
    assert_eq!(ask(&session, "click 250 140")?, "ok");
    // What:     `wait_for_line(&session, "button popup 272 1")?;` waits for the popup's left press.
    // Why:      Evdev button 272 is left; the click reached the popup.
    wait_for_line(&session, "button popup 272 1")?;
    // What:     `assert_eq!(ask(&session, "key escape")?, "ok");` sends Escape to the focused popup.
    // Why:      The client closes the popup on Escape, as the player's menu does.
    assert_eq!(ask(&session, "key escape")?, "ok");
    // What:     `wait_for_line(&session, "popup-closed")?;` waits for the client's popup destruction.
    // Why:      The test must close it before checking where the next key goes.
    wait_for_line(&session, "popup-closed")?;
    // What:     `assert_eq!(ask(&session, "move 50 50")?, "ok");` moves the pointer after the popup closed.
    // Why:      A stale popup pointer grab would replace this move with the old pointer position.
    assert_eq!(ask(&session, "move 50 50")?, "ok");
    // What:     `wait_for_line(&session, "pointer-enter window 50 50")?;` waits for the pointer to
    //           enter the window at the real new point.
    // Why:      Entering a surface reports its local coordinates; the move must not be replaced by
    //           a restored motion at the old popup position.
    wait_for_line(&session, "pointer-enter window 50 50")?;
    // What:     `assert_eq!(ask(&session, "key c")?, "ok");` sends a key after the popup closed.
    // Why:      The window must get the keys back.
    assert_eq!(ask(&session, "key c")?, "ok");
    // What:     `wait_for_line(&session, "key window 46 1")?;` waits for the pressed `c` on the window.
    // Why:      Evdev code 46 is `c`; the keyboard returned to the window.
    wait_for_line(&session, "key window 46 1")?;
    // What:     `return Ok(());` ends the passing test.
    // Why:      The `Drop` impl stops the compositor and removes the folder.
    return Ok(());
}

/// A popup that does not ask for the grab leaves the keyboard on the window.
/// What:
///     `a_popup_without_a_grab_leaves_the_keyboard_on_the_window` opens a popup started with `--no-grab` and proves the
///     window still receives keys and the popup received no keyboard enter.
/// Why:
///     xdg-shell says only an explicit grab moves the keyboard to a popup;
/// without one the window keeps it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a popup without a grab leaves the keyboard on the window', async () => { ... });
/// ```
#[test]
fn a_popup_without_a_grab_leaves_the_keyboard_on_the_window() -> Result<()> {
    // What:     `let session = start(false)?;` starts a session whose popup does not request a grab.
    // Why:      The test's subject is the absence of `xdg_popup.grab`.
    let session = start(false)?;
    // What:     `wait_for_line(&session, "window-ready")?;` waits for the mapped window.
    // Why:      The click needs a mapped window.
    wait_for_line(&session, "window-ready")?;
    // What:     `wait_for_line(&session, "keyboard-enter window")?;` waits for the window's keyboard focus.
    // Why:      The keyboard baseline belongs to the window.
    wait_for_line(&session, "keyboard-enter window")?;
    // What:     `wait_for_window(&session)?;` waits for `windows` to list the window.
    // Why:      The pointer hit test needs a mapped window.
    wait_for_window(&session)?;
    // What:     `assert_eq!(ask(&session, "click 50 50")?, "ok");` opens the ungrabbed popup.
    // Why:      The popup appears, but without a grab request.
    assert_eq!(ask(&session, "click 50 50")?, "ok");
    // What:     `wait_for_line(&session, "popup-created no-grab")?;` waits for the popup creation without a grab.
    // Why:      This proves the client did not call `xdg_popup_grab`.
    wait_for_line(&session, "popup-created no-grab")?;
    // What:     `wait_for_line(&session, "popup-ready")?;` waits for the popup's first frame.
    // Why:      The popup is mapped before keys are sent.
    wait_for_line(&session, "popup-ready")?;
    // What:     `assert_eq!(ask(&session, "key d")?, "ok");` sends a key while the ungrabbed popup is open.
    // Why:      The keyboard must stay on the window.
    assert_eq!(ask(&session, "key d")?, "ok");
    // What:     `wait_for_line(&session, "key window 32 1")?;` waits for the pressed `d` on the window.
    // Why:      Evdev code 32 is `d`; the window receives it.
    wait_for_line(&session, "key window 32 1")?;
    // What:     `ensure!(!session_log(&session).contains("keyboard-enter popup"), "...");` fails if the popup got focus.
    // Why:      Without a grab the popup must never receive the keyboard.
    ensure!(
        !session_log(&session).contains("keyboard-enter popup"),
        "an ungrabbed popup got keyboard focus: {}",
        session_log(&session)
    );
    // What:     `return Ok(());` ends the passing test.
    // Why:      The `Drop` impl cleans up.
    return Ok(());
}

/// A press outside a grabbing popup dismisses it with `popup_done` and reaches nothing.
/// What:
///     `a_press_outside_a_grabbing_popup_dismisses_it_and_reaches_nothing` opens the grabbing popup,
/// clicks an empty corner
///     of the screen,
/// and checks the popup received `popup_done` and the client saw no button event for that press.
/// Why:
///     KWin cancels grabbing popups on such a press and filters the press so nothing under it receives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a press outside a grabbing popup dismisses it and reaches nothing', async () => { ... });
/// ```
#[test]
fn a_press_outside_a_grabbing_popup_dismisses_it_and_reaches_nothing() -> Result<()> {
    // What:     `let session = start(true)?;` starts a session whose popup takes the grab.
    // Why:      The dismissal belongs to the popup pointer grab.
    let session = start(true)?;
    // What:     `wait_for_line(&session, "window-ready")?;` waits for the mapped window.
    // Why:      The opening click needs a mapped window.
    wait_for_line(&session, "window-ready")?;
    // What:     `wait_for_line(&session, "keyboard-enter window")?;` waits for the window's focus.
    // Why:      The test starts from the normal window session.
    wait_for_line(&session, "keyboard-enter window")?;
    // What:     `wait_for_window(&session)?;` waits for the window list.
    // Why:      The click only hits a mapped window.
    wait_for_window(&session)?;
    // What:     `assert_eq!(ask(&session, "click 50 50")?, "ok");` opens the grabbing popup.
    // Why:      The popup must hold the grab for the outside press to dismiss it.
    assert_eq!(ask(&session, "click 50 50")?, "ok");
    // What:     `wait_for_line(&session, "popup-ready")?;` waits for the popup's frame.
    // Why:      The popup is mapped before the outside click.
    wait_for_line(&session, "popup-ready")?;
    // What:     `wait_for_line(&session, "keyboard-enter popup")?;` waits for the popup's keyboard focus.
    // Why:      This proves the grab is installed.
    wait_for_line(&session, "keyboard-enter popup")?;
    // What:     `let presses_before = count_lines(&session, "button window 272 1");` counts the opening press line.
    // Why:      After the outside press no new button line may appear.
    let presses_before = count_lines(&session, "button window 272 1");
    // What:     `assert_eq!(ask(&session, "click 390 290")?, "ok");` clicks the screen corner outside every surface.
    // Why:      KWin dismisses the popup on a press on no window and filters the press.
    assert_eq!(ask(&session, "click 390 290")?, "ok");
    // What:     `wait_for_line(&session, "popup-done")?;` waits for the compositor's `xdg_popup.popup_done`.
    // Why:      The protocol requires a dismissed popup to be told so.
    wait_for_line(&session, "popup-done")?;
    // What:     `wait_for_line(&session, "popup-closed")?;` waits for the client to destroy the popup.
    // Why:      A mapped popup goes away after `popup_done`.
    wait_for_line(&session, "popup-closed")?;
    // What:     `assert_eq!(count_lines(&session, "button window 272 1"), presses_before);` proves the press did not reach the window.
    // Why:      The press that dismissed the popup is filtered, as KWin filters it.
    assert_eq!(
        count_lines(&session, "button window 272 1"),
        presses_before,
        "the outside press reached the window: {}",
        session_log(&session)
    );
    // What:     `assert_eq!(ask(&session, "key e")?, "ok");` sends a key after the dismissal.
    // Why:      The window must have the keyboard back once the popup is gone.
    assert_eq!(ask(&session, "key e")?, "ok");
    // What:     `wait_for_line(&session, "key window 18 1")?;` waits for the pressed `e` on the window.
    // Why:      Evdev code 18 is `e`; the dismissal returned focus to the window.
    wait_for_line(&session, "key window 18 1")?;
    // What:     `return Ok(());` ends the passing test.
    // Why:      The `Drop` impl cleans up.
    return Ok(());
}
