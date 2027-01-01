//! What:
//!     Builds one disposable Podman stand-in world,
//!     runs both programs over matching worlds,
//!     and reads calls,
//!     container state and records back.
//! Why:
//!     Every case compares the Rust `create` answer with today's TypeScript program on the same world.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const makeSandbox = ...; const compareRuns = ...;
//! ```

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::os::unix::process::CommandExt as _;
use std::os::unix::process::ExitStatusExt as _;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Output,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};
use tempfile::{
    Builder,
    TempDir,
};

/// The built `mvm` binary under test.
pub const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// The trap `node` script's exit status,
/// chosen so only the trap can have produced it.
pub const TRAP_NODE_STATUS: i32 = 23;

/// One case's disposable folder and its stand-in state.
pub struct Sandbox {
    /// The root kept alive while the case runs.
    _root: TempDir,
    /// The home folder both programs read.
    pub home: PathBuf,
    /// The only folder on the Rust program's `PATH`.
    pub bin: PathBuf,
    /// The stand-in's state folder holding the call log and container state.
    pub state: PathBuf,
    /// The provider-record folder both programs read through `MVM_PROVIDER_RECORDS_DIR`.
    pub records: PathBuf,
    /// The folder with no `chromapm.lock.json` above it.
    pub nolock: PathBuf,
    /// The file the trap `node` writes when anything starts it.
    pub node_marker: PathBuf,
    /// The `MVM_PODMAN_COMMAND` JSON array naming the Podman stand-in.
    pub podman_command: String,
}

/// Find Node on this test process's `PATH`.
pub fn node_on_path() -> PathBuf {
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

/// The stand-in's JavaScript source,
/// written into each sandbox.
pub fn stand_in_source() -> &'static str {
    r#"const fs = require('node:fs');
const path = require('node:path');
const dir = process.env.MVM_FAKE_PODMAN_DIR;
const mode = process.env.MVM_FAKE_PODMAN_MODE || 'ok';
const args = process.argv.slice(2);
fs.appendFileSync(path.join(dir, 'calls.jsonl'), JSON.stringify(args) + '\n');
const stateFile = path.join(dir, 'state.json');
let state = { containers: [] };
try { state = JSON.parse(fs.readFileSync(stateFile, 'utf8')); } catch {}
function save() { fs.writeFileSync(stateFile, JSON.stringify(state)); }
function sleep(ms) { Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms); }
function hold(name) {
  fs.writeFileSync(path.join(dir, name), '');
  while (true) { sleep(50); }
}
function listed() {
  const filters = [];
  for (let i = 0; i < args.length - 1; i += 1) if (args[i] === '--filter') filters.push(args[i + 1]);
  return state.containers.filter((c) => filters.every((f) => {
    if (f === 'label=mvm=true') return c.Labels && c.Labels.mvm === 'true';
    if (f.startsWith('ancestor=')) return c.Image === f.slice('ancestor='.length);
    return true;
  }));
}
if (args[0] === 'ps') {
  if (mode === 'ps-fail') { process.stderr.write('Error: ps broken\n'); process.exit(125); }
  if (mode === 'concurrent') {
    const until = Date.now() + 10000;
    while (Date.now() < until) {
      const text = fs.readFileSync(path.join(dir, 'calls.jsonl'), 'utf8');
      if (text.split('\n').filter((l) => l.startsWith('["ps"')).length >= 2) break;
      sleep(5);
    }
  }
  if (mode === 'hold-ps') hold('holding-ps');
  process.stdout.write(JSON.stringify(listed()) + '\n');
  process.exit(0);
}
if (args[0] === 'create') {
  const name = args[args.indexOf('--name') + 1];
  if (mode === 'create-fail') { process.stderr.write('Error: no space left on device\n'); process.exit(125); }
  if (mode === 'create-kill') { process.stdout.write('partial answer\n'); process.kill(process.pid, 'SIGKILL'); }
  if (mode === 'hold-create') hold('holding-create');
  let lock = null;
  if (mode === 'concurrent') {
    const lockFile = path.join(dir, 'create.lock');
    const until = Date.now() + 10000;
    while (lock === null && Date.now() < until) {
      try { lock = fs.openSync(lockFile, 'wx'); }
      catch { sleep(5); }
    }
    try { state = JSON.parse(fs.readFileSync(stateFile, 'utf8')); } catch {}
  }
  if (state.containers.some((c) => c.Names.includes(name))) {
    if (lock !== null) { fs.closeSync(lock); fs.unlinkSync(path.join(dir, 'create.lock')); }
    process.stderr.write('Error: container name "' + name + '" already exists\n');
    process.exit(125);
  }
  const labels = {};
  for (let i = 0; i < args.length - 1; i += 1) if (args[i] === '--label') {
    const word = args[i + 1];
    const eq = word.indexOf('=');
    if (eq > 0) labels[word.slice(0, eq)] = word.slice(eq + 1);
  }
  const image = args[args.length - 2];
  state.containers.push({ Image: image, Labels: labels, Names: [name], State: 'created' });
  save();
  if (lock !== null) { fs.closeSync(lock); fs.unlinkSync(path.join(dir, 'create.lock')); }
  process.stdout.write('container-id\n');
  process.exit(0);
}
if (args[0] === 'start') {
  const name = args[1];
  if (mode === 'start-fail') { process.stderr.write('Error: start broke\n'); process.exit(125); }
  if (mode === 'hold-start') hold('holding-start');
  const found = state.containers.find((c) => c.Names.includes(name));
  if (found) found.State = 'running';
  save();
  if (mode === 'hold-start-after') hold('holding-start');
  process.exit(0);
}
if (args[0] === 'rm') {
  const name = args[args.length - 1];
  state.containers = state.containers.filter((c) => !c.Names.includes(name));
  save();
  process.exit(0);
}
process.exit(0);
"#
}

