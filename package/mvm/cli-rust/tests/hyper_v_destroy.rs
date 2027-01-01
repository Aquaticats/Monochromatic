//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend hyper-v destroy <name>`,
//!     over the TypeScript tests' SSH stand-in and made-up host state,
//!     comparing both programs' streams,
//!     exit status,
//!     calls in order and the files left.
//! Why:
//!     The Rust program ends a named Hyper-V machine without starting Node,
//!     keeps today's words and status,
//!     and hands another form or a note of another computer or backend over before it changes anything.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // hyper-v-destroy.test.ts: write one stand-in host world, run both programs, compare every result.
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse and JSON.stringify.
/// ```
use serde_json::Value;
/// Import the filesystem calls that build the sandbox and read its results.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// Import `PermissionsExt` to make the trap `node` executable and the notes folder read-only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: chmodSync(path, 0o700).
/// ```
use std::os::unix::fs::PermissionsExt as _;
/// Import the borrowed and owned path types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder that starts each program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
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

/// The backend word a Hyper-V note carries,
/// copied from `backend: 'hyper-v'` in `package/mvm/cli/src/backend/hyper-v/create.ts`.
const NOTE_BACKEND: &str = "hyper-v";

/// A backend word another machine on the same Windows host carries,
/// copied from `HOST_BACKEND_KINDS` in `package/mvm/cli/src/backend/host-backend-kind.ts:12`.
const OTHER_BACKEND: &str = "windows-sandbox";

/// The kept connection folder name inside `XDG_RUNTIME_DIR`,
/// copied from `HOST_SOCKET_FOLDER_NAME` in `package/mvm/cli/src/backend/hosts/socket.ts:38`.
const SOCKET_FOLDER_NAME: &str = "mvm-host-ssh";

/// Mode a notes folder is restored to before a case is prepared again.
const USABLE_FOLDER_MODE: u32 = 0o700;

/// Purpose the stand-in logs for a notes read,
/// copied from `hostCallPurpose` in `package/mvm/cli/src/backend/hosts/fixture.ssh-stand-in.ts:7012`.
const PURPOSE_READ_NOTES: &str = "read host notes";

/// Purpose the stand-in logs for a call that carries no PowerShell script,
/// copied from `hostCallPurpose` in `package/mvm/cli/src/backend/hosts/fixture.ssh-stand-in.ts:6992`.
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

/// Read this computer's mark as today's `computerMark` reads it.
/// What:
///     `fn computer_mark_of_this_computer` reads `/etc/machine-id` trimmed when it holds text,
///     else `/proc/sys/kernel/hostname` trimmed.
///     Its sibling is today's `computerMark` in `package/mvm/cli/src/backend/computer-mark.ts:15`.
/// Why:
///     A note says it is ours only when its `computer` equals this mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mark = (await readFile('/etc/machine-id', 'utf8')).trim() || hostname();
/// ```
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

/// Build one sandbox with a trap `node`,
/// a trap stand-in command and a runtime folder of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const makeSandbox = (prefix, node) => { ... };
/// ```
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
        .prefix("hv-")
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
/// What:
///     `fn clear_world` makes the notes folder writable,
///     removes the host root,
///     state,
///     home,
///     records and kept sockets,
///     and starts them empty.
///     Its sibling is the `prepare` of the libvirt destroy test.
/// Why:
///     Both programs run over the same sandbox path so failure sentences that name a path match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clearWorld = (sandbox) => { ... };
/// ```
fn clear_world(sandbox: &Sandbox) {
    let notes: PathBuf = sandbox.host_root.join("notes");
    if notes.exists() {
        fs::set_permissions(
            notes.as_path(),
            fs::Permissions::from_mode(USABLE_FOLDER_MODE),
        )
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
        format!("{{\n  \"hosts\": {{\"{HOST_ALIAS}\": {{\"backends\": [\"hyper-v\"]}}}}\n}}\n"),
    )
    .expect("the hosts file must be writable");
    write_world(sandbox, None);
}

