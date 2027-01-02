//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend beam create`,
//!     over the Beam stand-in the TypeScript tests use,
//!     comparing both programs' streams and exit status,
//!     the calls the stand-in got and the world and records left.
//! Why:
//!     The Rust program makes the same machine with the same words without starting Node,
//!     and hands over every other form before Beam is asked.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // beam-create.test.ts: write two identical stand-in worlds, run both programs, compare all results.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the trap script, signals and `/bin/sh` are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;

/// Import the filesystem calls that build the sandbox and read its results.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import `PermissionsExt` to make the trap `node` script executable.
use std::os::unix::fs::PermissionsExt as _;

/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Import the process builder and its stream handles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn, spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};

/// Import the wall clock for the kept price list's moment.
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Import the timestamp type that formats the kept price list's moment.
use jiff::Timestamp;

/// Import the JSON value type that writes the stand-in's world.
use serde_json::Value;

/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// The built `mvm` binary under test.
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// The trap `node` script's exit status,
/// chosen so only the trap can have produced it.
const TRAP_NODE_STATUS: i32 = 23;

/// Calendar day the stand-in price list carries as its read date,
/// copied from `FIXTURE_PRICE_READ_ON` in `package/mvm/cli/src/backend/price-lists/fixture.price-lists.ts`.
const PRICE_READ_ON: &str = "2026-12-19";

/// Stand-in source field of the kept copy.
const PRICE_SOURCE: &str = "https://example.test/pricing.md";

/// One case's disposable folder and its stand-in state.
struct Sandbox {
    /// The root kept alive while the case runs.
    _root: TempDir,
    /// The home folder both programs read.
    home: PathBuf,
    /// The only folder on the Rust program's `PATH`.
    bin: PathBuf,
    /// The stand-in's state folder holding `world.json` and the call log.
    state: PathBuf,
    /// The file the trap `node` writes when anything starts it.
    node_marker: PathBuf,
    /// The file the trap `node` writes its arguments to.
    node_args: PathBuf,
    /// The provider-record folder both programs read through `MVM_PROVIDER_RECORDS_DIR`.
    records: PathBuf,
}

/// Find Node on this test process's `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nodeOnPath = () => process.env.PATH.split(':').map(f => join(f, 'node')).find(isExecutable);
/// ```
fn node_on_path() -> PathBuf {
    let path = std::env::var_os("PATH").expect("this test needs PATH to find Node");
    for folder in std::env::split_paths(path.as_os_str()) {
        let candidate: PathBuf = folder.join("node");
        if let Ok(metadata) = fs::metadata(candidate.as_path())
            && metadata.is_file()
            && ((metadata.permissions().mode() & 0o111) != 0)
        {
            return candidate;
        }
    }
    panic!("no executable node on PATH");
}

/// Milliseconds since 1970 of the current moment.
fn now_ms() -> i64 {
    let span = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock must be after 1970");
    return i64::try_from(span.as_millis()).expect("the clock must fit in milliseconds");
}

/// Format the current moment as an ISO timestamp with milliseconds.
fn iso_now() -> String {
    let instant = Timestamp::from_millisecond(now_ms()).expect("moment must be in range");
    return instant.strftime("%Y-%m-%dT%H:%M:%S.%3fZ").to_string();
}

/// Write the stand-in dated Beam price list both programs read.
fn write_price_list(home: &Path) {
    let dir: PathBuf = home.join(".cache").join("mvm").join("price-lists");
    fs::create_dir_all(dir.as_path()).expect("the price list folder must be creatable");
    let mut entries = serde_json::Map::new();
    for (tier, cpu_per_hour, memory_gib_hour) in [
        ("spot", 0.0063, 0.00135),
        ("shared", 0.011, 0.0055),
        ("performance", 0.05, 0.01),
    ] {
        let mut rates = serde_json::Map::new();
        rates.insert("cpuPerHour".to_owned(), Value::from(cpu_per_hour));
        rates.insert("memoryGiBHour".to_owned(), Value::from(memory_gib_hour));
        entries.insert(tier.to_owned(), Value::Object(rates));
    }
    let mut file_map = serde_json::Map::new();
    file_map.insert("version".to_owned(), Value::from(1));
    file_map.insert("source".to_owned(), Value::from(PRICE_SOURCE));
    file_map.insert("readOn".to_owned(), Value::from(PRICE_READ_ON));
    file_map.insert("savedAt".to_owned(), Value::from(iso_now()));
    file_map.insert("entries".to_owned(), Value::Object(entries));
    fs::write(
        dir.join("beam.json").as_path(),
        Value::Object(file_map).to_string(),
    )
    .expect("the price list file must be writable");
}