/// Build a sandbox with a trap `node` and one Podman stand-in script.
pub fn make_sandbox(
    prefix: &str,
    _mode: &str,
) -> Sandbox {
    let root: TempDir = Builder::new()
        .prefix(prefix)
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the sandbox must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let bin: PathBuf = root.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("the bin folder must be creatable");
    let state: PathBuf = root.path().join("podman-state");
    fs::create_dir_all(state.as_path()).expect("the state folder must be creatable");
    let records: PathBuf = root.path().join("provider-records");
    let nolock: PathBuf = root.path().join("no-lock");
    fs::create_dir_all(nolock.as_path()).expect("the no-lock folder must be creatable");
    let node_marker: PathBuf = root.path().join("node-started");
    let node_script: PathBuf = bin.join("node");
    fs::write(
        node_script.as_path(),
        format!(
            "#!/bin/sh\nprintf 'started\\n' >> \"{}\"\nprintf 'node-started\\n'\nexit {TRAP_NODE_STATUS}\n",
            node_marker.display()
        ),
    )
    .expect("the trap node must be writable");
    fs::set_permissions(node_script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the trap node must be executable");
    let node: PathBuf = node_on_path();
    let stand_in: PathBuf = bin.join("podman-stand-in.cjs");
    fs::write(stand_in.as_path(), stand_in_source()).expect("the stand-in must be writable");
    let encoded: String = serde_json::to_string(&[
        node.to_str().expect("the Node path must be UTF-8"),
        stand_in.to_str().expect("the stand-in path must be UTF-8"),
    ])
    .expect("the stand-in command must encode as JSON");
    return Sandbox {
        _root: root,
        home,
        bin,
        state,
        records,
        nolock,
        node_marker,
        podman_command: encoded,
    };
}

/// Build the command that runs one of the two programs.
pub fn program_command(
    program: &Path,
    words: &[&str],
    args: &[&str],
    sandbox: &Sandbox,
    mode: &str,
    extra_env: &[(&str, &str)],
) -> Command {
    let mut command = Command::new(program);
    command.args(words);
    command.args(["--backend", "podman"]);
    command.args(args);
    command.env_clear();
    command.env("HOME", sandbox.home.as_os_str());
    command.env("PATH", sandbox.bin.as_os_str());
    command.env("MVM_PODMAN_COMMAND", sandbox.podman_command.as_str());
    command.env("MVM_FAKE_PODMAN_DIR", sandbox.state.as_os_str());
    command.env("MVM_FAKE_PODMAN_MODE", mode);
    command.env("MVM_PROVIDER_RECORDS_DIR", sandbox.records.as_os_str());
    command.env("MVM_DEV_TOOLS_LOCK_ROOT", "/");
    for (name, value) in extra_env {
        command.env(name, value);
    }
    return crate::file_sink_off::with_file_sink_off(command);
}

/// Read the stand-in's call log as one word list per call.
pub fn calls_of(state: &Path) -> Vec<Vec<String>> {
    let text: String = fs::read_to_string(state.join("calls.jsonl")).unwrap_or_default();
    let mut calls: Vec<Vec<String>> = Vec::new();
    for line in text.lines() {
        if line.is_empty() {
            continue;
        }
        calls.push(
            serde_json::from_str::<Vec<String>>(line).expect("each call line must be a JSON array"),
        );
    }
    return calls;
}

/// Read one sandbox's container state text.
pub fn state_text(state: &Path) -> String {
    return fs::read_to_string(state.join("state.json")).unwrap_or_default();
}

/// Read every file under the provider-record folder as text.
pub fn records_snapshot(records: &Path) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = Vec::new();
    let Ok(entries) = fs::read_dir(records) else {
        return found;
    };
    for entry in entries {
        let Ok(item) = entry else {
            continue;
        };
        let name: String = item.file_name().to_string_lossy().into_owned();
        let text: String = fs::read_to_string(item.path()).unwrap_or_default();
        found.push((name, text));
    }
    found.sort();
    return found;
}

