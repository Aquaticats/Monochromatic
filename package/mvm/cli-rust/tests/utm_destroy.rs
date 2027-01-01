//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend utm destroy <name>`,
//!     over the TypeScript tests' SSH stand-in and made-up Mac state,
//!     comparing both programs' streams,
//!     exit status,
//!     calls in order and the files left.
//! Why:
//!     The Rust program ends a named UTM machine without starting Node,
//!     keeps today's words and status,
//!     and hands another form over before it changes anything.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // utm-destroy.test.ts: write one stand-in Mac world, run both programs, compare every result.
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
/// Import `PermissionsExt` to make the trap `node` and the `utmctl` stand-in executable.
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
const HOST_ALIAS: &str = "made-up-mac";

/// The kept connection folder name inside `XDG_RUNTIME_DIR`,
/// copied from `HOST_SOCKET_FOLDER_NAME` in `package/mvm/cli/src/backend/hosts/socket.ts:38`.
const SOCKET_FOLDER_NAME: &str = "mvm-host-ssh";

/// One case's disposable Mac world,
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
    /// The made-up Mac's root folder on this disk.
    host_root: PathBuf,
    /// This computer's UTM data folder,
    /// holding the machine key folders.
    utm_data: PathBuf,
    /// The file the stand-in `utmctl` prints as its machine list.
    utm_rows: PathBuf,
    /// The file the stand-in `utmctl` appends its arguments to.
    utm_calls: PathBuf,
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
    /// The `MVM_UTMCTL_COMMAND` JSON array naming the stand-in `utmctl`.
    utmctl_command: String,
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

/// Build one sandbox with a trap `node`,
/// a `utmctl` stand-in that maintains a rows file,
/// and a runtime folder of its own.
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
    let utm_data: PathBuf = root.path().join("utm-data");
    fs::create_dir_all(utm_data.as_path()).expect("the utm data folder must be creatable");
    let utm_rows: PathBuf = state.join("utm-rows.txt");
    let utm_calls: PathBuf = state.join("utm-calls.txt");
    let utmctl_script: PathBuf = root.path().join("utmctl-stand-in.sh");
    let fail_stop: PathBuf = state.join("fail-stop");
    fs::write(
        utmctl_script.as_path(),
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nif [ \"$1\" = list ]; then\n  cat '{}'\nelif [ \"$1\" = stop ]; then\n  if [ -e '{}' ]; then printf 'made-up stop refusal\\n' >&2; exit 3; fi\n  awk -v id=\"$2\" '$1 == id {{ $2 = \"stopped\" }} {{ print }}' '{}' > '{}.tmp' && mv '{}.tmp' '{}'\nelif [ \"$1\" = delete ]; then\n  awk -v id=\"$2\" '$1 != id {{ print }}' '{}' > '{}.tmp' && mv '{}.tmp' '{}'\nelse\n  printf 'unexpected utmctl call: %s\\n' \"$*\" >&2\n  exit 1\nfi\n",
            utm_calls.display(),
            utm_rows.display(),
            fail_stop.display(),
            utm_rows.display(),
            utm_rows.display(),
            utm_rows.display(),
            utm_rows.display(),
            utm_rows.display(),
            utm_rows.display(),
            utm_rows.display(),
            utm_rows.display()
        ),
    )
    .expect("the utmctl stand-in must be writable");
    fs::set_permissions(utmctl_script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the utmctl stand-in must be executable");
    let runtime_parent: PathBuf = real_home_path("temp/agent");
    fs::create_dir_all(runtime_parent.as_path()).expect("the runtime root must be creatable");
    let runtime_dir: TempDir = Builder::new()
        .prefix("ud-")
        .tempdir_in(runtime_parent.as_path())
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
    let utmctl_words: Vec<String> = vec![
        String::from("sh"),
        utmctl_script
            .to_str()
            .expect("the utmctl script path must be UTF-8")
            .to_owned(),
    ];
    let utmctl_command: String =
        serde_json::to_string(&utmctl_words).expect("the utmctl command must encode as JSON");
    return Sandbox {
        _root: root,
        home,
        bin,
        state,
        records,
        hosts,
        host_root,
        utm_data,
        utm_rows,
        utm_calls,
        runtime,
        _runtime: runtime_dir,
        node_marker,
        node_args,
        ssh_command: encoded,
        utmctl_command,
    };
}