/// Build a sandbox with a trap `node` and the chosen world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const makeSandbox = (prefix, worldValue) => ({ root, home, bin, state });
/// ```
fn make_sandbox(
    prefix: &str,
    world_value: Value,
) -> Sandbox {
    let root: TempDir = Builder::new()
        .prefix(prefix)
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the sandbox must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    write_price_list(home.as_path());
    let bin: PathBuf = root.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("the bin folder must be creatable");
    let state: PathBuf = root.path().join("beam-state");
    fs::create_dir_all(state.as_path()).expect("the state folder must be creatable");
    fs::write(state.join("world.json").as_path(), world_value.to_string())
        .expect("the world file must be writable");
    let node_marker: PathBuf = root.path().join("node-started");
    let node_args: PathBuf = root.path().join("node-args");
    let records: PathBuf = root.path().join("provider-records");
    let node_script: PathBuf = bin.join("node");
    fs::write(
        node_script.as_path(),
        format!(
            "#!/bin/sh\nprintf 'started\\n' >> \"{}\"\nprintf '%s\\n' \"$@\" > \"{}\"\nprintf 'node-started\\n'\nexit {TRAP_NODE_STATUS}\n",
            node_marker.display(),
            node_args.display()
        ),
    )
    .expect("the trap node must be writable");
    fs::set_permissions(node_script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the trap node must be executable");
    return Sandbox {
        _root: root,
        home,
        bin,
        state,
        node_marker,
        node_args,
        records,
    };
}

/// Build the command that runs one of the two programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const programCommand = (program, words, args, sandbox, node) => spawn(program, [...words, '--backend', 'beam', ...args], { env });
/// ```
fn program_command(
    program: &Path,
    words: &[&str],
    args: &[&str],
    sandbox: &Sandbox,
    node: &Path,
) -> Command {
    let stand_in: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/src/backend/beam/fixture.beam-cli-stand-in.ts");
    let encoded: String = serde_json::to_string(&[
        node.to_str().expect("the Node path must be UTF-8"),
        stand_in.to_str().expect("the stand-in path must be UTF-8"),
    ])
    .expect("the stand-in command must encode as JSON");
    let price_dir: PathBuf = sandbox.home.join(".cache").join("mvm").join("price-lists");
    let mut command = Command::new(program);
    command.args(words);
    command.args(["--backend", "beam"]);
    command.args(args);
    command.env_clear();
    command.env("HOME", sandbox.home.as_os_str());
    command.env("PATH", sandbox.bin.as_os_str());
    command.env("MVM_BEAM_COMMAND", encoded);
    command.env("MVM_FAKE_BEAM_DIR", sandbox.state.as_os_str());
    command.env("MVM_PROVIDER_RECORDS_DIR", sandbox.records.as_os_str());
    command.env("MVM_BEAM_DESTROY_POLL_MS", "1");
    command.env("MVM_BEAM_QUOTA_RETRY_MS", "1");
    // The test folder may stand below a checkout, whose `chromapm.lock.json` would hand the call over.
    command.env("MVM_DEV_TOOLS_LOCK_ROOT", "/");
    command.env("MVM_PRICE_LISTS_DIR", price_dir.as_os_str());
    return file_sink_off::with_file_sink_off(command);
}

/// Replace the timestamp of every info line with `TIME`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const normalize = (text) => text.replace(/^\[info\] \[[^\]]+\] /gm, '[info] [TIME] ');
/// ```
fn normalized_info_times(text: &str) -> String {
    let mut out = String::new();
    for line in text.split_inclusive('\n') {
        if let Some(rest) = line.strip_prefix("[info] [")
            && let Some(end) = rest.find("] ")
        {
            out.push_str("[info] [TIME] ");
            out.push_str(&rest[end + 2..]);
            continue;
        }
        out.push_str(line);
    }
    return out;
}

/// Read the sorted file names and bytes left in one provider-record folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const snapshot = (dir) => { try { return readdirSync(dir).sort().map(n => [n, readFileSync(join(dir, n), 'base64')]); } catch (e) { if (e.code === 'ENOENT') return []; throw e; } };
/// ```
fn record_folder_snapshot(records: &Path) -> Vec<(String, Vec<u8>)> {
    let entries = match fs::read_dir(records) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Vec::new(),
        Err(error) => panic!("the record folder must be readable: {error}"),
    };
    let mut names: Vec<String> = Vec::new();
    for entry in entries {
        let item = entry.expect("a record folder entry must be readable");
        if item
            .file_type()
            .expect("a record entry's type must be readable")
            .is_file()
        {
            names.push(item.file_name().to_string_lossy().into_owned());
        }
    }
    names.sort();
    let mut snapshot: Vec<(String, Vec<u8>)> = Vec::with_capacity(names.len());
    for name in names {
        let bytes: Vec<u8> = fs::read(records.join(name.as_str()))
            .expect("a record file left behind must be readable");
        snapshot.push((name, bytes));
    }
    return snapshot;
}

