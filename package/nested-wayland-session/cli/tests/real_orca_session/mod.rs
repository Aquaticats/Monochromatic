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

/// Imports the process-table collections used to print one session's process tree.
use std::collections::{
    HashMap,
    HashSet,
    VecDeque,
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

/// Most characters one evidence section carries in a failure message.
///
/// What:
///     `const EVIDENCE_CHARACTER_LIMIT: usize = 128 * 1024`.
///  A usize is the unsigned integer that can index a collection on this platform,
///  the sibling of `u32` and `u64`.
/// Why:
///     A failed test must carry its session log,
///     Orca debug log and process tree in the message itself,
///  cut to a size a CI log holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EVIDENCE_CHARACTER_LIMIT = 128 * 1024;
/// ```
const EVIDENCE_CHARACTER_LIMIT: usize = 128 * 1024;

/// Most characters one line of an evidence section carries in a failure message.
///
/// What:
///     `const EVIDENCE_LINE_CHARACTER_LIMIT: usize = 400`.
///  The sibling of `u32` and `u64` is chosen because slicing a string in Rust counts bytes,
///  and a line limit built from characters is counted after splitting into characters.
/// Why:
///     One tracing line listing every EGL extension would otherwise fill the whole log budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EVIDENCE_LINE_CHARACTER_LIMIT = 400;
/// ```
const EVIDENCE_LINE_CHARACTER_LIMIT: usize = 400;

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

/// Cuts one evidence line to the log-friendly width.
///
/// What:
///     `fn truncate_evidence_line(line: &str) -> String`
///  keeps at most [`EVIDENCE_LINE_CHARACTER_LIMIT`] characters and appends a cut marker.
///  `&str` is borrowed text and `String` is owned text,
///  the sibling of `&str`.
/// Why:
///     Long tracing and command lines must not hide the other evidence lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const truncateEvidenceLine = (line: string): string =>
///   line.length <= EVIDENCE_LINE_CHARACTER_LIMIT ? line : line.slice(0, EVIDENCE_LINE_CHARACTER_LIMIT) + " ... [line cut]";
/// ```
fn truncate_evidence_line(line: &str) -> String {
    // What:     `line.chars().collect::<Vec<char>>()` turns the UTF-8 text into its characters,
    //           a `Vec` being the growable list sibling of an array or slice.
    // Why:      Cutting by character never splits a multi-byte character.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const characters = [...line];
    // ```
    let characters: Vec<char> = line.chars().collect();
    if characters.len() <= EVIDENCE_LINE_CHARACTER_LIMIT {
        // `line.to_owned()` copies the borrowed text into an owned String.
        return line.to_owned();
    }
    // `.take(...)` keeps only the first N characters before collecting them into owned text.
    let head: String = characters
        .into_iter()
        .take(EVIDENCE_LINE_CHARACTER_LIMIT)
        .collect();
    // `format!` builds the owned result with the cut marker.
    return format!("{head} ... [line cut]");
}

/// Cuts a whole evidence section to the log-friendly budget,
/// keeping its beginning and end.
///
/// What:
///     `fn bounded_evidence_text(text: &str) -> String`
///  truncates each line,
///  keeps the whole text when it fits,
///  and otherwise keeps half the character budget from each end with an omission note.
/// Why:
///     The startup of a log and its failure end both matter,
///  and a failure message must stay small enough for a CI log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function boundedEvidenceText(text: string): string {
///   const joined = text.split("\n").map(truncateEvidenceLine).join("\n");
///   const characters = [...joined];
///   if (characters.length <= EVIDENCE_CHARACTER_LIMIT) return joined;
///   const half = Math.floor(EVIDENCE_CHARACTER_LIMIT / 2);
///   return characters.slice(0, half).join("") + `... ${characters.length - 2 * half} characters omitted ...`
///     + characters.slice(-half).join("");
/// }
/// ```
fn bounded_evidence_text(text: &str) -> String {
    // What:     `.lines()` splits on newlines, `.map(truncate_evidence_line)` shortens each line,
    //           and `.collect::<Vec<String>>()` gathers the owned lines into a list.
    // Why:      Every line is bounded before the whole section's budget is measured.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = text.split("\n").map(truncateEvidenceLine);
    // ```
    let lines: Vec<String> = text.lines().map(truncate_evidence_line).collect();
    let joined: String = lines.join("\n");
    // `chars()` walks the joined text one character at a time.
    let characters: Vec<char> = joined.chars().collect();
    if characters.len() <= EVIDENCE_CHARACTER_LIMIT {
        return joined;
    }
    let half = EVIDENCE_CHARACTER_LIMIT / 2;
    let omitted = characters.len() - half * 2;
    // `collect()` builds owned text from an iterator of characters.
    let head: String = characters.iter().take(half).copied().collect();
    let tail: String = characters
        .iter()
        .skip(characters.len() - half)
        .copied()
        .collect();
    // What:     `format!` builds the owned section with both ends and the omitted count,
    //           `{omitted}` naming the local variable.
    // Why:      A reader sees how much sat between the kept parts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${head}\n... ${omitted} characters omitted ...\n${tail}`;
    // ```
    return format!("{head}\n... {omitted} characters omitted ...\n{tail}");
}

/// Reads one evidence file and bounds its text for a failure message.
///
/// What:
///     `fn read_evidence_file(path: &Path) -> String`
///  reads `path` as UTF-8 and answers the bounded text,
///  or a sentence naming the path when it cannot be read.
/// Why:
///     The path is gone with a rented machine,
///  so the failure message must carry the file's content itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readEvidenceFile(path: string): string {
///   try { return boundedEvidenceText(readFileSync(path, "utf8")); }
///   catch (error) { return `(could not read ${path}: ${String(error)})`; }
/// }
/// ```
fn read_evidence_file(path: &Path) -> String {
    // `match` branches on the `Result` ("success or error") of reading the file.
    return match fs::read_to_string(path) {
        Ok(text) => bounded_evidence_text(&text),
        Err(error) => format!("(could not read {}: {error})", path.display()),
    };
}

/// One process entry printed in a session's process tree.
struct ProcessEvidence {
    /// Process number.
    process: u32,
    /// Parent process number.
    parent: u32,
    /// Command name from `/proc/<pid>/stat`.
    name: String,
    /// Process state letter from `/proc/<pid>/stat`.
    state: char,
    /// Command line joined from `/proc/<pid>/cmdline`.
    command: String,
}

/// Builds the process tree below one session process from `/proc`.
///
/// What:
///     `fn process_tree_evidence(root: u32) -> String`
///  walks `/proc`,
///  keeps every descendant of `root`,
///  and prints each as indented `pid ppid state name command` lines.
/// Why:
///     A missing Orca,
///     dead helper or missing hosted app in a failure must be visible in the log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processTreeEvidence(root: number): string {
///   const processes = new Map();
///   for (const entry of readdirSync("/proc")) { /* parse stat and cmdline */ }
///   const children = groupBy(processes, p => p.parent);
///   const lines = [];
///   const queue = [[root, 0]];
///   while (queue.length) { const [pid, depth] = queue.shift();
///     lines.push("  ".repeat(depth) + `${pid} ...`); queue.push(...(children.get(pid) ?? []).map(kid => [kid, depth + 1])); }
///   return boundedEvidenceText(lines.join("\n"));
/// }
/// ```
fn process_tree_evidence(root: u32) -> String {
    // What:     `HashMap<u32, ProcessEvidence>` is a hash table keyed by process number,
    //           the sibling of `BTreeMap` which keeps its keys sorted.
    // Why:      Each `/proc` entry is looked up by its process number while walking the tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const processes = new Map<number, ProcessEvidence>();
    // ```
    let mut processes: HashMap<u32, ProcessEvidence> = HashMap::new();
    // `std::fs::read_dir("/proc")` answers `Result<ReadDir>`; `let Ok(...) = ... else` returns early on error.
    let Ok(entries) = fs::read_dir("/proc") else {
        return String::from("(could not list /proc)");
    };
    for entry in entries.flatten() {
        // What:     `.file_name().to_string_lossy().into_owned()` turns the directory entry name
        //           into owned UTF-8 even if the raw bytes were not UTF-8.
        // Why:      `/proc` holds non-numeric entries beside process directories.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = entry.name;
        // ```
        let name = entry.file_name().to_string_lossy().into_owned();
        let Ok(process_number) = name.parse::<u32>() else {
            continue;
        };
        let Ok(stat) = fs::read_to_string(entry.path().join("stat")) else {
            continue;
        };
        let Some(close) = stat.rfind(") ") else {
            continue;
        };
        let Some(open) = stat.find('(') else {
            continue;
        };
        let Some(command_name) = stat.get(open + 1..close) else {
            continue;
        };
        let Some(rest) = stat.get(close + 2..) else {
            continue;
        };
        let mut fields = rest.split_whitespace();
        let Some(state) = fields.next().and_then(|value| value.chars().next()) else {
            continue;
        };
        let Some(parent) = fields.next().and_then(|value| value.parse::<u32>().ok()) else {
            continue;
        };
        // What:     `fs::read` reads raw bytes and `String::from_utf8_lossy` views them as text,
        //           replacing invalid sequences; `.replace('\0', " ")` turns NUL separators into spaces.
        // Why:      A command line is NUL-separated and may hold non-UTF-8 paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = readFileSync(`/proc/${processNumber}/cmdline`).toString().replaceAll("\0", " ").trim();
        // ```
        let command_bytes = fs::read(entry.path().join("cmdline")).unwrap_or_default();
        let command = String::from_utf8_lossy(&command_bytes)
            .replace('\0', " ")
            .trim()
            .to_owned();
        // `processes.insert(...)` stores the record under its process number.
        processes.insert(
            process_number,
            ProcessEvidence {
                process: process_number,
                parent,
                name: command_name.to_owned(),
                state,
                command,
            },
        );
    }
    // What:     `HashMap<u32, Vec<u32>>` groups child process numbers by parent,
    //           a `Vec` being the growable list sibling of an array or slice.
    // Why:      Walking children from the root prints one tree rather than a flat process list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const children = new Map<number, number[]>();
    // ```
    let mut children: HashMap<u32, Vec<u32>> = HashMap::new();
    for process in processes.values() {
        children
            .entry(process.parent)
            .or_default()
            .push(process.process);
    }
    for list in children.values_mut() {
        list.sort_unstable();
    }
    // What:     `VecDeque<(u32, usize)>` is a queue of process number and tree depth,
    //           its sibling `Vec` popping from the front is O(n) where this queue is O(1).
    // Why:      Descendants are visited breadth first so every child prints below its parent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const queue: Array<[number, number]> = [[root, 0]];
    // ```
    let mut queue: VecDeque<(u32, usize)> = VecDeque::new();
    queue.push_back((root, 0));
    // `HashSet<u32>` remembers visited process numbers, the sibling of `BTreeSet` which keeps order.
    let mut seen: HashSet<u32> = HashSet::new();
    let mut lines: Vec<String> = Vec::new();
    while let Some((process_number, depth)) = queue.pop_front() {
        if !seen.insert(process_number) {
            continue;
        }
        let Some(process) = processes.get(&process_number) else {
            if process_number == root {
                lines.push(format!("{root} (session process not found in /proc)"));
            }
            continue;
        };
        // `"  ".repeat(depth)` builds the indentation of a child line.
        let indent = "  ".repeat(depth);
        lines.push(format!(
            "{indent}pid={} ppid={} state={} name={} command={}",
            process.process, process.parent, process.state, process.name, process.command
        ));
        if let Some(kids) = children.get(&process_number) {
            for kid in kids {
                queue.push_back((*kid, depth + 1));
            }
        }
    }
    if lines.len() <= 1 && processes.contains_key(&root) {
        lines.push(String::from("(no descendant processes found)"));
    }
    return bounded_evidence_text(&lines.join("\n"));
}

/// Builds the bounded text of a session's Orca debug and error logs.
///
/// What:
///     `fn orca_debug_log_evidence(runtime: &Path, session_process: u32) -> String`
///  finds the `nws-orca-log-<session process>-*` directories under the runtime directory
///  and appends the bounded content of `orca-debug.log` and `orca-stderr.log` from each.
/// Why:
///     The session log names the debug path on the rented machine,
///  and that path is gone when the machine is destroyed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function orcaDebugLogEvidence(runtime: string, sessionProcess: number): string {
///   const prefix = `nws-orca-log-${sessionProcess}-`;
///   const directories = readdirSync(runtime).filter(n => n.startsWith(prefix)).sort();
///   return directories.flatMap(dir => ["orca-debug.log", "orca-stderr.log"].map(file =>
///     `--- ${join(runtime, dir, file)} ---\n${readEvidenceFile(join(runtime, dir, file))}`)).join("\n");
/// }
/// ```
fn orca_debug_log_evidence(
    runtime: &Path,
    session_process: u32,
) -> String {
    // What:     `format!("nws-orca-log-{session_process}-")` builds the directory-name prefix
    //           the session's `OrcaLayout` uses.
    // Why:      The prefix ties this session's logs to its own process number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefix = `nws-orca-log-${sessionProcess}-`;
    // ```
    let prefix = format!("nws-orca-log-{session_process}-");
    let Ok(entries) = fs::read_dir(runtime) else {
        return format!("(could not list runtime directory {})", runtime.display());
    };
    let mut directories: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let matches = path
            .file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with(&prefix));
        if matches {
            directories.push(path);
        }
    }
    directories.sort();
    if directories.is_empty() {
        return format!(
            "(no Orca log directory named {prefix}* in {})",
            runtime.display()
        );
    }
    let mut sections: Vec<String> = Vec::new();
    for directory in directories {
        for file_name in ["orca-debug.log", "orca-stderr.log"] {
            let path = directory.join(file_name);
            if !path.is_file() {
                continue;
            }
            sections.push(format!(
                "--- {} ---\n{}",
                path.display(),
                read_evidence_file(&path)
            ));
        }
    }
    if sections.is_empty() {
        return format!("(no Orca log files under {})", runtime.display());
    }
    return sections.join("\n");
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
    ///     `fn failure_evidence(&self) -> String`
    ///  reads this session's log,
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
