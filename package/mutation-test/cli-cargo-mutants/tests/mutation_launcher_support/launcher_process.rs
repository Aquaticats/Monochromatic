//! What:
//!  Running the real parallel launcher executable in one disposable fixture and reading its artifacts.
//! Why:
//!  Fixture rows compare exit status,
//!  output,
//!  created paths,
//!  recorded stand-in calls and the fake registry against captured TypeScript behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const child = spawn(process.execPath, [launcher, ...argv], { cwd, env });
//! const closed = await once(child, 'close');
//! ```

/// Import the fixture folder helpers.
use crate::fixture_process::{
    disposable_root,
    install_stand_ins,
    materialize_setup,
    path_kind,
    write_images,
};
/// Import fixture value helpers.
use crate::fixture_values::{
    expand_text,
    normalize_text,
    normalize_value,
    string_list,
    string_map,
    text_field,
};
/// Import the signal name parser from the native fixture helper library.
use monochromatic_mutation_test_cli_cargo_mutants::bounded_tool_fixture_actions::signal_named;
/// Import the shared signal name table.
/// What:
///     `signal_name` turns a terminating signal number into Node's `SIGTERM`-style name.
/// Why:
///     The captured interruption row records `SIGTERM`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { signalName } from '@monochromatic-dev/starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::naming_a_signal_from_its_number::signal_name::signal_name;
/// Import process id and signal types for the launcher interruption row.
use rustix::process::{
    Pid,
    Signal,
    kill_process,
};
/// Import JSON values for recorded calls and registry comparison.
use serde_json::Value;
/// Import sorted environment and path maps.
use std::collections::BTreeMap;
/// Import filesystem reading and writing for process streams.
use std::fs;
/// Import process signal access for the launcher exit status.
use std::os::unix::process::ExitStatusExt;
/// Import path types for fixture files and folders.
use std::path::{
    Path,
    PathBuf,
};
/// Import process types and standard stream setup.
use std::process::{
    Child,
    Command,
    ExitStatus,
    Stdio,
};
/// Import monotonic time for bounded waits.
use std::time::{
    Duration,
    Instant,
};

/// What:
///  Spells one signal number for the observed record,
///  falling back to `SIG<number>` for a number the shared table does not name.
/// Why:
///  The captured row compares the signal word against Node's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const signalWordOf = (number: number) => signalName(number) ?? `SIG${number}`;
/// ```
fn signal_word_of(number: i32) -> String {
    // What: `match` lifts the shared optional name to a printable word.
    // Why:  An unknown number still prints as itself.
    return match signal_name(number) {
        Some(name) => String::from(name),
        None => format!("SIG{number}"),
    };
}

/// What:
///  `Observed` is everything one launcher fixture run left behind.
///  Option fields are present only for rows that observe them,
///  and owned strings and vectors copy the output before the fixture tree is removed.
/// Why:
///  The test compares each field against the captured expected object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Observed = {
///   exitCode: number | null; signal: string | null;
///   stdout: string; stderr: string;
///   paths: Record<string, string>;
///   podmanCalls: unknown[]; systemdRunCalls: unknown[];
///   registryAfter: unknown; childSurvived: boolean | null;
/// };
/// ```
#[derive(Debug)]
pub struct Observed {
    /// Process exit code,
    /// or absent when a signal ended the launcher.
    pub exit_code: Option<i32>,
    /// Signal name that ended the launcher,
    /// or absent for a normal exit.
    pub signal: Option<String>,
    /// Standard output text normalized with `<root>`.
    pub stdout: String,
    /// Standard error text normalized with `<root>`.
    pub stderr: String,
    /// Kind of every inspected path relative to the fixture root.
    pub paths: BTreeMap<String, String>,
    /// Podman stand-in calls in call order.
    pub podman_calls: Vec<Value>,
    /// systemd-run stand-in calls sorted by unit name.
    pub systemd_run_calls: Vec<Value>,
    /// Fake image registry after the run.
    pub registry_after: Value,
    /// Whether the sleeping unit stand-in was running after the launcher ended.
    pub child_survived: Option<bool>,
}

/// What:
///  Build one temporary folder prefix from a fixture row identifier.
/// Why:
///  Row identifiers contain punctuation that is awkward in folder names.
fn safe_prefix(id: &str) -> String {
    // What: Replace every non-alphanumeric character with a hyphen.
    // Why: The result is one plain folder name prefix.
    let safe: String = id
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                return character;
            }
            return '-';
        })
        .collect();
    return format!("mutation-launcher-{safe}-");
}