/// Read the stand-in's call log,
/// or empty text when it was never called.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const calls = (state) => { try { return readFileSync(join(state, 'calls.jsonl'), 'utf8'); } catch { return ''; } };
/// ```
fn calls_log(state: &Path) -> String {
    return fs::read_to_string(state.join("calls.jsonl")).unwrap_or_default();
}

/// Read the stand-in world file text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const worldText = (state) => readFileSync(join(state, 'world.json'), 'utf8');
/// ```
fn world_text(state: &Path) -> String {
    return fs::read_to_string(state.join("world.json"))
        .expect("the stand-in world must stay readable");
}

/// Build one stand-in world from machine records and scenario fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const world = (machines) => ({ machines });
/// ```
fn world(machines: Vec<(&str, Value)>) -> Value {
    let mut machine_map = serde_json::Map::new();
    for (name, machine) in machines {
        machine_map.insert(name.to_owned(), machine);
    }
    let mut root = serde_json::Map::new();
    root.insert("machines".to_owned(), Value::Object(machine_map));
    return Value::Object(root);
}

/// Add one field to a built world object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withField = (value, key, field) => ({ ...value, [key]: field });
/// ```
fn with_field(
    mut value: Value,
    key: &str,
    field: Value,
) -> Value {
    let object = value
        .as_object_mut()
        .expect("a built world is always an object");
    object.insert(key.to_owned(), field);
    return value;
}

/// Run the Rust program and today's program over identical sandboxes and compare every result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkBoth = (name, args, worldValue) => { ... };
/// ```
fn check_both(
    name: &str,
    args: &[&str],
    world_value: Value,
) -> (Sandbox, Sandbox, Output) {
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let rust_sandbox: Sandbox = make_sandbox("mvm-beam-create-", world_value.clone());
    let mut ts_sandbox: Sandbox = make_sandbox("mvm-beam-create-ts-", world_value);
    ts_sandbox.home = rust_sandbox.home.clone();
    write_price_list(ts_sandbox.home.as_path());
    let rust_output: Output =
        program_command(Path::new(BIN), &[], args, &rust_sandbox, node.as_path())
            .output()
            .expect("the Rust program must start");
    assert!(
        !rust_sandbox.node_marker.exists(),
        "the Rust program must answer {name} without starting Node; trap args: {}",
        fs::read_to_string(rust_sandbox.node_args.as_path()).unwrap_or_default()
    );
    let ts_output: Output = program_command(
        node.as_path(),
        &[cli_text.as_str()],
        args,
        &ts_sandbox,
        node.as_path(),
    )
    .output()
    .expect("the TypeScript program must start");
    assert_eq!(
        (
            rust_output.status.code(),
            normalized_info_times(String::from_utf8_lossy(rust_output.stdout.as_slice()).as_ref()),
            String::from_utf8_lossy(rust_output.stderr.as_slice()).into_owned()
        ),
        (
            ts_output.status.code(),
            normalized_info_times(String::from_utf8_lossy(ts_output.stdout.as_slice()).as_ref()),
            String::from_utf8_lossy(ts_output.stderr.as_slice()).into_owned()
        ),
        "the two programs must answer {name} alike; rust stdout={:?} stderr={:?} ts stdout={:?} stderr={:?}",
        String::from_utf8_lossy(rust_output.stdout.as_slice()),
        String::from_utf8_lossy(rust_output.stderr.as_slice()),
        String::from_utf8_lossy(ts_output.stdout.as_slice()),
        String::from_utf8_lossy(ts_output.stderr.as_slice()),
    );
    assert_eq!(
        calls_log(rust_sandbox.state.as_path()),
        calls_log(ts_sandbox.state.as_path()),
        "both programs must make the same Beam calls for {name}"
    );
    assert_eq!(
        world_text(rust_sandbox.state.as_path()),
        world_text(ts_sandbox.state.as_path()),
        "both programs must leave the same stand-in world for {name}"
    );
    assert_eq!(
        record_folder_snapshot(rust_sandbox.records.as_path()),
        record_folder_snapshot(ts_sandbox.records.as_path()),
        "both programs must leave the same provider records for {name}"
    );
    return (rust_sandbox, ts_sandbox, rust_output);
}

