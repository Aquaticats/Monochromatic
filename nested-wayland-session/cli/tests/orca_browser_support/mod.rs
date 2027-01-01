//! Shared harness for the Chromium,
//! Firefox and Electron screen reader tests.
//!
//! Each test starts a headless `--screen-reader orca` session with one local browser or Electron page,
//! waits for its window and for Orca's speech over the control socket,
//! and stops the session and removes its fixtures before returning.

// Each test binary includes this module and uses only its own subset of helpers.
#![allow(dead_code)]

/// Shares the evidence builder every failed speech wait uses.
#[path = "../real_orca_session/what_a_failed_session_leaves.rs"]
mod what_a_failed_session_leaves;

/// Imports the shared evidence builder for a failed session.
use what_a_failed_session_leaves::speech_failure_evidence;

/// Imports buffered reads and writes for the control socket.
use std::{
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
    time::{
        Duration,
        Instant,
    },
};

/// Imports error context and the result channel.
use anyhow::{
    Context,
    Result,
    bail,
};

/// The local page title every browser test opens.
pub const PAGE_TITLE: &str = "Orca Browser Page";

/// The local page every browser test opens without any network.
pub const PAGE_DATA_URL: &str = "data:text/html;base64,PCFkb2N0eXBlIGh0bWw+PGh0bWw+PGhlYWQ+PHRpdGxlPk9yY2EgQnJvd3NlciBQYWdlPC90aXRsZT48L2hlYWQ+PGJvZHk+PGgxPk9yY2EgQnJvd3NlciBQYWdlPC9oMT48YnV0dG9uIGF1dG9mb2N1cz5TcGVhayBUYXJnZXQ8L2J1dHRvbj48L2JvZHk+PC9odG1sPg==";

/// Percent-encoded page title Orca must speak.
pub const PAGE_TITLE_SPOKEN: &str = "Orca%20Browser%20Page";

/// Percent-encoded focused control Orca must speak.
pub const FOCUSED_CONTROL_SPOKEN: &str = "Speak%20Target%20button";

/// Host of the discard proxy that blocks all browser network traffic.
pub const BLOCKED_PROXY_HOST: &str = "127.0.0.1";

/// Port of the discard proxy that blocks all browser network traffic.
pub const BLOCKED_PROXY_PORT: u16 = 9;

/// How long one session may take to answer `ping`.
const SESSION_START_BOUND: Duration = Duration::from_secs(60);

/// How long a browser may take to map its first window.
const WINDOW_BOUND: Duration = Duration::from_secs(45);

/// How long Orca has to speak the expected title and control.
const SPEECH_BOUND: Duration = Duration::from_secs(60);

/// How long `quit` has to stop the session before the test kills it.
const QUIT_BOUND: Duration = Duration::from_secs(15);

/// Minimum quiet time a `speech` read waits before answering.
const SPEECH_QUIET_MS: u64 = 500;

/// Timeout of one `speech` read while waiting for the next utterance.
const SPEECH_TIMEOUT_MS: u64 = 5000;

/// Read timeout of one control request.
const CONTROL_READ_TIMEOUT: Duration = Duration::from_secs(90);

/// Sleep between control polls.
const POLL_INTERVAL: Duration = Duration::from_millis(100);

/// Number of trailing session-log lines included in a window failure.
const FAILURE_LOG_TAIL_LINES: usize = 120;

/// The returned proxy URL that refuses every connection.
#[must_use]
pub fn blocked_proxy_url() -> String {
    return format!("http://{BLOCKED_PROXY_HOST}:{BLOCKED_PROXY_PORT}");
}

/// The per-test scratch directory under the build output directory.
#[must_use]
pub fn test_directory(name: &str) -> PathBuf {
    return PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("nws-orca-browser-{}-{name}", std::process::id()));
}

/// The short per-user runtime directory where the sockets fit.
#[must_use]
pub fn runtime_directory() -> PathBuf {
    return PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").expect("XDG_RUNTIME_DIR is set"));
}

/// The real user home,
/// used only to find AppArmor-allowed Firefox profile parents.
/// `HOME` itself names the empty folder every Rust test runs with,
/// where that profile lets Firefox write nothing.
#[must_use]
pub fn real_home_directory() -> PathBuf {
    return monochromatic_empty_home::real_home_path("");
}

