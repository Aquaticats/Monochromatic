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
pub(super) fn orca_debug_log_evidence(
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
        let matches = path.file_name().is_some_and(|name| {
            return name.to_string_lossy().starts_with(&prefix);
        });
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
