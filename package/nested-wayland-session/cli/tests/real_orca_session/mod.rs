//! Shared harness for the real-Orca toolkit tests.
//!
//! Starts the session binary headless with `--screen-reader orca` and one hosted app,
//! drives the control socket through its speech and accessibility commands,
//! and removes its own runtime entries and socket when the test ends.

/// Imports the result channel for fallible test steps.
use anyhow::{
    Context,
    Result,
    bail,
};

/// Imports the standard library pieces for files,
/// sockets,
/// processes,
/// and time.
use std::{
    fs::{
        self,
        File,
    },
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

/// Imports the control-protocol text encoder so expectations match the wire form.
use nested_wayland_session::wire_text::encode_text;

/// Reads what a failed session leaves behind:
/// its log,
/// Orca's logs and its process tree.
mod what_a_failed_session_leaves;

/// Imports the three readers a failure message is built from.
use what_a_failed_session_leaves::{
    orca_debug_log_evidence,
    process_tree_evidence,
    read_evidence_file,
};

/// How long a session gets to answer `ping` after it starts.
const SESSION_START_TIMEOUT: Duration = Duration::from_secs(60);

/// How long one speech expectation may wait.
const SPEECH_DEADLINE: Duration = Duration::from_secs(30);

/// How long the speech command waits for no new utterance before answering.
const SPEECH_QUIET_MS: u64 = 300;

/// How long one `speech` control call waits before reporting its timeout.
const SPEECH_POLL_TIMEOUT_MS: u64 = 4000;

/// How long a control-socket read may wait.
const CONTROL_READ_TIMEOUT: Duration = Duration::from_secs(60);

/// How long a graceful `quit` waits for the session process to exit.
const QUIT_TIMEOUT: Duration = Duration::from_secs(15);

/// How long between polling attempts for speech or the accessibility tree.
const POLL_INTERVAL: Duration = Duration::from_millis(100);

/// How long the state-tree check waits for the expected focused button.
const FOCUS_DEADLINE: Duration = Duration::from_secs(20);

/// A running screen reader session and the paths its test owns.
pub struct RealOrcaSession {
    /// The session process.
    child: Child,
    /// Process number recorded for runtime-entry cleanup.
    process_id: u32,
    /// The control socket in the short runtime directory.
    socket: PathBuf,
    /// The per-test directory holding the session log.
    test_directory: PathBuf,
    /// The per-user runtime directory where session entries are created.
    runtime_directory: PathBuf,
    /// The session stderr log,
    /// named in failure messages.
    log_path: PathBuf,
}

/// The path of one fixture file under `tests/fixtures`.
pub fn fixture_path(name: &str) -> PathBuf {
    return PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
}

/// Reads the short per-user runtime directory where sockets fit.
fn runtime_directory() -> Result<PathBuf> {
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").context("XDG_RUNTIME_DIR is not set")?;
    return Ok(PathBuf::from(runtime));
}

/// Removes runtime entries whose names carry one session process number.
fn remove_runtime_entries_for_process(
    runtime: &Path,
    process: u32,
) {
    let marker = format!("-{process}-");
    let Ok(entries) = fs::read_dir(runtime) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let is_ours = name.starts_with("monochromatic-nested-wayland-session")
            || name.starts_with("nws-orca");
        if is_ours && name.contains(&marker) {
            if entry.path().is_dir() {
                let _ = fs::remove_dir_all(entry.path());
            } else {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
}

/// Starts a headless screen reader session hosting `program fixture`.
pub fn start(
    name: &str,
    program: &str,
    fixture: &Path,
) -> Result<RealOrcaSession> {
    let runtime_directory = runtime_directory()
        .context("finding the runtime directory for the screen reader session")?;
    let test_directory = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("nws-orca-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&test_directory);
    fs::create_dir_all(&test_directory).context("making the test directory")?;
    let socket = runtime_directory.join(format!(
        "nws-orca-toolkit-{}-{name}.sock",
        std::process::id()
    ));
    let _ = fs::remove_file(&socket);
    let log_path = test_directory.join(format!("{name}-session.log"));
    let log_file = File::create(&log_path).context("creating the session log")?;
    let mut command = Command::new(env!("CARGO_BIN_EXE_monochromatic-nested-wayland-session"));
    command
        .args([
            "--headless",
            "--gpu",
            "software",
            "--screen-reader",
            "orca",
            "--socket",
        ])
        .arg(&socket)
        .arg("--")
        .arg(program)
        .arg(fixture)
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .env_remove("XAUTHORITY")
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .env_remove("DBUS_STARTER_ADDRESS")
        .env_remove("DBUS_STARTER_BUS_TYPE")
        .env_remove("QT_LINUX_ACCESSIBILITY_ALWAYS_ON")
        .env_remove("QT_ACCESSIBILITY")
        .env_remove("QT_QPA_PLATFORM")
        .env_remove("SLINT_BACKEND")
        .env_remove("NO_AT_BRIDGE")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(log_file));
    let child = command
        .spawn()
        .context("starting the screen reader session")?;
    let process_id = child.id();
    return Ok(RealOrcaSession {
        child,
        process_id,
        socket,
        test_directory,
        runtime_directory,
        log_path,
    });
}

/// Sends one request line to the control socket and returns its trimmed reply.
fn control(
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

/// Extracts the `states` token of one `a11y` record.
fn states_of_record(record: &str) -> &str {
    for token in record.split_whitespace() {
        if let Some(states) = token.strip_prefix("states=") {
            return states;
        }
    }
    return "";
}

/// Methods that drive one running session.
impl RealOrcaSession {
    /// Builds the bounded evidence a failed test shows in its message.
    ///
    /// What:
    ///     `fn failure_evidence(&self) -> String` reads this session's log,
    ///  its Orca debug and error logs,
    ///  and the process tree below the session process.
    /// Why:
    ///     The files and the rented machine do not outlive the test,
    ///  so the failure message itself must carry what a reader needs to name the cause.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// failureEvidence(): string {
    ///   return `\n--- session log: ${this.logPath} ---\n${readEvidenceFile(this.logPath)}`
    ///     + `\n--- Orca debug log ---\n${orcaDebugLogEvidence(this.runtimeDirectory, this.processId)}`
    ///     + `\n--- process tree of session ${this.processId} ---\n${processTreeEvidence(this.processId)}`;
    /// }
    /// ```
    fn failure_evidence(&self) -> String {
        // `format!` builds the one owned text every failure message appends.
        return format!(
            "\n--- session log: {} ---\n{}\n--- Orca debug log ---\n{}\n--- process tree of session {} ---\n{}",
            self.log_path.display(),
            read_evidence_file(&self.log_path),
            orca_debug_log_evidence(&self.runtime_directory, self.process_id),
            self.process_id,
            process_tree_evidence(self.process_id),
        );
    }

    /// Waits until the session answers `ping` with `ok`.
    pub fn wait_for_ping(&mut self) -> Result<()> {
        let deadline = Instant::now() + SESSION_START_TIMEOUT;
        loop {
            if let Ok(reply) = control(&self.socket, "ping")
                && reply == "ok"
            {
                return Ok(());
            }
            if let Some(status) = self
                .child
                .try_wait()
                .context("checking the session process")?
            {
                bail!(
                    "the session exited before answering ping: {status};{}",
                    self.failure_evidence(),
                );
            }
            if Instant::now() >= deadline {
                bail!(
                    "the session did not answer ping within {} s;{}",
                    SESSION_START_TIMEOUT.as_secs(),
                    self.failure_evidence(),
                );
            }
            std::thread::sleep(POLL_INTERVAL);
        }
    }

    /// Reads speech records after `since` until `predicate` sees the new text or the deadline passes.
    ///
    /// Returns the new transcript and the last sequence number to pass as `since` next time.
    pub fn read_speech_until(
        &self,
        since: u64,
        predicate: impl Fn(&str) -> bool,
    ) -> Result<(String, u64)> {
        let deadline = Instant::now() + SPEECH_DEADLINE;
        let mut sequence = since;
        let mut transcript = String::new();
        loop {
            let request = format!(
                "speech --since {sequence} --quiet-ms {SPEECH_QUIET_MS} --timeout-ms {SPEECH_POLL_TIMEOUT_MS}"
            );
            let reply = control(&self.socket, &request)?;
            if reply == "ok 0" {
                // No utterance arrived after the last sequence number yet.
            } else if let Some(rest) = reply.strip_prefix("ok ")
                && let Some((_count, records)) = rest.split_once(' ')
            {
                for record in records.split("; ") {
                    for field in record.split_whitespace() {
                        if let Some(value) = field.strip_prefix("sequence=")
                            && let Ok(parsed) = value.parse::<u64>()
                        {
                            sequence = sequence.max(parsed);
                        }
                    }
                    if let Some(text) = record.find("text=") {
                        transcript.push_str(&record[text + 5..]);
                        transcript.push('\n');
                    }
                }
                if predicate(&transcript) {
                    return Ok((transcript, sequence));
                }
            } else if !reply.starts_with("err speech read after sequence")
                && !reply.starts_with("err no application registered")
                && !reply.starts_with("err Orca screen reader is not ready yet")
            {
                bail!(
                    "unexpected speech answer: {reply};{}",
                    self.failure_evidence(),
                );
            }
            if Instant::now() >= deadline {
                bail!(
                    "expected speech did not arrive; transcript: {transcript}; last answer: {reply};{}",
                    self.failure_evidence(),
                );
            }
            std::thread::sleep(POLL_INTERVAL);
        }
    }

    /// Waits until the accessibility tree shows a focused push button with `label`.
    pub fn wait_for_focused_button(
        &self,
        label: &str,
    ) -> Result<String> {
        let encoded_role = "role=push%20button";
        let encoded_name = format!("name={}", encode_text(label));
        let deadline = Instant::now() + FOCUS_DEADLINE;
        loop {
            let reply = control(&self.socket, "a11y")?;
            if let Some(rest) = reply.strip_prefix("ok ")
                && let Some((_count, records)) = rest.split_once(' ')
            {
                for record in records.split("; ") {
                    let is_button = record
                        .split_whitespace()
                        .any(|token| return token == encoded_role);
                    let has_name = record
                        .split_whitespace()
                        .any(|token| return token == encoded_name);
                    if is_button && has_name && states_of_record(record).contains("focused") {
                        return Ok(record.to_string());
                    }
                }
            }
            if Instant::now() >= deadline {
                bail!(
                    "the focused push button {label} did not appear; last a11y answer: {reply};{}",
                    self.failure_evidence(),
                );
            }
            std::thread::sleep(POLL_INTERVAL);
        }
    }

    /// Sends one named key through the session's `key` command and checks the `ok` reply.
    pub fn press_key(
        &self,
        key: &str,
    ) -> Result<()> {
        let reply = control(&self.socket, &format!("key {key}"))?;
        if reply != "ok" {
            bail!("key {key} answered {reply};{}", self.failure_evidence());
        }
        return Ok(());
    }

    /// Asks the session to quit,
    /// waits for it,
    /// and removes the test directory.
    pub fn finish(mut self) -> Result<()> {
        let reply = control(&self.socket, "quit")?;
        if reply != "ok" {
            bail!("quit answered {reply};{}", self.failure_evidence());
        }
        let deadline = Instant::now() + QUIT_TIMEOUT;
        loop {
            if self
                .child
                .try_wait()
                .context("checking the session process after quit")?
                .is_some()
            {
                break;
            }
            if Instant::now() >= deadline {
                let _ = self.child.kill();
                let _ = self.child.wait();
                bail!(
                    "the session did not exit within {} s;{}",
                    QUIT_TIMEOUT.as_secs(),
                    self.failure_evidence(),
                );
            }
            std::thread::sleep(POLL_INTERVAL);
        }
        if std::env::var_os("NWS_KEEP_ORCA_RUNTIME").is_none() {
            let _ = fs::remove_dir_all(&self.test_directory);
        }
        return Ok(());
    }
}

/// Stops the session and removes its runtime entries when the test ends or panics.
impl Drop for RealOrcaSession {
    fn drop(&mut self) {
        if let Ok(None) = self.child.try_wait() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
        if std::env::var_os("NWS_KEEP_ORCA_RUNTIME").is_some() {
            return;
        }
        let _ = fs::remove_file(&self.socket);
        remove_runtime_entries_for_process(&self.runtime_directory, self.process_id);
    }
}