/// Remove what the previous case wrote and start every folder empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clearWorld = (sandbox) => { ... };
/// ```
fn clear_world(sandbox: &Sandbox) {
    let outside: PathBuf = sandbox.host_root.with_extension("outside");
    let _ = fs::remove_dir_all(outside.as_path());
    let _ = fs::remove_dir_all(sandbox.host_root.as_path());
    let _ = fs::remove_dir_all(sandbox.state.as_path());
    let _ = fs::remove_dir_all(sandbox.home.as_path());
    let _ = fs::remove_dir_all(sandbox.records.as_path());
    let _ = fs::remove_dir_all(sandbox.utm_data.as_path());
    let _ = fs::remove_dir_all(sandbox.runtime.join(SOCKET_FOLDER_NAME).as_path());
    fs::create_dir_all(sandbox.host_root.as_path()).expect("the host root must be creatable");
    fs::create_dir_all(sandbox.state.as_path()).expect("the state folder must be creatable");
    fs::create_dir_all(sandbox.home.as_path()).expect("the home folder must be creatable");
    fs::create_dir_all(sandbox.records.as_path()).expect("the records folder must be creatable");
    fs::create_dir_all(sandbox.utm_data.as_path()).expect("the utm data folder must be creatable");
    let _ = fs::remove_file(sandbox.node_marker.as_path());
    let _ = fs::remove_file(sandbox.node_args.as_path());
    fs::write(
        sandbox.hosts.as_path(),
        format!("{{\n  \"hosts\": {{\"{HOST_ALIAS}\": {{\"backends\": [\"utm\"]}}}}\n}}\n"),
    )
    .expect("the hosts file must be writable");
    fs::write(sandbox.utm_rows.as_path(), "UUID Status Name\n")
        .expect("the rows file must be writable");
    fs::write(
        sandbox.state.join(format!("{HOST_ALIAS}.json")).as_path(),
        "{}",
    )
    .expect("the world file must be writable");
}

/// Write one note file into a sandbox's host root at the named folder.
/// What:
///     `fn write_note_at` answers the folder the note names.
///     Its sibling is `writeHostNoteBeforeMachine` and `markHostNoteReady` in today's host note module.
/// Why:
///     The destroy reads the note's name,
///     machine identifier and folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeNote = (sandbox, attempt, name, state, machineId, folder) => { writeFileSync(join(sandbox.hostRoot, 'notes', `${attempt}.json`), JSON.stringify(note) + '\n'); return folder; };
/// ```
fn write_note_at(
    sandbox: &Sandbox,
    attempt: &str,
    name: &str,
    state: &str,
    machine_id: Option<&str>,
    folder: &str,
) {
    let notes_folder: PathBuf = sandbox.host_root.join("notes");
    fs::create_dir_all(notes_folder.as_path()).expect("the notes folder must be creatable");
    let mut object = serde_json::Map::new();
    object.insert("attempt".to_owned(), Value::from(attempt));
    object.insert("backend".to_owned(), Value::from("utm"));
    object.insert("computer".to_owned(), Value::from("made-up-computer"));
    object.insert("createdAt".to_owned(), Value::from("2027-01-01T00:00:00Z"));
    object.insert("folder".to_owned(), Value::from(folder));
    object.insert("name".to_owned(), Value::from(name));
    object.insert("pid".to_owned(), Value::from(1));
    object.insert("state".to_owned(), Value::from(state));
    if let Some(id) = machine_id {
        object.insert("machineId".to_owned(), Value::from(id));
    }
    let path: PathBuf = notes_folder.join(format!("{attempt}.json"));
    fs::write(path.as_path(), format!("{}\n", Value::Object(object)))
        .expect("the note file must be writable");
}