/// A directory created for one test and removed when it goes away.
pub struct CreatedDirectory {
    /// The directory this guard owns.
    path: PathBuf,
    /// A parent to remove if it becomes empty and the test created it.
    prune_parent: Option<PathBuf>,
}

/// Creating and dropping one test directory.
impl CreatedDirectory {
    /// Creates the directory and remembers whether its parent must be pruned.
    ///
    /// What:
    ///      `pub fn create(path: PathBuf, prune_parent: Option<PathBuf>) -> Result<Self>`.
    /// Why:
    ///       Browser profiles must be fresh and must disappear after the test.
    ///
    /// # Errors
    ///
    /// Fails when the directory cannot be created.
    pub fn create(
        path: PathBuf,
        prune_parent: Option<PathBuf>,
    ) -> Result<Self> {
        std::fs::create_dir_all(&path)
            .with_context(|| return format!("creating test directory {}", path.display()))?;
        return Ok(Self {
            path,
            prune_parent,
        });
    }

    /// The directory path.
    #[must_use]
    pub fn path(&self) -> &Path {
        return self.path.as_path();
    }
}

/// Removing one test directory and an empty parent it created.
impl Drop for CreatedDirectory {
    /// Removes the directory tree and,
    /// when configured,
    /// its empty parent.
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
        if let Some(parent) = &self.prune_parent {
            let _ = std::fs::remove_dir(parent);
        }
    }
}

/// A child session process killed and reaped when the test ends or panics.
pub struct ChildGuard {
    /// The running session process.
    pub child: Child,
    /// The file holding the session's stderr for failure messages.
    pub log_path: PathBuf,
}

/// Evidence that explains what one session saw when a speech wait fails.
impl ChildGuard {
    /// Builds the session,
    /// Orca,
    /// listener,
    /// and process evidence for this child session.
    pub fn failure_evidence(&self) -> String {
        // The shared builder reads the log and Orca files while the session still runs.
        let runtime: PathBuf = runtime_directory();
        return speech_failure_evidence(
            self.log_path.as_path(),
            runtime.as_path(),
            self.child.id(),
        );
    }
}