/// What:
///  Wait for a fixture pid file to appear with nonempty content.
/// Why:
///  The interruption row sends its signal only after the stand-in unit start began.
fn wait_for_pid_file(
    path: &Path,
    deadline: Duration,
) {
    // What: Record the start time of the bounded wait.
    // Why: A missing file must fail the test rather than hang.
    let started: Instant = Instant::now();
    loop {
        // What: Read the pid file text when it exists.
        // Why: Nonempty text proves the stand-in wrote its process id.
        if let Ok(text) = fs::read_to_string(path)
            && !text.trim().is_empty()
        {
            return;
        }
        // What: Check the bounded wait deadline.
        // Why: The test stops with a clear failure when the stand-in never starts.
        if started.elapsed() >= deadline {
            panic!("stand-in pid file did not appear at {}", path.display());
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// What:
///  Wait for one started launcher child to end within a deadline.
/// Why:
///  A broken launcher must not hang the test run and a timeout kills only the child it started.
fn wait_for_child(
    child: &mut Child,
    launcher_pid: u32,
    deadline: Duration,
) -> ExitStatus {
    // What: Record the start time of the bounded wait.
    // Why: Timeout cleanup needs a deadline.
    let started: Instant = Instant::now();
    loop {
        // What: Poll whether the launcher child ended.
        // Why: A normal case finishes in milliseconds without blocking.
        if let Some(status) = child.try_wait().expect("launcher child wait") {
            return status;
        }
        // What: Check whether the wait deadline passed.
        // Why: A stuck launcher is stopped by the pid the spawn returned.
        if started.elapsed() >= deadline {
            let raw_pid: i32 = i32::try_from(launcher_pid).expect("launcher pid fits i32");
            if let Some(process) = Pid::from_raw(raw_pid) {
                let _sent: Result<(), rustix::io::Errno> = kill_process(process, Signal::KILL);
            }
            let _status: ExitStatus = child.wait().expect("killed launcher is reaped");
            panic!("launcher fixture timed out");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// What:
///  Tell whether one process is still running and not a zombie.
/// Why:
///  The interruption row checks the sleeping stand-in without sending it a signal.
fn process_runs(pid: u32) -> bool {
    // What: Read the process status file.
    // Why: /proc exposes the process state without signaling the process.
    let text: String = match fs::read_to_string(format!("/proc/{pid}/stat")) {
        Ok(value) => value,
        Err(_) => return false,
    };
    // What: Find the closing parenthesis of the command name.
    // Why: The state letter follows the last closing parenthesis.
    let Some(close) = text.rfind(')') else {
        return false;
    };
    // What: Read the trimmed text after the command name.
    // Why: A zombie is no longer running.
    let Some(after) = text.get(close + 1..) else {
        return false;
    };
    return !after.trim_start().starts_with('Z');
}

/// What:
///  Wait until a process that exits on its own is gone.
/// Why:
///  The fixture directory is removed only after the sleeping stand-in ended.
fn wait_until_gone(
    pid: u32,
    deadline: Duration,
) {
    // What: Record the start time of the bounded wait.
    // Why: The stand-in sleeps for a fixed short time before exiting.
    let started: Instant = Instant::now();
    while process_runs(pid) {
        if started.elapsed() >= deadline {
            panic!("stand-in child {pid} did not end");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// What:
///  Read and normalize the recorded Podman call log.
/// Why:
///  The test compares every call's arguments and replacement environment.
fn read_podman_calls(root: &Path) -> Vec<Value> {
    // What: Build the call log path under the fake folder.
    // Why: The stand-in appends one JSON line per call.
    let log_path: PathBuf = root.join("fake").join("podman-calls.log");
    // What: Return no calls when the log was never created.
    // Why: Refusal and directory failure rows make no Podman calls.
    if !log_path.exists() {
        return Vec::<Value>::new();
    }
    // What: Read the whole call log text.
    // Why: Each non-empty line is one call record.
    let text: String = fs::read_to_string(log_path).expect("podman call log readable");
    let mut calls: Vec<Value> = Vec::<Value>::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        // What: Parse and normalize one call record.
        // Why: The captured oracle replaces the fixture root with `<root>`.
        let value: Value = serde_json::from_str(line).expect("podman call is JSON");
        calls.push(normalize_value(&value, root));
    }
    return calls;
}

/// What:
///  Read and normalize the recorded systemd-run unit call files.
/// Why:
///  One file per unit keeps concurrent stand-in calls from interleaving.
fn read_systemd_run_calls(root: &Path) -> Vec<Value> {
    // What: Build the unit call folder path.
    // Why: The stand-in writes one JSON file per unit there.
    let directory: PathBuf = root.join("fake").join("systemd-run-calls");
    // What: Return no calls when the folder was never created.
    // Why: Rows that refuse before launching never call systemd-run.
    if !directory.exists() {
        return Vec::<Value>::new();
    }
    // What: Collect the call file paths.
    // Why: Every unit start wrote one record.
    let mut paths: Vec<PathBuf> = fs::read_dir(directory)
        .expect("systemd-run call folder readable")
        .map(|entry| return entry.expect("call entry").path())
        .collect();
    // What: Sort the call file paths by unit file name.
    // Why: Units start together and the oracle orders calls by unit name.
    paths.sort_by(|left, right| return left.file_name().cmp(&right.file_name()));
    let mut calls: Vec<Value> = Vec::<Value>::new();
    for path in paths {
        // What: Parse and normalize one unit call record.
        // Why: The fixture stores the same normalized environment and arguments.
        let text: String = fs::read_to_string(path).expect("unit call file readable");
        let value: Value = serde_json::from_str(text.as_str()).expect("unit call is JSON");
        calls.push(normalize_value(&value, root));
    }
    return calls;
}

/// What:
///  Read and normalize the fake image registry after a launch.
/// Why:
///  Image tag preparation may add tags or move an existing tag.
fn read_registry(root: &Path) -> Value {
    // What: Build the fake registry file path.
    // Why: The Podman stand-in reads and writes this file.
    let path: PathBuf = root.join("fake").join("images.json");
    if !path.exists() {
        return Value::Object(serde_json::Map::new());
    }
    // What: Parse the registry JSON.
    // Why: The expected registry is compared as a JSON object.
    let text: String = fs::read_to_string(path).expect("image registry readable");
    let value: Value = serde_json::from_str(text.as_str()).expect("image registry is JSON");
    return normalize_value(&value, root);
}

/// What:
///  Run the real launcher executable on one fixture input and collect its artifacts.
/// Why:
///  Every captured launch row replays through the same real binary path and inert stand-ins.
pub fn run_fixture_case(
    id: &str,
    input: &Value,
) -> Observed {
    // What: Create a fresh disposable fixture directory.
    // Why: No case sees another case's files or recorded calls.
    let root_owner = disposable_root(safe_prefix(id).as_str());
    let root: &Path = root_owner.path();
    // What: Install the native stand-ins and fixture folder layout.
    // Why: The launcher runs the real path with no-op stand-ins first on PATH.
    install_stand_ins(root).expect("stand-ins are installed");
    // What: Write the fixture's fake image registry when present.
    // Why: Image inspections answer from this registry.
    if let Some(images) = input.get("images") {
        write_images(root, images).expect("fixture images are written");
    }
    // What: Materialize fixture setup files and directories.
    // Why: Directory failure rows need a file where a directory would be made.
    materialize_setup(root, input).expect("fixture setup files are written");
    // What: Read and expand the launcher arguments.
    // Why: Every `<root>` token names the disposable fixture directory.
    let arguments: Vec<String> = string_list(&input["argv"])
        .into_iter()
        .map(|argument| return expand_text(argument.as_str(), root))
        .collect();
    // What: Read and expand the launcher environment.
    // Why: The child sees only the fixed environment captured for the row.
    let mut environment: BTreeMap<String, String> = BTreeMap::<String, String>::new();
    for (name, value) in string_map(&input["environment"]) {
        environment.insert(name, expand_text(value.as_str(), root));
    }
    // What: Read and expand the working directory.
    // Why: The launcher resolves relative paths from this directory.
    let working_directory: String = expand_text(text_field(input, "workingDirectory"), root);
    // What: Build the standard output and error file paths.
    // Why: Writing to files keeps output written before a signal.
    let stdout_path: PathBuf = root.join("stdout.txt");
    let stderr_path: PathBuf = root.join("stderr.txt");
    // What: Create both output files for the child to inherit as standard streams.
    // Why: Node's captured streams were files in the capture driver.
    let stdout_file = fs::File::create(stdout_path.as_path()).expect("stdout file created");
    let stderr_file = fs::File::create(stderr_path.as_path()).expect("stderr file created");
    // What: Build the launcher command with no shell.
    // Why: Arguments pass one by one and the environment is replaced entirely.
    let mut command: Command = Command::new(env!("CARGO_BIN_EXE_mutation_parallel"));
    command.args(arguments.as_slice());
    command.current_dir(working_directory.as_str());
    command.env_clear();
    command.envs(environment);
    command.stdin(Stdio::null());
    command.stdout(Stdio::from(stdout_file));
    command.stderr(Stdio::from(stderr_file));
    // What: Start the launcher child.
    // Why: The test observes its status and cleans up only this started process on timeout.
    let mut child: Child = command.spawn().expect("launcher binary starts");
    let launcher_pid: u32 = child.id();
    // What: Track whether an interrupted stand-in child survived the launcher.
    // Why: Only the interruption row records this observation.
    let mut child_survived: Option<bool> = None;
    // What: Observe the optional interruption configuration.
    // Why: An interrupted launcher receives a signal after its stand-in unit start begins.
    let interrupt = input.get("interrupt");
    // What: Wait for the launcher to end and read its exit outcome.
    // Why: The row compares exit code or signal and all recorded artifacts.
    let status: ExitStatus = match interrupt {
        Some(config) => {
            // What: Wait for the unit stand-in to write its pid file.
            // Why: The launcher is running the unit start when the signal is sent.
            let wait_relative: String = expand_text(text_field(config, "waitForPidFile"), root);
            let wait_path: PathBuf = PathBuf::from(wait_relative);
            let pid_file: PathBuf = if wait_path.is_absolute() {
                wait_path
            } else {
                root.join(wait_path)
            };
            wait_for_pid_file(pid_file.as_path(), Duration::from_secs(5));
            // What: Resolve the configured signal name.
            // Why: The signal goes only to the launcher pid returned by spawn.
            let configured_signal: &str = text_field(config, "signal");
            let signal: Signal = signal_named(configured_signal).expect("fixture signal is known");
            // What: Send the configured signal to the launcher child.
            // Why: The launcher ends by that signal while the unit stand-in keeps sleeping.
            let raw_pid: i32 = i32::try_from(launcher_pid).expect("launcher pid fits i32");
            let launcher_process: Pid = Pid::from_raw(raw_pid).expect("launcher pid is valid");
            let _sent: Result<(), rustix::io::Errno> = kill_process(launcher_process, signal);
            // What: Wait for the signaled launcher to end.
            // Why: Its status proves the signal ended it rather than a normal exit.
            let ended: ExitStatus =
                wait_for_child(&mut child, launcher_pid, Duration::from_secs(10));
            // What: Read the stand-in child pid written by the stand-in itself.
            // Why: The test checks the process state in /proc without signaling it.
            let pid_text: String =
                fs::read_to_string(pid_file.as_path()).expect("stand-in pid file readable");
            let child_pid: u32 = pid_text
                .trim()
                .parse::<u32>()
                .expect("stand-in pid is a number");
            child_survived = Some(process_runs(child_pid));
            wait_until_gone(child_pid, Duration::from_secs(5));
            ended
        }
        None => wait_for_child(&mut child, launcher_pid, Duration::from_secs(15)),
    };
    // What: Read the raw standard output and error text.
    // Why: The comparison normalizes the disposable root back to `<root>`.
    let stdout_text: String = String::from_utf8_lossy(
        fs::read(stdout_path.as_path())
            .expect("stdout readable")
            .as_slice(),
    )
    .into_owned();
    let stderr_text: String = String::from_utf8_lossy(
        fs::read(stderr_path.as_path())
            .expect("stderr readable")
            .as_slice(),
    )
    .into_owned();
    // What: Inspect every path the row asks about.
    // Why: The row proves whether log and temporary directories were created.
    let mut paths: BTreeMap<String, String> = BTreeMap::<String, String>::new();
    if let Some(inspected) = input.get("inspectPaths").and_then(Value::as_array) {
        for relative in inspected {
            let name: &str = relative.as_str().expect("inspected path is text");
            paths.insert(
                String::from(name),
                String::from(path_kind(root.join(name).as_path())),
            );
        }
    }
    // What: Return the observed outcome before the fixture directory is removed.
    // Why: Every field owns its text or parsed JSON after cleanup.
    // What: Reads the terminating signal number, if one ended the launcher.
    // Why:  The captured row compares the signal word against Node's.
    let signal_word: Option<String> = status.signal().map(signal_word_of);
    return Observed {
        exit_code: status.code(),
        signal: signal_word,
        stdout: normalize_text(stdout_text.as_str(), root),
        stderr: normalize_text(stderr_text.as_str(), root),
        paths,
        podman_calls: read_podman_calls(root),
        systemd_run_calls: read_systemd_run_calls(root),
        registry_after: read_registry(root),
        child_survived,
    };
}
