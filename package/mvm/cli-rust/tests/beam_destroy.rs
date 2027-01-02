//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend beam destroy <name>`,
//!     over the Beam stand-in the TypeScript tests use,
//!     comparing both programs' streams and exit status,
//!     the calls the stand-in got and the records left.
//! Why:
//!     The Rust program ends a Beam machine by name without starting Node,
//!     removes the provider record as today's wrapper does,
//!     and keeps today's words and status for every plain case.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // beam-destroy.test.ts: write two identical stand-in worlds, run both programs, compare all four results.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the trap script, the stand-in and `/bin/sh` are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;

/// Import the JSON value type that writes the stand-in's world.
use serde_json::Value;
/// Import the filesystem calls that build the sandbox and read its results.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// Import the buffered reader that reads one stdout line at a time.
/// What:
///     `BufReader::read_line` reads text up to and including its newline.
///     Its sibling `read_to_string` waits until the stream closes,
/// which would hide a line printed early.
/// Why:
///     The streaming test reads the first line while the delete is still held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: readline.createInterface({ input: child.stdout }).
/// ```
use std::io::{
    BufRead,
    BufReader,
};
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
    Stdio,
};
/// Import the channel that carries lines read from the child's stdout.
/// What:
///     `std::sync::mpsc::channel` passes text from the reader thread to the test.
///     Its sibling is a shared `Mutex<Vec<String>>`,
/// which needs a lock on every read.
/// Why:
///     The test waits on the first line with a bounded timeout while the delete is held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // readline emits lines to a listener; no channel is needed.
/// ```
use std::sync::mpsc;
/// Import the thread call that reads the child's stdout beside the test.
/// What:
///     `std::thread::spawn` starts a thread that reads lines.
///     Its sibling `thread::scope` borrows locals instead of owning them.
/// Why:
///     The test waits on the first line while the child is still held,
/// so one thread must block on its stdout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // readline on child.stdout emits lines; no thread is needed.
/// ```
use std::thread;
/// Import the clock moment type used to time the hanging delete.
/// What:
///     `Instant` is a monotonic moment on this process's clock,
///     and `Duration` a span of time.
///     Its sibling `SystemTime` is wall-clock time and can step.
/// Why:
///     The hanging case measures how long the Rust program waits before ending Beam,
///     and the streaming case bounds its reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // performance.now().
/// ```
use std::time::{
    Duration,
    Instant,
};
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

/// Version number today's `isProviderRecord` accepts,
/// copied from `PROVIDER_RECORD_VERSION` in `package/mvm/cli/src/backend/provider-record-types.ts:24`.
const PROVIDER_RECORD_VERSION: i64 = 1;

/// Deadline both programs are given for a delete that never answers,
/// in milliseconds.
/// Why:
///     two seconds keeps the case quick while still proving the limit stops it.
const HANGING_DEADLINE_MS: &str = "2000";

/// Shortest a hanging delete may run before the Rust program ends it:
/// three quarters of the configured two-second deadline,
/// chosen to catch the deadline not reaching the delete start.
const LEAST_HANGING_MILLIS: u128 = 1_500;

/// Longest the Rust program may take to end a delete that never answers:
/// four times the configured two-second deadline,
/// chosen to catch a missing deadline while keeping the case bounded.
const MOST_HANGING_MILLIS: u128 = 8_000;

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
    // What: the PATH value this test process carries.
    // Why:  Node and the stand-in runtime are found there.
    let path = std::env::var_os("PATH").expect("this test needs PATH to find Node");
    for folder in std::env::split_paths(path.as_os_str()) {
        // What: this PATH folder's `node` candidate.
        // Why:  an executable regular file is the Node to start.
        let candidate: PathBuf = folder.join("node");
        if let Ok(metadata) = fs::metadata(candidate.as_path())
            && metadata.is_file()
            && ((metadata.permissions().mode() & 0o111) != 0)
        {
            // The first executable candidate is the Node this test runs directly.
            return candidate;
        }
    }
    // What: `panic!` stops the test when no Node exists.
    // Why:  every case needs a real Node to run today's program.
    panic!("no executable node on PATH");
}