/// A plain create makes the same machine and lines in both programs.
#[test]
fn plain_create_answers_alike() {
    check_both("plain create", &["create", "dev-01"], world(Vec::new()));
}

/// The size options make the same machine and lines in both programs.
#[test]
fn vcpus_and_memory_options_answer_alike() {
    check_both(
        "vcpus and memory create",
        &["create", "--vcpus", "2", "--memory", "4", "dev-01"],
        world(Vec::new()),
    );
}

/// Both rental kinds answer alike.
#[test]
fn rental_options_answer_alike() {
    check_both(
        "spot rental",
        &["create", "--rental", "spot", "dev-01"],
        world(Vec::new()),
    );
    check_both(
        "on-demand rental",
        &["create", "--rental", "on-demand", "dev-01"],
        world(Vec::new()),
    );
}

/// A disk size and `--delete-after` are refused in today's words before Beam is asked.
#[test]
fn refusals_answer_alike_before_beam() {
    check_both(
        "disk size refusal",
        &["create", "--disk-gib", "50", "dev-01"],
        world(Vec::new()),
    );
    check_both(
        "delete after refusal",
        &["create", "--delete-after", "30m", "dev-01"],
        world(Vec::new()),
    );
}

/// A name a standing machine holds is refused without removing it.
#[test]
fn name_taken_answers_alike_and_keeps_the_machine() {
    let mut machine_spec = serde_json::Map::new();
    machine_spec.insert("cpu".to_owned(), Value::from(4_000));
    machine_spec.insert("memory".to_owned(), Value::from(8_192));
    machine_spec.insert("cpu_tier".to_owned(), Value::from("spot"));
    let mut machine = serde_json::Map::new();
    machine.insert("name".to_owned(), Value::from("mvm-dev-01"));
    machine.insert("status".to_owned(), Value::from("running"));
    machine.insert("spec".to_owned(), Value::Object(machine_spec));
    check_both(
        "name taken",
        &["create", "dev-01"],
        world(vec![("mvm-dev-01", Value::Object(machine))]),
    );
}

/// An unreadable create answer is reported and its machine removed alike.
#[test]
fn unreadable_answer_answers_alike() {
    check_both(
        "unreadable answer",
        &["create", "dev-01"],
        with_field(world(Vec::new()), "newUnreadableAnswer", Value::from(true)),
    );
}

/// An error-state machine is reported and removed alike.
#[test]
fn error_state_machine_answers_alike() {
    let ends_in_error: Value =
        serde_json::from_str("{\"exitStatus\": 0, \"message\": \"VM failed to start\"}")
            .expect("the scenario JSON must parse");
    check_both(
        "error state answer",
        &["create", "dev-01"],
        with_field(world(Vec::new()), "newEndsInError", ends_in_error),
    );
}

/// A capacity refusal tries the next tier alike.
#[test]
fn capacity_fallback_answers_alike() {
    let unavailable = Value::Array(vec![Value::from("spot")]);
    check_both(
        "spot unavailable",
        &["create", "dev-01"],
        with_field(world(Vec::new()), "unavailableTiers", unavailable),
    );
}

/// A quota refusal waits for room and retries the same tier alike.
#[test]
fn quota_wait_answers_alike() {
    check_both(
        "quota wait",
        &["create", "--quota-wait-seconds", "30", "dev-01"],
        with_field(world(Vec::new()), "quotaRefusalsBeforeRoom", Value::from(1)),
    );
}