/// Replace each info line's time so two programs' logs compare.
pub fn normalized_info_times(text: &str) -> String {
    let mut out: String = String::new();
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

/// The TypeScript program's path.
pub fn cli_path() -> PathBuf {
    return fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
        .expect("the checkout's TypeScript program must resolve");
}

/// Run both programs over two sandboxes holding the same stand-in and compare their answers.
pub fn compare_runs(
    name: &str,
    args: &[&str],
    rust_sandbox: &Sandbox,
    ts_sandbox: &Sandbox,
    mode: &str,
    extra_env: &[(&str, &str)],
) -> Output {
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf = cli_path();
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let rust_output: Output =
        program_command(Path::new(BIN), &[], args, rust_sandbox, mode, extra_env)
            .output()
            .expect("the Rust program must start");
    assert!(
        !rust_sandbox.node_marker.exists(),
        "the Rust program must answer {name} without starting Node"
    );
    let ts_output: Output = program_command(
        node.as_path(),
        &[cli_text.as_str()],
        args,
        ts_sandbox,
        mode,
        extra_env,
    )
    .output()
    .expect("the TypeScript program must start");
    assert_eq!(
        rust_output.status.code(),
        ts_output.status.code(),
        "the two programs must exit alike for {name}; rust stderr={:?} ts stderr={:?}",
        String::from_utf8_lossy(rust_output.stderr.as_slice()),
        String::from_utf8_lossy(ts_output.stderr.as_slice()),
    );
    assert_eq!(
        normalized_info_times(&String::from_utf8_lossy(rust_output.stdout.as_slice())),
        normalized_info_times(&String::from_utf8_lossy(ts_output.stdout.as_slice())),
        "the two programs must print the same standard output for {name}"
    );
    assert_eq!(
        String::from_utf8_lossy(rust_output.stderr.as_slice()),
        String::from_utf8_lossy(ts_output.stderr.as_slice()),
        "the two programs must print the same standard error for {name}"
    );
    assert_eq!(
        calls_of(rust_sandbox.state.as_path()),
        calls_of(ts_sandbox.state.as_path()),
        "both programs must make the same Podman calls for {name}"
    );
    assert_eq!(
        state_text(rust_sandbox.state.as_path()),
        state_text(ts_sandbox.state.as_path()),
        "both programs must leave the same container state for {name}"
    );
    assert_eq!(
        records_snapshot(rust_sandbox.records.as_path()),
        records_snapshot(ts_sandbox.records.as_path()),
        "both programs must leave the same records for {name}"
    );
    return rust_output;
}

/// Build two sandboxes with the same stand-in and compare both programs over them.
pub fn check_both(
    name: &str,
    args: &[&str],
    mode: &str,
    prestate: &str,
    extra_env: &[(&str, &str)],
) -> Output {
    let rust_sandbox: Sandbox = make_sandbox("mvm-podman-create-", mode);
    let ts_sandbox: Sandbox = make_sandbox("mvm-podman-create-ts-", mode);
    if !prestate.is_empty() {
        fs::write(rust_sandbox.state.join("state.json").as_path(), prestate)
            .expect("the Rust world state must be writable");
        fs::write(ts_sandbox.state.join("state.json").as_path(), prestate)
            .expect("the TypeScript world state must be writable");
    }
    return compare_runs(name, args, &rust_sandbox, &ts_sandbox, mode, extra_env);
}

/// Run the Rust program with the trap `node` on PATH and require a hand-over before Podman.
pub fn expect_handover(
    name: &str,
    args: &[&str],
    extra_env: &[(&str, &str)],
) -> Output {
    let sandbox: Sandbox = make_sandbox("mvm-podman-create-handover-", "ok");
    let output: Output = program_command(Path::new(BIN), &[], args, &sandbox, "ok", extra_env)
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
    assert_eq!(
        String::from_utf8_lossy(output.stdout.as_slice()),
        "node-started\n",
        "no line may print before the hand-over for {name}"
    );
    return output;
}

/// Count the containers in one sandbox's state file.
pub fn container_count(state: &Path) -> usize {
    let text: String = state_text(state);
    if text.is_empty() {
        return 0;
    }
    let value: serde_json::Value = serde_json::from_str(text.as_str()).unwrap_or_default();
    return value
        .get("containers")
        .and_then(serde_json::Value::as_array)
        .map(|rows| rows.len())
        .unwrap_or(0);
}

/// Spawn one program in its own process group and wait for the stand-in's hold file.
pub fn spawn_held(
    mut command: Command,
    sandbox: &Sandbox,
    hold_file: &str,
) -> Child {
    command.process_group(0);
    let child: Child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("the program must start");
    let marker: PathBuf = sandbox.state.join(hold_file);
    let deadline: Instant = Instant::now() + Duration::from_secs(15);
    while Instant::now() < deadline && !marker.exists() {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(marker.exists(), "the stand-in must reach {hold_file}");
    return child;
}

/// Wait for a child with a deadline and answer the signal number that ended it.
pub fn wait_for_signal(child: &mut Child) -> i32 {
    let deadline: Instant = Instant::now() + Duration::from_secs(15);
    while Instant::now() < deadline {
        if let Some(status) = child.try_wait().expect("the child status must be readable") {
            return status
                .signal()
                .expect("the stopped program must have died by the signal sent");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("the signaled program did not end before its deadline");
}

/// Send one signal to a started program's whole process group.
pub fn signal_group(
    pid: u32,
    signal: i32,
) {
    // SAFETY: `kill` only sends a signal to the process group this test started.
    let result = unsafe { libc::kill(-(pid as i32), signal) };
    assert_eq!(result, 0, "the process group must accept signal {signal}");
}