/// Write one note whose folder stands directly below the host root,
/// with its attempt folder and marker file,
/// and answer the folder path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeNote = (sandbox, attempt, name, state, machineId) => { ... };
/// ```
fn write_note(
    sandbox: &Sandbox,
    attempt: &str,
    name: &str,
    state: &str,
    machine_id: Option<&str>,
) -> String {
    let folder: String = format!("{}/{}", sandbox.host_root.display(), attempt);
    write_note_at(sandbox, attempt, name, state, machine_id, folder.as_str());
    fs::create_dir_all(Path::new(folder.as_str())).expect("the attempt folder must be creatable");
    fs::write(Path::new(folder.as_str()).join("marker.txt"), "kept")
        .expect("the attempt marker must be writable");
    return folder;
}

/// Append one UTM row to the stand-in's rows file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeUtmRow = (sandbox, uuid, status, name) => appendFileSync(sandbox.utmRows, `${uuid} ${status} ${name}\n`);
/// ```
fn write_utm_row(
    sandbox: &Sandbox,
    uuid: &str,
    status: &str,
    name: &str,
) {
    use std::io::Write as _;
    let mut file = fs::OpenOptions::new()
        .append(true)
        .open(sandbox.utm_rows.as_path())
        .expect("the rows file must open");
    writeln!(file, "{uuid} {status} {name}").expect("the rows file must be writable");
}

