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
/// compiled once in each test process.
/// nextest starts a process for every test,
/// so each builds in a folder of its own and moves the finished program into place:
/// in one folder for all,
/// a test emptied the generated header while another one compiled it.
fn client_binary() -> Result<PathBuf> {
    static CLIENT: OnceLock<PathBuf> = OnceLock::new();
    if let Some(path) = CLIENT.get() {
        return Ok(path.clone());
    }
    let shared = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("nws-ime-client");
    let root = shared.join(std::process::id().to_string());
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
    let built = root.join("text-input-client");
    let status = Command::new("gcc")
        .arg("-O2")
        .arg("-I")
        .arg(&root)
        .arg(fixtures.join("text-input-client.c"))
        .arg(root.join("xdg-shell-protocol.c"))
        .arg(root.join("text-input-unstable-v3-protocol.c"))
        .arg("-o")
        .arg(&built)
        .arg("-lwayland-client")
        .status()
        .context("compiling the small text-input-v3 client")?;
    if !status.success() {
        bail!("compiling the small text-input-v3 client failed: {status}");
    }
    // A rename puts the whole program there at once,
    // and a test that already runs the older one keeps it.
    let binary = shared.join("text-input-client");
    fs::rename(&built, &binary).context("moving the finished client into place")?;
    fs::remove_dir_all(&root).context("removing the client build directory")?;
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
    return start_with_client_arguments(method, scale, &[]);
}