/// A form this step does not answer is handed over before Beam is asked.
#[test]
fn hands_over_other_forms_before_beam() {
    let node: PathBuf = node_on_path();
    let forms: [&[&str]; 6] = [
        &["create", "--image", "fedora", "dev-01"],
        &["create", "--screen", "on", "dev-01"],
        &["create", "--needs-vm", "graphics-card", "dev-01"],
        &["create", "--from", "other", "dev-01"],
        &["create", "--network", "none", "dev-01"],
        &["create", "--server-type", "b3-8", "dev-01"],
    ];
    for args in forms {
        let sandbox: Sandbox = make_sandbox("mvm-beam-create-handover-", world(Vec::new()));
        let output: Output = program_command(Path::new(BIN), &[], args, &sandbox, node.as_path())
            .output()
            .expect("the Rust program must start");
        assert_eq!(
            output.status.code(),
            Some(TRAP_NODE_STATUS),
            "must hand over {args:?}"
        );
        assert!(sandbox.node_marker.exists(), "must start Node for {args:?}");
        assert!(
            !sandbox.state.join("calls.jsonl").exists(),
            "must not ask Beam before handing over {args:?}"
        );
    }
}

/// Longest any poll or wait in the hard-case tests may take.
const CASE_WAIT: std::time::Duration = std::time::Duration::from_secs(20);

/// How long a prologue poll sleeps between looks.
const CASE_POLL: std::time::Duration = std::time::Duration::from_millis(20);

/// One program's ending and streams.
struct Outcome {
    /// Exit status or ending signal.
    status: std::process::ExitStatus,
    /// Everything written on standard output.
    stdout: Vec<u8>,
    /// Everything written on standard error.
    stderr: Vec<u8>,
    /// How long the program ran.
    elapsed: std::time::Duration,
}

/// One started program whose streams are read while it runs.
struct Running {
    child: std::process::Child,
    stdout_chunks: std::sync::mpsc::Receiver<Vec<u8>>,
    stdout_reader: std::thread::JoinHandle<Vec<u8>>,
    stderr_reader: std::thread::JoinHandle<Vec<u8>>,
    seen_stdout: Vec<u8>,
    started: std::time::Instant,
}

/// Start one program with both streams piped and read beside the test.
fn start_running(mut command: Command) -> Running {
    use std::io::{
        BufRead,
        BufReader,
        Read,
    };
    use std::process::Stdio;
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the program must start");
    let stdout = child.stdout.take().expect("the stdout pipe must exist");
    let stderr = child.stderr.take().expect("the stderr pipe must exist");
    let (sender, receiver) = std::sync::mpsc::channel();
    let stdout_reader = std::thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let mut all: Vec<u8> = Vec::new();
        loop {
            let mut chunk: Vec<u8> = Vec::new();
            let count = reader
                .read_until(b'\n', &mut chunk)
                .expect("stdout must be readable");
            if count == 0 {
                break;
            }
            all.extend_from_slice(chunk.as_slice());
            let _ = sender.send(chunk);
        }
        return all;
    });
    let stderr_reader = std::thread::spawn(move || {
        let mut reader = BufReader::new(stderr);
        let mut all: Vec<u8> = Vec::new();
        reader
            .read_to_end(&mut all)
            .expect("stderr must be readable");
        return all;
    });
    return Running {
        child,
        stdout_chunks: receiver,
        stdout_reader,
        stderr_reader,
        seen_stdout: Vec::new(),
        started: std::time::Instant::now(),
    };
}

impl Running {
    /// Wait until standard output holds `needle`,
    /// bounded by [`CASE_WAIT`].
    fn wait_for_stdout(
        &mut self,
        needle: &str,
    ) {
        let deadline = std::time::Instant::now() + CASE_WAIT;
        loop {
            let seen = String::from_utf8_lossy(self.seen_stdout.as_slice()).into_owned();
            if seen.contains(needle) {
                return;
            }
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            assert!(
                !left.is_zero(),
                "the program never printed {needle:?}; saw {seen:?}"
            );
            match self.stdout_chunks.recv_timeout(left) {
                Ok(chunk) => self.seen_stdout.extend_from_slice(chunk.as_slice()),
                Err(_) => continue,
            }
        }
    }

