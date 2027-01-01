//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend podman destroy <name>`,
//!     over the Podman stand-in the TypeScript tests use,
//!     comparing both programs' streams,
//!     exit status,
//!     Podman calls,
//!     container state and provider records.
//! Why:
//!     The Rust program answers Podman's named destroy without starting Node,
//!     keeps every word and status today's program gives,
//!     removes the provider record after the container is gone,
//!     and hands over every other form before Podman removes anything.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // podman-destroy.test.ts: write the stand-in's world and run both programs with one environment.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the stand-in, the trap script and `/bin/sh` are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;

/// Import the JSON value type that writes the stand-in's state.
use serde_json::Value;
/// Import the filesystem calls that build the sandbox and its state file.
use std::fs;
/// Import `PermissionsExt` to make the trap `node` and stand-in scripts executable.
use std::os::unix::fs::PermissionsExt as _;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder and stream handles that start each program.
/// What:
///     `Command` describes one program to start,
///     `Output` holds what a finished child wrote,
///     and `Stdio` names how each stream is wired.
///     Their sibling `Child` is a still-running process.
/// Why:
///     Both programs run as real child processes and the closed-output case drops a pipe end.
use std::process::{
    Command,
    Output,
    Stdio,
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

/// Version number `isProviderRecord` accepts,
/// copied from `PROVIDER_RECORD_VERSION` in `package/mvm/cli/src/backend/provider-record-types.ts:24`.
const PROVIDER_RECORD_VERSION: i64 = 1;

/// One case's disposable folder,
/// its home,
/// the trap `node` and the stand-in command.
struct Sandbox {
    /// The root kept alive while the case runs.
    _root: TempDir,
    /// The home folder both programs read.
    home: PathBuf,
    /// The only folder on both programs' `PATH`,
    /// holding the trap `node`.
    bin: PathBuf,
    /// The stand-in's state folder holding `state.json` and the call log.
    state: PathBuf,
    /// The provider-record folder both programs read through `MVM_PROVIDER_RECORDS_DIR`.
    records: PathBuf,
    /// The file the trap `node` writes when anything starts it.
    node_marker: PathBuf,
    /// The file the trap `node` writes its arguments to.
    node_args: PathBuf,
    /// The `MVM_PODMAN_COMMAND` JSON array naming the Podman stand-in.
    podman_command: String,
}

/// Find Node on this test process's `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nodeOnPath = () => process.env.PATH.split(':').map(f => join(f, 'node')).find(isExecutable);
/// ```
fn node_on_path() -> PathBuf {
    // What: the PATH value this test process carries.
    // Why:  Node and the stand-in's runtime are found there.
    let path = std::env::var_os("PATH").expect("this test needs PATH to find Node");
    for folder in std::env::split_paths(path.as_os_str()) {
        // What: this PATH folder's `node` candidate.
        // Why:  an executable regular file is the Node to start.
        let candidate: PathBuf = folder.join("node");
        if let Ok(metadata) = fs::metadata(candidate.as_path())
            && metadata.is_file()
            && ((metadata.permissions().mode() & 0o111) != 0)
        {
            return candidate;
        }
    }
    // What: `panic!` stops the test when no Node exists.
    // Why:  every case needs a real Node to run today's program.
    panic!("no executable node on PATH");
}

/// Build one container row in the stand-in state.
/// What:
///     `fn stand_in_container` builds one object with `Image`,
///     `Names` holding the full name,
///     `State` holding the reported state and,
///     when `owned` is true,
///     the `mvm=true` label the listing filter reads.
///     Its sibling is TypeScript's `FakeContainer` in `package/mvm/cli/src/fixture.fake-podman.ts`.
/// Why:
///     The stand-in prints these rows back as Podman's `ps --format json` answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standInContainer = (name, state, owned) => ({ Image: 'docker.io/library/ubuntu:26.04', Labels: owned ? { mvm: 'true' } : {}, Names: [name], State: state });
/// ```
fn stand_in_container(
    name: &str,
    state: &str,
    owned: bool,
) -> Value {
    // What: the label map the stand-in returns unchanged.
    // Why:  destroy does not read the label, but a listing test would.
    let mut labels = serde_json::Map::new();
    if owned {
        labels.insert("mvm".to_owned(), Value::from("true"));
    }
    // What: the row itself.
    // Why:  mvm reads its name and state from these fields.
    let mut container = serde_json::Map::new();
    container.insert(
        "Image".to_owned(),
        Value::from("docker.io/library/ubuntu:26.04"),
    );
    container.insert("Labels".to_owned(), Value::Object(labels));
    container.insert("Names".to_owned(), Value::Array(vec![Value::from(name)]));
    container.insert("State".to_owned(), Value::from(state));
    return Value::Object(container);
}

/// Build the stand-in state file's JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const state = (containers) => ({ builds: [], containers, images: [] });
/// ```
fn stand_in_state(containers: Vec<Value>) -> Value {
    // What: the root object the stand-in expects.
    // Why:  a state file missing any empty array is ignored by the stand-in.
    let mut root = serde_json::Map::new();
    root.insert("builds".to_owned(), Value::Array(Vec::new()));
    root.insert("containers".to_owned(), Value::Array(containers));
    root.insert("images".to_owned(), Value::Array(Vec::new()));
    return Value::Object(root);
}

/// Build a sandbox with a trap `node`,
/// the chosen stand-in state and a preparation step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const makeSandbox = (prefix, containers, prepare) => { const s = {...}; prepare(s); return s; };
/// ```
fn make_sandbox(
    prefix: &str,
    containers: Vec<Value>,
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
    // What: the state folder holding the stand-in's state.
    // Why:  `MVM_FAKE_PODMAN_DIR` names this folder to the stand-in.
    let state: PathBuf = root.path().join("podman-state");
    fs::create_dir_all(state.as_path()).expect("the state folder must be creatable");
    fs::write(
        state.join("state.json").as_path(),
        stand_in_state(containers).to_string(),
    )
    .expect("the state file must be writable");
    // What: the provider-record folder this case may fill or leave absent.
    // Why:  no test reads or writes the real account folder.
    let records: PathBuf = root.path().join("provider-records");
    // What: the marker files the trap `node` writes.
    // Why:  their presence proves the Rust program started Node instead of answering.
    let node_marker: PathBuf = root.path().join("node-started");
    let node_args: PathBuf = root.path().join("node-args");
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
    // What: the stand-in's command words: Node and the fake Podman script.
    // Why:  both programs start the same stand-in through `MVM_PODMAN_COMMAND`.
    let node: PathBuf = node_on_path();
    let stand_in: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/fixture.fake-podman.ts");
    let encoded: String = serde_json::to_string(&[
        node.to_str().expect("the Node path must be UTF-8"),
        stand_in.to_str().expect("the stand-in path must be UTF-8"),
    ])
    .expect("the stand-in command must encode as JSON");
    // What: the sandbox record the preparation step may change.
    // Why:  each case writes only its own record folder state.
    let sandbox: Sandbox = Sandbox {
        _root: root,
        home,
        bin,
        state,
        records,
        node_marker,
        node_args,
        podman_command: encoded,
    };
    prepare(&sandbox);
    return sandbox;
}

/// Build the command that runs one of the two programs.
/// What:
///     `fn program_command` gives `program` and its leading `words` the call's
///     arguments and the environment both programs read.
///     Its sibling is the TypeScript `runCli` test helper.
/// Why:
///     Both programs must see the same HOME,
///     PATH,
///     stand-in command,
///     state folder and extra variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const programCommand = (program, words, args, sandbox, extraEnv) => spawn(program, [...words, '--backend', 'podman', ...args], { env });
/// ```
fn program_command(
    program: &Path,
    words: &[&str],
    args: &[&str],
    sandbox: &Sandbox,
    extra_env: &[(&str, &str)],
) -> Command {
    // What: the command builder for the chosen program.
    // Why:  each caller adds its own leading words and shared environment.
    let mut command = Command::new(program);
    command.args(words);
    command.args(["--backend", "podman"]);
    command.args(args);
    command.env_clear();
    command.env("HOME", sandbox.home.as_os_str());
    command.env("PATH", sandbox.bin.as_os_str());
    command.env("MVM_PODMAN_COMMAND", sandbox.podman_command.as_str());
    command.env("MVM_FAKE_PODMAN_DIR", sandbox.state.as_os_str());
    command.env("MVM_PROVIDER_RECORDS_DIR", sandbox.records.as_os_str());
    for (name, value) in extra_env {
        command.env(name, value);
    }
    return file_sink_off::with_file_sink_off(command);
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

/// Read the stand-in's state file text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stateText = (state) => readFileSync(join(state, 'state.json'), 'utf8');
/// ```
fn state_text(state: &Path) -> String {
    return fs::read_to_string(state.join("state.json"))
        .expect("the stand-in state must stay readable");
}

/// Write one valid provider record into a sandbox's own record folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeRecord = (sandbox, name, provider) => { mkdirSync(sandbox.records); writeFileSync(join(sandbox.records, `${name}.json`), JSON.stringify(record)); };
/// ```
fn write_record(
    sandbox: &Sandbox,
    name: &str,
    provider: &str,
) {
    fs::create_dir_all(sandbox.records.as_path())
        .expect("the sandbox provider-record folder must be creatable");
    // What: every required field of a provider record, in its JSON object.
    // Why:  today's `isProviderRecord` accepts the record and destroy removes only this provider's.
    let mut object = serde_json::Map::new();
    object.insert("version".to_owned(), Value::from(PROVIDER_RECORD_VERSION));
    object.insert("name".to_owned(), Value::from(name));
    object.insert("provider".to_owned(), Value::from(provider));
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

/// Write a small stand-in script into a sandbox and point `MVM_PODMAN_COMMAND` at it.
/// What:
///     `fn point_at_script` writes `content` as an executable file in the sandbox's
///     bin folder and sets the command JSON array to that one path.
///     Its sibling is the shared fake Podman script `make_sandbox` points at.
/// Why:
///     A failure or no-such-container answer needs a script the shared stand-in does not give.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pointAtScript = (sandbox, name, content) => { const path = join(sandbox.bin, name); writeFileSync(path, content, { mode: 0o700 }); sandbox.podmanCommand = JSON.stringify([path]); };
/// ```
fn point_at_script(
    sandbox: &mut Sandbox,
    name: &str,
    content: &str,
) {
    let script: PathBuf = sandbox.bin.join(name);
    fs::write(script.as_path(), content).expect("the stand-in script must be writable");
    fs::set_permissions(script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the stand-in script must be executable");
    sandbox.podman_command =
        serde_json::to_string(&[script.to_str().expect("the stand-in path must be UTF-8")])
            .expect("the stand-in command must encode as JSON");
}

/// Leave a case's provider-record folder as `make_sandbox` made it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const leaveAsItIs = (_sandbox) => {};
/// ```
fn leave_as_it_is(_sandbox: &Sandbox) {}

/// Write one valid Podman provider record named for the machine `dev`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withDevRecord = (sandbox) => writeRecord(sandbox, 'dev', 'podman');
/// ```
fn with_a_podman_dev_record(sandbox: &Sandbox) {
    write_record(sandbox, "dev", "podman");
}

/// Run both programs over two prepared sandboxes and compare every field a destroy touches.
/// What:
///     `fn compare_runs` runs the Rust program in the first sandbox with the trap `node` on PATH,
///     requires that trap never ran,
///     runs today's TypeScript program in the second,
///     and compares exit status,
///     both streams,
///     Podman calls,
///     container state and provider records.
///     Its sibling is `check_both`,
///     which makes the two sandboxes the same way.
/// Why:
///     One destroy changes the container and the record,
///     so each program needs its own copy of the world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const compareRuns = (name, args, rustSandbox, tsSandbox, extraEnv) => { ... };
/// ```
fn compare_runs(
    name: &str,
    args: &[&str],
    rust_sandbox: &Sandbox,
    ts_sandbox: &Sandbox,
    extra_env: &[(&str, &str)],
) -> Output {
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
    // What: the Rust program's answer.
    // Why:  it must answer without starting Node.
    let rust_output: Output = program_command(Path::new(BIN), &[], args, rust_sandbox, extra_env)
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
        ts_sandbox,
        extra_env,
    )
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
        "the two programs must answer {name} alike; rust stdout={:?} stderr={:?} ts stdout={:?} stderr={:?}",
        String::from_utf8_lossy(rust_output.stdout.as_slice()),
        String::from_utf8_lossy(rust_output.stderr.as_slice()),
        String::from_utf8_lossy(ts_output.stdout.as_slice()),
        String::from_utf8_lossy(ts_output.stderr.as_slice()),
    );
    assert_eq!(
        calls_log(rust_sandbox.state.as_path()),
        calls_log(ts_sandbox.state.as_path()),
        "both programs must make the same Podman calls for {name}"
    );
    assert_eq!(
        state_text(rust_sandbox.state.as_path()),
        state_text(ts_sandbox.state.as_path()),
        "both programs must leave the same container state for {name}"
    );
    assert_eq!(
        record_folder_snapshot(rust_sandbox.records.as_path()),
        record_folder_snapshot(ts_sandbox.records.as_path()),
        "both programs must leave the same provider records for {name}"
    );
    return rust_output;
}

/// Make two sandboxes from one state and preparation step,
/// then compare both programs' runs over them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkBoth = (name, args, containers, prepare, extraEnv = []) => { const r = makeSandbox(...); const t = makeSandbox(...); t.home = r.home; return compareRuns(...); };
/// ```
fn check_both(
    name: &str,
    args: &[&str],
    containers: Vec<Value>,
    prepare: &dyn Fn(&Sandbox),
) -> (Sandbox, Sandbox, Output) {
    // What: the two sandboxes, one per program, with the same world and records.
    // Why:  a destroy removes a container and maybe a record, so neither program may use the other's work.
    let rust_sandbox: Sandbox = make_sandbox("mvm-podman-destroy-", containers.clone(), prepare);
    let mut ts_sandbox: Sandbox = make_sandbox("mvm-podman-destroy-ts-", containers, prepare);
    // What: the same HOME path for both programs.
    // Why:  any path a refusal names must hold that same path byte for byte.
    ts_sandbox.home = rust_sandbox.home.clone();
    let output: Output = compare_runs(name, args, &rust_sandbox, &ts_sandbox, &[]);
    return (rust_sandbox, ts_sandbox, output);
}

/// Run the Rust program with the trap `node` on PATH and require a hand-over before Podman.
/// What:
///     `fn expect_handover` starts the Rust program over a prepared sandbox and asserts
///     the trap ran and no Podman call was recorded.
///     Its sibling is `compare_runs`,
///     which requires an answer without starting Node.
/// Why:
///     A case the Rust program does not answer must reach Node before Podman removes anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const expectHandover = (name, args, sandbox, extraEnv) => { const out = spawn(...); expect(out.status).toBe(23); expect(nodeMarker).toBe(true); expect(callsLog).toBe(''); };
/// ```
fn expect_handover(
    name: &str,
    args: &[&str],
    sandbox: &Sandbox,
    extra_env: &[(&str, &str)],
) -> Output {
    // What: the Rust program's whole run with the trap Node on PATH.
    // Why:  the trap's status and marker show the call was handed over.
    let output: Output = program_command(Path::new(BIN), &[], args, sandbox, extra_env)
        .output()
        .expect("the Rust program must start");
    assert_eq!(
        output.status.code(),
        Some(TRAP_NODE_STATUS),
        "the Rust program must hand over to Node for {name}"
    );
    assert!(
        sandbox.node_marker.exists(),
        "the Rust program must start Node for {name}"
    );
    assert!(
        !sandbox.state.join("calls.jsonl").exists(),
        "the Rust program must not start Podman before handing over for {name}"
    );
    return output;
}

/// A machine with one Podman record is ended and the record and its temporary file are removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ends the machine and removes its record', () => { ... });
/// ```
#[test]
fn ends_a_machine_and_removes_its_record() {
    let (rust_sandbox, _ts_sandbox, output) = check_both(
        "a machine with a record",
        &["destroy", "dev"],
        vec![stand_in_container("mvm-dev", "running", true)],
        &|sandbox| {
            with_a_podman_dev_record(sandbox);
            fs::write(
                sandbox.records.join(".dev.attempt-1.tmp").as_path(),
                "left by a crash",
            )
            .expect("the temporary record file must be writable");
        },
    );
    assert_eq!(output.status.code(), Some(0));
    assert!(
        !rust_sandbox.records.join("dev.json").exists(),
        "the machine's provider record must be gone after the destroy"
    );
    assert!(
        !rust_sandbox.records.join(".dev.attempt-1.tmp").exists(),
        "the machine's temporary record file must be gone after the destroy"
    );
}

/// A machine without any provider record is ended and leaves no record folder behind.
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
        vec![stand_in_container("mvm-dev", "running", true)],
        &leave_as_it_is,
    );
    assert_eq!(output.status.code(), Some(0));
    assert!(
        !rust_sandbox.records.exists(),
        "a destroy of a machine with no record must not make a record folder"
    );
}