/// Start a headless session with the small client and extra arguments for its caret.
fn start_with_client_arguments(
    method: Option<&str>,
    scale: &str,
    arguments: &[&str],
) -> Result<Session> {
    let client = client_binary()?;
    let mut program = vec![client.display().to_string()];
    for argument in arguments {
        program.push((*argument).to_string());
    }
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

/// One process found below a session,
/// with the start time that proves it is still that process.
#[derive(Clone, Debug)]
struct TreeProcess {
    /// The process number.
    pid: u32,
    /// The parent process number at the time it was read.
    parent: u32,
    /// The start time the kernel recorded for it,
    /// in clock ticks since boot.
    started: u64,
    /// The kernel's short command name for the failure message.
    name: String,
    /// Whether the kernel holds it as a zombie,
    /// which is already ended.
    zombie: bool,
}

/// Reads one process's state,
/// parent,
/// command name and start time from `/proc`.
fn read_process(pid: u32) -> Option<TreeProcess> {
    let text = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let name_start = text.find('(')?;
    let name_end = text.rfind(") ")?;
    let name = text.get(name_start + 1..name_end)?.to_string();
    let rest = text.get(name_end + 2..)?;
    let fields: Vec<&str> = rest.split_whitespace().collect();
    let state = fields.first().copied()?;
    let parent = fields.get(1)?.parse::<u32>().ok()?;
    let started = fields.get(19)?.parse::<u64>().ok()?;
    return Some(TreeProcess {
        pid,
        parent,
        started,
        name,
        zombie: state == "Z",
    });
}

/// Lists every living process below `root`,
/// found by the parent link it has to the root's tree.
fn process_tree_below(root: u32) -> Vec<TreeProcess> {
    let mut all = Vec::new();
    if let Ok(entries) = fs::read_dir("/proc") {
        for entry in entries.flatten() {
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            let Ok(pid) = name.parse::<u32>() else {
                continue;
            };
            if let Some(process) = read_process(pid)
                && !process.zombie
            {
                all.push(process);
            }
        }
    }
    let mut found = Vec::new();
    let mut frontier = vec![root];
    while let Some(parent) = frontier.pop() {
        for process in &all {
            if process.parent == parent {
                frontier.push(process.pid);
                found.push(process.clone());
            }
        }
    }
    return found;
}

/// Tells whether the process recorded still runs as the same process.
fn tree_process_still_runs(process: &TreeProcess) -> bool {
    let Some(now) = read_process(process.pid) else {
        return false;
    };
    return !now.zombie && now.started == process.started;
}

/// Ends any recorded process left alive when the test drops,
/// so a failing red run leaves no helper behind.
struct TreeCleanup {
    /// The processes the test recorded below its session.
    processes: Vec<TreeProcess>,
}

impl Drop for TreeCleanup {
    fn drop(&mut self) {
        for process in &self.processes {
            if tree_process_still_runs(process) {
                // SAFETY: `kill` takes two integers; the number came from this test's own session tree,
                // and the start time matched just before the signal, so it names the same process.
                unsafe {
                    libc::kill(process.pid as libc::pid_t, libc::SIGKILL);
                }
            }
        }
    }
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

/// The field colour the small client paints behind typed text.
const FIELD_COLOUR: [u8; 3] = [0x30, 0x50, 0x70];

/// The small client's default caret rectangle.
const DEFAULT_CARET: (i32, i32, i32, i32) = (100, 104, 2, 24);

/// The logical rectangle around the start of the small client's typed text.
fn typed_text_rect(
    caret: (i32, i32, i32, i32),
    screen_width: i32,
) -> (i32, i32, i32, i32) {
    let field_right = screen_width - 20;
    let width = (field_right - caret.0).clamp(1, 40);
    return (caret.0, caret.1, width, 18);
}

/// Count pixels in a logical rectangle that match a colour,
/// and the rectangle's pixel total.
fn background_pixels(
    image: &image::DynamicImage,
    rect: (i32, i32, i32, i32),
    scale: f64,
    background: [u8; 3],
) -> (usize, usize) {
    let rgba = image.to_rgba8();
    let left = ((rect.0 as f64) * scale).floor() as u32;
    let top = ((rect.1 as f64) * scale).floor() as u32;
    let right = (((rect.0 + rect.2) as f64) * scale).ceil() as u32;
    let bottom = (((rect.1 + rect.3) as f64) * scale).ceil() as u32;
    let mut matching = 0;
    let mut total = 0;
    for y in top..bottom.min(rgba.height()) {
        for x in left..right.min(rgba.width()) {
            total += 1;
            let pixel = rgba.get_pixel(x, y);
            let same = pixel[0].abs_diff(background[0]) <= 8
                && pixel[1].abs_diff(background[1]) <= 8
                && pixel[2].abs_diff(background[2]) <= 8;
            if same {
                matching += 1;
            }
        }
    }
    return (matching, total);
}

/// Check that the typed text is drawn on the field and no candidate list covers it.
fn assert_typed_text_visible(
    image: &image::DynamicImage,
    caret: (i32, i32, i32, i32),
    screen_width: i32,
    scale: f64,
    label: &str,
) -> Result<()> {
    let rect = typed_text_rect(caret, screen_width);
    let (background, total) = background_pixels(image, rect, scale, FIELD_COLOUR);
    if total == 0 {
        bail!("{label}: the typed text rectangle {rect:?} is outside the screenshot");
    }
    if total - background == 0 {
        bail!("{label}: no typed text pixels were drawn in {rect:?}");
    }
    if background * 2 <= total {
        bail!(
            "{label}: the candidate list covers the typed text in {rect:?} ({background} of {total} field pixels remain)"
        );
    }
    return Ok(());
}

/// Wait for the `ime` answer's caret rectangle.
fn wait_caret(
    session: &Session,
    label: &str,
) -> Result<(i32, i32, i32, i32)> {
    let caret = wait_for(session, label, || match ime_field(session, "caret")? {
        Some(value) if value != "none" => return Ok(Some(value)),
        _ => return Ok(None),
    })?;
    return parse_rectangle(&caret);
}

/// Wait for a caret rectangle that satisfies a condition.
fn wait_caret_where(
    session: &Session,
    label: &str,
    condition: impl Fn((i32, i32, i32, i32)) -> bool,
) -> Result<(i32, i32, i32, i32)> {
    let caret = wait_for(session, label, || {
        let Some(value) = ime_field(session, "caret")? else {
            return Ok(None);
        };
        if value == "none" {
            return Ok(None);
        }
        let rect = parse_rectangle(&value)?;
        if condition(rect) {
            return Ok(Some(rect));
        }
        return Ok(None);
    })?;
    return Ok(caret);
}

/// Wait for the `ime` answer's candidate rectangle.
fn wait_candidate(
    session: &Session,
    label: &str,
) -> Result<(i32, i32, i32, i32)> {
    let candidate = wait_for(session, label, || match ime_field(session, "candidate")? {
        Some(value) if value != "none" => return Ok(Some(value)),
        _ => return Ok(None),
    })?;
    return parse_rectangle(&candidate);
}

/// Wait for a candidate rectangle that satisfies a condition.
fn wait_candidate_where(
    session: &Session,
    label: &str,
    condition: impl Fn((i32, i32, i32, i32)) -> bool,
) -> Result<(i32, i32, i32, i32)> {
    let candidate = wait_for(session, label, || {
        let Some(value) = ime_field(session, "candidate")? else {
            return Ok(None);
        };
        if value == "none" {
            return Ok(None);
        }
        let rect = parse_rectangle(&value)?;
        if condition(rect) {
            return Ok(Some(rect));
        }
        return Ok(None);
    })?;
    return Ok(candidate);
}

/// Wait for the client to enable text input and the input method to grab the keyboard.
fn wait_for_input_method(session: &Session) -> Result<()> {
    wait_ready(session)?;
    wait_for(session, "the client to enable text input", || {
        if session_log(session).contains("ENTER") {
            return Ok(Some(()));
        } else {
            return Ok(None);
        }
    })?;
    wait_for(
        session,
        "the input method to grab the keyboard",
        || match ime_field(session, "enabled")? {
            Some(value) if value == "yes" => return Ok(Some(())),
            _ => return Ok(None),
        },
    )?;
    return Ok(());
}

/// Take one screenshot and fail when the control command refuses it.
fn take_screenshot(
    session: &Session,
    name: &str,
) -> Result<image::DynamicImage> {
    let path = session.runtime.join(name);
    let reply = ask(session, &format!("screenshot {}", path.display()))?;
    if reply != "ok" {
        bail!("screenshot {name} answered {reply}");
    }
    return image::open(&path).with_context(|| format!("opening screenshot {name}"));
}

/// Wait until the typed text is drawn,
/// then check that no candidate list covers it.
///
/// The session tells where the list stands before the client has drawn the letters it was given,
/// so the first picture can show an empty field.
fn wait_typed_text_visible(
    session: &Session,
    name: &str,
    caret: (i32, i32, i32, i32),
    screen_width: i32,
    scale: f64,
    label: &str,
) -> Result<()> {
    return wait_for(session, &format!("the typed text in {name}"), || {
        let picture = take_screenshot(session, name)?;
        let rect = typed_text_rect(caret, screen_width);
        let (background, total) = background_pixels(&picture, rect, scale, FIELD_COLOUR);
        if total > 0 && background == total {
            return Ok(None);
        }
        assert_typed_text_visible(&picture, caret, screen_width, scale, label)?;
        return Ok(Some(()));
    });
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
    wait_for_input_method(&session)?;
    let before = take_screenshot(&session, "b.png")?;
    let text_rect = typed_text_rect(DEFAULT_CARET, 640);
    if scale == 1.0 {
        let (background, total) = background_pixels(&before, text_rect, scale, FIELD_COLOUR);
        if background != total {
            bail!(
                "the field already had drawn text before typing: {} pixels",
                total - background
            );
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
    let caret = wait_caret(&session, "the caret rectangle")?;
    if caret != DEFAULT_CARET {
        bail!("caret is {caret:?}, expected {DEFAULT_CARET:?}");
    }
    let candidate_rect = wait_candidate(&session, "the candidate window")?;
    if candidate_rect.0 != caret.0 || candidate_rect.2 <= 0 || candidate_rect.3 <= 0 {
        bail!("candidate {candidate_rect:?} is not at caret {caret:?} or has no size");
    }
    if candidate_rect.1 != caret.1 + caret.3 {
        bail!(
            "candidate {candidate_rect:?} is not below caret {caret:?}: expected y={}",
            caret.1 + caret.3
        );
    }
    let during_path = session.runtime.join("d.png");
    let during = wait_for(&session, "the candidate and preedit to draw", || {
        let during_reply = ask(&session, &format!("screenshot {}", during_path.display()))?;
        if during_reply != "ok" {
            return Ok(None);
        }
        let during = match image::open(&during_path) {
            Ok(image) => image,
            Err(_) => return Ok(None),
        };
        let candidate_pixels = changed_pixels(&before, &during, candidate_rect, scale);
        let (background, total) = background_pixels(&during, text_rect, scale, FIELD_COLOUR);
        if candidate_pixels > 0 && background < total {
            return Ok(Some(during));
        }
        return Ok(None);
    })?;
    assert_typed_text_visible(&during, DEFAULT_CARET, 640, scale, "before commit")?;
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
    let after = wait_for(&session, "the committed text to draw", || {
        let after_reply = ask(&session, &format!("screenshot {}", after_path.display()))?;
        if after_reply != "ok" {
            return Ok(None);
        }
        let after = match image::open(&after_path) {
            Ok(image) => image,
            Err(_) => return Ok(None),
        };
        let committed_pixels = differing_pixels(&after, text_rect, scale, FIELD_COLOUR);
        if committed_pixels > 0 {
            return Ok(Some(after));
        }
        return Ok(None);
    })?;
    assert_typed_text_visible(&after, DEFAULT_CARET, 640, scale, "after commit")?;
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

/// With no room below the caret,
/// the candidate list stands above it and leaves the typed text visible.
#[test]
fn candidate_goes_above_when_below_has_no_room() -> Result<()> {
    let session = start_with_client_arguments(
        Some("fcitx-pinyin"),
        "1",
        &["--caret", "100", "330", "2", "24"],
    )?;
    wait_for_input_method(&session)?;
    let type_reply = ask(&session, "type nihao")?;
    if type_reply != "ok" {
        bail!("type nihao answered {type_reply}");
    }
    let caret = wait_caret_where(&session, "the low caret rectangle", |rect| {
        return rect == (100, 330, 2, 24);
    })?;
    let candidate = wait_candidate(&session, "the candidate above the caret")?;
    if candidate.0 != caret.0 {
        bail!("candidate {candidate:?} does not share the caret's x in {caret:?}");
    }
    if candidate.1 + candidate.3 != caret.1 {
        bail!("candidate {candidate:?} is not above caret {caret:?}");
    }
    if candidate.1 < 0 {
        bail!("candidate {candidate:?} starts above the screen");
    }
    wait_typed_text_visible(&session, "above.png", caret, 640, 1.0, "above the caret")?;
    return Ok(());
}

/// A candidate list near the right edge moves left so it stays on screen.
#[test]
fn candidate_moves_left_when_it_would_leave_the_screen() -> Result<()> {
    let session = start_with_client_arguments(
        Some("fcitx-pinyin"),
        "1",
        &["--caret", "600", "104", "2", "24"],
    )?;
    wait_for_input_method(&session)?;
    let type_reply = ask(&session, "type nihao")?;
    if type_reply != "ok" {
        bail!("type nihao answered {type_reply}");
    }
    let caret = wait_caret_where(&session, "the right-edge caret rectangle", |rect| {
        return rect == (600, 104, 2, 24);
    })?;
    let candidate = wait_candidate(&session, "the shifted candidate")?;
    if candidate.0 + candidate.2 != 640 {
        bail!("candidate {candidate:?} leaves the screen on the right (width 640)");
    }
    if candidate.0 < 0 {
        bail!("candidate {candidate:?} moved off the left edge");
    }
    if candidate.1 != caret.1 + caret.3 {
        bail!("candidate {candidate:?} is not below caret {caret:?}");
    }
    wait_typed_text_visible(&session, "shifted.png", caret, 640, 1.0, "shifted left")?;
    return Ok(());
}

/// The candidate list follows a caret that moves along a line.
#[test]
fn candidate_follows_the_caret_when_it_moves() -> Result<()> {
    let session =
        start_with_client_arguments(Some("fcitx-pinyin"), "1", &["--preedit-moves-caret"])?;
    wait_for_input_method(&session)?;
    let first_type = ask(&session, "type ni")?;
    if first_type != "ok" {
        bail!("type ni answered {first_type}");
    }
    let first_caret = wait_caret_where(&session, "the first moved caret", |rect| {
        return rect == (120, 104, 2, 24);
    })?;
    let first_candidate = wait_candidate(&session, "the first placed candidate")?;
    if first_candidate.0 != first_caret.0 || first_candidate.1 != first_caret.1 + first_caret.3 {
        bail!("candidate {first_candidate:?} did not follow the moved caret {first_caret:?}");
    }
    let second_type = ask(&session, "type hao")?;
    if second_type != "ok" {
        bail!("type hao answered {second_type}");
    }
    let second_caret = wait_caret_where(&session, "the second moved caret", |rect| {
        return rect == (160, 104, 2, 24);
    })?;
    let second_candidate = wait_candidate(&session, "the second placed candidate")?;
    if second_candidate.0 != second_caret.0 || second_candidate.1 != second_caret.1 + second_caret.3
    {
        bail!("candidate {second_candidate:?} did not follow the moved caret {second_caret:?}");
    }
    wait_typed_text_visible(
        &session,
        "moved.png",
        DEFAULT_CARET,
        640,
        1.0,
        "after the caret moved",
    )?;
    return Ok(());
}

/// The candidate list follows a caret that wraps onto a new line.
#[test]
fn candidate_follows_a_wrapped_line() -> Result<()> {
    let session =
        start_with_client_arguments(Some("fcitx-pinyin"), "1", &["--preedit-wraps-caret"])?;
    wait_for_input_method(&session)?;
    let first_type = ask(&session, "type ni")?;
    if first_type != "ok" {
        bail!("type ni answered {first_type}");
    }
    let line_caret = wait_caret_where(&session, "the first-line caret", |rect| {
        return rect == (120, 104, 2, 24);
    })?;
    let line_candidate = wait_candidate(&session, "the first-line candidate")?;
    if line_candidate.0 != line_caret.0 || line_candidate.1 != line_caret.1 + line_caret.3 {
        bail!("candidate {line_candidate:?} did not sit below caret {line_caret:?}");
    }
    let wrapped_type = ask(&session, "type h")?;
    if wrapped_type != "ok" {
        bail!("type h answered {wrapped_type}");
    }
    let wrapped_caret = wait_caret_where(&session, "the wrapped caret", |rect| {
        return rect == (100, 128, 2, 24);
    })?;
    let wrapped_candidate = wait_candidate(&session, "the wrapped-line candidate")?;
    if wrapped_candidate.0 != wrapped_caret.0
        || wrapped_candidate.1 != wrapped_caret.1 + wrapped_caret.3
    {
        bail!("candidate {wrapped_candidate:?} did not follow the wrapped caret {wrapped_caret:?}");
    }
    wait_typed_text_visible(
        &session,
        "wrapped.png",
        DEFAULT_CARET,
        640,
        1.0,
        "after the line wrapped",
    )?;
    return Ok(());
}

/// Resizing the nested screen re-places the candidate list inside the new screen.
#[test]
fn candidate_follows_the_window_when_it_is_resized() -> Result<()> {
    let session = start(Some("fcitx-pinyin"), "1")?;
    wait_for_input_method(&session)?;
    let type_reply = ask(&session, "type nihao")?;
    if type_reply != "ok" {
        bail!("type nihao answered {type_reply}");
    }
    let caret = wait_caret_where(&session, "the default caret", |rect| {
        return rect == DEFAULT_CARET;
    })?;
    let before_resize = wait_candidate(&session, "the candidate before resizing")?;
    if before_resize.0 != caret.0 || before_resize.1 != caret.1 + caret.3 {
        bail!("candidate {before_resize:?} was not below caret {caret:?} before resizing");
    }
    let resize_reply = ask(&session, "resize 400 150")?;
    if resize_reply != "ok" {
        bail!("resize 400 150 answered {resize_reply}");
    }
    let resized_path = session.runtime.join("resized.png");
    wait_for(&session, "the 400x150 screenshot", || {
        let reply = ask(&session, &format!("screenshot {}", resized_path.display()))?;
        if reply != "ok" {
            return Ok(None);
        }
        let Ok(image) = image::open(&resized_path) else {
            return Ok(None);
        };
        if image.width() == 400 && image.height() == 150 {
            return Ok(Some(image));
        }
        return Ok(None);
    })?;
    let candidate = wait_candidate(&session, "the candidate after resizing")?;
    if candidate.0 + candidate.2 != 400 {
        bail!("candidate {candidate:?} is not inside the 400-pixel-wide screen");
    }
    if candidate.1 + candidate.3 != caret.1 {
        bail!(
            "candidate {candidate:?} did not flip above caret {caret:?} after the screen became 150 tall"
        );
    }
    if candidate.1 < 0 {
        bail!("candidate {candidate:?} starts above the resized screen");
    }
    wait_typed_text_visible(
        &session,
        "resized-after.png",
        caret,
        400,
        1.0,
        "after resizing",
    )?;
    return Ok(());
}

/// A candidate list that grows wider is moved so it still ends on screen.
#[test]
fn candidate_follows_the_list_when_it_changes_size() -> Result<()> {
    let session = start_with_client_arguments(
        Some("fcitx-pinyin"),
        "1",
        &["--caret", "280", "104", "2", "24"],
    )?;
    wait_for_input_method(&session)?;
    let first_type = ask(&session, "type ni")?;
    if first_type != "ok" {
        bail!("type ni answered {first_type}");
    }
    let caret = wait_caret_where(&session, "the list-size caret", |rect| {
        return rect == (280, 104, 2, 24);
    })?;
    let narrow = wait_candidate(&session, "the narrow candidate list")?;
    if narrow.0 != caret.0 || narrow.1 != caret.1 + caret.3 {
        bail!("narrow candidate {narrow:?} was not below caret {caret:?}");
    }
    let narrow_width = narrow.2;
    let wider_type = ask(&session, "type h")?;
    if wider_type != "ok" {
        bail!("type h answered {wider_type}");
    }
    let wider = wait_candidate_where(&session, "the wider candidate list", |rect| {
        return rect.2 != narrow_width;
    })?;
    if wider.0 + wider.2 != 640 {
        bail!("wider candidate {wider:?} leaves the screen on the right (width 640)");
    }
    if wider.0 >= caret.0 {
        bail!(
            "wider candidate {wider:?} did not move left from x={}",
            caret.0
        );
    }
    if wider.1 != caret.1 + caret.3 {
        bail!("wider candidate {wider:?} is not below caret {caret:?}");
    }
    wait_typed_text_visible(
        &session,
        "wider-list.png",
        caret,
        640,
        1.0,
        "after the list grew",
    )?;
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
    let caret = wait_caret_where(&session, "the tall GTK caret rectangle", |rect| {
        return rect.2 == 0 && rect.3 > 100;
    })?;
    let candidate = wait_candidate(&session, "the candidate beside the tall GTK field")?;
    if caret.1 + caret.3 + candidate.3 <= 360 && caret.1 >= candidate.3 {
        bail!(
            "caret {caret:?} leaves room for candidate {candidate:?}; the tall-field fallback was not exercised"
        );
    }
    if candidate.0 != caret.0 {
        bail!("candidate {candidate:?} does not share the caret's x in {caret:?}");
    }
    if candidate.1 + candidate.3 != 360 {
        bail!(
            "candidate {candidate:?} was not clamped to the screen bottom when caret {caret:?} leaves no room below or above"
        );
    }
    if candidate.1 < 0 {
        bail!("candidate {candidate:?} starts above the screen");
    }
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

/// Killing the compositor with SIGKILL leaves none of the processes the session started running.
#[test]
fn killing_the_session_leaves_none_of_its_tree_running() -> Result<()> {
    let session = start(Some("launcher-pinyin"), "1")?;
    wait_for_input_method(&session)?;
    let root = session.compositor.borrow().id();
    let tree = wait_for(&session, "the session's helper tree", || {
        let processes = process_tree_below(root);
        if processes.len() >= 2 {
            return Ok(Some(processes));
        }
        return Ok(None);
    })?;
    let _cleanup = TreeCleanup {
        processes: tree.clone(),
    };
    session
        .compositor
        .borrow_mut()
        .kill()
        .context("killing the session with SIGKILL")?;
    let _ = session.compositor.borrow_mut().wait();
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut alive: Vec<TreeProcess>;
    loop {
        alive = tree
            .iter()
            .filter(|process| return tree_process_still_runs(process))
            .cloned()
            .collect();
        if alive.is_empty() || Instant::now() >= deadline {
            break;
        }
        std::thread::sleep(LOOK_AGAIN);
    }
    if !alive.is_empty() {
        let listing: Vec<String> = alive
            .iter()
            .map(|process| return format!("{} ({})", process.pid, process.name))
            .collect();
        bail!(
            "processes started by the session still run after SIGKILL: {}",
            listing.join(", ")
        );
    }
    return Ok(());
}

/// A key typed before any text field is enabled still reaches the focused window.
#[test]
fn a_key_before_any_text_field_reaches_the_hosted_program() -> Result<()> {
    let client = client_binary()?;
    let program = vec![client.display().to_string(), "--no-text-input".to_string()];
    let session = start_program(Some("fcitx-pinyin"), "1", &program)?;
    wait_ready(&session)?;
    let reply = ask(&session, "key f")?;
    if reply != "ok" {
        bail!("key f answered {reply}");
    }
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if session_log(&session).contains("KEY ") {
            return Ok(());
        }
        if Instant::now() >= deadline {
            bail!(
                "the key typed before any text field did not reach the hosted program; session log:\n{}",
                session_log(&session)
            );
        }
        std::thread::sleep(LOOK_AGAIN);
    }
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