/// Write the stand-in host's world file with an optional mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeWorld = (sandbox, mode) => writeFileSync(join(sandbox.state, `${HOST_ALIAS}.json`), JSON.stringify(mode ? { mode } : {}));
/// ```
fn write_world(
    sandbox: &Sandbox,
    mode: Option<&str>,
) {
    let path: PathBuf = sandbox.state.join(format!("{HOST_ALIAS}.json"));
    let mut object = serde_json::Map::new();
    if let Some(word) = mode {
        object.insert("mode".to_owned(), Value::from(word));
    }
    fs::write(path.as_path(), Value::Object(object).to_string())
        .expect("the world file must be writable");
}

/// Write one note file into a sandbox's host root.
/// What:
///     `fn write_note` writes one whole note and answers its attempt folder path.
///     Its sibling is `writeHostNoteBeforeMachine` and `markHostNoteReady` in today's host note module.
/// Why:
///     The destroy reads the note's computer,
///     backend,
///     name,
///     machine identifier and folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeNote = (sandbox, backend, attempt, name, computer, state, machineId) => { writeFileSync(join(sandbox.hostRoot, 'notes', `${attempt}.json`), JSON.stringify(note) + '\n'); return folder; };
/// ```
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

/// Add one Hyper-V machine record to a sandbox's host state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeVm = (sandbox, id, folder, state) => { const file = join(sandbox.state, HOST_ALIAS, 'hyperv-vms.json'); ...; };
/// ```
fn write_vm(
    sandbox: &Sandbox,
    id: &str,
    folder: &str,
    state: &str,
) {
    let alias_folder: PathBuf = sandbox.state.join(HOST_ALIAS);
    fs::create_dir_all(alias_folder.as_path()).expect("the alias folder must be creatable");
    let file: PathBuf = alias_folder.join("hyperv-vms.json");
    let mut vms: Vec<Value> = match fs::read_to_string(file.as_path()) {
        Ok(text) => serde_json::from_str::<Value>(text.as_str())
            .ok()
            .and_then(|value| return value.as_array().cloned())
            .unwrap_or_default(),
        Err(_error) => Vec::new(),
    };
    let mut object = serde_json::Map::new();
    object.insert("id".to_owned(), Value::from(id));
    object.insert("name".to_owned(), Value::from("made-up-vm"));
    object.insert("folder".to_owned(), Value::from(folder));
    object.insert("diskPath".to_owned(), Value::from("C:\\mvm\\disk.vhdx"));
    object.insert("parentPath".to_owned(), Value::from("C:\\mvm\\base.vhdx"));
    object.insert("state".to_owned(), Value::from(state));
    object.insert("computerName".to_owned(), Value::from("made-up-computer"));
    object.insert("mac".to_owned(), Value::from("00:00:00:00:00:01"));
    object.insert("networkAdapter".to_owned(), Value::from(true));
    vms.push(Value::Object(object));
    fs::write(file.as_path(), Value::Array(vms).to_string())
        .expect("the vm state file must be writable");
}

/// Write the deadline task one ready machine's note names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeTask = (sandbox, machineId) => writeFileSync(join(sandbox.state, HOST_ALIAS, 'tasks.json'), JSON.stringify({ [`mvm-deadline-${machineId}`]: {} }));
/// ```
fn write_task(
    sandbox: &Sandbox,
    machine_id: &str,
) {
    let alias_folder: PathBuf = sandbox.state.join(HOST_ALIAS);
    fs::create_dir_all(alias_folder.as_path()).expect("the alias folder must be creatable");
    let mut tasks = serde_json::Map::new();
    tasks.insert(
        format!("mvm-deadline-{machine_id}"),
        Value::Object(serde_json::Map::new()),
    );
    fs::write(
        alias_folder.join("tasks.json").as_path(),
        Value::Object(tasks).to_string(),
    )
    .expect("the tasks file must be writable");
}