/// Build one machine record the stand-in's world holds.
/// What:
///     `fn stand_in_machine` builds one object with `name`,
///     `status` and `spec` carrying `cpu` in millicores,
///     `memory` in MiB and `cpu_tier`.
///     Its sibling is the stand-in's own typed `StandInMachine` in TypeScript.
/// Why:
///     The stand-in prints these records back as its `beam vm list` answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standInMachine = (name, vcpus, memoryGiB, status) => ({ name, status, spec: { cpu: vcpus * 1000, memory: memoryGiB * 1024, cpu_tier: 'spot' } });
/// ```
fn stand_in_machine(
    name: &str,
    vcpus: i64,
    memory_gib: i64,
    status: &str,
) -> Value {
    // What: the spec block holding the numbers mvm reads.
    // Why:  the stand-in copies the record unchanged into its JSON list.
    let mut spec = serde_json::Map::new();
    spec.insert("cpu".to_owned(), Value::from(vcpus * 1_000));
    spec.insert("memory".to_owned(), Value::from(memory_gib * 1_024));
    spec.insert("cpu_tier".to_owned(), Value::from("spot"));
    // What: the machine record itself.
    // Why:  the stand-in's `vm list` prints every world record in order.
    let mut record = serde_json::Map::new();
    record.insert("name".to_owned(), Value::from(name));
    record.insert("status".to_owned(), Value::from(status));
    record.insert("spec".to_owned(), Value::Object(spec));
    return Value::Object(record);
}

/// Build one stand-in world from machine records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const world = (machines) => ({ machines });
/// ```
fn world(machines: Vec<(&str, Value)>) -> Value {
    // What: the map from full machine name to record.
    // Why:  the stand-in keys its world machines by their names.
    let mut machine_map = serde_json::Map::new();
    for (name, machine) in machines {
        machine_map.insert(name.to_owned(), machine);
    }
    // What: the world object holding the machines map.
    // Why:  the stand-in reads `world.json` with a top-level `machines` field.
    let mut root = serde_json::Map::new();
    root.insert("machines".to_owned(), Value::Object(machine_map));
    return Value::Object(root);
}

/// Add one field to a built world object.
/// What:
///     `fn with_field` puts a named JSON value beside `machines`.
///     Its sibling is building every possible field in `world` itself.
/// Why:
///     Each failure scenario adds only the one scenario field it needs.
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
    // What: the world's top-level object, borrowed mutably to add one field.
    // Why:  a built world always has a top-level object.
    let object = value
        .as_object_mut()
        .expect("a built world is always an object");
    object.insert(key.to_owned(), field);
    return value;
}

/// Build a sandbox with a trap `node`,
/// the chosen world and a preparation step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const makeSandbox = (prefix, worldValue, prepare) => { const s = {...}; prepare(s); return s; };
/// ```
fn make_sandbox(
    prefix: &str,
    world_value: Value,
    prepare: &dyn Fn(&Sandbox),
) -> Sandbox {
    // What: the disposable folder under Cargo's test temporary folder.
    // Why:  the repository forbids scratch under the system temporary folder.
    let root: TempDir = Builder::new()
        .prefix(prefix)
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the sandbox must be creatable");
    // What: the home folder and the one-entry PATH folder.
    // Why:  both programs read HOME and the Rust program looks for `node` on PATH.
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let bin: PathBuf = root.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("the bin folder must be creatable");
    // What: the state folder holding the stand-in's world.
    // Why:  `MVM_FAKE_BEAM_DIR` names this folder to the stand-in.
    let state: PathBuf = root.path().join("beam-state");
    fs::create_dir_all(state.as_path()).expect("the state folder must be creatable");
    fs::write(state.join("world.json").as_path(), world_value.to_string())
        .expect("the world file must be writable");
    // What: the marker files the trap `node` writes.
    // Why:  their presence proves the Rust program started Node instead of answering.
    let node_marker: PathBuf = root.path().join("node-started");
    let node_args: PathBuf = root.path().join("node-args");
    // What: the provider-record folder this case may fill or leave absent.
    // Why:  no test reads or writes the real account folder.
    let records: PathBuf = root.path().join("provider-records");
    // What: the trap `node` script.
    // Why:  a hand-over reaches it and ends with status 23 and `node-started` on stdout.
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
    // What: the sandbox record the preparation step may change.
    // Why:  each case writes only its own record folder state.
    let sandbox: Sandbox = Sandbox {
        _root: root,
        home,
        bin,
        state,
        node_marker,
        node_args,
        records,
    };
    prepare(&sandbox);
    return sandbox;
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
    // What: the executable and leading arguments of the beam stand-in.
    // Why:  both programs start the same stand-in through `MVM_BEAM_COMMAND`.
    let stand_in: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/src/backend/beam/fixture.beam-cli-stand-in.ts");
    // What: the JSON array naming the runtime and the stand-in script.
    // Why:  today's `beamCommand` reads exactly this variable.
    let encoded: String = serde_json::to_string(&[
        node.to_str().expect("the Node path must be UTF-8"),
        stand_in.to_str().expect("the stand-in path must be UTF-8"),
    ])
    .expect("the stand-in command must encode as JSON");
    // What: the command builder for the chosen program.
    // Why:  each caller adds its own leading words and shared environment.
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
    return file_sink_off::with_file_sink_off(command);
}

