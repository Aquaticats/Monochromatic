//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend windows-sandbox destroy <name>`,
//!     over the TypeScript tests' SSH stand-in and made-up host state,
//!     comparing both programs' streams,
//!     exit status,
//!     calls in order and the files left.
//! Why:
//!     The Rust program ends a named Windows Sandbox machine without starting Node,
//!     keeps today's words and status,
//!     and hands another form or a note of another computer over before it changes anything.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // windows-sandbox-destroy.test.ts: write one stand-in host world, run both programs, compare every result.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the trap script, the stand-in and `/bin/sh` are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;
/// Import the real home folder helper for a short runtime folder.
use monochromatic_empty_home::real_home_path;

/// Import the JSON value type that writes the stand-in's world.
use serde_json::Value;
/// Import the filesystem calls that build the sandbox and read its results.
use std::fs;
/// Import `PermissionsExt` to make the trap `node` executable.
use std::os::unix::fs::PermissionsExt as _;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder that starts each program.
use std::process::{
    Command,
    Output,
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

/// The made-up SSH alias every sandbox uses.
const HOST_ALIAS: &str = "made-up-host";

/// The backend word a Windows Sandbox note carries,
/// copied from `backend: 'windows-sandbox'` in `package/mvm/cli/src/backend/windows-sandbox/index.ts:39`.
const NOTE_BACKEND: &str = "windows-sandbox";

/// A backend word another machine on the same Windows host carries,
/// copied from `HOST_BACKEND_KINDS` in `package/mvm/cli/src/backend/host-backend-kind.ts:12`.
const OTHER_BACKEND: &str = "hyper-v";

/// The kept connection folder name inside `XDG_RUNTIME_DIR`,
/// copied from `HOST_SOCKET_FOLDER_NAME` in `package/mvm/cli/src/backend/hosts/socket.ts:38`.
const SOCKET_FOLDER_NAME: &str = "mvm-host-ssh";

/// Purpose the stand-in logs for a notes read,
/// copied from `hostCallPurpose` in `package/mvm/cli/src/backend/hosts/fixture.ssh-stand-in.ts:7038`.
const PURPOSE_READ_NOTES: &str = "read host notes";

/// Purpose the stand-in logs for a call that carries no PowerShell script,
/// copied from `hostCallPurpose` in `package/mvm/cli/src/backend/hosts/fixture.ssh-stand-in.ts:7010`.
const PURPOSE_OTHER: &str = "other";

/// One case's disposable host world,
/// its home and the trap `node` and stand-in command.
struct Sandbox {
    /// The root kept alive while the case runs.
    _root: TempDir,
    /// The home folder both programs read.
    home: PathBuf,
    /// The only folder on both programs' `PATH`,
    /// holding the trap `node`.
    bin: PathBuf,
    /// The stand-in's state folder holding `calls.jsonl` and the alias world.
    state: PathBuf,
    /// The provider-record folder both programs read.
    records: PathBuf,
    /// The hosts file naming the made-up host.
    hosts: PathBuf,
    /// The made-up host's root folder on this disk.
    host_root: PathBuf,
    /// The runtime folder the sockets stand in.
    runtime: PathBuf,
    /// The runtime folder kept alive while the case runs.
    _runtime: TempDir,
    /// The file the trap `node` writes when anything starts it.
    node_marker: PathBuf,
    /// The file the trap `node` writes its arguments to.
    node_args: PathBuf,
    /// The `MVM_HOST_SSH_COMMAND` JSON array naming the stand-in command.
    ssh_command: String,
}

/// Find Node on this test process's `PATH`.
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

/// Read this computer's mark as today's `computerMark` reads it.
fn computer_mark_of_this_computer() -> String {
    if let Ok(text) = fs::read_to_string("/etc/machine-id") {
        let trimmed: &str = text.trim();
        if !trimmed.is_empty() {
            return trimmed.to_owned();
        }
    }
    let text: String =
        fs::read_to_string("/proc/sys/kernel/hostname").expect("the host name must be readable");
    return text.trim().to_owned();
}

/// Build one sandbox with a trap `node` and a runtime folder of its own.
fn make_sandbox(
    prefix: &str,
    node: &Path,
) -> Sandbox {
    let root: TempDir = Builder::new()
        .prefix(prefix)
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the sandbox must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let bin: PathBuf = root.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("the bin folder must be creatable");
    let state: PathBuf = root.path().join("ssh-state");
    fs::create_dir_all(state.as_path()).expect("the state folder must be creatable");
    let records: PathBuf = root.path().join("provider-records");
    let hosts: PathBuf = root.path().join("hosts.jsonc");
    let host_root: PathBuf = root.path().join("host-root");
    fs::create_dir_all(host_root.as_path()).expect("the host root must be creatable");
    let runtime_root: PathBuf = real_home_path("temp/agent");
    fs::create_dir_all(runtime_root.as_path()).expect("the runtime root must be creatable");
    let runtime_dir: TempDir = Builder::new()
        .prefix("wsd-")
        .tempdir_in(runtime_root.as_path())
        .expect("the runtime folder must be creatable");
    let runtime: PathBuf = runtime_dir.path().to_path_buf();
    let node_marker: PathBuf = root.path().join("node-started");
    let node_args: PathBuf = root.path().join("node-args");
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
    let stand_in: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/src/backend/hosts/fixture.ssh-stand-in.ts");
    let words: Vec<String> = vec![
        node.to_str()
            .expect("the Node path must be UTF-8")
            .to_owned(),
        stand_in
            .to_str()
            .expect("the stand-in path must be UTF-8")
            .to_owned(),
    ];
    let encoded: String =
        serde_json::to_string(&words).expect("the stand-in command must encode as JSON");
    return Sandbox {
        _root: root,
        home,
        bin,
        state,
        records,
        hosts,
        host_root,
        runtime,
        _runtime: runtime_dir,
        node_marker,
        node_args,
        ssh_command: encoded,
    };
}

/// Restore the notes folder's mode and remove what the previous case wrote.
fn clear_world(sandbox: &Sandbox) {
    let notes: PathBuf = sandbox.host_root.join("notes");
    if notes.exists() {
        fs::set_permissions(notes.as_path(), fs::Permissions::from_mode(0o700))
            .expect("the notes folder mode must be restorable");
    }
    let _ = fs::remove_dir_all(sandbox.host_root.as_path());
    let _ = fs::remove_dir_all(sandbox.state.as_path());
    let _ = fs::remove_dir_all(sandbox.home.as_path());
    let _ = fs::remove_dir_all(sandbox.records.as_path());
    let _ = fs::remove_dir_all(sandbox.runtime.join(SOCKET_FOLDER_NAME).as_path());
    fs::create_dir_all(sandbox.host_root.as_path()).expect("the host root must be creatable");
    fs::create_dir_all(sandbox.state.as_path()).expect("the state folder must be creatable");
    fs::create_dir_all(sandbox.home.as_path()).expect("the home folder must be creatable");
    fs::create_dir_all(sandbox.records.as_path()).expect("the records folder must be creatable");
    let _ = fs::remove_file(sandbox.node_marker.as_path());
    let _ = fs::remove_file(sandbox.node_args.as_path());
    fs::write(
        sandbox.hosts.as_path(),
        format!(
            "{{\n  \"hosts\": {{\"{HOST_ALIAS}\": {{\"backends\": [\"windows-sandbox\"]}}}}\n}}\n"
        ),
    )
    .expect("the hosts file must be writable");
}

/// Write hosts file naming several aliases offering this backend.
fn write_two_hosts(sandbox: &Sandbox) {
    let text: String = "{\n  \"hosts\": {\n    \"alpha-host\": {\"backends\": [\"windows-sandbox\"]},\n    \"beta-host\": {\"backends\": [\"windows-sandbox\"]}\n  }\n}\n".to_owned();
    fs::write(sandbox.hosts.as_path(), text).expect("the hosts file must be writable");
}

/// Write one note file into a sandbox's host root.
fn write_note(
    sandbox: &Sandbox,
    backend: &str,
    attempt: &str,
    name: &str,
    computer: &str,
    state: &str,
    machine_id: Option<&str>,
) -> String {
    let folder: String = format!("{}/{}", sandbox.host_root.display(), attempt);
    let notes_folder: PathBuf = sandbox.host_root.join("notes");
    fs::create_dir_all(notes_folder.as_path()).expect("the notes folder must be creatable");
    let mut object = serde_json::Map::new();
    object.insert("attempt".to_owned(), Value::from(attempt));
    object.insert("backend".to_owned(), Value::from(backend));
    object.insert("computer".to_owned(), Value::from(computer));
    object.insert("createdAt".to_owned(), Value::from("2027-01-01T00:00:00Z"));
    object.insert("folder".to_owned(), Value::from(folder.as_str()));
    object.insert("name".to_owned(), Value::from(name));
    object.insert("pid".to_owned(), Value::from(1));
    object.insert("state".to_owned(), Value::from(state));
    if let Some(id) = machine_id {
        object.insert("machineId".to_owned(), Value::from(id));
    }
    let path: PathBuf = notes_folder.join(format!("{attempt}.json"));
    fs::write(path.as_path(), format!("{}\n", Value::Object(object)))
        .expect("the note file must be writable");
    return folder;
}

/// Write the open sandbox identifiers the stand-in host answers with.
fn write_open_sandboxes(
    sandbox: &Sandbox,
    ids: &[&str],
) {
    let alias_folder: PathBuf = sandbox.state.join(HOST_ALIAS);
    fs::create_dir_all(alias_folder.as_path()).expect("the alias folder must be creatable");
    let value = Value::Array(
        ids.iter()
            .map(|id| return Value::from(*id))
            .collect::<Vec<Value>>(),
    );
    fs::write(
        alias_folder.join("sandboxes.json").as_path(),
        value.to_string(),
    )
    .expect("the sandbox list must be writable");
}

/// Write one true flag into the stand-in's world file for the made-up host.
fn write_world_flag(
    sandbox: &Sandbox,
    flag: &str,
) {
    let path: PathBuf = sandbox.state.join(format!("{HOST_ALIAS}.json"));
    let mut object: serde_json::Map<String, Value> = match fs::read_to_string(path.as_path()) {
        Ok(text) => serde_json::from_str(text.as_str())
            .expect("the world file this test wrote must be JSON"),
        Err(_) => serde_json::Map::new(),
    };
    object.insert(flag.to_owned(), Value::from(true));
    fs::write(path.as_path(), Value::Object(object).to_string())
        .expect("the world file must be writable");
}

/// Write the maker identity file a create wrote into the attempt folder.
fn write_maker_file(folder: &str) {
    let mut object = serde_json::Map::new();
    object.insert("pid".to_owned(), Value::from(4242));
    object.insert(
        "startTime".to_owned(),
        Value::from("2027-01-01T00:00:00.0000000Z"),
    );
    fs::write(
        Path::new(folder).join("maker.json").as_path(),
        Value::Object(object).to_string(),
    )
    .expect("the maker file must be writable");
}

/// Write one task identity file into an attempt folder.
fn write_task_identity(
    folder: &str,
    name: &str,
) {
    let mut object = serde_json::Map::new();
    object.insert("pid".to_owned(), Value::from(4242));
    object.insert(
        "startTime".to_owned(),
        Value::from("2027-01-01T00:00:00.0000000Z"),
    );
    fs::write(
        Path::new(folder).join(name).as_path(),
        Value::Object(object).to_string(),
    )
    .expect("the task identity file must be writable");
}

/// Write one ready Windows Sandbox machine's note and attempt folder.
fn setup_machine(
    sandbox: &Sandbox,
    name: &str,
    attempt: &str,
    id: &str,
    state: &str,
) -> String {
    let mark: String = computer_mark_of_this_computer();
    let machine_id: Option<&str> = if state == "ready" {
        Some(id)
    } else {
        Option::None
    };
    let folder: String = write_note(
        sandbox,
        NOTE_BACKEND,
        attempt,
        name,
        mark.as_str(),
        state,
        machine_id,
    );
    fs::create_dir_all(Path::new(folder.as_str())).expect("the attempt folder must be creatable");
    fs::write(Path::new(folder.as_str()).join("marker.txt"), "kept")
        .expect("the attempt marker must be writable");
    write_maker_file(folder.as_str());
    if state == "ready" {
        write_task_identity(folder.as_str(), "task-called.json");
    }
    return folder;
}

/// Build the command that runs one of the two programs over one sandbox.
fn program_command(
    program: &Path,
    words: &[&str],
    args: &[&str],
    sandbox: &Sandbox,
    extra_env: &[(&str, &str)],
) -> Command {
    let mut command = Command::new(program);
    command.args(words);
    command.args(["--backend", "windows-sandbox"]);
    command.args(args);
    command.env_clear();
    command.env("HOME", sandbox.home.as_os_str());
    command.env("PATH", sandbox.bin.as_os_str());
    command.env("XDG_RUNTIME_DIR", sandbox.runtime.as_os_str());
    command.env("MVM_FAKE_HOST_ALIAS", HOST_ALIAS);
    command.env("MVM_FAKE_SSH_DIR", sandbox.state.as_os_str());
    command.env("MVM_HOST_ROOT_FOLDER", sandbox.host_root.as_os_str());
    command.env("MVM_HOSTS_FILE", sandbox.hosts.as_os_str());
    command.env("MVM_HOST_SSH_COMMAND", sandbox.ssh_command.as_str());
    command.env("MVM_HOST_COMMAND_TIMEOUT_MS", "30000");
    command.env("MVM_HOST_CONNECTION_IDLE_SECONDS", "30");
    command.env("MVM_HOST_CONNECTION_PROBE_MS", "500");
    command.env("MVM_PROVIDER_RECORDS_DIR", sandbox.records.as_os_str());
    command.env("MONOCHROMATIC_WARN", "false");
    for (name, value) in extra_env {
        command.env(name, value);
    }
    return file_sink_off::with_file_sink_off(command);
}

/// Remove logger notices a loaded host can add to a program's standard error.
fn without_logger_notices(text: &str) -> String {
    let mut out = String::new();
    for line in text.split_inclusive('\n') {
        if line.starts_with("logger notice:") {
            continue;
        }
        out.push_str(line);
    }
    return out;
}

/// Read the stand-in's calls as stable text lines without their clock readings.
fn calls_of(sandbox: &Sandbox) -> Vec<String> {
    let text: String =
        fs::read_to_string(sandbox.state.join("calls.jsonl").as_path()).unwrap_or_default();
    let mut calls: Vec<String> = Vec::new();
    for line in text.lines() {
        if line.is_empty() {
            continue;
        }
        let Ok(value) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let alias: &str = value.get("alias").and_then(Value::as_str).unwrap_or("");
        let kind: &str = value.get("kind").and_then(Value::as_str).unwrap_or("");
        let purpose: &str = value.get("purpose").and_then(Value::as_str).unwrap_or("");
        let opens: bool = value.get("opensConnection") == Some(&Value::from(true));
        calls.push(format!("{alias}|{kind}|{purpose}|{opens}"));
    }
    return calls;
}

/// Read every path and file under one folder,
/// sorted.
fn walk_entries(
    root: &Path,
    current: &Path,
    entries: &mut Vec<(String, bool, Vec<u8>)>,
) {
    let mut names: Vec<PathBuf> = match fs::read_dir(current) {
        Ok(found) => found.flatten().map(|entry| return entry.path()).collect(),
        Err(_) => return,
    };
    names.sort();
    for path in names {
        let relative: String = path
            .strip_prefix(root)
            .expect("a walked path stands under the root")
            .to_string_lossy()
            .into_owned();
        let metadata =
            fs::symlink_metadata(path.as_path()).expect("a walked entry must be readable");
        if metadata.is_dir() {
            entries.push((relative, true, Vec::new()));
            walk_entries(root, path.as_path(), entries);
        } else {
            let bytes: Vec<u8> = fs::read(path.as_path()).expect("a walked file must be readable");
            entries.push((relative, false, bytes));
        }
    }
}

/// Snapshot one folder's entries in sorted order.
fn folder_snapshot(folder: &Path) -> Vec<(String, bool, Vec<u8>)> {
    let mut entries: Vec<(String, bool, Vec<u8>)> = Vec::new();
    walk_entries(folder, folder, &mut entries);
    return entries;
}

/// Snapshot the stand-in state folder without the call log.
fn state_snapshot(sandbox: &Sandbox) -> Vec<(String, bool, Vec<u8>)> {
    let mut entries: Vec<(String, bool, Vec<u8>)> = Vec::new();
    walk_entries(
        sandbox.state.as_path(),
        sandbox.state.as_path(),
        &mut entries,
    );
    entries.retain(|(path, _, _)| return path != "calls.jsonl");
    return entries;
}

/// One program's complete result and world after its destroy ran.
struct Snapshot {
    /// Exit status the program reported.
    status: Option<i32>,
    /// Standard output.
    stdout: String,
    /// Standard error without logger notices.
    stderr: String,
    /// The stand-in's calls in order without their clock readings.
    calls: Vec<String>,
    /// Every path and file left under the host root.
    host_root: Vec<(String, bool, Vec<u8>)>,
    /// Every path and file left under the stand-in state folder without `calls.jsonl`.
    state: Vec<(String, bool, Vec<u8>)>,
}

/// Prepare one world,
/// run one program,
/// and snapshot its answer and world.
fn run_one(
    program: &Path,
    words: &[&str],
    args: &[&str],
    sandbox: &Sandbox,
    setup: &dyn Fn(&Sandbox),
    extra_env: &[(&str, &str)],
) -> Snapshot {
    clear_world(sandbox);
    setup(sandbox);
    let output: Output = program_command(program, words, args, sandbox, extra_env)
        .output()
        .expect("the program must start");
    return Snapshot {
        status: output.status.code(),
        stdout: String::from_utf8_lossy(output.stdout.as_slice()).into_owned(),
        stderr: without_logger_notices(String::from_utf8_lossy(output.stderr.as_slice()).as_ref()),
        calls: calls_of(sandbox),
        host_root: folder_snapshot(sandbox.host_root.as_path()),
        state: state_snapshot(sandbox),
    };
}

/// Compare both programs over the same prepared world and answer the Rust world.
fn check_both(
    name: &str,
    args: &[&str],
    setup: &dyn Fn(&Sandbox),
    extra_env: &[(&str, &str)],
) -> (Snapshot, Sandbox) {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox("mvm-windows-sandbox-destroy-", node.as_path());
    let rust_snapshot: Snapshot = run_one(Path::new(BIN), &[], args, &sandbox, setup, extra_env);
    assert!(
        !sandbox.node_marker.exists(),
        "the Rust program must answer {name} without starting Node; trap args: {}",
        fs::read_to_string(sandbox.node_args.as_path()).unwrap_or_default()
    );
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let ts_snapshot: Snapshot = run_one(
        node.as_path(),
        &[cli_text.as_str()],
        args,
        &sandbox,
        setup,
        extra_env,
    );
    assert_eq!(
        (
            rust_snapshot.status,
            rust_snapshot.stdout.as_str(),
            rust_snapshot.stderr.as_str()
        ),
        (
            ts_snapshot.status,
            ts_snapshot.stdout.as_str(),
            ts_snapshot.stderr.as_str()
        ),
        "the two programs must answer {name} alike; rust stdout={:?} stderr={:?} ts stdout={:?} stderr={:?}",
        rust_snapshot.stdout,
        rust_snapshot.stderr,
        ts_snapshot.stdout,
        ts_snapshot.stderr,
    );
    assert_eq!(
        rust_snapshot.calls, ts_snapshot.calls,
        "both programs must make the same calls in the same order for {name}"
    );
    assert_eq!(
        rust_snapshot.host_root, ts_snapshot.host_root,
        "both programs must leave the same host files for {name}"
    );
    assert_eq!(
        rust_snapshot.state, ts_snapshot.state,
        "both programs must leave the same stand-in state for {name}"
    );
    return (rust_snapshot, sandbox);
}

/// Run the Rust program with the trap `node` on `PATH` and require a hand-over.
fn expect_handover(
    name: &str,
    args: &[&str],
    setup: &dyn Fn(&Sandbox),
    extra_env: &[(&str, &str)],
) -> Sandbox {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox("mvm-windows-sandbox-destroy-handover-", node.as_path());
    clear_world(&sandbox);
    setup(&sandbox);
    let output: Output = program_command(Path::new(BIN), &[], args, &sandbox, extra_env)
        .output()
        .expect("the Rust program must start");
    assert_eq!(
        output.status.code(),
        Some(TRAP_NODE_STATUS),
        "the Rust program must hand over for {name}; stderr={:?}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    assert!(
        sandbox.node_marker.exists(),
        "the Rust program must start Node for {name}"
    );
    return sandbox;
}

/// The note file of one attempt stands in the snapshot's host files.
fn snapshot_has_path(
    entries: &[(String, bool, Vec<u8>)],
    path: &str,
) -> bool {
    return entries.iter().any(|(found, _, _)| return found == path);
}

/// Every byte left in the stand-in state as one text for substring checks.
fn state_text(snapshot: &Snapshot) -> String {
    return snapshot
        .state
        .iter()
        .map(|(_, _, bytes)| return String::from_utf8_lossy(bytes.as_slice()).into_owned())
        .collect::<Vec<String>>()
        .join("\n");
}

/// Ending the named machine runs every cleanup step in today's order and leaves nothing behind.
#[test]
fn ends_the_named_machine_with_todays_calls_in_order() {
    let setup = |sandbox: &Sandbox| {
        setup_machine(sandbox, "sb-01", "attempt-1", "sb-1", "ready");
        write_open_sandboxes(sandbox, &["sb-1"]);
    };
    let (snapshot, _sandbox) = check_both("one named machine", &["destroy", "sb-01"], &setup, &[]);
    assert_eq!(snapshot.status, Some(0));
    assert_eq!(snapshot.stdout, "");
    assert_eq!(snapshot.stderr, "");
    assert!(
        snapshot.calls.len() >= 8,
        "the cleanup makes its host calls: {:?}",
        snapshot.calls
    );
    assert!(
        snapshot.calls[0].ends_with("|true"),
        "the first call opens the kept connection: {:?}",
        snapshot.calls[0]
    );
    assert!(
        snapshot.calls[1].contains(PURPOSE_READ_NOTES),
        "the notes are read first: {:?}",
        snapshot.calls
    );
    let purposes: Vec<&str> = snapshot
        .calls
        .iter()
        .map(|call| return call.as_str())
        .collect();
    let index_of = |purpose: &str| -> usize {
        return purposes
            .iter()
            .position(|call| return call.contains(purpose))
            .unwrap_or_else(|| panic!("no call with {purpose}: {:?}", snapshot.calls));
    };
    let list_calls: Vec<usize> = purposes
        .iter()
        .enumerate()
        .filter(|(_, call)| return call.contains("sandbox task list"))
        .map(|(index, _)| return index)
        .collect();
    assert!(
        list_calls.len() >= 2,
        "the open sandboxes are listed before and after the stop: {:?}",
        snapshot.calls
    );
    let maker: usize = index_of("end maker task");
    let list_tasks: usize = index_of("list sandbox tasks");
    let stop_attempt_task: usize = index_of("stop sandbox task");
    let first_list: usize = list_calls[0];
    let stop_sandbox: usize = index_of("sandbox task stop");
    let second_list: usize = list_calls[1];
    let remove_folder: usize = index_of("remove attempt folder");
    let remove_note: usize = index_of("remove attempt-1.json");
    assert!(maker < list_tasks, "calls={:?}", snapshot.calls);
    assert!(list_tasks < stop_attempt_task, "calls={:?}", snapshot.calls);
    assert!(stop_attempt_task < first_list, "calls={:?}", snapshot.calls);
    assert!(first_list < stop_sandbox, "calls={:?}", snapshot.calls);
    assert!(
        stop_sandbox < second_list,
        "the sandboxes are listed again after the stop: {:?}",
        snapshot.calls
    );
    assert!(second_list < remove_folder, "calls={:?}", snapshot.calls);
    assert!(
        remove_folder < remove_note,
        "the note goes after the folder: {:?}",
        snapshot.calls
    );
    assert!(
        !snapshot_has_path(&snapshot.host_root, "notes/attempt-1.json"),
        "the note must be gone"
    );
    assert!(
        !snapshot_has_path(&snapshot.host_root, "attempt-1"),
        "the attempt folder must be gone"
    );
    let state: String = state_text(&snapshot);
    assert!(
        !state.contains("\"sb-1\""),
        "the machine must be gone from the host state: {state}"
    );
}

/// A machine whose name begins the same way stays when its neighbour is destroyed.
#[test]
fn ends_only_the_machine_of_the_whole_name() {
    let setup = |sandbox: &Sandbox| {
        setup_machine(sandbox, "sb-01", "attempt-1", "sb-1", "ready");
        setup_machine(sandbox, "sb-010", "attempt-2", "sb-2", "ready");
        write_open_sandboxes(sandbox, &["sb-1", "sb-2"]);
    };
    let (snapshot, _sandbox) =
        check_both("name beginning alike", &["destroy", "sb-01"], &setup, &[]);
    assert_eq!(snapshot.status, Some(0));
    let state: String = state_text(&snapshot);
    assert!(
        !state.contains("\"sb-1\""),
        "the named machine must be gone: {state}"
    );
    assert!(
        state.contains("\"sb-2\""),
        "the machine whose name begins the same way must stay: {state}"
    );
    assert!(
        snapshot_has_path(&snapshot.host_root, "notes/attempt-2.json"),
        "the neighbour's note must stay"
    );
    assert!(
        snapshot_has_path(&snapshot.host_root, "attempt-2"),
        "the neighbour's folder must stay"
    );
}

/// A machine that is gone already has its folder and note cleared like today's program.
#[test]
fn ends_a_machine_that_is_gone_already() {
    let setup = |sandbox: &Sandbox| {
        let mark: String = computer_mark_of_this_computer();
        let folder: String = write_note(
            sandbox,
            NOTE_BACKEND,
            "attempt-1",
            "sb-01",
            mark.as_str(),
            "ready",
            Some("sb-1"),
        );
        fs::create_dir_all(Path::new(folder.as_str()))
            .expect("the attempt folder must be creatable");
        write_maker_file(folder.as_str());
        write_open_sandboxes(sandbox, &[]);
    };
    let (snapshot, _sandbox) = check_both("gone machine", &["destroy", "sb-01"], &setup, &[]);
    assert_eq!(snapshot.status, Some(0));
    assert!(
        !snapshot_has_path(&snapshot.host_root, "notes/attempt-1.json"),
        "the note must be gone"
    );
    assert!(
        !snapshot_has_path(&snapshot.host_root, "attempt-1"),
        "the folder must be gone"
    );
    assert!(
        snapshot
            .calls
            .iter()
            .all(|call| return !call.contains("sandbox task stop")),
        "no sandbox is stopped when none is open: {:?}",
        snapshot.calls
    );
}

/// A note still being created and naming no sandbox identity ends its folder without listing sandboxes.
#[test]
fn ends_a_making_note_without_identity_without_listing_sandboxes() {
    let setup = |sandbox: &Sandbox| {
        setup_machine(sandbox, "sb-01", "attempt-1", "unused", "making");
        write_open_sandboxes(sandbox, &[]);
    };
    let (snapshot, _sandbox) = check_both("making note", &["destroy", "sb-01"], &setup, &[]);
    assert_eq!(snapshot.status, Some(0));
    assert!(
        !snapshot_has_path(&snapshot.host_root, "notes/attempt-1.json"),
        "the note must be gone"
    );
    assert!(
        !snapshot_has_path(&snapshot.host_root, "attempt-1"),
        "the folder must be gone"
    );
    assert!(
        snapshot
            .calls
            .iter()
            .all(|call| return !call.contains("sandbox task list")),
        "no open-sandbox list runs when no identity is named: {:?}",
        snapshot.calls
    );
}

/// A destroy whose folder stays reports today's failure,
/// exits one and keeps the note.
#[test]
fn keeps_the_note_when_the_folder_stays() {
    let setup = |sandbox: &Sandbox| {
        let folder: String = setup_machine(sandbox, "sb-01", "attempt-1", "sb-1", "ready");
        fs::remove_file(Path::new(folder.as_str()).join("task-called.json"))
            .expect("the task identity file must be removable");
        fs::write(Path::new(folder.as_str()).join("task-alive"), "kept")
            .expect("the task-alive marker must be writable");
        write_open_sandboxes(sandbox, &[]);
    };
    let (snapshot, _sandbox) = check_both("folder stays", &["destroy", "sb-01"], &setup, &[]);
    assert_eq!(snapshot.status, Some(1));
    assert!(
        snapshot
            .stderr
            .starts_with("mvm: ending Windows Sandbox sb-01 on host made-up-host left something: the attempt folder "),
        "stderr={:?}",
        snapshot.stderr
    );
    assert!(
        snapshot
            .stderr
            .ends_with("could not be removed; the note stays\n"),
        "stderr={:?}",
        snapshot.stderr
    );
    assert!(
        snapshot_has_path(&snapshot.host_root, "notes/attempt-1.json"),
        "the note must stay"
    );
    assert!(
        snapshot_has_path(&snapshot.host_root, "attempt-1"),
        "the folder must stay"
    );
    assert!(
        snapshot
            .calls
            .iter()
            .all(|call| return !call.contains("remove attempt-1.json")),
        "the note is not removed: {:?}",
        snapshot.calls
    );
}

/// A maker task that cannot be ended keeps the note and reports today's failure.
#[test]
fn keeps_the_note_when_the_maker_task_cannot_be_ended() {
    let setup = |sandbox: &Sandbox| {
        setup_machine(sandbox, "sb-01", "attempt-1", "sb-1", "ready");
        write_open_sandboxes(sandbox, &["sb-1"]);
        write_world_flag(sandbox, "makerEndFails");
    };
    let (snapshot, _sandbox) = check_both("maker task stays", &["destroy", "sb-01"], &setup, &[]);
    assert_eq!(snapshot.status, Some(1));
    assert_eq!(
        snapshot.stderr,
        "mvm: ending Windows Sandbox sb-01 on host made-up-host left something: the maker task of sb-01 on host made-up-host is still running or could not be ended; the note stays\n"
    );
    assert!(
        snapshot_has_path(&snapshot.host_root, "notes/attempt-1.json"),
        "the note must stay"
    );
    assert!(
        snapshot_has_path(&snapshot.host_root, "attempt-1"),
        "the folder must stay"
    );
    let state: String = state_text(&snapshot);
    assert!(
        state.contains("\"sb-1\""),
        "the sandbox must still stand: {state}"
    );
    assert!(
        snapshot
            .calls
            .iter()
            .all(|call| return !call.contains("sandbox task stop")),
        "no sandbox is stopped when the maker task stays: {:?}",
        snapshot.calls
    );
}

/// A sandbox still open after its stop keeps the note and reports today's failure.
#[test]
fn keeps_the_note_when_the_sandbox_is_still_open_after_its_stop() {
    let setup = |sandbox: &Sandbox| {
        setup_machine(sandbox, "sb-01", "attempt-1", "sb-1", "ready");
        write_open_sandboxes(sandbox, &["sb-1"]);
        write_world_flag(sandbox, "sandboxStaysAfterStop");
    };
    let (snapshot, _sandbox) = check_both("sandbox stays", &["destroy", "sb-01"], &setup, &[]);
    assert_eq!(snapshot.status, Some(1));
    assert_eq!(
        snapshot.stderr,
        "mvm: ending Windows Sandbox sb-01 on host made-up-host left something: Windows Sandbox sb-1 of sb-01 on host made-up-host is still open; the note stays\n"
    );
    assert!(
        snapshot_has_path(&snapshot.host_root, "notes/attempt-1.json"),
        "the note must stay"
    );
    assert!(
        snapshot_has_path(&snapshot.host_root, "attempt-1"),
        "the folder must stay"
    );
    let state: String = state_text(&snapshot);
    assert!(
        state.contains("\"sb-1\""),
        "the sandbox must still stand: {state}"
    );
}

/// A call naming no recorded machine is refused in today's words and changes nothing.
#[test]
fn refuses_a_name_with_no_note() {
    let setup = |sandbox: &Sandbox| {
        setup_machine(sandbox, "sb-01", "attempt-1", "sb-1", "ready");
        write_open_sandboxes(sandbox, &["sb-1"]);
    };
    let (snapshot, _sandbox) = check_both("no such note", &["destroy", "sb-none"], &setup, &[]);
    assert_eq!(snapshot.status, Some(1));
    assert_eq!(
        snapshot.stderr,
        "mvm: no Windows Sandbox named sb-none stands on host made-up-host\n"
    );
    assert!(
        snapshot
            .calls
            .iter()
            .all(|call| return !call.contains("end maker task")),
        "no destroy command goes out: {:?}",
        snapshot.calls
    );
    assert!(
        snapshot_has_path(&snapshot.host_root, "notes/attempt-1.json"),
        "the standing note must stay"
    );
    let state: String = state_text(&snapshot);
    assert!(
        state.contains("\"sb-1\""),
        "the standing machine must stay: {state}"
    );
}

/// A note of another backend is not matched by the Windows Sandbox destroy.
#[test]
fn does_not_match_a_note_of_another_backend() {
    let setup = |sandbox: &Sandbox| {
        let mark: String = computer_mark_of_this_computer();
        let folder: String = write_note(
            sandbox,
            OTHER_BACKEND,
            "attempt-1",
            "sb-01",
            mark.as_str(),
            "ready",
            Some("sb-1"),
        );
        fs::create_dir_all(Path::new(folder.as_str()))
            .expect("the attempt folder must be creatable");
        write_open_sandboxes(sandbox, &["sb-1"]);
    };
    let (snapshot, _sandbox) = check_both("other backend", &["destroy", "sb-01"], &setup, &[]);
    assert_eq!(snapshot.status, Some(1));
    assert_eq!(
        snapshot.stderr,
        "mvm: no Windows Sandbox named sb-01 stands on host made-up-host\n"
    );
    assert!(
        snapshot_has_path(&snapshot.host_root, "notes/attempt-1.json"),
        "the other backend's note must stay"
    );
}

/// Several hosts offering the backend are refused in today's words before any host is asked.
#[test]
fn refuses_several_hosts_like_today() {
    let setup = |sandbox: &Sandbox| {
        setup_machine(sandbox, "sb-01", "attempt-1", "sb-1", "ready");
        write_open_sandboxes(sandbox, &["sb-1"]);
        write_two_hosts(sandbox);
    };
    let (snapshot, _sandbox) = check_both("several hosts", &["destroy", "sb-01"], &setup, &[]);
    assert_eq!(snapshot.status, Some(1));
    assert_eq!(
        snapshot.stderr,
        "mvm: several hosts offer the windows-sandbox backend; name one with --host: alpha-host, beta-host\n"
    );
    assert!(
        snapshot.calls.is_empty(),
        "no host call may go out: {:?}",
        snapshot.calls
    );
    assert!(
        snapshot_has_path(&snapshot.host_root, "notes/attempt-1.json"),
        "the standing note must stay"
    );
}

/// A call with `--all` is handed over before any host is asked.
#[test]
fn hands_over_destroy_all_before_asking_the_host() {
    let sandbox: Sandbox = expect_handover(
        "destroy --all",
        &["destroy", "--all"],
        &|sandbox: &Sandbox| {
            setup_machine(sandbox, "sb-01", "attempt-1", "sb-1", "ready");
            write_open_sandboxes(sandbox, &["sb-1"]);
        },
        &[],
    );
    assert!(
        calls_of(&sandbox).is_empty(),
        "no host call may go out before the hand-over"
    );
}

/// A verbose destroy is handed over before any host is asked.
#[test]
fn hands_over_a_verbose_destroy_before_asking_the_host() {
    let sandbox: Sandbox = expect_handover(
        "verbose destroy",
        &["--verbose", "destroy", "sb-01"],
        &|sandbox: &Sandbox| {
            setup_machine(sandbox, "sb-01", "attempt-1", "sb-1", "ready");
            write_open_sandboxes(sandbox, &["sb-1"]);
        },
        &[],
    );
    assert!(
        calls_of(&sandbox).is_empty(),
        "no host call may go out before the hand-over"
    );
}

/// An identifier reading is handed over before any host is asked.
#[test]
fn hands_over_an_identifier_reading_before_asking_the_host() {
    let sandbox: Sandbox = expect_handover(
        "identifier reading",
        &["destroy", "--by", "id", "sb-1"],
        &|sandbox: &Sandbox| {
            setup_machine(sandbox, "sb-01", "attempt-1", "sb-1", "ready");
            write_open_sandboxes(sandbox, &["sb-1"]);
        },
        &[],
    );
    assert!(
        calls_of(&sandbox).is_empty(),
        "no host call may go out before the hand-over"
    );
}

/// Another logger destination is handed over before any host is asked.
#[test]
fn hands_over_another_logger_destination_before_asking_the_host() {
    let sandbox: Sandbox = expect_handover(
        "another logger destination",
        &["destroy", "sb-01"],
        &|sandbox: &Sandbox| {
            setup_machine(sandbox, "sb-01", "attempt-1", "sb-1", "ready");
            write_open_sandboxes(sandbox, &["sb-1"]);
        },
        &[("MONOCHROMATIC_LOG_CONSOLE", "stderr")],
    );
    assert!(
        calls_of(&sandbox).is_empty(),
        "no host call may go out before the hand-over"
    );
}

/// A malformed ssh command variable is handed over before any host is asked.
#[test]
fn hands_over_a_malformed_ssh_command_before_asking_the_host() {
    let sandbox: Sandbox = expect_handover(
        "malformed ssh command",
        &["destroy", "sb-01"],
        &|sandbox: &Sandbox| {
            setup_machine(sandbox, "sb-01", "attempt-1", "sb-1", "ready");
            write_open_sandboxes(sandbox, &["sb-1"]);
        },
        &[("MVM_HOST_SSH_COMMAND", "not json")],
    );
    assert!(
        calls_of(&sandbox).is_empty(),
        "no host call may go out before the hand-over"
    );
}

/// A hosts file this reader does not word is handed over before any host is asked.
#[test]
fn hands_over_a_damaged_hosts_file_before_asking_the_host() {
    let sandbox: Sandbox = expect_handover(
        "damaged hosts file",
        &["destroy", "sb-01"],
        &|sandbox: &Sandbox| {
            setup_machine(sandbox, "sb-01", "attempt-1", "sb-1", "ready");
            write_open_sandboxes(sandbox, &["sb-1"]);
            fs::write(sandbox.hosts.as_path(), "{")
                .expect("the damaged hosts file must be writable");
        },
        &[],
    );
    assert!(
        calls_of(&sandbox).is_empty(),
        "no host call may go out before the hand-over"
    );
}

/// A note written on another computer sends no destroy command before the hand-over.
#[test]
fn hands_over_a_note_of_another_computer_without_changing_the_machine() {
    let sandbox: Sandbox = expect_handover(
        "another computer's note",
        &["destroy", "sb-01"],
        &|sandbox: &Sandbox| {
            let folder: String = write_note(
                sandbox,
                NOTE_BACKEND,
                "attempt-1",
                "sb-01",
                "another-computer",
                "ready",
                Some("sb-1"),
            );
            fs::create_dir_all(Path::new(folder.as_str()))
                .expect("the attempt folder must be creatable");
            write_open_sandboxes(sandbox, &["sb-1"]);
        },
        &[],
    );
    let state: String = fs::read_to_string(
        sandbox
            .state
            .join(HOST_ALIAS)
            .join("sandboxes.json")
            .as_path(),
    )
    .expect("the sandbox list must be readable");
    assert!(
        state.contains("\"sb-1\""),
        "the machine must still stand: {state}"
    );
    assert!(
        sandbox.host_root.join("attempt-1").exists(),
        "the folder must still stand"
    );
    assert!(
        calls_of(&sandbox)
            .iter()
            .all(|call| return call.contains(PURPOSE_OTHER) || call.contains(PURPOSE_READ_NOTES)),
        "only the connection opener and the notes read may go out: {:?}",
        calls_of(&sandbox)
    );
}
