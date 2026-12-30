//! What a failed real-Orca session leaves behind,
//! cut to a size a CI log holds:
//! the session's log,
//! Orca's debug and error logs,
//! and the processes below the session.
//!
//! The rented machine is gone when somebody reads the failure,
//! so the message carries the contents and not the paths.

/// Imports the process-table collections used to print one session's process tree.
use std::{
    collections::{
        HashMap,
        HashSet,
        VecDeque,
    },
    fs,
    path::{
        Path,
        PathBuf,
    },
};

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
///     `fn bounded_evidence_text(text: &str) -> String` truncates each line,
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
///     `fn read_evidence_file(path: &Path) -> String` reads `path` as UTF-8 and answers the bounded text,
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
pub(super) fn read_evidence_file(path: &Path) -> String {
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
///     `fn process_tree_evidence(root: u32) -> String` walks `/proc`,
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
pub(super) fn process_tree_evidence(root: u32) -> String {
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
        let Some(state) = fields.next().and_then(|value| {
            return value.chars().next();
        }) else {
            continue;
        };
        let Some(parent) = fields.next().and_then(|value| {
            return value.parse::<u32>().ok();
        }) else {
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

/// Finds the kept Orca log directories of one session process under the runtime directory.
///
/// What:
///     `fn orca_log_directory_entries(runtime: &Path, session_process: u32)`
///  lists and sorts the `nws-orca-log-<session process>-*` directories under `runtime`.
/// Why:
///     The timeline summary and the full log reader must select the same directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const orcaLogDirectories = (runtime: string, sessionProcess: number): string[] =>
///   readdirSync(runtime).filter(n => n.startsWith(`nws-orca-log-${sessionProcess}-`)).sort();
/// ```
fn orca_log_directory_entries(
    runtime: &Path,
    session_process: u32,
) -> Result<Vec<PathBuf>, String> {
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
        return Err(format!(
            "(could not list runtime directory {})",
            runtime.display()
        ));
    };
    let mut directories: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let matches = path.file_name().is_some_and(|name| {
            return name.to_string_lossy().starts_with(&prefix);
        });
        if matches {
            directories.push(path);
        }
    }
    directories.sort();
    if directories.is_empty() {
        return Err(format!(
            "(no Orca log directory named {prefix}* in {})",
            runtime.display()
        ));
    }
    return Ok(directories);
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
///   const directories = orcaLogDirectories(runtime, sessionProcess);
///   return directories.flatMap(dir => ["orca-debug.log", "orca-stderr.log"].map(file =>
///     `--- ${join(runtime, dir, file)} ---\n${readEvidenceFile(join(runtime, dir, file))}`)).join("\n");
/// }
/// ```
pub(super) fn orca_debug_log_evidence(
    runtime: &Path,
    session_process: u32,
) -> String {
    // The shared directory reader names why it has no directories.
    let directories: Vec<PathBuf> = match orca_log_directory_entries(runtime, session_process) {
        Ok(found) => found,
        Err(message) => return message,
    };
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

/// Session lines that name a window,
/// its focus,
/// or GTK's accessibility listener state.
///
/// What:
///     `const SESSION_WINDOW_TRACE_MARKERS: [&str; 12]`
///  holds the message fragments the focused failure summary keeps from the session log.
/// Why:
///     The fixture's own signal handlers,
///     GTK's accessibility debug lines,
///  and the session's focus logs share one log file;
///  this list keeps exactly those timing lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SESSION_WINDOW_TRACE_MARKERS = [
///   "NWS_GTK4_DIALOG",
///   "Registering event listener",
///   "Connected to the a11y registry",
///   "keyboard focus moved to a toplevel",
///   "giving first keyboard focus",
///   "re-sending keyboard focus",
/// ];
/// ```
const SESSION_WINDOW_TRACE_MARKERS: [&str; 12] = [
    "NWS_GTK4_DIALOG",
    "Registering event listener",
    "Connected to the a11y registry",
    "Registering (",
    "Using ATSPI bus address",
    "Orca is ready and its speech capture is running",
    "spawned hosted client",
    "scheduled the readiness-gated first keyboard focus",
    "the named accessible toplevel appeared on the accessibility bus",
    "giving first keyboard focus",
    "re-sending keyboard focus",
    "keyboard focus moved to a toplevel",
];

/// Whether one session log line belongs in the window and listener timing summary.
fn is_window_or_listener_trace_line(line: &str) -> bool {
    for marker in SESSION_WINDOW_TRACE_MARKERS {
        if line.contains(marker) {
            return true;
        }
    }
    return false;
}

/// States,
/// in one line,
/// whether the application saw an accessibility listener before activating.
///
/// What:
///     `fn listener_before_activation_summary(lines: &[String]) -> String`
///  compares the first GTK listener registration line with the first fixture activation line.
/// Why:
///     A reader must see at once whether GTK could emit its active event to any listener.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listenerBeforeActivationSummary(lines: string[]): string {
///   const listener = lines.findIndex(line => line.includes("Registering event listener"));
///   const active = lines.findIndex(line => line.includes("NWS_GTK4_DIALOG")
///     && line.includes("event=notify_is_active_enter") && line.includes("active=true"));
///   return `listener seen before activation: ${listener >= 0 && active >= 0 ? (listener < active ? "yes" : "no") : "unknown"}`;
/// }
/// ```
fn listener_before_activation_summary(lines: &[String]) -> String {
    let first_listener: Option<usize> = lines
        .iter()
        .position(|line| return line.contains("Registering event listener"));
    let first_activation: Option<usize> = lines.iter().position(|line| {
        return line.contains("NWS_GTK4_DIALOG")
            && line.contains("event=notify_is_active_enter")
            && line.contains("active=true");
    });
    return match (first_listener, first_activation) {
        (Some(listener), Some(activation)) => {
            let order = if listener < activation { "yes" } else { "no" };
            format!("listener seen before activation: {order}")
        }
        (Some(_), None) => {
            String::from("listener seen before activation: unknown (no fixture activation line)")
        }
        (None, Some(_)) => {
            String::from("listener seen before activation: no (no GTK listener registration line)")
        }
        (None, None) => String::from(
            "listener seen before activation: unknown (no listener registration or fixture activation line)",
        ),
    };
}

/// Builds the session-log lines that show GTK listener registration and window focus and activation.
///
/// What:
///     `fn session_focus_and_listener_trace(session_log: &Path) -> String`
///  keeps the fixture trace,
///     GTK accessibility debug lines,
///     and the session's own focus lines,
///  prefixed with the derived listener-before-activation answer.
/// Why:
///     The failure message must show the order and times without a reader filtering a large log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sessionFocusAndListenerTrace(log: string): string {
///   const lines = readFileSync(log, "utf8").split("\n").filter(isWindowOrListenerTraceLine);
///   return listenerBeforeActivationSummary(lines) + "\n" + boundedEvidenceText(lines.join("\n"));
/// }
/// ```
pub(super) fn session_focus_and_listener_trace(session_log: &Path) -> String {
    // What:     `fs::read_to_string(session_log)` returns the log text or an error.
    // Why:      A session that failed before writing its log still needs a readable answer.
    let Ok(text) = fs::read_to_string(session_log) else {
        return format!("(could not read session log {})", session_log.display());
    };
    let lines: Vec<String> = text
        .lines()
        .filter(|line| return is_window_or_listener_trace_line(line))
        .map(str::to_owned)
        .collect();
    let summary: String = listener_before_activation_summary(&lines);
    if lines.is_empty() {
        return format!(
            "{summary}\n(no fixture, GTK accessibility, or session focus lines in session log)"
        );
    }
    return format!("{summary}\n{}", bounded_evidence_text(&lines.join("\n")));
}

/// Orca debug-log fragments that name a focus or activation event and what Orca did with it.
///
/// What:
///     `const ORCA_FOCUS_ACTIVATION_MARKERS: [&str; 6]`
///  holds the event,
///     queue,
///     focus-manager,
///     and speech markers kept from Orca's debug log.
/// Why:
///     These are the lines that tell which event Orca took first and whether it spoke the title.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ORCA_FOCUS_ACTIVATION_MARKERS = [
///   "object:state-changed:active",
///   "object:state-changed:focused",
///   "window:activate",
///   "window:deactivate",
///   "FOCUS MANAGER",
///   "SPEECH OUTPUT",
/// ];
/// ```
const ORCA_FOCUS_ACTIVATION_MARKERS: [&str; 6] = [
    "object:state-changed:active",
    "object:state-changed:focused",
    "window:activate",
    "window:deactivate",
    "FOCUS MANAGER",
    "SPEECH OUTPUT",
];

/// Whether one Orca debug-log line names a focus or activation event or its handling.
fn is_orca_focus_or_activation_line(line: &str) -> bool {
    for marker in ORCA_FOCUS_ACTIVATION_MARKERS {
        if line.contains(marker) {
            return true;
        }
    }
    return false;
}

/// Builds the Orca debug-log lines that show the focus and activation events Orca took.
///
/// What:
///     `fn orca_focus_activation_timeline_evidence(runtime: &Path, session_process: u32) -> String`
///  reads each of the session's Orca debug logs and keeps the event,
///     queue,
///     focus-manager,
///  and speech lines with their own timestamps.
/// Why:
///     The failure message must show which focus and activation events Orca took and what it did,
///  even when the full debug log is cut by the evidence budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function orcaFocusActivationTimelineEvidence(runtime: string, sessionProcess: number): string {
///   const files = orcaLogDirectories(runtime, sessionProcess).map(dir => join(dir, "orca-debug.log"));
///   return files.map(file => `--- ${file} ---\n` + boundedEvidenceText(
///     readFileSync(file, "utf8").split("\n").filter(isOrcaFocusOrActivationLine).join("\n"))).join("\n");
/// }
/// ```
pub(super) fn orca_focus_activation_timeline_evidence(
    runtime: &Path,
    session_process: u32,
) -> String {
    let directories: Vec<PathBuf> = match orca_log_directory_entries(runtime, session_process) {
        Ok(found) => found,
        Err(message) => return message,
    };
    let mut sections: Vec<String> = Vec::new();
    for directory in directories {
        let path: PathBuf = directory.join("orca-debug.log");
        if !path.is_file() {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let lines: Vec<String> = text
            .lines()
            .filter(|line| return is_orca_focus_or_activation_line(line))
            .map(str::to_owned)
            .collect();
        sections.push(format!(
            "--- {} ---\n{}",
            path.display(),
            bounded_evidence_text(&lines.join("\n"))
        ));
    }
    if sections.is_empty() {
        return format!("(no Orca debug log under {})", runtime.display());
    }
    return sections.join("\n");
}

/// Builds every evidence section a failed speech wait appends to its message.
///
/// What:
///     `pub(crate) fn speech_failure_evidence(session_log: &Path, runtime: &Path, session_process: u32) -> String`
///  joins the listener and focus summary,
///     Orca's focus and activation timeline,
///  the full session log,
///     the full Orca debug log,
///     and the process tree.
/// Why:
///     Every Orca test's speech wait shows the same cause evidence from its own session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function speechFailureEvidence(sessionLog: string, runtime: string, sessionProcess: number): string {
///   return `\n--- session focus, listener and fixture trace: ${sessionLog} ---\n`
///     + sessionFocusAndListenerTrace(sessionLog)
///     + `\n--- Orca focus and activation timeline ---\n${orcaFocusActivationTimelineEvidence(runtime, sessionProcess)}`
///     + `\n--- session log: ${sessionLog} ---\n${readEvidenceFile(sessionLog)}`
///     + `\n--- Orca debug log ---\n${orcaDebugLogEvidence(runtime, sessionProcess)}`
///     + `\n--- process tree of session ${sessionProcess} ---\n${processTreeEvidence(sessionProcess)}`;
/// }
/// ```
pub(crate) fn speech_failure_evidence(
    session_log: &Path,
    runtime: &Path,
    session_process: u32,
) -> String {
    return format!(
        "\n--- session focus, listener and fixture trace: {} ---\n{}\n--- Orca focus and activation timeline ---\n{}\n--- session log: {} ---\n{}\n--- Orca debug log ---\n{}\n--- process tree of session {} ---\n{}",
        session_log.display(),
        session_focus_and_listener_trace(session_log),
        orca_focus_activation_timeline_evidence(runtime, session_process),
        session_log.display(),
        read_evidence_file(session_log),
        orca_debug_log_evidence(runtime, session_process),
        session_process,
        process_tree_evidence(session_process),
    );
}
