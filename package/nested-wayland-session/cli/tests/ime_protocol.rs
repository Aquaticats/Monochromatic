//! The input method option starts fcitx and typing reaches it through text-input-v3.
//!
//! Each test runs the real compositor headless with `--headless --gpu software` and hosts the
//! small C client in `tests/fixtures/text-input-client.c`,
//! which speaks text-input-v3 itself.
//! The session gets its own short runtime directory,
//! HOME and XDG folders,
//! and never touches
//! the owner's fcitx or session bus.

use monochromatic_empty_home as _;

/// Failure messages carry what was being done.
use anyhow::{
    Context,
    Result,
    bail,
};
/// The control socket is line based;
/// the client and compositor are child processes.
use std::{
    cell::RefCell,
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

/// How long one wait for the session may take.
const WAIT_BOUND: Duration = Duration::from_secs(90);

/// Pause between looks at a condition.
const LOOK_AGAIN: Duration = Duration::from_millis(25);

/// Percent-encoded UTF-8 for 你好.
const NIHAO_ENCODED: &str = "%E4%BD%A0%E5%A5%BD";

/// Sequence number for test runtime directories.
static TEST_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// The built C client's path,
/// compiled once for all tests in this file.
fn client_binary() -> Result<PathBuf> {
    static CLIENT: OnceLock<PathBuf> = OnceLock::new();
    if let Some(path) = CLIENT.get() {
        return Ok(path.clone());
    }
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("nws-ime-client");
    fs::create_dir_all(&root).context("creating the client build directory")?;
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    for (xml, header, code) in [
        (
            "xdg-shell.xml",
            "xdg-shell-client-protocol.h",
            "xdg-shell-protocol.c",
        ),
        (
            "text-input-unstable-v3.xml",
            "text-input-unstable-v3-client-protocol.h",
            "text-input-unstable-v3-protocol.c",
        ),
    ] {
        run_tool(
            "wayland-scanner",
            &[
                "client-header".to_string(),
                fixtures.join(xml).display().to_string(),
                root.join(header).display().to_string(),
            ],
        )?;
        run_tool(
            "wayland-scanner",
            &[
                "private-code".to_string(),
                fixtures.join(xml).display().to_string(),
                root.join(code).display().to_string(),
            ],
        )?;
    }
    let binary = root.join("text-input-client");
    let status = Command::new("gcc")
        .arg("-O2")
        .arg("-I")
        .arg(&root)
        .arg(fixtures.join("text-input-client.c"))
        .arg(root.join("xdg-shell-protocol.c"))
        .arg(root.join("text-input-unstable-v3-protocol.c"))
        .arg("-o")
        .arg(&binary)
        .arg("-lwayland-client")
        .status()
        .context("compiling the small text-input-v3 client")?;
    if !status.success() {
        bail!("compiling the small text-input-v3 client failed: {status}");
    }
    let _ = CLIENT.set(binary.clone());
    return Ok(binary);
}

/// Run one build helper and fail naming it when it does not succeed.
fn run_tool(
    program: &str,
    arguments: &[String],
) -> Result<()> {
    let status = Command::new(program)
        .args(arguments)
        .status()
        .with_context(|| format!("running {program}"))?;
    if !status.success() {
        bail!("{program} failed: {status}");
    }
    return Ok(());
}

/// One running headless session and the disposable folders it owns.
struct Session {
    /// The compositor process,
    /// in a cell because every wait asks it whether it still runs.
    compositor: RefCell<Child>,
    /// The short runtime directory that holds the control socket and sockets.
    runtime: PathBuf,
    /// The session log with both compositor and hosted client output.
    log_path: PathBuf,
    /// The HOME and XDG folders this test created.
    home: PathBuf,
}

impl Drop for Session {
    fn drop(&mut self) {
        let compositor = self.compositor.get_mut();
        let _ = compositor.kill();
        let _ = compositor.wait();
        let _ = fs::remove_dir_all(&self.runtime);
        let _ = fs::remove_dir_all(&self.home);
    }
}

/// Start a headless session with the chosen input method and small client.
fn start(
    method: Option<&str>,
    scale: &str,
) -> Result<Session> {
    let client = client_binary()?;
    let program = vec![client.display().to_string()];
    return start_program(method, scale, &program);
}

/// Start a headless session hosting the given program and arguments.
fn start_program(
    method: Option<&str>,
    scale: &str,
    program: &[String],
) -> Result<Session> {
    let runtime_base = std::env::var_os("XDG_RUNTIME_DIR").context("XDG_RUNTIME_DIR is not set")?;
    let sequence = TEST_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let runtime = PathBuf::from(runtime_base).join(format!("i{sequence}"));
    let _ = fs::remove_dir_all(&runtime);
    fs::create_dir_all(&runtime).context("making the test directory")?;
    let home = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("nws-ime-home-{}-{sequence}", std::process::id()));
    let _ = fs::remove_dir_all(&home);
    for sub in ["home", "config", "data", "cache"] {
        fs::create_dir_all(home.join(sub)).context("making the test home")?;
    }
    let log_path = home.join("session.log");
    let log = fs::File::create(&log_path).context("creating the session log")?;
    let mut command = Command::new(env!("CARGO_BIN_EXE_monochromatic-nested-wayland-session"));
    command.arg("--headless").arg("--gpu").arg("software");
    command.arg("--size").arg("640x360");
    command.arg("--scale").arg(scale);
    command.arg("--socket").arg(runtime.join("c"));
    if let Some(value) = method {
        command.arg("--input-method").arg(value);
    }
    command.arg("--");
    for argument in program {
        command.arg(argument);
    }
    let compositor = command
        .env("XDG_RUNTIME_DIR", &runtime)
        .env("HOME", home.join("home"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_CACHE_HOME", home.join("cache"))
        .env("LC_ALL", "C.UTF-8")
        .env("LANG", "C.UTF-8")
        .env_remove("DISPLAY")
        .env_remove("XAUTHORITY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .env_remove("DBUS_STARTER_ADDRESS")
        .env_remove("DBUS_STARTER_BUS_TYPE")
        .env_remove("GTK_IM_MODULE")
        .env_remove("QT_IM_MODULE")
        .env_remove("QT_IM_MODULES")
        .env_remove("XMODIFIERS")
        .stdin(Stdio::null())
        .stdout(log.try_clone().context("duplicating the session log")?)
        .stderr(log)
        .spawn()
        .context("starting the compositor")?;
    return Ok(Session {
        compositor: RefCell::new(compositor),
        runtime,
        log_path,
        home,
    });
}

/// Send one request line and read the one reply line.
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

/// Read the session log,
/// including the hosted client's printed lines.
fn session_log(session: &Session) -> String {
    return fs::read_to_string(&session.log_path).unwrap_or_default();
}

/// Wait until `probe` returns a value,
/// or fail with the session log as soon as the session has ended or the time is over.
fn wait_for<T>(
    session: &Session,
    label: &str,
    probe: impl Fn() -> Result<Option<T>>,
) -> Result<T> {
    let deadline = Instant::now() + WAIT_BOUND;
    loop {
        if let Some(value) = probe()? {
            return Ok(value);
        }
        // A session that ended says why in its log, such as an input method that is not installed.
        let ended = session
            .compositor
            .borrow_mut()
            .try_wait()
            .context("asking whether the session still runs")?;
        if let Some(status) = ended {
            let log = session_log(session);
            bail!("the session ended ({status}) before {label} was there; session log:\n{log}");
        }
        if Instant::now() >= deadline {
            let log = session_log(session);
            bail!("timed out waiting for {label}; session log:\n{log}");
        }
        std::thread::sleep(LOOK_AGAIN);
    }
}

/// Wait until the session answers `ping` and the hosted window was drawn.
fn wait_ready(session: &Session) -> Result<()> {
    wait_for(session, "the control socket", || {
        match ask(session, "ping") {
            Ok(reply) if reply == "ok" => return Ok(Some(())),
            _ => return Ok(None),
        }
    })?;
    wait_for(session, "the hosted window", || {
        let listing = ask(session, "windows")?;
        return Ok(if listing.starts_with("ok 1") {
            Some(())
        } else {
            None
        });
    })?;
    return Ok(());
}

/// Fields of an `ime` answer split by spaces.
fn ime_fields(session: &Session) -> Result<Vec<(String, String)>> {
    let answer = ask(session, "ime")?;
    if !answer.starts_with("ok ") {
        bail!("ime answered {answer}");
    }
    let mut fields = Vec::new();
    for token in answer[3..].split_whitespace() {
        let Some((name, value)) = token.split_once('=') else {
            continue;
        };
        fields.push((name.to_string(), value.to_string()));
    }
    return Ok(fields);
}

/// Read one field from an `ime` answer.
fn ime_field(
    session: &Session,
    name: &str,
) -> Result<Option<String>> {
    let fields = ime_fields(session)?;
    return Ok(fields.into_iter().find_map(|(key, value)| {
        if key == name {
            return Some(value);
        }
        return None;
    }));
}

/// Parse a logical rectangle `x,y,w,h` into four numbers.
fn parse_rectangle(text: &str) -> Result<(i32, i32, i32, i32)> {
    let parts: Vec<i32> = text
        .split(',')
        .map(|part| {
            return part
                .parse::<i32>()
                .context("parsing a rectangle coordinate");
        })
        .collect::<Result<_>>()?;
    if parts.len() != 4 {
        bail!("rectangle {text:?} does not have four numbers");
    }
    return Ok((parts[0], parts[1], parts[2], parts[3]));
}

/// Count pixels in the logical rectangle that changed between two screenshots.
fn changed_pixels(
    before: &image::DynamicImage,
    after: &image::DynamicImage,
    rect: (i32, i32, i32, i32),
    scale: f64,
) -> usize {
    let before_pixels = before.to_rgba8();
    let after_pixels = after.to_rgba8();
    let left = ((rect.0 as f64) * scale).floor() as u32;
    let top = ((rect.1 as f64) * scale).floor() as u32;
    let right = (((rect.0 + rect.2) as f64) * scale).ceil() as u32;
    let bottom = (((rect.1 + rect.3) as f64) * scale).ceil() as u32;
    let mut count = 0;
    for y in top..bottom.min(after_pixels.height()) {
        for x in left..right.min(after_pixels.width()) {
            let first = before_pixels.get_pixel(x, y);
            let second = after_pixels.get_pixel(x, y);
            let differs = first[0].abs_diff(second[0]) > 8
                || first[1].abs_diff(second[1]) > 8
                || first[2].abs_diff(second[2]) > 8;
            if differs {
                count += 1;
            }
        }
    }
    return count;
}

/// Count pixels in the logical rectangle that differ from one colour.
fn differing_pixels(
    image: &image::DynamicImage,
    rect: (i32, i32, i32, i32),
    scale: f64,
    background: [u8; 3],
) -> usize {
    let rgba = image.to_rgba8();
    let left = ((rect.0 as f64) * scale).floor() as u32;
    let top = ((rect.1 as f64) * scale).floor() as u32;
    let right = (((rect.0 + rect.2) as f64) * scale).ceil() as u32;
    let bottom = (((rect.1 + rect.3) as f64) * scale).ceil() as u32;
    let mut count = 0;
    for y in top..bottom.min(rgba.height()) {
        for x in left..right.min(rgba.width()) {
            let pixel = rgba.get_pixel(x, y);
            let differs = pixel[0].abs_diff(background[0]) > 8
                || pixel[1].abs_diff(background[1]) > 8
                || pixel[2].abs_diff(background[2]) > 8;
            if differs {
                count += 1;
            }
        }
    }
    return count;
}

/// Run one composition scenario at a scale,
/// asserting preedit,
/// candidate placement and commit.
fn exercise_composition(
    method: &str,
    scale_text: &str,
    expected_commit: Option<&str>,
) -> Result<()> {
    let scale = scale_text.parse::<f64>().context("parsing the scale")?;
    let session = start(Some(method), scale_text)?;
    wait_ready(&session)?;
    wait_for(&session, "the client to enable text input", || {
        if session_log(&session).contains("ENTER") {
            return Ok(Some(()));
        } else {
            return Ok(None);
        }
    })?;
    wait_for(
        &session,
        "the input method to grab the keyboard",
        || match ime_field(&session, "enabled")? {
            Some(value) if value == "yes" => return Ok(Some(())),
            _ => return Ok(None),
        },
    )?;
    let before_path = session.runtime.join("b.png");
    let before_reply = ask(&session, &format!("screenshot {}", before_path.display()))?;
    if before_reply != "ok" {
        bail!("screenshot before typing answered {before_reply}");
    }
    let before = image::open(&before_path).context("opening the before screenshot")?;
    if scale == 1.0 {
        let field_before = differing_pixels(&before, (90, 70, 340, 30), scale, [0x30, 0x50, 0x70]);
        if field_before != 0 {
            bail!("the field already had drawn text before typing: {field_before} pixels");
        }
    }

    let type_reply = ask(&session, "type nihao")?;
    if type_reply != "ok" {
        bail!("type nihao answered {type_reply}");
    }
    let preedit = wait_for(&session, "the unfinished preedit text", || match ime_field(
        &session, "preedit",
    )? {
        Some(value) if !value.is_empty() && value != "n%6Fne" => return Ok(Some(value)),
        _ => return Ok(None),
    })?;
    let stripped: String = preedit
        .to_ascii_lowercase()
        .chars()
        .filter(|character| return character.is_ascii_alphabetic())
        .collect();
    if !stripped.contains("nihao") {
        bail!("preedit {preedit:?} does not hold the typed letters nihao");
    }
    let caret = wait_for(&session, "the caret rectangle", || {
        match ime_field(&session, "caret")? {
            Some(value) if value != "none" => return Ok(Some(value)),
            _ => return Ok(None),
        }
    })?;
    if caret != "100,104,2,24" {
        bail!("caret is {caret}, expected 100,104,2,24");
    }
    let candidate = wait_for(&session, "the candidate window", || {
        match ime_field(&session, "candidate")? {
            Some(value) if value != "none" => return Ok(Some(value)),
            _ => return Ok(None),
        }
    })?;
    let candidate_rect = parse_rectangle(&candidate)?;
    let caret_rect = parse_rectangle(&caret)?;
    if candidate_rect.0 != caret_rect.0 || candidate_rect.2 <= 0 || candidate_rect.3 <= 0 {
        bail!("candidate {candidate} is not at caret {caret} or has no size");
    }
    if candidate_rect.1 < caret_rect.1 || candidate_rect.1 > caret_rect.1 + 64 {
        bail!("candidate {candidate} is not placed at caret {caret}");
    }
    let during_path = session.runtime.join("d.png");
    wait_for(&session, "the candidate and preedit to draw", || {
        let during_reply = ask(&session, &format!("screenshot {}", during_path.display()))?;
        if during_reply != "ok" {
            return Ok(None);
        }
        let during = match image::open(&during_path) {
            Ok(image) => image,
            Err(_) => return Ok(None),
        };
        let candidate_pixels = changed_pixels(&before, &during, candidate_rect, scale);
        let preedit_pixels =
            differing_pixels(&during, (90, 70, 340, 30), scale, [0x30, 0x50, 0x70]);
        if candidate_pixels > 0 && preedit_pixels > 0 {
            return Ok(Some((candidate_pixels, preedit_pixels)));
        }
        return Ok(None);
    })?;
    let key_reply = ask(&session, "key space")?;
    if key_reply != "ok" {
        bail!("key space answered {key_reply}");
    }
    if let Some(expected) = expected_commit {
        let marker = format!("COMMIT {expected}");
        wait_for(&session, "the committed text in the client", || {
            if session_log(&session).contains(&marker) {
                return Ok(Some(()));
            } else {
                return Ok(None);
            }
        })?;
        let committed = wait_for(&session, "the committed text in ime", || {
            match ime_field(&session, "last-committed")? {
                Some(value) if value == NIHAO_ENCODED => return Ok(Some(value)),
                _ => return Ok(None),
            }
        })?;
        if committed != NIHAO_ENCODED {
            bail!("last-committed is {committed}");
        }
    } else {
        wait_for(&session, "the committed text in the client", || {
            if session_log(&session).contains("COMMIT ") {
                return Ok(Some(()));
            } else {
                return Ok(None);
            }
        })?;
        wait_for(&session, "the committed text in ime", || {
            match ime_field(&session, "last-committed")? {
                Some(value) if !value.is_empty() => return Ok(Some(value)),
                _ => return Ok(None),
            }
        })?;
    }
    let preedit_after = ime_field(&session, "preedit")?;
    if preedit_after.as_deref() != Some("") {
        bail!("preedit after commit is {preedit_after:?}");
    }
    let after_path = session.runtime.join("a.png");
    wait_for(&session, "the committed text to draw", || {
        let after_reply = ask(&session, &format!("screenshot {}", after_path.display()))?;
        if after_reply != "ok" {
            return Ok(None);
        }
        let after = match image::open(&after_path) {
            Ok(image) => image,
            Err(_) => return Ok(None),
        };
        let committed_pixels =
            differing_pixels(&after, (90, 70, 340, 30), scale, [0x30, 0x50, 0x70]);
        if committed_pixels > 0 {
            return Ok(Some(()));
        }
        return Ok(None);
    })?;
    return Ok(());
}

/// The launcher and the plain Fcitx 5 entry both compose Pinyin and commit 你好.
#[test]
fn pinyin_composes_through_both_launch_methods_and_scales() -> Result<()> {
    exercise_composition("launcher-pinyin", "1", Some("你好"))?;
    exercise_composition("launcher-pinyin", "1.5", Some("你好"))?;
    exercise_composition("launcher-pinyin", "2", Some("你好"))?;
    exercise_composition("fcitx-pinyin", "1", Some("你好"))?;
    return Ok(());
}

/// The same ready answer works with Shuangpin,
/// the owner's input method.
#[test]
fn shuangpin_composes_and_commits() -> Result<()> {
    exercise_composition("fcitx-shuangpin", "1", None)?;
    return Ok(());
}

/// A real GTK 4 entry receives the committed Chinese text through text-input-v3.
#[test]
fn gtk4_entry_receives_the_committed_text() -> Result<()> {
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/gtk4_entry.py");
    let program = vec!["python3".to_string(), fixture.display().to_string()];
    let session = start_program(Some("fcitx-pinyin"), "1", &program)?;
    wait_ready(&session)?;
    wait_for(&session, "the GTK entry to appear", || {
        if session_log(&session).contains("TEXT ") {
            return Ok(Some(()));
        } else {
            return Ok(None);
        }
    })?;
    let gtk_type_reply = ask(&session, "type nihao")?;
    if gtk_type_reply != "ok" {
        bail!("type nihao answered {gtk_type_reply}");
    }
    wait_for(
        &session,
        "the GTK entry to show preedit",
        || match ime_field(&session, "preedit")? {
            Some(value) if !value.is_empty() => return Ok(Some(())),
            _ => return Ok(None),
        },
    )?;
    let gtk_space_reply = ask(&session, "key space")?;
    if gtk_space_reply != "ok" {
        bail!("key space answered {gtk_space_reply}");
    }
    wait_for(&session, "the GTK entry to show 你好", || {
        if session_log(&session).contains("TEXT 你好") {
            return Ok(Some(()));
        } else {
            return Ok(None);
        }
    })?;
    return Ok(());
}

/// Without the option `ime` answers that no input method was started.
#[test]
fn without_the_option_ime_refuses() -> Result<()> {
    let session = start(None, "1")?;
    wait_ready(&session)?;
    let answer = ask(&session, "ime")?;
    if !answer.starts_with("err ") || !answer.contains("--input-method") {
        bail!("ime without the option answered {answer}");
    }
    return Ok(());
}