/// Stopping a session that is still running when the test ends.
impl Drop for ChildGuard {
    /// Kills and reaps the child.
    fn drop(&mut self) {
        if let Ok(Some(_status)) = self.child.try_wait() {
            return;
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Finds an executable candidate on `PATH` or in the standard binary directories.
///
/// What:
///      `pub fn find_program(candidates: &[&str]) -> Option<PathBuf>`.
/// Why:
///       The caller turns a missing program into a failure that names it.
#[must_use]
pub fn find_program(candidates: &[&str]) -> Option<PathBuf> {
    let mut directories: Vec<PathBuf> = Vec::new();
    if let Some(search_path) = std::env::var_os("PATH") {
        directories.extend(std::env::split_paths(&search_path));
    }
    for directory in ["/usr/bin", "/usr/local/bin"] {
        directories.push(PathBuf::from(directory));
    }
    for candidate in candidates {
        for directory in &directories {
            let path = directory.join(candidate);
            let Ok(metadata) = std::fs::metadata(&path) else {
                continue;
            };
            if metadata.is_file() && (metadata.permissions().mode() & 0o111) != 0 {
                return Some(path);
            }
        }
    }
    return None;
}

/// Starts a headless Orca session with the given hosted command.
///
/// What:
///      `pub fn start_session(...) -> Result<(PathBuf, ChildGuard)>`.
/// Why:
///       One helper gives every browser test the same isolated environment and log capture.
///
/// # Errors
///
/// Fails when the session log cannot be created or the session process cannot start.
pub fn start_session(
    name: &str,
    directory: &Path,
    client_arguments: &[String],
    environment: &[(&str, &str)],
) -> Result<(PathBuf, ChildGuard)> {
    let runtime = runtime_directory();
    let socket = runtime.join(format!(
        "nws-orca-browser-{}-{name}.sock",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&socket);
    let log_path = directory.join(format!("{name}-session.log"));
    let log_file = std::fs::File::create(&log_path)
        .with_context(|| return format!("creating the session log {}", log_path.display()))?;
    // What:     `log_file.try_clone()` duplicates the log descriptor so stdout and stderr share one open file.
    // Why:      The hosted browser inherits the session's streams; capturing both keeps its own diagnostics.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logForStdout = fs.openSync(logPath, 'a');
    // ```
    let log_for_stdout = log_file
        .try_clone()
        .context("cloning the session log handle for stdout")?;
    let mut command = Command::new(env!("CARGO_BIN_EXE_monochromatic-nested-wayland-session"));
    command.args(["--headless", "--gpu", "software", "--screen-reader", "orca"]);
    command
        .arg("--socket")
        .arg(&socket)
        .arg("--")
        .args(client_arguments);
    for variable in [
        "DISPLAY",
        "WAYLAND_DISPLAY",
        "WAYLAND_SOCKET",
        "XAUTHORITY",
        "DBUS_SESSION_BUS_ADDRESS",
        "DBUS_STARTER_ADDRESS",
        "DBUS_STARTER_BUS_TYPE",
        "TMPDIR",
        "NO_AT_BRIDGE",
        "GNOME_ACCESSIBILITY",
        "ACCESSIBILITY_ENABLED",
    ] {
        command.env_remove(variable);
    }
    for (variable, value) in environment {
        command.env(variable, value);
    }
    command
        .stdin(Stdio::null())
        .stdout(Stdio::from(log_for_stdout))
        .stderr(Stdio::from(log_file));
    let child = command
        .spawn()
        .context("starting the screen reader session")?;
    return Ok((
        socket,
        ChildGuard {
            child,
            log_path,
        },
    ));
}

/// Sends one request line to the control socket and returns its reply line.
///
/// # Errors
///
/// Fails when the socket cannot be reached,
/// written or read.
pub fn control(
    socket: &Path,
    line: &str,
) -> Result<String> {
    let mut stream = UnixStream::connect(socket)
        .with_context(|| return format!("connecting to control socket {}", socket.display()))?;
    stream
        .set_read_timeout(Some(CONTROL_READ_TIMEOUT))
        .context("setting the control read timeout")?;
    stream
        .write_all(line.as_bytes())
        .context("writing the control request")?;
    stream
        .write_all(b"\n")
        .context("writing the request newline")?;
    let mut reader = BufReader::new(stream);
    let mut reply = String::new();
    reader
        .read_line(&mut reply)
        .context("reading the control reply")?;
    return Ok(reply.trim_end().to_string());
}

/// Waits until the control socket answers `ping` with `ok`.
///
/// # Errors
///
/// Fails when the session exits or the start bound passes.
pub fn wait_for_ping(
    socket: &Path,
    session: &mut ChildGuard,
) -> Result<()> {
    let deadline = Instant::now() + SESSION_START_BOUND;
    loop {
        if let Ok(reply) = control(socket, "ping")
            && reply == "ok"
        {
            return Ok(());
        }
        if let Some(status) = session
            .child
            .try_wait()
            .context("checking the session process")?
        {
            bail!(
                "the session exited before answering ping: {status}; session log: {}",
                session.log_path.display(),
            );
        }
        if Instant::now() >= deadline {
            bail!(
                "the session did not answer ping within {SESSION_START_BOUND:?}; session log: {}",
                session.log_path.display(),
            );
        }
        std::thread::sleep(POLL_INTERVAL);
    }
}

/// Reads the trailing lines of one session log for a failure message.
///
/// What:
///      `fn session_log_tail(path: &Path) -> String`.
/// Why:
///       A failed browser test must show Firefox's own output beside the session log path.
#[must_use]
pub fn session_log_tail(path: &Path) -> String {
    // What:     `std::fs::read_to_string(path)` reads the whole log as UTF-8, returning an error if unreadable.
    // Why:      The log may not exist when the session failed before creating it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text: string;
    // try { text = fs.readFileSync(path, 'utf8'); } catch { return 'no session log'; }
    // ```
    let Ok(text) = std::fs::read_to_string(path) else {
        return String::from("no session log");
    };
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.len().saturating_sub(FAILURE_LOG_TAIL_LINES);
    return lines[start..].join("\n");
}

/// Waits until `windows` lists a title containing `encoded_title`.
///
/// # Errors
///
/// Fails when the session exits or the bound passes before the window appears.
pub fn wait_for_window_title(
    socket: &Path,
    session: &mut ChildGuard,
    encoded_title: &str,
) -> Result<String> {
    let deadline = Instant::now() + WINDOW_BOUND;
    let mut last = String::new();
    loop {
        if let Some(status) = session
            .child
            .try_wait()
            .context("checking the session process while waiting for its window")?
        {
            bail!(
                "the session exited before window {encoded_title} appeared: {status}; last windows answer: {last}; session log: {}\n{}",
                session.log_path.display(),
                session_log_tail(&session.log_path),
            );
        }
        if let Ok(reply) = control(socket, "windows") {
            last = reply;
            if last.starts_with("ok ") && last.contains(encoded_title) {
                return Ok(last);
            }
        }
        if Instant::now() >= deadline {
            bail!(
                "no window with title {encoded_title} appeared: {last}; session log: {}\n{}",
                session.log_path.display(),
                session_log_tail(&session.log_path),
            );
        }
        std::thread::sleep(POLL_INTERVAL);
    }
}

/// Reads recorded speech in rounds until every expected snippet is in the transcript.
///
/// # Errors
///
/// Fails when the speech bound passes or the control socket answers an unexpected error.
pub fn read_speech_until(
    socket: &Path,
    session: &ChildGuard,
    expected: &[&str],
) -> Result<String> {
    let deadline = Instant::now() + SPEECH_BOUND;
    let mut since: u64 = 0;
    let mut transcript = String::new();
    let mut has_utterance = false;
    loop {
        let request = format!(
            "speech --since {since} --quiet-ms {SPEECH_QUIET_MS} --timeout-ms {SPEECH_TIMEOUT_MS}"
        );
        let reply = control(socket, &request)?;
        if reply == "ok 0" {
            // No utterance arrived after the last sequence number yet.
        } else if let Some(rest) = reply.strip_prefix("ok ")
            && let Some((_count, records)) = rest.split_once(' ')
        {
            for record in records.split("; ") {
                let mut fields = record.split_whitespace();
                let sequence = fields
                    .next()
                    .and_then(|field| return field.strip_prefix("sequence="))
                    .and_then(|value| return value.parse::<u64>().ok());
                if let Some(value) = sequence {
                    since = since.max(value);
                }
                if let Some(text) = record.find("text=") {
                    // Orca can split one phrase into adjacent records when the voice changes between name and role;
                    // join records with the encoded space so a phrase spoken across them still matches.
                    if has_utterance {
                        transcript.push_str("%20");
                    }
                    transcript.push_str(&record[text + 5..]);
                    has_utterance = true;
                }
            }
            if expected
                .iter()
                .all(|snippet| return transcript.contains(snippet))
            {
                return Ok(transcript);
            }
        } else if !reply.starts_with("err speech read after sequence")
            && !reply.starts_with("err no application registered")
            && !reply.starts_with("err Orca screen reader is not ready yet")
        {
            bail!(
                "unexpected speech answer: {reply};{}",
                session.failure_evidence()
            );
        }
        if Instant::now() >= deadline {
            bail!(
                "expected speech did not arrive; transcript: {transcript}; last answer: {reply};{}",
                session.failure_evidence()
            );
        }
        std::thread::sleep(POLL_INTERVAL);
    }
}

/// Removes runtime directory entries whose name contains one session's process number.
fn remove_runtime_entries_for_process(
    runtime: &Path,
    process: u32,
) {
    let marker = format!("-{process}-");
    let Ok(entries) = std::fs::read_dir(runtime) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let is_ours = name.starts_with("monochromatic-nested-wayland-session")
            || name.starts_with("nws-orca");
        if is_ours && name.contains(&marker) {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// Asks a session to quit,
/// waits for it bounded,
/// and cleans its runtime entries.
///
/// What:
///      `pub fn stop_session(socket: &Path, session: &mut ChildGuard)`.
/// Why:
///       Every test path,
///      including a failed assertion,
///      must leave no helper behind.
pub fn stop_session(
    socket: &Path,
    session: &mut ChildGuard,
) {
    let _ = control(socket, "quit");
    let deadline = Instant::now() + QUIT_BOUND;
    loop {
        match session.child.try_wait() {
            Ok(Some(_status)) => break,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(POLL_INTERVAL),
            _ => {
                let _ = session.child.kill();
                let _ = session.child.wait();
                break;
            }
        }
    }
    remove_runtime_entries_for_process(&runtime_directory(), session.child.id());
}