    /// Send one signal to the started child by the number its spawn answered.
    fn signal(
        &mut self,
        signal: i32,
    ) {
        let number = i32::try_from(self.child.id()).expect("the child number must fit");
        // SAFETY: the number came from this test's own spawn call, and kill only sends a signal.
        let sent = unsafe { libc::kill(number, signal) };
        assert_eq!(
            sent, 0,
            "sending signal {signal} must reach the started program"
        );
    }

    /// Wait for the child and both stream readers to finish.
    fn finish(mut self) -> Outcome {
        let status = self.child.wait().expect("the program must end");
        let stdout = self
            .stdout_reader
            .join()
            .expect("the stdout reader must finish");
        let stderr = self
            .stderr_reader
            .join()
            .expect("the stderr reader must finish");
        return Outcome {
            status,
            stdout,
            stderr,
            elapsed: self.started.elapsed(),
        };
    }
}

/// Wait until one path exists,
/// bounded by [`CASE_WAIT`].
fn wait_for_path(path: &Path) {
    let deadline = std::time::Instant::now() + CASE_WAIT;
    while std::time::Instant::now() < deadline {
        if path.exists() {
            return;
        }
        std::thread::sleep(CASE_POLL);
    }
    panic!("{} did not appear before the deadline", path.display());
}

/// The key two outcomes are sorted and compared by.
fn outcome_key(outcome: &Outcome) -> (Option<i32>, Option<i32>, String, String) {
    use std::os::unix::process::ExitStatusExt as _;
    return (
        outcome.status.code(),
        outcome.status.signal(),
        normalized_info_times(String::from_utf8_lossy(outcome.stdout.as_slice()).as_ref()),
        String::from_utf8_lossy(outcome.stderr.as_slice()).into_owned(),
    );
}

/// Assert both programs ended with the same status,
/// signal and streams.
fn assert_endings_alike(
    name: &str,
    rust: &Outcome,
    ts: &Outcome,
) {
    assert_eq!(
        outcome_key(rust),
        outcome_key(ts),
        "the two programs must answer {name} alike; rust elapsed {:?}, ts elapsed {:?}",
        rust.elapsed,
        ts.elapsed,
    );
}

/// Assert both programs left the same stand-in calls,
/// world and records.
fn assert_same_world(
    name: &str,
    rust: &Sandbox,
    ts: &Sandbox,
) {
    assert_eq!(
        calls_log(rust.state.as_path()),
        calls_log(ts.state.as_path()),
        "calls differ for {name}"
    );
    assert_eq!(
        world_text(rust.state.as_path()),
        world_text(ts.state.as_path()),
        "world differs for {name}"
    );
    assert_eq!(
        record_folder_snapshot(rust.records.as_path()),
        record_folder_snapshot(ts.records.as_path()),
        "records differ for {name}"
    );
}