/// Build the command that runs one of the two programs over one sandbox.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const programCommand = (program, words, args, sandbox, extraEnv) => { ... };
/// ```
fn program_command(
    program: &Path,
    words: &[&str],
    args: &[&str],
    sandbox: &Sandbox,
    extra_env: &[(&str, &str)],
) -> Command {
    let mut command = Command::new(program);
    command.args(words);
    command.args(["--backend", "hyper-v"]);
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

/// Replace the clock reading of every info line with `TIME`.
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

/// Remove logger notices a loaded host can add to a program's standard error.
/// What:
///     `fn without_logger_notices` drops every line starting `logger notice:`.
///     Its sibling is `normalized_info_times`,
/// which removes the clock reading from stdout.
/// Why:
///     Today's logger prints that notice when its own file probe misses its five-second bound on a busy disk,
///     which is not a word of the destroy's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutLoggerNotices = (text) => text.split('\n').filter((line) => !line.startsWith('logger notice:')).join('\n');
/// ```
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
/// What:
///     `fn calls_of` parses `calls.jsonl` and joins alias,
///     kind,
///     purpose and whether the call opened the connection.
///     Its sibling is the raw call log the list test reads.
/// Why:
///     Two runs at different moments keep the same sequence only when the clock is left out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const callsOf = (sandbox) => readFileSync(join(sandbox.state, 'calls.jsonl'), 'utf8').trim().split('\n').map(JSON.parse).map(({ alias, kind, purpose, opensConnection }) => `${alias}|${kind}|${purpose}|${opensConnection === true}`);
/// ```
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const walk = (dir) => readdirSync(dir, { withFileTypes: true }).flatMap(...);
/// ```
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const snapshot = (dir) => { const entries = []; walk(dir, dir, entries); return entries; };
/// ```
fn folder_snapshot(folder: &Path) -> Vec<(String, bool, Vec<u8>)> {
    let mut entries: Vec<(String, bool, Vec<u8>)> = Vec::new();
    walk_entries(folder, folder, &mut entries);
    return entries;
}

/// Snapshot the stand-in state folder without the call log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stateSnapshot = (sandbox) => folderSnapshot(sandbox.state).filter(([path]) => path !== 'calls.jsonl');
/// ```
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
    /// Standard output with info timestamps replaced.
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runOne = (program, words, args, sandbox, setup, extraEnv) => { clearWorld(sandbox); setup(sandbox); const out = spawn(...); return snapshot; };
/// ```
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
        stdout: normalized_info_times(String::from_utf8_lossy(output.stdout.as_slice()).as_ref()),
        stderr: without_logger_notices(String::from_utf8_lossy(output.stderr.as_slice()).as_ref()),
        calls: calls_of(sandbox),
        host_root: folder_snapshot(sandbox.host_root.as_path()),
        state: state_snapshot(sandbox),
    };
}