/// A machine whose name shares a start with another ends only the named container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ends only the named container', () => { ... });
/// ```
#[test]
fn ends_only_the_named_container() {
    let (rust_sandbox, _ts_sandbox, output) = check_both(
        "two containers whose names share a start",
        &["destroy", "dev"],
        vec![
            stand_in_container("mvm-dev", "running", true),
            stand_in_container("mvm-dev-2", "running", true),
        ],
        &leave_as_it_is,
    );
    assert_eq!(output.status.code(), Some(0));
    let state: Value = serde_json::from_str(state_text(rust_sandbox.state.as_path()).as_str())
        .expect("the stand-in state left must be JSON");
    let containers = state
        .get("containers")
        .and_then(Value::as_array)
        .expect("the state left must hold a containers array");
    assert_eq!(containers.len(), 1, "only one container must be left");
    assert_eq!(
        containers[0]
            .get("Names")
            .and_then(Value::as_array)
            .and_then(|names| return names.first())
            .and_then(Value::as_str),
        Some("mvm-dev-2"),
        "the other container must still stand"
    );
}

/// The `--by name` reading ends the named machine exactly as no reading does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('accepts the name reading', () => { checkBoth('the name reading', ['destroy', '--by', 'name', 'dev'], ...); });
/// ```
#[test]
fn accepts_the_name_reading() {
    let (_rust_sandbox, _ts_sandbox, output) = check_both(
        "the name reading",
        &["destroy", "--by", "name", "dev"],
        vec![stand_in_container("mvm-dev", "running", true)],
        &leave_as_it_is,
    );
    assert_eq!(output.status.code(), Some(0));
}