/// What a signalled create waits for before the signal is sent.
enum ReadyFor {
    NewStarted,
    Text(&'static str),
}

/// Run one create on both programs,
/// signal both at the named point,
/// and compare.
fn check_interruption(
    name: &str,
    signal: i32,
    args: &[&str],
    world_value: Value,
    ready: ReadyFor,
    extra_env: &[(&str, &str)],
) {
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let rust_sandbox = make_sandbox("mvm-beam-create-signal-", world_value.clone());
    let mut ts_sandbox = make_sandbox("mvm-beam-create-signal-ts-", world_value);
    ts_sandbox.home = rust_sandbox.home.clone();
    write_price_list(ts_sandbox.home.as_path());
    let mut rust_command =
        program_command(Path::new(BIN), &[], args, &rust_sandbox, node.as_path());
    let mut ts_command = program_command(
        node.as_path(),
        &[cli_text.as_str()],
        args,
        &ts_sandbox,
        node.as_path(),
    );
    for (key, value) in extra_env {
        rust_command.env(key, value);
        ts_command.env(key, value);
    }
    let mut rust = start_running(rust_command);
    let mut ts = start_running(ts_command);
    match ready {
        ReadyFor::NewStarted => {
            wait_for_path(rust_sandbox.state.join("new-started").as_path());
            wait_for_path(ts_sandbox.state.join("new-started").as_path());
        }
        ReadyFor::Text(text) => {
            rust.wait_for_stdout(text);
            ts.wait_for_stdout(text);
        }
    }
    rust.signal(signal);
    ts.signal(signal);
    let rust_outcome = rust.finish();
    let ts_outcome = ts.finish();
    assert!(
        !rust_sandbox.node_marker.exists(),
        "the Rust program must answer {name} without starting Node"
    );
    assert_endings_alike(name, &rust_outcome, &ts_outcome);
    assert_same_world(name, &rust_sandbox, &ts_sandbox);
}

/// Ctrl-C while Beam is creating removes nothing because none was made,
/// and both end by SIGINT.
#[test]
fn ctrl_c_while_beam_creates_answers_alike() {
    check_interruption(
        "Ctrl-C while creating",
        libc::SIGINT,
        &["create", "dev-sigint"],
        with_field(world(Vec::new()), "newHangs", Value::from(true)),
        ReadyFor::NewStarted,
        &[],
    );
}

/// SIGTERM while Beam is creating removes nothing because none was made,
/// and both end by SIGTERM.
#[test]
fn sigterm_while_beam_creates_answers_alike() {
    check_interruption(
        "SIGTERM while creating",
        libc::SIGTERM,
        &["create", "dev-sigterm"],
        with_field(world(Vec::new()), "newHangs", Value::from(true)),
        ReadyFor::NewStarted,
        &[],
    );
}

/// SIGHUP while Beam is creating removes the machine it made,
/// prints the interruption lines,
/// and ends the Rust program by SIGHUP.
#[test]
fn sighup_while_beam_creates_cleans_up_and_ends_by_sighup() {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox(
        "mvm-beam-create-sighup-",
        with_field(world(Vec::new()), "newHangs", Value::from(true)),
    );
    let args: [&str; 2] = ["create", "dev-sighup"];
    let mut rust = start_running(program_command(
        Path::new(BIN),
        &[],
        &args,
        &sandbox,
        node.as_path(),
    ));
    wait_for_path(sandbox.state.join("new-started").as_path());
    rust.signal(libc::SIGHUP);
    let outcome: Outcome = rust.finish();
    use std::os::unix::process::ExitStatusExt as _;
    assert_eq!(
        outcome.status.signal(),
        Some(libc::SIGHUP),
        "Rust must end by SIGHUP"
    );
    let stdout: String = String::from_utf8_lossy(outcome.stdout.as_slice()).into_owned();
    let stderr: String = String::from_utf8_lossy(outcome.stderr.as_slice()).into_owned();
    assert!(
        stdout.contains("received SIGHUP while creating mvm-dev-sighup"),
        "Rust must say it is cleaning up after SIGHUP; stdout={stdout:?} stderr={stderr:?}"
    );
    assert!(
        stderr.contains("mvm: the create of mvm-dev-sighup was interrupted by SIGHUP."),
        "Rust must name SIGHUP as the interruption; stdout={stdout:?} stderr={stderr:?}"
    );
    let world: String = world_text(sandbox.state.as_path());
    assert!(
        !world.contains("mvm-dev-sighup"),
        "the made machine must be removed after SIGHUP; world={world:?}"
    );
}

/// Ctrl-C while waiting for quota room ends both programs by SIGINT with today's lines.
#[test]
fn ctrl_c_while_waiting_for_room_answers_alike() {
    check_interruption(
        "Ctrl-C while waiting for room",
        libc::SIGINT,
        &[
            "create",
            "--vcpus",
            "2",
            "--memory",
            "4",
            "--quota-wait-seconds",
            "30",
            "dev-quota-int",
        ],
        with_field(
            world(Vec::new()),
            "quotaRefusalsBeforeRoom",
            Value::from(100),
        ),
        ReadyFor::Text("waiting for room on Beam"),
        &[("MVM_BEAM_QUOTA_RETRY_MS", "5000")],
    );
}

/// SIGTERM while waiting for quota room ends both programs by SIGTERM with today's lines.
#[test]
fn sigterm_while_waiting_for_room_answers_alike() {
    check_interruption(
        "SIGTERM while waiting for room",
        libc::SIGTERM,
        &[
            "create",
            "--vcpus",
            "2",
            "--memory",
            "4",
            "--quota-wait-seconds",
            "30",
            "dev-quota-term",
        ],
        with_field(
            world(Vec::new()),
            "quotaRefusalsBeforeRoom",
            Value::from(100),
        ),
        ReadyFor::Text("waiting for room on Beam"),
        &[("MVM_BEAM_QUOTA_RETRY_MS", "5000")],
    );
}

/// Two creates of one name started at once answer one success and one name-taken refusal alike.
#[test]
fn two_creates_of_one_name_at_once_answers_alike() {
    let node = node_on_path();
    let cli_path =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let args = ["create", "dev-race"];
    let rust_sandbox = make_sandbox("mvm-beam-create-race-", world(Vec::new()));
    let mut ts_sandbox = make_sandbox("mvm-beam-create-race-ts-", world(Vec::new()));
    ts_sandbox.home = rust_sandbox.home.clone();
    write_price_list(ts_sandbox.home.as_path());
    let rust_slow = {
        let mut command =
            program_command(Path::new(BIN), &[], &args, &rust_sandbox, node.as_path());
        command.env("MVM_STAND_IN_PAUSE_MS", "1500");
        command
    };
    let rust_fast = program_command(Path::new(BIN), &[], &args, &rust_sandbox, node.as_path());
    let ts_slow = {
        let mut command = program_command(
            node.as_path(),
            &[cli_text.as_str()],
            &args,
            &ts_sandbox,
            node.as_path(),
        );
        command.env("MVM_STAND_IN_PAUSE_MS", "1500");
        command
    };
    let ts_fast = program_command(
        node.as_path(),
        &[cli_text.as_str()],
        &args,
        &ts_sandbox,
        node.as_path(),
    );
    let rust_slow_running = start_running(rust_slow);
    let rust_fast_running = start_running(rust_fast);
    let ts_slow_running = start_running(ts_slow);
    let ts_fast_running = start_running(ts_fast);
    let mut rust_outcomes = [rust_slow_running.finish(), rust_fast_running.finish()];
    let mut ts_outcomes = [ts_slow_running.finish(), ts_fast_running.finish()];
    rust_outcomes.sort_by_key(outcome_key);
    ts_outcomes.sort_by_key(outcome_key);
    assert!(
        !rust_sandbox.node_marker.exists(),
        "the Rust program must answer two creates without starting Node"
    );
    assert_eq!(rust_outcomes.len(), ts_outcomes.len());
    for (index, (rust, ts)) in rust_outcomes.iter().zip(ts_outcomes.iter()).enumerate() {
        assert_endings_alike(format!("concurrent create {index}").as_str(), rust, ts);
    }
    assert_same_world("two creates of one name", &rust_sandbox, &ts_sandbox);
}

/// Format a non-negative whole number in lower-case base 36 padded to eight characters.
fn base36_text(mut value: u64) -> String {
    let digits: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut reversed: Vec<char> = Vec::new();
    if value == 0 {
        reversed.push('0');
    }
    while value > 0 {
        let at = usize::try_from(value % 36).expect("a base-36 digit fits");
        reversed.push(digits[at] as char);
        value /= 36;
    }
    reversed.reverse();
    let mut text: String = reversed.into_iter().collect();
    while text.len() < 8 {
        text.insert(0, '0');
    }
    return text;
}

/// Build one well-formed Beam dev-tools template name for a made-at moment.
fn dev_tools_template_name(
    made_at_ms: i64,
    digest_prefix: &str,
) -> String {
    let millis = u64::try_from(made_at_ms).expect("the template moment must be after 1970");
    return format!("mvm-dt-{}-{digest_prefix}", base36_text(millis));
}

/// An expired dev-tools template is swept and the fresh one is booted,
/// alike in both programs.
#[test]
fn expired_dev_tools_template_is_removed_and_a_fresh_one_is_used() {
    let now = now_ms();
    let expired_at = now - (48 * 60 * 60 * 1_000);
    let fresh_at = now - (2 * 60 * 60 * 1_000);
    let expired_name = dev_tools_template_name(expired_at, "01234567");
    let fresh_name = dev_tools_template_name(fresh_at, "89abcdef");
    let mut expired_record = serde_json::Map::new();
    expired_record.insert("createdAtMs".to_owned(), Value::from(expired_at));
    let mut fresh_record = serde_json::Map::new();
    fresh_record.insert("createdAtMs".to_owned(), Value::from(fresh_at));
    let mut templates = serde_json::Map::new();
    templates.insert(expired_name, Value::Object(expired_record));
    templates.insert(fresh_name, Value::Object(fresh_record));
    check_both(
        "expired template swept and fresh template booted",
        &["create", "dev-01"],
        with_field(world(Vec::new()), "templates", Value::Object(templates)),
    );
}