/// Compare both programs over the same prepared world and answer the Rust world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkBoth = (name, args, setup, extraEnv) => { const rust = runOne(BIN, ...); expectNoNode; const ts = runOne(node, [cli], ...); assert deepEqual; return rust; };
/// ```
fn check_both(
    name: &str,
    args: &[&str],
    setup: &dyn Fn(&Sandbox),
    extra_env: &[(&str, &str)],
) -> (Snapshot, Sandbox) {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox("mvm-hyper-v-destroy-", node.as_path());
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const expectHandover = (name, args, setup, extraEnv) => { ...; expect(out.status).toBe(23); expect(nodeMarker).toBe(true); };
/// ```
fn expect_handover(
    name: &str,
    args: &[&str],
    setup: &dyn Fn(&Sandbox),
    extra_env: &[(&str, &str)],
) -> Sandbox {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox("mvm-hyper-v-destroy-handover-", node.as_path());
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

/// One machine's note,
/// machine record,
/// folder and deadline task,
/// all named ours.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const setupOneMachine = (sandbox, name, attempt, id) => { ... };
/// ```
fn setup_one_machine(
    sandbox: &Sandbox,
    name: &str,
    attempt: &str,
    id: &str,
    state: &str,
) -> String {
    let mark: String = computer_mark_of_this_computer();
    let folder: String = write_note(
        sandbox,
        NOTE_BACKEND,
        attempt,
        name,
        mark.as_str(),
        "ready",
        Some(id),
    );
    fs::create_dir_all(Path::new(folder.as_str())).expect("the attempt folder must be creatable");
    fs::write(Path::new(folder.as_str()).join("marker.txt"), "kept")
        .expect("the attempt marker must be writable");
    write_vm(sandbox, id, folder.as_str(), state);
    write_task(sandbox, id);
    return folder;
}

/// The note file of one attempt stands in the snapshot's host files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hasPath = (snapshot, path) => snapshot.host_root.some(([p]) => p === path);
/// ```
fn snapshot_has_path(
    entries: &[(String, bool, Vec<u8>)],
    path: &str,
) -> bool {
    return entries.iter().any(|(found, _, _)| return found == path);
}

/// Ending the named machine runs the notes read,
/// the destroy script and the note removal in today's order and leaves nothing behind.
#[test]
fn ends_the_named_machine_with_todays_calls_in_order() {
    let setup = |sandbox: &Sandbox| {
        setup_one_machine(sandbox, "yd-01", "attempt-1", "id-1", "Running");
    };
    let (snapshot, _sandbox) = check_both("one named machine", &["destroy", "yd-01"], &setup, &[]);
    assert_eq!(snapshot.status, Some(0));
    assert!(
        snapshot
            .stdout
            .contains("ended machine yd-01 on host made-up-host"),
        "stdout={:?}",
        snapshot.stdout
    );
    assert_eq!(snapshot.stderr, "");
    assert_eq!(snapshot.calls.len(), 4, "calls={:?}", snapshot.calls);
    assert!(
        snapshot.calls[0].ends_with("|true"),
        "the first call opens the kept connection: {:?}",
        snapshot.calls[0]
    );
    assert!(
        snapshot.calls[1].contains(PURPOSE_READ_NOTES),
        "the notes are read before anything changes: {:?}",
        snapshot.calls
    );
    assert!(
        snapshot.calls[3].contains("remove attempt-1.json"),
        "the note goes after the destroy script: {:?}",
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
    let state_text: String = snapshot
        .state
        .iter()
        .map(|(_, _, bytes)| return String::from_utf8_lossy(bytes.as_slice()).into_owned())
        .collect::<Vec<String>>()
        .join("\n");
    assert!(
        !state_text.contains("\"id-1\""),
        "the machine must be gone from the host state: {state_text}"
    );
    assert!(
        !state_text.contains("mvm-deadline-id-1"),
        "the deadline task must be gone: {state_text}"
    );
}

/// A machine whose name begins the same way stays when its neighbour is destroyed.
#[test]
fn ends_only_the_machine_of_the_whole_name() {
    let setup = |sandbox: &Sandbox| {
        setup_one_machine(sandbox, "yd-01", "attempt-1", "id-1", "Running");
        setup_one_machine(sandbox, "yd-010", "attempt-2", "id-2", "Running");
    };
    let (snapshot, _sandbox) =
        check_both("name beginning alike", &["destroy", "yd-01"], &setup, &[]);
    assert_eq!(snapshot.status, Some(0));
    let state_text: String = snapshot
        .state
        .iter()
        .map(|(_, _, bytes)| return String::from_utf8_lossy(bytes.as_slice()).into_owned())
        .collect::<Vec<String>>()
        .join("\n");
    assert!(
        !state_text.contains("\"id-1\""),
        "the named machine must be gone: {state_text}"
    );
    assert!(
        state_text.contains("\"id-2\""),
        "the machine whose name begins the same way must stay: {state_text}"
    );
    assert!(
        snapshot_has_path(&snapshot.host_root, "notes/attempt-2.json"),
        "the neighbour's note must stay"
    );
}

/// A call naming no recorded machine is refused in today's words and changes nothing.
#[test]
fn refuses_a_name_with_no_note() {
    let setup = |sandbox: &Sandbox| {
        setup_one_machine(sandbox, "yd-01", "attempt-1", "id-1", "Running");
    };
    let (snapshot, _sandbox) = check_both("no such note", &["destroy", "yd-none"], &setup, &[]);
    assert_eq!(snapshot.status, Some(1));
    assert_eq!(
        snapshot.stderr,
        "mvm: no Hyper-V machine named yd-none is recorded on any host: run mvm --backend hyper-v list\n"
    );
    assert!(
        snapshot
            .calls
            .iter()
            .all(|call| return !call.contains("remove attempt-1.json")),
        "no note is removed: {:?}",
        snapshot.calls
    );
    assert!(
        snapshot_has_path(&snapshot.host_root, "notes/attempt-1.json"),
        "the standing note must stay"
    );
    let state_text: String = snapshot
        .state
        .iter()
        .map(|(_, _, bytes)| return String::from_utf8_lossy(bytes.as_slice()).into_owned())
        .collect::<Vec<String>>()
        .join("\n");
    assert!(
        state_text.contains("\"id-1\""),
        "the standing machine must stay: {state_text}"
    );
}

/// A machine that is off is still ended like today's program.
#[test]
fn ends_a_machine_that_is_off() {
    let setup = |sandbox: &Sandbox| {
        setup_one_machine(sandbox, "yd-01", "attempt-1", "id-1", "Off");
    };
    let (snapshot, _sandbox) = check_both("off machine", &["destroy", "yd-01"], &setup, &[]);
    assert_eq!(snapshot.status, Some(0));
    assert!(
        !snapshot_has_path(&snapshot.host_root, "notes/attempt-1.json"),
        "the note must be gone"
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
            "yd-01",
            mark.as_str(),
            "ready",
            Some("id-1"),
        );
        fs::create_dir_all(Path::new(folder.as_str()))
            .expect("the attempt folder must be creatable");
        write_task(sandbox, "id-1");
    };
    let (snapshot, _sandbox) = check_both("gone machine", &["destroy", "yd-01"], &setup, &[]);
    assert_eq!(snapshot.status, Some(0));
    assert!(
        !snapshot_has_path(&snapshot.host_root, "notes/attempt-1.json"),
        "the note must be gone"
    );
    assert!(
        !snapshot_has_path(&snapshot.host_root, "attempt-1"),
        "the folder must be gone"
    );
}

/// A destroy whose host script fails reports today's failure,
/// exits one and leaves the note.
/// What:
///     A folder at the stand-in's machine file path makes the stand-in's own write fail,
///     which a root account cannot bypass.
/// Why:
///     The control must fail the end the same way for every account.
#[test]
fn reports_an_end_that_fails_half_way() {
    let setup = |sandbox: &Sandbox| {
        setup_one_machine(sandbox, "yd-01", "attempt-1", "id-1", "Running");
        let machines: PathBuf = sandbox.state.join(HOST_ALIAS).join("hyperv-vms.json");
        fs::remove_file(machines.as_path()).expect("the vm file must be removable");
        fs::create_dir(machines.as_path()).expect("the vm folder must be creatable");
    };
    let (snapshot, _sandbox) = check_both("half-way failure", &["destroy", "yd-01"], &setup, &[]);
    assert_eq!(snapshot.status, Some(1));
    assert!(
        snapshot.stderr.contains("failed with status 1"),
        "stderr={:?}",
        snapshot.stderr
    );
    assert!(
        snapshot_has_path(&snapshot.host_root, "notes/attempt-1.json"),
        "the note must stay"
    );
    assert!(
        snapshot_has_path(&snapshot.host_root, "attempt-1"),
        "the machine's folder must stay"
    );
}

/// A named host that names no host in the file is ignored by today's destroy,
/// which asks every host offering the backend.
#[test]
fn ignores_a_named_host_like_todays_destroy() {
    let setup = |sandbox: &Sandbox| {
        setup_one_machine(sandbox, "yd-01", "attempt-1", "id-1", "Running");
    };
    let (snapshot, _sandbox) = check_both(
        "named host",
        &["destroy", "yd-01", "--host", "no-such-host"],
        &setup,
        &[],
    );
    assert_eq!(snapshot.status, Some(0));
    assert!(
        !snapshot_has_path(&snapshot.host_root, "notes/attempt-1.json"),
        "the machine is ended although the host alias names no host"
    );
}

/// A call with `--all` is handed over before any host is asked.
#[test]
fn hands_over_destroy_all_before_asking_the_host() {
    let sandbox: Sandbox = expect_handover(
        "destroy --all",
        &["destroy", "--all"],
        &|sandbox: &Sandbox| {
            setup_one_machine(sandbox, "yd-01", "attempt-1", "id-1", "Running");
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
        &["--verbose", "destroy", "yd-01"],
        &|sandbox: &Sandbox| {
            setup_one_machine(sandbox, "yd-01", "attempt-1", "id-1", "Running");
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
        &["destroy", "--by", "id", "id-1"],
        &|sandbox: &Sandbox| {
            setup_one_machine(sandbox, "yd-01", "attempt-1", "id-1", "Running");
        },
        &[],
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
        &["destroy", "yd-01"],
        &|sandbox: &Sandbox| {
            setup_one_machine(sandbox, "yd-01", "attempt-1", "id-1", "Running");
        },
        &[("MVM_HOST_SSH_COMMAND", "not json")],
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
        &["destroy", "yd-01"],
        &|sandbox: &Sandbox| {
            let folder: String = write_note(
                sandbox,
                NOTE_BACKEND,
                "attempt-1",
                "yd-01",
                "another-computer",
                "ready",
                Some("id-1"),
            );
            fs::create_dir_all(Path::new(folder.as_str()))
                .expect("the attempt folder must be creatable");
            write_vm(sandbox, "id-1", folder.as_str(), "Running");
            write_task(sandbox, "id-1");
        },
        &[],
    );
    let state_text: String = fs::read_to_string(
        sandbox
            .state
            .join(HOST_ALIAS)
            .join("hyperv-vms.json")
            .as_path(),
    )
    .expect("the vm file must be readable");
    assert!(
        state_text.contains("\"id-1\""),
        "the machine must still stand: {state_text}"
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

/// A note of another backend sends no destroy command before the hand-over.
#[test]
fn hands_over_a_note_of_another_backend_without_changing_the_machine() {
    let sandbox: Sandbox = expect_handover(
        "another backend's note",
        &["destroy", "yd-01"],
        &|sandbox: &Sandbox| {
            let mark: String = computer_mark_of_this_computer();
            let folder: String = write_note(
                sandbox,
                OTHER_BACKEND,
                "attempt-1",
                "yd-01",
                mark.as_str(),
                "ready",
                Some("id-1"),
            );
            fs::create_dir_all(Path::new(folder.as_str()))
                .expect("the attempt folder must be creatable");
            write_vm(sandbox, "id-1", folder.as_str(), "Running");
            write_task(sandbox, "id-1");
        },
        &[],
    );
    let state_text: String = fs::read_to_string(
        sandbox
            .state
            .join(HOST_ALIAS)
            .join("hyperv-vms.json")
            .as_path(),
    )
    .expect("the vm file must be readable");
    assert!(
        state_text.contains("\"id-1\""),
        "the machine must still stand: {state_text}"
    );
    assert!(
        sandbox.host_root.join("attempt-1").exists(),
        "the folder must still stand"
    );
}