/// A name no container carries still removes its Podman record and exits zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('succeeds when no container stands', () => { ... });
/// ```
#[test]
fn succeeds_when_no_container_stands_and_removes_its_record() {
    let (rust_sandbox, _ts_sandbox, output) = check_both(
        "no container with a record",
        &["destroy", "dev"],
        Vec::new(),
        &with_a_podman_dev_record,
    );
    assert_eq!(output.status.code(), Some(0));
    assert!(
        !rust_sandbox.records.join("dev.json").exists(),
        "a record under a name with no container is still removed"
    );
}

/// A `podman rm` that says `no such container` is tolerated and the gone wait confirms it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('tolerates no such container from rm', () => { ... });
/// ```
#[test]
fn tolerates_no_such_container_from_rm() {
    let mut rust_sandbox: Sandbox =
        make_sandbox("mvm-podman-destroy-no-such-", Vec::new(), &leave_as_it_is);
    let mut ts_sandbox: Sandbox = make_sandbox(
        "mvm-podman-destroy-no-such-ts-",
        Vec::new(),
        &leave_as_it_is,
    );
    ts_sandbox.home = rust_sandbox.home.clone();
    let script: &str = "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$MVM_FAKE_PODMAN_DIR/calls.jsonl\"\nif [ \"$1\" = \"rm\" ]; then\n  printf 'Error: no such container: mvm-dev\\n' >&2\n  exit 1\nfi\nprintf '[]\\n'\nexit 0\n";
    point_at_script(&mut rust_sandbox, "podman-no-such", script);
    point_at_script(&mut ts_sandbox, "podman-no-such", script);
    let output: Output = compare_runs(
        "no such container",
        &["destroy", "dev"],
        &rust_sandbox,
        &ts_sandbox,
        &[],
    );
    assert_eq!(output.status.code(), Some(0));
}