/// Replace the timestamp of every info line with `TIME`.
/// What:
///     `fn normalized_info_times` keeps every byte of a stream except the clock reading inside `[info] [<ISO>]`,
/// which two runs at different moments cannot share.
///     Its sibling is comparing the other fields exactly.
/// Why:
///     Today's logger prints the moment it logged at,
///     so both programs' lines are compared byte for byte outside that one token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const normalize = (text) => text.replace(/^\[info\] \[[^\]]+\] /gm, '[info] [TIME] ');
/// ```
fn normalized_info_times(text: &str) -> String {
    // What: the text rebuilt line by line.
    // Why:  only lines that start with the logger's info prefix change.
    let mut out = String::new();
    for line in text.split_inclusive('\n') {
        if let Some(rest) = line.strip_prefix("[info] [")
            && let Some(end) = rest.find("] ")
        {
            // Keep the logger level, put `TIME` where the clock stood and append the message.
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
    // What: the names read so far.
    // Why:  folder order is not fixed, so the comparison sorts them.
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
    // What: each file's name and bytes, sorted by name.
    // Why:  both programs' folders must hold the same bytes.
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

/// Read the stand-in's world file text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const worldText = (state) => readFileSync(join(state, 'world.json'), 'utf8');
/// ```
fn world_text(state: &Path) -> String {
    return fs::read_to_string(state.join("world.json"))
        .expect("the stand-in world must stay readable");
}

/// Write one valid Beam provider record into a sandbox's own record folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeRecord = (sandbox, name) => { mkdirSync(sandbox.records); writeFileSync(join(sandbox.records, `${name}.json`), JSON.stringify(record)); };
/// ```
fn write_beam_record(
    sandbox: &Sandbox,
    name: &str,
) {
    fs::create_dir_all(sandbox.records.as_path())
        .expect("the sandbox provider-record folder must be creatable");
    // What: every required field of a provider record, in its JSON object.
    // Why:  today's `isProviderRecord` accepts the record and its destroy removes it.
    let mut object = serde_json::Map::new();
    object.insert("version".to_owned(), Value::from(PROVIDER_RECORD_VERSION));
    object.insert("name".to_owned(), Value::from(name));
    object.insert("provider".to_owned(), Value::from("beam"));
    object.insert("state".to_owned(), Value::from("ready"));
    object.insert("attempt".to_owned(), Value::from("attempt-1"));
    object.insert(
        "createdAt".to_owned(),
        Value::from("2027-01-01T00:00:00+00:00"),
    );
    object.insert("pid".to_owned(), Value::from(1));
    object.insert("processStart".to_owned(), Value::from("0"));
    // What: the record file's path, `<name>.json` inside the case's folder.
    // Why:  today's record store reads every `.json` file in its folder.
    let path: PathBuf = sandbox.records.join(format!("{name}.json"));
    fs::write(path.as_path(), Value::Object(object).to_string())
        .expect("the test record must be writable");
}

/// Run the Rust program and today's program over identical sandboxes and compare every result.
/// What:
///     `fn check_both` prepares two sandboxes from one world,
///     runs the Rust program in one and today's TypeScript program in the other,
///     and requires the same exit status,
///     streams (outside the logged moment),
///     stand-in calls,
///     world left and provider-record folder left.
///     Its sibling is the case that runs both at once for a hanging delete.
/// Why:
///     One call changes everything a destroy touches,
/// so each program needs its own copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkBoth = (name, args, worldValue, prepare) => { ... };
/// ```
fn check_both(
    name: &str,
    args: &[&str],
    world_value: Value,
    prepare: &dyn Fn(&Sandbox),
) -> (Sandbox, Sandbox, Output) {
    // What: locate Node and the checkout's TypeScript program.
    // Why:  the direct run and the stand-in need their absolute paths.
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    // What: the two sandboxes, one per program, with the same world and records.
    // Why:  a destroy removes a machine and maybe a record, so neither program may see the other's work.
    let rust_sandbox: Sandbox = make_sandbox("mvm-beam-destroy-", world_value.clone(), prepare);
    let mut ts_sandbox: Sandbox = make_sandbox("mvm-beam-destroy-ts-", world_value, prepare);
    // What: the same HOME path for both programs.
    // Why:  a refusal names the host folder under HOME, and both answers must hold that same path byte for byte.
    ts_sandbox.home = rust_sandbox.home.clone();
    // What: the Rust program's answer.
    // Why:  it must answer without starting Node.
    let rust_output: Output =
        program_command(Path::new(BIN), &[], args, &rust_sandbox, node.as_path())
            .output()
            .expect("the Rust program must start");
    assert!(
        !rust_sandbox.node_marker.exists(),
        "the Rust program must answer {name} without starting Node; trap args: {}",
        fs::read_to_string(rust_sandbox.node_args.as_path()).unwrap_or_default()
    );
    // What: today's TypeScript program's answer over the same world.
    // Why:  every compared field must match it.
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

/// Leave a case's provider-record folder as `make_sandbox` made it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const leaveAsItIs = (_sandbox) => {};
/// ```
fn leave_as_it_is(_sandbox: &Sandbox) {}

/// Write one valid Beam provider record named for the machine `dev`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withDevRecord = (sandbox) => writeBeamRecord(sandbox, 'dev');
/// ```
fn with_a_dev_record(sandbox: &Sandbox) {
    write_beam_record(sandbox, "dev");
}

/// A machine with one Beam provider record is ended and the record is removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ends the machine and removes its record', () => { ... });
/// ```
#[test]
fn ends_a_machine_that_has_a_record() {
    let (rust_sandbox, _ts_sandbox, output) = check_both(
        "a machine with a record",
        &["destroy", "dev"],
        world(vec![(
            "mvm-dev",
            stand_in_machine("mvm-dev", 4, 8, "running"),
        )]),
        &with_a_dev_record,
    );
    assert_eq!(output.status.code(), Some(0));
    assert!(
        !rust_sandbox.records.join("dev.json").exists(),
        "the machine's provider record must be gone after the destroy"
    );
}

/// A machine without any provider record is ended and leaves no record behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ends the machine when no record stands', () => { ... });
/// ```
#[test]
fn ends_a_machine_without_a_record() {
    let (rust_sandbox, _ts_sandbox, output) = check_both(
        "a machine without a record",
        &["destroy", "dev"],
        world(vec![(
            "mvm-dev",
            stand_in_machine("mvm-dev", 4, 8, "running"),
        )]),
        &leave_as_it_is,
    );
    assert_eq!(output.status.code(), Some(0));
    assert!(
        !rust_sandbox.records.exists(),
        "a destroy of a machine with no record must not make a record folder"
    );
}

/// A name no machine and no folder carries says so before changing anything on Beam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses a name nobody has', () => { ... });
/// ```
#[test]
fn refuses_a_name_nobody_has() {
    let (_rust_sandbox, _ts_sandbox, output) = check_both(
        "a name nobody has",
        &["destroy", "missing"],
        world(Vec::new()),
        &leave_as_it_is,
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("no mvm-managed Beam machine named missing"),
        "the refusal must name the missing machine: {stderr:?}"
    );
}

/// A machine whose name starts with the same word is not ended by the destroy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ends only the machine the exact name names', () => { ... });
/// ```
#[test]
fn ends_only_the_machine_the_name_names() {
    let (rust_sandbox, _ts_sandbox, output) = check_both(
        "two machines whose names share a start",
        &["destroy", "dev"],
        world(vec![
            ("mvm-dev", stand_in_machine("mvm-dev", 4, 8, "running")),
            ("mvm-dev-2", stand_in_machine("mvm-dev-2", 2, 4, "running")),
        ]),
        &leave_as_it_is,
    );
    assert_eq!(output.status.code(), Some(0));
    // What: the world left after the destroy.
    // Why:  only the machine named mvm-dev may have left it.
    let left: Value = serde_json::from_str(world_text(rust_sandbox.state.as_path()).as_str())
        .expect("the world left must be JSON");
    let machines = left
        .get("machines")
        .and_then(Value::as_object)
        .expect("the world left must hold a machines object");
    assert!(
        !machines.contains_key("mvm-dev"),
        "the named machine must be gone: {machines:?}"
    );
    assert!(
        machines.contains_key("mvm-dev-2"),
        "the other machine must still stand: {machines:?}"
    );
}

/// A delete Beam refuses keeps the machine and its record and prints today's refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('keeps the machine and record when the delete fails', () => { ... });
/// ```
#[test]
fn keeps_the_machine_and_record_when_the_delete_fails() {
    let (rust_sandbox, _ts_sandbox, output) = check_both(
        "a failing delete",
        &["destroy", "dev"],
        with_field(
            world(vec![(
                "mvm-dev",
                stand_in_machine("mvm-dev", 4, 8, "running"),
            )]),
            "rmFails",
            Value::from(true),
        ),
        &with_a_dev_record,
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("did not confirm it gone"),
        "the refusal must say the destroy was not confirmed: {stderr:?}"
    );
    // What: the world after the failed delete.
    // Why:  the machine must still be listed by the stand-in.
    let left: Value = serde_json::from_str(world_text(rust_sandbox.state.as_path()).as_str())
        .expect("the world left must be JSON");
    let machines = left
        .get("machines")
        .and_then(Value::as_object)
        .expect("the world left must hold a machines object");
    assert!(
        machines.contains_key("mvm-dev"),
        "the machine must still stand after a failed delete: {machines:?}"
    );
    assert!(
        rust_sandbox.records.join("dev.json").exists(),
        "the provider record must stay after a failed delete"
    );
}

/// A delete that never answers is ended at today's deadline with today's refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ends a hanging delete at the deadline', () => { run both concurrently; expect same timeout answer; });
/// ```
#[test]
fn stops_a_delete_that_never_answers_at_the_deadline() {
    // What: locate Node and the checkout's TypeScript program.
    // Why:  both programs start the same hanging stand-in and are timed alike.
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    // What: a world whose `vm rm` never answers.
    // Why:  each program's two-minute deadline must end it with the same refusal.
    let world_value: Value = with_field(
        world(vec![(
            "mvm-dev",
            stand_in_machine("mvm-dev", 4, 8, "running"),
        )]),
        "rmHeld",
        Value::from(true),
    );
    let rust_sandbox: Sandbox = make_sandbox(
        "mvm-beam-destroy-hang-",
        world_value.clone(),
        &leave_as_it_is,
    );
    let ts_sandbox: Sandbox =
        make_sandbox("mvm-beam-destroy-hang-ts-", world_value, &leave_as_it_is);
    // What: start both programs before waiting on either, timing the Rust one.
    // Why:  their deadlines run at the same time and the test waits one deadline, not two.
    let mut rust_command = program_command(
        Path::new(BIN),
        &[],
        &["destroy", "dev"],
        &rust_sandbox,
        node.as_path(),
    );
    rust_command.env("MVM_BEAM_RM_TIMEOUT_MS", HANGING_DEADLINE_MS);
    let rust_started: Instant = Instant::now();
    let rust_child = rust_command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the Rust program must start");
    let mut ts_command = program_command(
        node.as_path(),
        &[cli_text.as_str()],
        &["destroy", "dev"],
        &ts_sandbox,
        node.as_path(),
    );
    ts_command.env("MVM_BEAM_RM_TIMEOUT_MS", HANGING_DEADLINE_MS);
    let ts_child = ts_command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the TypeScript program must start");
    // What: the two programs' finished answers.
    // Why:  both children and their hanging stand-ins end at their deadlines before either wait returns.
    let rust_output: Output = wait_bounded(rust_child, MOST_HANGING_MILLIS);
    // What: how long the Rust program took to end its hanging delete.
    // Why:  a deadline shortened or widened must turn this case red.
    let rust_elapsed: u128 = rust_started.elapsed().as_millis();
    let ts_output: Output = wait_bounded(ts_child, MOST_HANGING_MILLIS);
    assert!(
        !rust_sandbox.node_marker.exists(),
        "the Rust program must answer a hanging delete without starting Node"
    );
    assert!(
        (LEAST_HANGING_MILLIS..=MOST_HANGING_MILLIS).contains(&rust_elapsed),
        "the Rust program must end a hanging delete at today's deadline, but took {rust_elapsed} ms"
    );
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
        "the two programs must answer a hanging delete alike"
    );
    assert_eq!(
        calls_log(rust_sandbox.state.as_path()),
        calls_log(ts_sandbox.state.as_path()),
        "both programs must make the same Beam calls for a hanging delete"
    );
    assert_eq!(
        world_text(rust_sandbox.state.as_path()),
        world_text(ts_sandbox.state.as_path()),
        "both programs must leave the same stand-in world for a hanging delete"
    );
}

/// A machine of somebody else is never touched and the refusal names no machine of mvm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('leaves a machine of somebody else alone', () => { ... });
/// ```
#[test]
fn leaves_a_machine_of_somebody_else_alone() {
    let (rust_sandbox, _ts_sandbox, output) = check_both(
        "a machine of somebody else",
        &["destroy", "other-01"],
        world(vec![(
            "other-01",
            stand_in_machine("other-01", 2, 4, "running"),
        )]),
        &leave_as_it_is,
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("no mvm-managed Beam machine named other-01"),
        "the refusal must name the missing mvm machine: {stderr:?}"
    );
    // What: the world after the refusal.
    // Why:  the foreign machine must still be listed by the stand-in.
    let left: Value = serde_json::from_str(world_text(rust_sandbox.state.as_path()).as_str())
        .expect("the world left must be JSON");
    let machines = left
        .get("machines")
        .and_then(Value::as_object)
        .expect("the world left must hold a machines object");
    assert!(
        machines.contains_key("other-01"),
        "the foreign machine must still stand: {machines:?}"
    );
}

/// The first info line arrives while the delete is still held,
/// not when it answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('prints the first line while the delete is held', () => { ... });
/// ```
#[test]
fn prints_the_first_line_while_the_delete_is_held() {
    // What: a world whose `vm rm` holds until the test writes the release file.
    // Why:  the stand-in holds the delete at once with no fixed pause.
    let world_value: Value = with_field(
        world(vec![(
            "mvm-dev",
            stand_in_machine("mvm-dev", 4, 8, "running"),
        )]),
        "rmHeld",
        Value::from(true),
    );
    // What: the sandbox both programs would read, here only the Rust program.
    // Why:  the held world and its call log show when the delete began.
    let sandbox: Sandbox = make_sandbox("mvm-beam-destroy-stream-", world_value, &leave_as_it_is);
    // What: locate Node for the stand-in the Rust program starts.
    // Why:  the stand-in runs through `MVM_BEAM_COMMAND`.
    let node: PathBuf = node_on_path();
    // What: the Rust program, its stdout piped so the first line can be read early.
    // Why:  a collected output would only be seen after the program ended.
    let mut child = program_command(
        Path::new(BIN),
        &[],
        &["destroy", "dev"],
        &sandbox,
        node.as_path(),
    )
    .stdout(Stdio::piped())
    .stderr(Stdio::null())
    .spawn()
    .expect("the Rust program must start");
    // What: the child's stdout read end, taken so a thread can read its lines.
    // Why:  the test must wait on a line while the child is held.
    let stdout = child
        .stdout
        .take()
        .expect("the Rust program's stdout must be piped");
    // What: a channel that carries every line the reader thread reads.
    // Why:  the test receives the first line with a timeout instead of blocking for ever.
    let (sender, receiver) = mpsc::channel();
    // What: the reader thread that reads stdout lines until it closes.
    // Why:  one thread blocks on a pipe while the test bounds its wait and releases the hold.
    let reader = thread::spawn(move || {
        // What: the buffered reader over the child's stdout.
        // Why:  one read returns one complete line.
        let mut buffered = BufReader::new(stdout);
        loop {
            // What: one line read from the pipe, newline included.
            // Why:  each line is sent to the test as soon as it arrives.
            let mut line = String::new();
            match buffered.read_line(&mut line) {
                Ok(0) => break,
                Ok(_) => {
                    let _ = sender.send(line);
                }
                Err(_) => break,
            }
        }
    });
    // What: when the wait for the stand-in's recorded delete call gives up.
    // Why:  a bounded wait keeps the test from hanging when the delete never starts.
    let deadline: Instant = Instant::now() + Duration::from_secs(30);
    // What: whether the stand-in's call log showed the held `vm rm` call.
    // Why:  the first line must arrive while that call cannot answer.
    let mut rm_started: bool = false;
    while Instant::now() < deadline {
        if calls_log(sandbox.state.as_path()).contains("\"rm\"") {
            rm_started = true;
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    // What: the first line's arrival, or a timeout while the delete is held.
    // Why:  an output collected until the end gives nothing here.
    let first_line = receiver.recv_timeout(Duration::from_secs(2));
    // What: the release file that lets the held delete answer and the child finish.
    // Why:  the test must reap the child even when its assertion fails.
    fs::write(sandbox.state.join("holds-released").as_path(), "")
        .expect("the hold release file must be writable");
    // What: the child's exit status after the hold was released.
    // Why:  the destroy must finish normally either way.
    let status = child.wait().expect("the Rust program must finish");
    reader.join().expect("the reader thread must finish");
    assert!(rm_started, "the stand-in must record the held vm rm call");
    let line: String =
        first_line.expect("the first info line must arrive while the delete is held");
    assert!(
        line.contains("destroying mvm-dev") && line.ends_with('\n'),
        "the first line must name the machine being destroyed: {line:?}"
    );
    assert_eq!(status.code(), Some(0));
    // What: the world after the destroy finished.
    // Why:  the held delete must still have removed the machine once released.
    let left: Value = serde_json::from_str(world_text(sandbox.state.as_path()).as_str())
        .expect("the world left must be JSON");
    assert!(
        !left
            .get("machines")
            .and_then(Value::as_object)
            .expect("the world left must hold a machines object")
            .contains_key(MACHINE_NAME_DEV),
        "the machine must be gone after the released delete"
    );
}

/// A closed standard output does not stop the destroy or its record removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ends the machine and removes the record when stdout is closed', () => { ... });
/// ```
#[test]
fn ends_the_machine_and_removes_the_record_with_closed_stdout() {
    // What: the sandbox with one machine and its Beam provider record.
    // Why:  both the end of the machine and the removed record are checked.
    let sandbox: Sandbox = make_sandbox(
        "mvm-beam-destroy-closed-out-",
        world(vec![(
            "mvm-dev",
            stand_in_machine("mvm-dev", 4, 8, "running"),
        )]),
        &with_a_dev_record,
    );
    // What: locate Node for the stand-in the Rust program starts.
    // Why:  the stand-in runs through `MVM_BEAM_COMMAND`.
    let node: PathBuf = node_on_path();
    // What: the Rust program with its stdout piped.
    // Why:  dropping the pipe's read end makes every write fail with EPIPE.
    let mut child = program_command(
        Path::new(BIN),
        &[],
        &["destroy", "dev"],
        &sandbox,
        node.as_path(),
    )
    .stdout(Stdio::piped())
    .stderr(Stdio::null())
    .spawn()
    .expect("the Rust program must start");
    // What: close the pipe's read end at once.
    // Why:  the reader is gone before the first line is written.
    drop(child.stdout.take());
    // What: the child's exit status after writing to the closed pipe.
    // Why:  a closed output must not stop the destroy.
    let status = child.wait().expect("the Rust program must finish");
    assert_eq!(status.code(), Some(0));
    // What: the world after the destroy.
    // Why:  the machine must be gone even though stdout was closed.
    let left: Value = serde_json::from_str(world_text(sandbox.state.as_path()).as_str())
        .expect("the world left must be JSON");
    assert!(
        !left
            .get("machines")
            .and_then(Value::as_object)
            .expect("the world left must hold a machines object")
            .contains_key(MACHINE_NAME_DEV),
        "the machine must be gone after a closed output"
    );
    assert!(
        !sandbox.records.join("dev.json").exists(),
        "the provider record must be gone after a closed output"
    );
}

/// A missing Beam program prints today's two-line sentence and exits one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reports a missing Beam program in todays words', () => { ... });
/// ```
#[test]
fn reports_a_missing_beam_program_in_todays_words() {
    // What: locate Node and the checkout's TypeScript program.
    // Why:  both programs must answer the missing command alike.
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    // What: a world with one machine so the destroy reaches its first Beam call.
    // Why:  the missing command fails before anything changes in the world.
    let sandbox: Sandbox = make_sandbox(
        "mvm-beam-destroy-missing-program-",
        world(vec![(
            "mvm-dev",
            stand_in_machine("mvm-dev", 4, 8, "running"),
        )]),
        &leave_as_it_is,
    );
    // What: the configured command naming a path that does not exist.
    // Why:  today's spawn reports this as the missing-executable error.
    let encoded: String = serde_json::to_string(&["/no/such/dir/beam"])
        .expect("the missing command must encode as JSON");
    // What: the Rust program's answer with the missing command configured.
    // Why:  it must print today's sentence without starting Node.
    let mut rust_command = program_command(
        Path::new(BIN),
        &[],
        &["destroy", "dev"],
        &sandbox,
        node.as_path(),
    );
    rust_command.env("MVM_BEAM_COMMAND", encoded.as_str());
    let rust_output: Output = rust_command.output().expect("the Rust program must start");
    assert!(
        !sandbox.node_marker.exists(),
        "the Rust program must answer a missing Beam command without starting Node"
    );
    // What: today's TypeScript program's answer over the same world.
    // Why:  every byte and the status must match it.
    let mut ts_command = program_command(
        node.as_path(),
        &[cli_text.as_str()],
        &["destroy", "dev"],
        &sandbox,
        node.as_path(),
    );
    ts_command.env("MVM_BEAM_COMMAND", encoded.as_str());
    let ts_output: Output = ts_command
        .output()
        .expect("the TypeScript program must start");
    assert_eq!(
        (
            rust_output.status.code(),
            rust_output.stdout.as_slice(),
            rust_output.stderr.as_slice()
        ),
        (
            ts_output.status.code(),
            ts_output.stdout.as_slice(),
            ts_output.stderr.as_slice()
        ),
        "the two programs must answer a missing Beam command alike; rust stderr={:?} ts stderr={:?}",
        String::from_utf8_lossy(rust_output.stderr.as_slice()),
        String::from_utf8_lossy(ts_output.stderr.as_slice()),
    );
}

/// Full name of the machine the streaming case destroys.
const MACHINE_NAME_DEV: &str = "mvm-dev";

/// Wait for one started program,
/// ending it when the test's own bound passes.
/// What:
///     `wait_bounded` waits for `child` until `bound_millis` passes,
///     kills it and panics if it is still running,
///     and answers its streams and status.
/// Why:
///     A program that ignores its limit must fail the deadline case red at the test's own bound
///     instead of hanging the suite.
fn wait_bounded(
    mut child: std::process::Child,
    bound_millis: u128,
) -> Output {
    let deadline = Instant::now() + std::time::Duration::from_millis(bound_millis as u64);
    while Instant::now() < deadline {
        if child
            .try_wait()
            .expect("the program state must be readable")
            .is_some()
        {
            return child
                .wait_with_output()
                .expect("the program answer must be readable");
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let _ = child.kill();
    let _ = child.wait();
    panic!("the program did not end within {bound_millis} ms");
}