/// Make one local machine key folder with its private key file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeKeyFolder = (sandbox, uuid) => { mkdirSync(join(sandbox.utmData, 'keys', uuid), { recursive: true }); writeFileSync(..., 'key'); };
/// ```
fn write_key_folder(
    sandbox: &Sandbox,
    uuid: &str,
) {
    let folder: PathBuf = sandbox.utm_data.join("keys").join(uuid);
    fs::create_dir_all(folder.as_path()).expect("the key folder must be creatable");
    fs::write(folder.join("id_ed25519"), "made-up-key").expect("the key file must be writable");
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
    command.args(["--backend", "utm"]);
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
    command.env("MVM_UTMCTL_COMMAND", sandbox.utmctl_command.as_str());
    command.env("MVM_UTMCTL_TIMEOUT_MS", "30000");
    command.env("MVM_UTM_DATA_DIR", sandbox.utm_data.as_os_str());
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

/// Calls the stand-in `utmctl` recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const utmCalls = (sandbox) => readFileSync(sandbox.utmCalls, 'utf8').trim().split('\n');
/// ```
fn utm_calls_of(sandbox: &Sandbox) -> Vec<String> {
    let text: String = fs::read_to_string(sandbox.utm_calls.as_path()).unwrap_or_default();
    return text.lines().map(str::to_owned).collect();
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
    /// Calls the stand-in `utmctl` recorded.
    utm_calls: Vec<String>,
    /// Every path and file left under the host root.
    host_root: Vec<(String, bool, Vec<u8>)>,
    /// Every path and file left under the stand-in state folder without `calls.jsonl`.
    state: Vec<(String, bool, Vec<u8>)>,
    /// Every path and file left under this computer's UTM data folder.
    utm_data: Vec<(String, bool, Vec<u8>)>,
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
        utm_calls: utm_calls_of(sandbox),
        host_root: folder_snapshot(sandbox.host_root.as_path()),
        state: state_snapshot(sandbox),
        utm_data: folder_snapshot(sandbox.utm_data.as_path()),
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
    let sandbox: Sandbox = make_sandbox("mvm-utm-destroy-", node.as_path());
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
        rust_snapshot.utm_calls, ts_snapshot.utm_calls,
        "both programs must ask utmctl the same things for {name}"
    );
    assert_eq!(
        rust_snapshot.host_root, ts_snapshot.host_root,
        "both programs must leave the same host files for {name}"
    );
    assert_eq!(
        rust_snapshot.state, ts_snapshot.state,
        "both programs must leave the same stand-in state for {name}"
    );
    assert_eq!(
        rust_snapshot.utm_data, ts_snapshot.utm_data,
        "both programs must leave the same key folders for {name}"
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
    let sandbox: Sandbox = make_sandbox("mvm-utm-destroy-handover-", node.as_path());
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
/// UTM row,
/// attempt folder and key folder,
/// all standing on the made-up Mac.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const setupOneMachine = (sandbox, name, attempt, id, status) => { ... };
/// ```
fn setup_one_machine(
    sandbox: &Sandbox,
    name: &str,
    attempt: &str,
    id: &str,
    status: &str,
) -> String {
    let folder: String = write_note(sandbox, attempt, name, "ready", Some(id));
    write_utm_row(sandbox, id, status, format!("mvm-{name}").as_str());
    write_key_folder(sandbox, id);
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

/// Ending the named machine stops and deletes it by its identifier,
/// removes its folder,
/// note and key folder,
/// and leaves the base it was made from standing.
///
/// What:
///     The base row and its folder stand beside the machine in the world,
///     because a copy's destroy must touch only the copy.
/// Why:
///     The UTM entry and folder of the base are not the note's identity.
#[test]
fn ends_the_named_machine_and_leaves_the_base() {
    let setup = |sandbox: &Sandbox| {
        setup_one_machine(sandbox, "yd-01", "attempt-1", "uuid-1", "started");
        write_utm_row(sandbox, "uuid-base", "started", "mvm-base");
        write_key_folder(sandbox, "uuid-base");
        let base_folder: PathBuf = sandbox.host_root.join("base");
        fs::create_dir_all(base_folder.as_path()).expect("the base folder must be creatable");
        fs::write(base_folder.join("base.txt"), "base").expect("the base marker must be writable");
    };
    let (snapshot, _sandbox) = check_both("one named machine", &["destroy", "yd-01"], &setup, &[]);
    assert_eq!(snapshot.status, Some(0));
    assert_eq!(snapshot.stdout, "");
    assert_eq!(snapshot.stderr, "");
    assert_eq!(
        snapshot.utm_calls,
        ["list", "stop uuid-1", "delete uuid-1", "list"],
        "utmctl calls={:?}",
        snapshot.utm_calls
    );
    assert!(
        !snapshot_has_path(&snapshot.host_root, "notes/attempt-1.json"),
        "the note must be gone"
    );
    assert!(
        !snapshot_has_path(&snapshot.host_root, "attempt-1"),
        "the attempt folder must be gone"
    );
    assert!(
        snapshot_has_path(&snapshot.host_root, "base/base.txt"),
        "the base folder must stay"
    );
    let state_text: String = snapshot
        .state
        .iter()
        .map(|(_, _, bytes)| return String::from_utf8_lossy(bytes.as_slice()).into_owned())
        .collect::<Vec<String>>()
        .join("\n");
    assert!(
        !state_text.contains("uuid-1 started"),
        "the named machine must be gone from UTM's list: {state_text}"
    );
    assert!(
        state_text.contains("uuid-base started"),
        "the base must stay in UTM's list: {state_text}"
    );
    assert!(
        !snapshot
            .utm_data
            .iter()
            .any(|(path, _, _)| return path.starts_with("keys/uuid-1")),
        "the machine's key folder must be gone"
    );
    assert!(
        snapshot
            .utm_data
            .iter()
            .any(|(path, _, _)| return path.starts_with("keys/uuid-base")),
        "the base's key folder must stay"
    );
}

/// A machine whose name begins the same way stays when its neighbour is destroyed.
#[test]
fn ends_only_the_machine_of_the_whole_name() {
    let setup = |sandbox: &Sandbox| {
        setup_one_machine(sandbox, "yd-01", "attempt-1", "uuid-1", "started");
        setup_one_machine(sandbox, "yd-010", "attempt-2", "uuid-2", "started");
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
        !state_text.contains("uuid-1 started"),
        "the named machine must be gone: {state_text}"
    );
    assert!(
        state_text.contains("uuid-2 started"),
        "the machine whose name begins the same way must stay: {state_text}"
    );
    assert!(
        snapshot_has_path(&snapshot.host_root, "notes/attempt-2.json"),
        "the neighbour's note must stay"
    );
}

/// A stopped machine is deleted without a stop call.
#[test]
fn ends_a_stopped_machine_without_stopping_it() {
    let setup = |sandbox: &Sandbox| {
        setup_one_machine(sandbox, "yd-01", "attempt-1", "uuid-1", "stopped");
    };
    let (snapshot, _sandbox) = check_both("stopped machine", &["destroy", "yd-01"], &setup, &[]);
    assert_eq!(snapshot.status, Some(0));
    assert!(
        !snapshot
            .utm_calls
            .iter()
            .any(|call| return call.starts_with("stop")),
        "a stopped machine needs no stop call: {:?}",
        snapshot.utm_calls
    );
    assert!(
        !snapshot_has_path(&snapshot.host_root, "notes/attempt-1.json"),
        "the note must be gone"
    );
}

/// A machine UTM no longer lists has its folder,
/// note and key folder cleared like today's program.
#[test]
fn ends_a_machine_utm_no_longer_lists() {
    let setup = |sandbox: &Sandbox| {
        write_note(sandbox, "attempt-1", "yd-01", "ready", Some("uuid-1"));
        write_key_folder(sandbox, "uuid-1");
    };
    let (snapshot, _sandbox) = check_both("gone machine", &["destroy", "yd-01"], &setup, &[]);
    assert_eq!(snapshot.status, Some(0));
    assert!(
        snapshot.utm_calls.iter().all(|call| return call == "list"),
        "a machine UTM does not list needs no stop or delete: {:?}",
        snapshot.utm_calls
    );
    assert!(
        !snapshot_has_path(&snapshot.host_root, "notes/attempt-1.json"),
        "the note must be gone"
    );
    assert!(
        !snapshot_has_path(&snapshot.host_root, "attempt-1"),
        "the folder must be gone"
    );
    assert!(
        !snapshot
            .utm_data
            .iter()
            .any(|(path, _, _)| return path.starts_with("keys/uuid-1")),
        "the key folder must be gone"
    );
}

/// A making note with no identifier yet has its folder and note cleared.
#[test]
fn ends_a_making_note_without_identifier() {
    let setup = |sandbox: &Sandbox| {
        write_note(sandbox, "attempt-1", "yd-01", "making", None);
    };
    let (snapshot, _sandbox) = check_both("making note", &["destroy", "yd-01"], &setup, &[]);
    assert_eq!(snapshot.status, Some(0));
    assert_eq!(
        snapshot.utm_calls,
        ["list"],
        "utmctl calls={:?}",
        snapshot.utm_calls
    );
    assert!(
        !snapshot_has_path(&snapshot.host_root, "notes/attempt-1.json"),
        "the note must be gone"
    );
    assert!(
        !snapshot_has_path(&snapshot.host_root, "attempt-1"),
        "the folder must be gone"
    );
}

/// A machine UTM does not stop keeps its note,
/// folder,
/// UTM entry and key folder,
/// and reports today's failure sentence.
#[test]
fn reports_a_machine_utm_does_not_stop() {
    let setup = |sandbox: &Sandbox| {
        setup_one_machine(sandbox, "yd-01", "attempt-1", "uuid-1", "started");
        fs::write(sandbox.state.join("fail-stop"), "1")
            .expect("the fail-stop marker must be writable");
    };
    let (snapshot, _sandbox) = check_both(
        "machine UTM does not stop",
        &["destroy", "yd-01"],
        &setup,
        &[],
    );
    assert_eq!(snapshot.status, Some(1));
    assert_eq!(
        snapshot.stderr,
        "mvm: could not end machine yd-01 (UTM uuid-1) on host made-up-mac: utmctl stop uuid-1 failed: made-up stop refusal; the note stays\n"
    );
    assert!(
        snapshot_has_path(&snapshot.host_root, "notes/attempt-1.json"),
        "the note must stay"
    );
    assert!(
        snapshot_has_path(&snapshot.host_root, "attempt-1/marker.txt"),
        "the attempt folder must stay"
    );
    assert!(
        snapshot
            .utm_data
            .iter()
            .any(|(path, _, _)| return path.starts_with("keys/uuid-1")),
        "the key folder must stay"
    );
}

/// A call naming no recorded machine is refused in today's words and changes nothing.
#[test]
fn refuses_a_word_with_no_note() {
    let setup = |sandbox: &Sandbox| {
        setup_one_machine(sandbox, "yd-01", "attempt-1", "uuid-1", "started");
    };
    let (snapshot, _sandbox) = check_both("no such note", &["destroy", "yd-none"], &setup, &[]);
    assert_eq!(snapshot.status, Some(1));
    assert_eq!(
        snapshot.stderr,
        "mvm: no machine recorded in mvm's notes on this host matches name yd-none; nothing is ended, and a machine UTM lists under that name without a note is somebody else's\n"
    );
    assert!(
        snapshot.utm_calls.is_empty(),
        "no utmctl call may go out: {:?}",
        snapshot.utm_calls
    );
    assert!(
        snapshot_has_path(&snapshot.host_root, "notes/attempt-1.json"),
        "the standing note must stay"
    );
}

/// A note whose folder lies outside mvm's folder on the Mac is refused in today's words and changes nothing.
#[test]
fn refuses_a_folder_outside_the_host_root() {
    let setup = |sandbox: &Sandbox| {
        let outside_root: PathBuf = sandbox.host_root.with_extension("outside");
        let folder: String = format!("{}/attempt-1", outside_root.display());
        write_note_at(
            sandbox,
            "attempt-1",
            "yd-01",
            "ready",
            Some("uuid-1"),
            folder.as_str(),
        );
        fs::create_dir_all(Path::new(folder.as_str()))
            .expect("the outside folder must be creatable");
        write_key_folder(sandbox, "uuid-1");
    };
    let (snapshot, _sandbox) = check_both(
        "folder outside the root",
        &["destroy", "yd-01"],
        &setup,
        &[],
    );
    assert_eq!(snapshot.status, Some(1));
    assert!(
        snapshot.stderr.contains("does not lie below mvm's folder"),
        "stderr={:?}",
        snapshot.stderr
    );
    assert!(
        snapshot.utm_calls.is_empty(),
        "no utmctl call may go out: {:?}",
        snapshot.utm_calls
    );
    assert!(
        snapshot_has_path(&snapshot.host_root, "notes/attempt-1.json"),
        "the note must stay"
    );
}

/// A named host that names no host in the file is ignored by today's destroy,
/// which asks the one host offering the backend.
#[test]
fn ignores_a_named_host_like_todays_destroy() {
    let setup = |sandbox: &Sandbox| {
        setup_one_machine(sandbox, "yd-01", "attempt-1", "uuid-1", "started");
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

/// An explicit name reading is answered like today's program.
#[test]
fn answers_an_explicit_name_reading() {
    let setup = |sandbox: &Sandbox| {
        setup_one_machine(sandbox, "yd-01", "attempt-1", "uuid-1", "started");
    };
    let (snapshot, _sandbox) = check_both(
        "explicit name reading",
        &["destroy", "--by", "name", "yd-01"],
        &setup,
        &[],
    );
    assert_eq!(snapshot.status, Some(0));
    assert!(
        !snapshot_has_path(&snapshot.host_root, "notes/attempt-1.json"),
        "the note must be gone"
    );
}

/// A call with `--all` is handed over before any host is asked.
#[test]
fn hands_over_destroy_all_before_asking_the_host() {
    let sandbox: Sandbox = expect_handover(
        "destroy --all",
        &["destroy", "--all"],
        &|sandbox: &Sandbox| {
            setup_one_machine(sandbox, "yd-01", "attempt-1", "uuid-1", "started");
        },
        &[],
    );
    assert!(
        calls_of(&sandbox).is_empty(),
        "no host call may go out before the hand-over"
    );
    assert!(utm_calls_of(&sandbox).is_empty());
}

/// A verbose destroy is handed over before any host is asked.
#[test]
fn hands_over_a_verbose_destroy_before_asking_the_host() {
    let sandbox: Sandbox = expect_handover(
        "verbose destroy",
        &["--verbose", "destroy", "yd-01"],
        &|sandbox: &Sandbox| {
            setup_one_machine(sandbox, "yd-01", "attempt-1", "uuid-1", "started");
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
        &["destroy", "--by", "id", "uuid-1"],
        &|sandbox: &Sandbox| {
            setup_one_machine(sandbox, "yd-01", "attempt-1", "uuid-1", "started");
        },
        &[],
    );
    assert!(
        calls_of(&sandbox).is_empty(),
        "no host call may go out before the hand-over"
    );
}

/// A run-name reading is handed over before any host is asked.
#[test]
fn hands_over_a_run_name_reading_before_asking_the_host() {
    let sandbox: Sandbox = expect_handover(
        "run-name reading",
        &["destroy", "--by", "run-name", "yd-01"],
        &|sandbox: &Sandbox| {
            setup_one_machine(sandbox, "yd-01", "attempt-1", "uuid-1", "started");
        },
        &[],
    );
    assert!(
        calls_of(&sandbox).is_empty(),
        "no host call may go out before the hand-over"
    );
}

/// Several hosts offering the backend are handed over before any host is asked,
/// because today's program refuses that case in its own words.
#[test]
fn hands_over_several_hosts_before_asking_a_host() {
    let sandbox: Sandbox = expect_handover(
        "several hosts",
        &["destroy", "yd-01"],
        &|sandbox: &Sandbox| {
            fs::write(
                sandbox.hosts.as_path(),
                format!(
                    "{{\"hosts\":{{\"{HOST_ALIAS}\":{{\"backends\":[\"utm\"]}},\"other-mac\":{{\"backends\":[\"utm\"]}}}}}}"
                ),
            )
            .expect("the hosts file must be writable");
            setup_one_machine(sandbox, "yd-01", "attempt-1", "uuid-1", "started");
        },
        &[],
    );
    assert!(
        calls_of(&sandbox).is_empty(),
        "no host call may go out before the hand-over"
    );
    assert!(utm_calls_of(&sandbox).is_empty());
}

/// A malformed ssh command variable is handed over before any host is asked.
#[test]
fn hands_over_a_malformed_ssh_command_before_asking_the_host() {
    let sandbox: Sandbox = expect_handover(
        "malformed ssh command",
        &["destroy", "yd-01"],
        &|sandbox: &Sandbox| {
            setup_one_machine(sandbox, "yd-01", "attempt-1", "uuid-1", "started");
        },
        &[("MVM_HOST_SSH_COMMAND", "not json")],
    );
    assert!(
        calls_of(&sandbox).is_empty(),
        "no host call may go out before the hand-over"
    );
}

/// A malformed `utmctl` command variable is handed over before any host is asked.
#[test]
fn hands_over_a_malformed_utmctl_command_before_asking_the_host() {
    let sandbox: Sandbox = expect_handover(
        "malformed utmctl command",
        &["destroy", "yd-01"],
        &|sandbox: &Sandbox| {
            setup_one_machine(sandbox, "yd-01", "attempt-1", "uuid-1", "started");
        },
        &[("MVM_UTMCTL_COMMAND", "not json")],
    );
    assert!(
        calls_of(&sandbox).is_empty(),
        "no host call may go out before the hand-over"
    );
}

/// A starter machine's note is handed over after the notes read,
/// before any command that changes anything goes out,
/// because ending it shuts the guest down from inside over its own SSH.
#[test]
fn hands_over_a_starter_note_without_changing_the_machine() {
    let sandbox: Sandbox = expect_handover(
        "starter note",
        &["destroy", "yd-st"],
        &|sandbox: &Sandbox| {
            let folder: String = format!("{}/macos-yd-st-attempt-1", sandbox.host_root.display());
            write_note_at(
                sandbox,
                "attempt-1",
                "yd-st",
                "ready",
                Some("uuid-1"),
                folder.as_str(),
            );
            fs::create_dir_all(Path::new(folder.as_str()))
                .expect("the starter folder must be creatable");
            write_utm_row(sandbox, "uuid-1", "started", "mvm-yd-st");
        },
        &[],
    );
    assert!(
        sandbox.host_root.join("macos-yd-st-attempt-1").is_dir(),
        "the starter folder must still stand"
    );
    assert!(
        sandbox
            .host_root
            .join("notes")
            .join("attempt-1.json")
            .is_file(),
        "the note must still stand"
    );
    assert!(
        utm_calls_of(&sandbox).is_empty(),
        "no utmctl call may go out: {:?}",
        utm_calls_of(&sandbox)
    );
}