/// A container of somebody else under another name is left alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('leaves a foreign container alone', () => { ... });
/// ```
#[test]
fn leaves_a_foreign_container_alone() {
    let (rust_sandbox, _ts_sandbox, output) = check_both(
        "a foreign container",
        &["destroy", "other-01"],
        vec![stand_in_container("other-01", "running", false)],
        &leave_as_it_is,
    );
    assert_eq!(output.status.code(), Some(0));
    let state: Value = serde_json::from_str(state_text(rust_sandbox.state.as_path()).as_str())
        .expect("the stand-in state left must be JSON");
    let containers = state
        .get("containers")
        .and_then(Value::as_array)
        .expect("the state left must hold a containers array");
    assert_eq!(
        containers.len(),
        1,
        "the foreign container must still stand"
    );
}

/// A container named `mvm-<name>` without mvm's label is still removed,
/// as today's program does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('removes a container by name without reading its label', () => { ... });
/// ```
#[test]
fn removes_a_container_by_name_without_reading_its_label() {
    let (rust_sandbox, _ts_sandbox, output) = check_both(
        "a container without the mvm label",
        &["destroy", "dev"],
        vec![stand_in_container("mvm-dev", "running", false)],
        &leave_as_it_is,
    );
    assert_eq!(output.status.code(), Some(0));
    let state: Value = serde_json::from_str(state_text(rust_sandbox.state.as_path()).as_str())
        .expect("the stand-in state left must be JSON");
    let containers = state
        .get("containers")
        .and_then(Value::as_array)
        .expect("the state left must hold a containers array");
    assert!(
        containers.is_empty(),
        "today's program removes the container by name without reading a label"
    );
}

/// An invalid name is refused before Podman is asked,
/// in today's words and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses an invalid name before podman', () => { for (const name of ['Dev', 'a_b', 'a-']) checkBoth(...); });
/// ```
#[test]
fn refuses_an_invalid_name_before_podman() {
    for invalid in ["Dev", "a_b", "a-"] {
        let (rust_sandbox, _ts_sandbox, output) = check_both(
            "an invalid name",
            &["destroy", invalid],
            vec![stand_in_container("mvm-dev", "running", true)],
            &with_a_podman_dev_record,
        );
        assert_eq!(output.status.code(), Some(1));
        assert!(
            !rust_sandbox.state.join("calls.jsonl").exists(),
            "an invalid name must reach Podman at no step"
        );
        assert!(
            rust_sandbox.records.join("dev.json").exists(),
            "an invalid name must leave the record alone"
        );
    }
}

/// The identifier reading is refused before Podman is asked,
/// in today's sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses the id reading before podman', () => { ... });
/// ```
#[test]
fn refuses_the_identifier_reading_before_podman() {
    let (rust_sandbox, _ts_sandbox, output) = check_both(
        "the id reading",
        &["destroy", "--by", "id", "dev"],
        vec![stand_in_container("mvm-dev", "running", true)],
        &with_a_podman_dev_record,
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(
        !rust_sandbox.state.join("calls.jsonl").exists(),
        "the id reading must reach Podman at no step"
    );
    assert!(
        rust_sandbox.records.join("dev.json").exists(),
        "the id reading must leave the record alone"
    );
}

/// A failed `podman rm` keeps the container and its record and prints today's refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('keeps the container and record when rm fails', () => { ... });
/// ```
#[test]
fn keeps_the_container_and_record_when_rm_fails() {
    let mut rust_sandbox: Sandbox = make_sandbox(
        "mvm-podman-destroy-rm-fails-",
        vec![stand_in_container("mvm-dev", "running", true)],
        &with_a_podman_dev_record,
    );
    let mut ts_sandbox: Sandbox = make_sandbox(
        "mvm-podman-destroy-rm-fails-ts-",
        vec![stand_in_container("mvm-dev", "running", true)],
        &with_a_podman_dev_record,
    );
    ts_sandbox.home = rust_sandbox.home.clone();
    let script: &str = "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$MVM_FAKE_PODMAN_DIR/calls.jsonl\"\nif [ \"$1\" = \"rm\" ]; then\n  printf 'Error: the stand-in refused the removal\\n' >&2\n  exit 1\nfi\nprintf '[]\\n'\nexit 0\n";
    point_at_script(&mut rust_sandbox, "podman-rm-fails", script);
    point_at_script(&mut ts_sandbox, "podman-rm-fails", script);
    let output: Output = compare_runs(
        "a failing rm",
        &["destroy", "dev"],
        &rust_sandbox,
        &ts_sandbox,
        &[],
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(
        rust_sandbox.records.join("dev.json").exists(),
        "a failed removal must leave the record alone"
    );
}

/// A record of another provider is left alone after the container is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('keeps a record of another provider', () => { ... });
/// ```
#[test]
fn keeps_a_record_of_another_provider() {
    let (rust_sandbox, _ts_sandbox, output) = check_both(
        "a record of another provider",
        &["destroy", "dev"],
        vec![stand_in_container("mvm-dev", "running", true)],
        &|sandbox| {
            write_record(sandbox, "dev", "beam");
        },
    );
    assert_eq!(output.status.code(), Some(0));
    assert!(
        rust_sandbox.records.join("dev.json").exists(),
        "a record of another provider must stay"
    );
}

/// A record that cannot be read as JSON is left untouched after the container is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('keeps an unreadable record', () => { ... });
/// ```
#[test]
fn keeps_a_record_that_cannot_be_read() {
    let (rust_sandbox, _ts_sandbox, output) = check_both(
        "an unreadable record",
        &["destroy", "dev"],
        vec![stand_in_container("mvm-dev", "running", true)],
        &|sandbox| {
            fs::create_dir_all(sandbox.records.as_path())
                .expect("the record folder must be creatable");
            fs::write(sandbox.records.join("dev.json").as_path(), "{not json")
                .expect("the broken record must be writable");
        },
    );
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        fs::read_to_string(rust_sandbox.records.join("dev.json").as_path())
            .expect("the broken record must stay readable"),
        "{not json",
        "a record that cannot be read must be left byte for byte"
    );
}

/// A failed confirmation listing keeps the record and prints today's refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('keeps the record when the confirmation listing fails', () => { ... });
/// ```
#[test]
fn keeps_the_record_when_the_confirmation_listing_fails() {
    let mut rust_sandbox: Sandbox = make_sandbox(
        "mvm-podman-destroy-ps-fails-",
        vec![stand_in_container("mvm-dev", "running", true)],
        &with_a_podman_dev_record,
    );
    let mut ts_sandbox: Sandbox = make_sandbox(
        "mvm-podman-destroy-ps-fails-ts-",
        vec![stand_in_container("mvm-dev", "running", true)],
        &with_a_podman_dev_record,
    );
    ts_sandbox.home = rust_sandbox.home.clone();
    let script: &str = "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$MVM_FAKE_PODMAN_DIR/calls.jsonl\"\nif [ \"$1\" = \"rm\" ]; then\n  exit 0\nfi\nprintf 'Error: the stand-in refused the listing\\n' >&2\nexit 1\n";
    point_at_script(&mut rust_sandbox, "podman-ps-fails", script);
    point_at_script(&mut ts_sandbox, "podman-ps-fails", script);
    let output: Output = compare_runs(
        "a failing confirmation listing",
        &["destroy", "dev"],
        &rust_sandbox,
        &ts_sandbox,
        &[],
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(
        rust_sandbox.records.join("dev.json").exists(),
        "a failed confirmation must keep the record"
    );
}

/// A gone wait whose listing keeps naming the container ends at its bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('stops a gone wait at its bound', () => { ... set MVM_PODMAN_DESTROY_TIMEOUT_MS to 50 ... });
/// ```
#[test]
fn stops_a_gone_wait_that_keeps_listing_the_container() {
    let mut rust_sandbox: Sandbox = make_sandbox(
        "mvm-podman-destroy-wait-bound-",
        vec![stand_in_container("mvm-dev", "running", true)],
        &with_a_podman_dev_record,
    );
    let mut ts_sandbox: Sandbox = make_sandbox(
        "mvm-podman-destroy-wait-bound-ts-",
        vec![stand_in_container("mvm-dev", "running", true)],
        &with_a_podman_dev_record,
    );
    ts_sandbox.home = rust_sandbox.home.clone();
    let script: &str = "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$MVM_FAKE_PODMAN_DIR/calls.jsonl\"\nif [ \"$1\" = \"rm\" ]; then\n  exit 0\nfi\nprintf '[{\"Names\":[\"mvm-dev\"],\"State\":\"running\"}]\\n'\nexit 0\n";
    point_at_script(&mut rust_sandbox, "podman-still-listed", script);
    point_at_script(&mut ts_sandbox, "podman-still-listed", script);
    let extra_env: &[(&str, &str)] = &[("MVM_PODMAN_DESTROY_TIMEOUT_MS", "50")];
    let output: Output = compare_runs(
        "a listing that keeps naming the container",
        &["destroy", "dev"],
        &rust_sandbox,
        &ts_sandbox,
        extra_env,
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("did not confirm it gone")
            && stderr.contains("mvm --backend podman list")
            && stderr.contains("mvm --backend podman destroy dev"),
        "the timeout sentence must name the wait and the commands: {stderr:?}"
    );
    assert!(
        rust_sandbox.records.join("dev.json").exists(),
        "an unconfirmed destroy must keep the record"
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
    // What: two sandboxes with one container and its Podman record.
    // Why:  both programs must end the container and remove the record with stdout closed.
    let rust_sandbox: Sandbox = make_sandbox(
        "mvm-podman-destroy-closed-out-",
        vec![stand_in_container("mvm-dev", "running", true)],
        &with_a_podman_dev_record,
    );
    let mut ts_sandbox: Sandbox = make_sandbox(
        "mvm-podman-destroy-closed-out-ts-",
        vec![stand_in_container("mvm-dev", "running", true)],
        &with_a_podman_dev_record,
    );
    ts_sandbox.home = rust_sandbox.home.clone();
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    // What: the Rust program with its stdout piped.
    // Why:  dropping the pipe's read end makes every write fail with EPIPE.
    let mut rust_child =
        program_command(Path::new(BIN), &[], &["destroy", "dev"], &rust_sandbox, &[])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("the Rust program must start");
    drop(rust_child.stdout.take());
    let rust_status = rust_child.wait().expect("the Rust program must finish");
    // What: today's program with the same closed stdout.
    // Why:  both programs must end in the same state.
    let mut ts_child = program_command(
        node.as_path(),
        &[cli_text.as_str()],
        &["destroy", "dev"],
        &ts_sandbox,
        &[],
    )
    .stdout(Stdio::piped())
    .stderr(Stdio::null())
    .spawn()
    .expect("the TypeScript program must start");
    drop(ts_child.stdout.take());
    let ts_status = ts_child.wait().expect("the TypeScript program must finish");
    assert_eq!(rust_status.code(), Some(0));
    assert_eq!(ts_status.code(), Some(0));
    assert!(
        !rust_sandbox.records.join("dev.json").exists(),
        "the provider record must be gone after a closed output"
    );
    assert!(
        !ts_sandbox.records.join("dev.json").exists(),
        "today's program must also remove the record after a closed output"
    );
    assert_eq!(
        calls_log(rust_sandbox.state.as_path()),
        calls_log(ts_sandbox.state.as_path()),
        "both programs must call Podman the same way with closed stdout"
    );
    // What: the stop time both programs hand to Podman.
    // Why:  nothing in a machine answers the stop signal, and waiting for it cost ten seconds at every destroy.
    assert!(
        calls_log(rust_sandbox.state.as_path()).contains("\"--time\",\"0\""),
        "a destroy must not wait for a stop signal nothing answers"
    );
}

/// A missing Podman program prints today's two-line sentence and exits one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reports a missing podman program in todays words', () => { ... });
/// ```
#[test]
fn reports_a_missing_podman_program_in_todays_words() {
    let rust_sandbox: Sandbox = make_sandbox(
        "mvm-podman-destroy-missing-program-",
        vec![stand_in_container("mvm-dev", "running", true)],
        &with_a_podman_dev_record,
    );
    let mut ts_sandbox: Sandbox = make_sandbox(
        "mvm-podman-destroy-missing-program-ts-",
        vec![stand_in_container("mvm-dev", "running", true)],
        &with_a_podman_dev_record,
    );
    ts_sandbox.home = rust_sandbox.home.clone();
    let encoded: String = serde_json::to_string(&["/no/such/dir/podman"])
        .expect("the missing command must encode as JSON");
    let extra_env: &[(&str, &str)] = &[("MVM_PODMAN_COMMAND", encoded.as_str())];
    let output: Output = compare_runs(
        "a missing Podman program",
        &["destroy", "dev"],
        &rust_sandbox,
        &ts_sandbox,
        extra_env,
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(
        rust_sandbox.records.join("dev.json").exists(),
        "a missing program must leave the record alone"
    );
}

/// `--all` is handed over before Podman is asked to remove anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands --all over before podman', () => { expectHandover('--all', ['destroy', '--all'], sandbox); });
/// ```
#[test]
fn hands_over_all_before_podman() {
    let sandbox: Sandbox = make_sandbox(
        "mvm-podman-destroy-all-handover-",
        vec![stand_in_container("mvm-dev", "running", true)],
        &with_a_podman_dev_record,
    );
    expect_handover("--all", &["destroy", "--all"], &sandbox, &[]);
}

/// A malformed Podman command variable is handed over before Podman is asked to remove anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands a malformed command variable over before podman', () => { expectHandover(..., [('MVM_PODMAN_COMMAND', 'not json')]); });
/// ```
#[test]
fn hands_over_a_malformed_podman_command_before_podman() {
    let sandbox: Sandbox = make_sandbox(
        "mvm-podman-destroy-bad-command-",
        vec![stand_in_container("mvm-dev", "running", true)],
        &with_a_podman_dev_record,
    );
    expect_handover(
        "a malformed command variable",
        &["destroy", "dev"],
        &sandbox,
        &[("MVM_PODMAN_COMMAND", "not json")],
    );
}

/// `--verbose` and `--host` are handed over before Podman,
/// and so is another logger destination.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands verbose, host and another logger over before podman', () => { ... });
/// ```
#[test]
fn hands_over_unusual_logging_and_host_before_podman() {
    let sandbox: Sandbox = make_sandbox(
        "mvm-podman-destroy-handover-",
        vec![stand_in_container("mvm-dev", "running", true)],
        &with_a_podman_dev_record,
    );
    expect_handover("--verbose", &["destroy", "--verbose", "dev"], &sandbox, &[]);
    expect_handover(
        "--host",
        &["--host", "some-host", "destroy", "dev"],
        &sandbox,
        &[],
    );
    expect_handover(
        "another logger destination",
        &["destroy", "dev"],
        &sandbox,
        &[("MONOCHROMATIC_LOG_CONSOLE", "stderr")],
    );
}
