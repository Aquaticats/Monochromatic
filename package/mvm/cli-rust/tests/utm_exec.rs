//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend utm exec <name> -- <command…>` on a Linux guest,
//!     over the TypeScript tests' SSH stand-ins and made-up Mac state,
//!     comparing both programs' streams,
//!     exit status and calls in order.
//! Why:
//!     The Rust program runs the guest command itself without starting Node,
//!     keeps today's words,
//!     host calls and statuses,
//!     and hands over whole before the guest is reached when a case needs another way in.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // utm-exec.test.ts: write two identical stand-in worlds, run both programs, compare outputs and calls.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the trap script, signals and the stand-in's execute bit are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;
/// Import the real home folder helper for a short runtime folder.
use monochromatic_empty_home::real_home_path;

/// Import the JSON value type that writes the stand-in's world.
use serde_json::Value;
/// Import the filesystem calls that build the sandbox and read the call log.
use std::fs;
/// Import `PermissionsExt` to make the trap `node` script and stand-ins executable.
use std::os::unix::fs::PermissionsExt as _;
/// Import `ExitStatusExt` to read the signal that ended a program.
use std::os::unix::process::ExitStatusExt as _;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder and its stream handles.
use std::process::{
    Command,
    Output,
    Stdio,
};
/// Import the thread pause between looks at a pause gate.
use std::thread;
/// Import the clock types for the bounded waits.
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

/// The made-up SSH alias every sandbox uses.
const HOST_ALIAS: &str = "made-up-mac";

/// The machine name every ordinary case runs its command in.
const MACHINE: &str = "yd-01";

/// The UTM identifier the machine's note carries.
const UUID: &str = "uuid-1";

/// The guest address UTM answers for the machine.
const ADDRESS: &str = "192.0.2.10";

/// One case's disposable Mac world,
/// its home,
/// the trap `node`,
/// and the stand-in commands.
struct Sandbox {
    /// The root kept alive while the case runs.
    _root: TempDir,
    /// The home folder both programs read.
    home: PathBuf,
    /// The only folder on both programs' `PATH`,
    /// holding the trap `node`.
    bin: PathBuf,
    /// The stand-in host SSH state folder.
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
    /// The `MVM_HOST_SSH_COMMAND` JSON array naming the host stand-in.
    ssh_command: String,
    /// The `MVM_UTMCTL_COMMAND` JSON array naming the `utmctl` stand-in.
    utmctl_command: String,
    /// The `MVM_UTM_SSH_COMMAND` JSON array naming the guest SSH stand-in.
    guest_ssh_command: String,
}

/// One note to write into a sandbox's host root.
struct Note<'a> {
    /// Identifier of the create attempt.
    attempt: &'a str,
    /// Machine name without mvm's prefix.
    name: &'a str,
    /// Computer that wrote the note.
    computer: &'a str,
    /// `ready` or `making`.
    state: &'a str,
    /// Machine identifier when the note carries one.
    machine_id: Option<&'a str>,
    /// Starter folder kind prefix,
    /// `macos` or `windows`,
    /// when the note folder names one.
    folder_prefix: Option<&'a str>,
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

/// The guest SSH stand-in script both programs start.
/// What:
///     It logs its arguments as a JSON array and plays the scenario file's output,
///     delay,
///     pause,
///     and status.
/// Why:
///     Each case scripts the guest's answer and the timing of its streams without a real machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standIn = `const fs = require('node:fs'); ...`;
/// ```
const GUEST_SSH_STAND_IN: &str = r#"
const fs = require('node:fs');
const path = require('node:path');
const state = process.env.MVM_FAKE_SSH_DIR;
const args = process.argv.slice(2);
fs.appendFileSync(path.join(state, 'guest-calls.jsonl'), JSON.stringify(args) + '\n');
const scenario = JSON.parse(fs.readFileSync(path.join(state, 'guest-scenario.json'), 'utf8'));
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
async function main() {
  if (scenario.earlyStdout) process.stdout.write(scenario.earlyStdout);
  if (scenario.earlyStderr) process.stderr.write(scenario.earlyStderr);
  if (scenario.startedFile) fs.writeFileSync(path.join(state, scenario.startedFile), '');
  if (scenario.delayMs) await sleep(scenario.delayMs);
  if (scenario.startFile) fs.writeFileSync(path.join(state, scenario.startFile), '');
  if (scenario.holdMs) {
    const started = Date.now();
    while ((Date.now() - started) < scenario.holdMs) {
      if (scenario.releaseFile && fs.existsSync(path.join(state, scenario.releaseFile))) break;
      await sleep(20);
    }
  }
  if (scenario.stdout) process.stdout.write(scenario.stdout);
  if (scenario.stderr) process.stderr.write(scenario.stderr);
  if (scenario.doneFile) fs.writeFileSync(path.join(state, scenario.doneFile), '');
  process.exitCode = scenario.exitCode ?? 0;
}
main();
"#;

/// Build one sandbox with a trap `node`,
/// a hosts file,
/// a `utmctl` stand-in answering an address,
/// and a guest SSH stand-in.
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
    fs::write(state.join("guest-scenario.json").as_path(), "{}")
        .expect("the guest scenario must be writable");
    fs::write(
        state.join("ip-address-answer").as_path(),
        format!("{ADDRESS}\n"),
    )
    .expect("the address answer must be writable");
    let utm_calls: PathBuf = root.path().join("utm-calls.txt");
    let utmctl_script: PathBuf = root.path().join("utmctl-stand-in.sh");
    fs::write(
        utmctl_script.as_path(),
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nif [ \"$1\" = list ]; then\n  printf 'UUID Status Name\\n'\nelif [ \"$1\" = ip-address ]; then\n  status=0\n  if [ -f '{state}/ip-address-status' ]; then status=$(cat '{state}/ip-address-status'); fi\n  if [ \"$status\" != 0 ]; then\n    printf 'no such machine\\n' >&2\n    exit \"$status\"\n  fi\n  cat '{state}/ip-address-answer'\nelse\n  printf 'unexpected utmctl call: %s\\n' \"$*\" >&2\n  exit 1\nfi\n",
            utm_calls.display(),
            state = state.display()
        ),
    )
    .expect("the utmctl stand-in must be writable");
    fs::set_permissions(utmctl_script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the utmctl stand-in must be executable");
    let runtime_parent: PathBuf = real_home_path("temp/agent");
    fs::create_dir_all(runtime_parent.as_path()).expect("the runtime parent must be creatable");
    let runtime_dir: TempDir = Builder::new()
        .prefix("utm-")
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
    let hosts_text: String = format!(
        "{{\n  // made-up comment\n  \"hosts\":{{\"{HOST_ALIAS}\":{{\"backends\":[\"utm\"]}}}}\n}}\n"
    );
    fs::write(hosts.as_path(), hosts_text).expect("the hosts file must be writable");
    let host_stand_in: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/src/backend/hosts/fixture.ssh-stand-in.ts");
    let ssh_words: Vec<String> = vec![
        node.to_str()
            .expect("the Node path must be UTF-8")
            .to_owned(),
        host_stand_in
            .to_str()
            .expect("the host stand-in path must be UTF-8")
            .to_owned(),
    ];
    let ssh_command: String =
        serde_json::to_string(&ssh_words).expect("the host stand-in must encode as JSON");
    let utmctl_words: Vec<String> = vec![
        String::from("sh"),
        utmctl_script
            .to_str()
            .expect("the utmctl script path must be UTF-8")
            .to_owned(),
    ];
    let utmctl_command: String =
        serde_json::to_string(&utmctl_words).expect("the utmctl command must encode as JSON");
    let guest_script: PathBuf = root.path().join("guest-ssh-stand-in.cjs");
    fs::write(guest_script.as_path(), GUEST_SSH_STAND_IN)
        .expect("the guest stand-in must be writable");
    let guest_words: Vec<String> = vec![
        node.to_str()
            .expect("the Node path must be UTF-8")
            .to_owned(),
        guest_script
            .to_str()
            .expect("the guest script path must be UTF-8")
            .to_owned(),
    ];
    let guest_ssh_command: String =
        serde_json::to_string(&guest_words).expect("the guest command must encode as JSON");
    return Sandbox {
        _root: root,
        home,
        bin,
        state,
        records,
        hosts,
        host_root,
        utm_data,
        utm_calls,
        runtime,
        _runtime: runtime_dir,
        node_marker,
        node_args,
        ssh_command,
        utmctl_command,
        guest_ssh_command,
    };
}

/// Write one note file into a sandbox's host root.
fn write_note(
    sandbox: &Sandbox,
    note: &Note,
) {
    let folder: String = match note.folder_prefix {
        Some(prefix) => format!(
            "{}/{prefix}-{}-{}",
            sandbox.host_root.display(),
            note.name,
            note.attempt
        ),
        None => format!("{}/{}", sandbox.host_root.display(), note.attempt),
    };
    write_note_at(sandbox, note, folder.as_str());
}

/// Write one note file naming the given attempt folder.
fn write_note_at(
    sandbox: &Sandbox,
    note: &Note,
    folder: &str,
) {
    let notes_folder: PathBuf = sandbox.host_root.join("notes");
    fs::create_dir_all(notes_folder.as_path()).expect("the notes folder must be creatable");
    let mut object = serde_json::Map::new();
    object.insert("attempt".to_owned(), Value::from(note.attempt));
    object.insert("backend".to_owned(), Value::from("utm"));
    object.insert("computer".to_owned(), Value::from(note.computer));
    object.insert("createdAt".to_owned(), Value::from("2027-01-01T00:00:00Z"));
    object.insert("folder".to_owned(), Value::from(folder));
    object.insert("name".to_owned(), Value::from(note.name));
    object.insert("pid".to_owned(), Value::from(1));
    object.insert("state".to_owned(), Value::from(note.state));
    if let Some(id) = note.machine_id {
        object.insert("machineId".to_owned(), Value::from(id));
    }
    let path: PathBuf = notes_folder.join(format!("{}.json", note.attempt));
    let text: String = Value::Object(object).to_string();
    fs::write(path.as_path(), format!("{text}\n")).expect("the note file must be writable");
}

/// Write the standard ready Linux note and the ordinary guest answer.
fn write_linux_machine(sandbox: &Sandbox) {
    write_note(
        sandbox,
        &Note {
            attempt: "attempt-1",
            name: MACHINE,
            computer: "computer-one",
            state: "ready",
            machine_id: Some(UUID),
            folder_prefix: None,
        },
    );
}

/// Write the guest scenario file.
fn write_guest_scenario(
    sandbox: &Sandbox,
    scenario: &str,
) {
    fs::write(
        sandbox.state.join("guest-scenario.json").as_path(),
        scenario,
    )
    .expect("the guest scenario must be writable");
}

/// Write the stand-in host's world file with an optional mode.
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
        .expect("the host world file must be writable");
}

/// Write the stand-in host's world file pausing the first call carrying the given text.
fn write_world_pause(
    sandbox: &Sandbox,
    pause_contains: &str,
) {
    let path: PathBuf = sandbox.state.join(format!("{HOST_ALIAS}.json"));
    let mut object = serde_json::Map::new();
    object.insert("pauseContains".to_owned(), Value::from(pause_contains));
    object.insert(
        "pauseReached".to_owned(),
        Value::from(
            sandbox
                .state
                .join("pause-reached")
                .to_string_lossy()
                .into_owned(),
        ),
    );
    object.insert(
        "pauseRelease".to_owned(),
        Value::from(
            sandbox
                .state
                .join("pause-release")
                .to_string_lossy()
                .into_owned(),
        ),
    );
    fs::write(path.as_path(), Value::Object(object).to_string())
        .expect("the host world file must be writable");
}

/// Build the command that runs one of the two programs.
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
    command.env("MVM_UTM_SSH_COMMAND", sandbox.guest_ssh_command.as_str());
    command.env("MVM_PROVIDER_RECORDS_DIR", sandbox.records.as_os_str());
    command.env("MONOCHROMATIC_WARN", "false");
    for (name, value) in extra_env {
        command.env(name, value);
    }
    return file_sink_off::with_file_sink_off(command);
}

/// Run the Rust program over one sandbox and assert it started no Node.
fn run_rust(
    args: &[&str],
    sandbox: &Sandbox,
    extra_env: &[(&str, &str)],
) -> Output {
    let output: Output = program_command(Path::new(BIN), &[], args, sandbox, extra_env)
        .output()
        .expect("the Rust program must start");
    assert!(
        !sandbox.node_marker.exists(),
        "the Rust program must answer {args:?} without starting Node; trap args: {}",
        fs::read_to_string(sandbox.node_args.as_path()).unwrap_or_default()
    );
    return output;
}

/// Run today's TypeScript program over one sandbox.
fn run_typescript(
    args: &[&str],
    sandbox: &Sandbox,
    extra_env: &[(&str, &str)],
) -> Output {
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path.to_string_lossy().into_owned();
    return program_command(
        node.as_path(),
        &[cli_text.as_str()],
        args,
        sandbox,
        extra_env,
    )
    .output()
    .expect("the TypeScript program must start");
}

/// Read the host stand-in's call log without its wall-clock stamp.
fn recorded_host_calls(sandbox: &Sandbox) -> Vec<Value> {
    let path: PathBuf = sandbox.state.join("calls.jsonl");
    let text: String = fs::read_to_string(path.as_path()).unwrap_or_default();
    let mut calls: Vec<Value> = Vec::new();
    for line in text.lines() {
        if line.is_empty() {
            continue;
        }
        let mut value: Value =
            serde_json::from_str(line).expect("each host call line must be JSON");
        if let Some(object) = value.as_object_mut() {
            object.remove("at");
        }
        calls.push(value);
    }
    return calls;
}

/// Read the calls the stand-in `utmctl` recorded.
fn recorded_utm_calls(sandbox: &Sandbox) -> Vec<String> {
    let text: String = fs::read_to_string(sandbox.utm_calls.as_path()).unwrap_or_default();
    return text.lines().map(str::to_owned).collect();
}

/// Read the calls the guest SSH stand-in recorded.
fn recorded_guest_calls(sandbox: &Sandbox) -> Vec<Vec<String>> {
    let path: PathBuf = sandbox.state.join("guest-calls.jsonl");
    let text: String = fs::read_to_string(path.as_path()).unwrap_or_default();
    let mut calls: Vec<Vec<String>> = Vec::new();
    for line in text.lines() {
        if line.is_empty() {
            continue;
        }
        calls.push(
            serde_json::from_str::<Vec<String>>(line)
                .expect("each guest call line must be a JSON array"),
        );
    }
    return calls;
}

/// Replace the sandbox's own path in one guest call word so two runs compare alike.
fn normalized_guest_calls(sandbox: &Sandbox) -> Vec<Vec<String>> {
    let root: String = sandbox
        ._root
        .path()
        .to_str()
        .expect("the sandbox path must be UTF-8")
        .to_owned();
    let mut calls: Vec<Vec<String>> = recorded_guest_calls(sandbox);
    for call in calls.iter_mut() {
        for word in call.iter_mut() {
            *word = word.replace(root.as_str(), "<sandbox>");
        }
    }
    return calls;
}

/// Compare both programs over two identical fresh sandboxes.
fn check_both<F: Fn(&Sandbox)>(
    name: &str,
    prefix: &str,
    args: &[&str],
    setup: F,
    extra_env: &[(&str, &str)],
) -> (Output, Sandbox, Output, Sandbox) {
    let node: PathBuf = node_on_path();
    let rust_sandbox: Sandbox = make_sandbox(prefix, node.as_path());
    setup(&rust_sandbox);
    let rust_output: Output = run_rust(args, &rust_sandbox, extra_env);
    let ts_sandbox: Sandbox = make_sandbox(prefix, node.as_path());
    setup(&ts_sandbox);
    let ts_output: Output = run_typescript(args, &ts_sandbox, extra_env);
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
        recorded_host_calls(&rust_sandbox),
        recorded_host_calls(&ts_sandbox),
        "both programs must make the same host SSH calls in order for {name}"
    );
    assert_eq!(
        recorded_utm_calls(&rust_sandbox),
        recorded_utm_calls(&ts_sandbox),
        "both programs must make the same utmctl calls in order for {name}"
    );
    assert_eq!(
        normalized_guest_calls(&rust_sandbox),
        normalized_guest_calls(&ts_sandbox),
        "both programs must make the same guest SSH calls in order for {name}"
    );
    return (rust_output, rust_sandbox, ts_output, ts_sandbox);
}

/// Run one program until its stand-in pauses,
/// call the given change and release it.
fn run_program_paused<F: FnOnce()>(
    program: &Path,
    words: &[&str],
    args: &[&str],
    sandbox: &Sandbox,
    extra_env: &[(&str, &str)],
    during_pause: F,
) -> Output {
    let mut child = program_command(program, words, args, sandbox, extra_env)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the program must start");
    let reached: PathBuf = sandbox.state.join("pause-reached");
    let release: PathBuf = sandbox.state.join("pause-release");
    let deadline: Instant = Instant::now() + Duration::from_secs(20);
    loop {
        if reached.exists() {
            break;
        }
        if child
            .try_wait()
            .expect("the program state must be readable")
            .is_some()
        {
            return child
                .wait_with_output()
                .expect("the program answer must be readable");
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            panic!("the stand-in pause was not reached for {args:?}");
        }
        thread::sleep(Duration::from_millis(10));
    }
    during_pause();
    fs::write(release.as_path(), "go").expect("the pause release must be writable");
    return child
        .wait_with_output()
        .expect("the program answer must be readable");
}

/// Compare both programs over two fresh sandboxes whose Mac connection breaks after the notes are read.
fn check_both_paused<F: Fn(&Sandbox), G: Fn(&Sandbox)>(
    name: &str,
    prefix: &str,
    args: &[&str],
    setup: F,
    during_pause: G,
    extra_env: &[(&str, &str)],
) -> (Output, Sandbox, Output, Sandbox) {
    let node: PathBuf = node_on_path();
    let rust_sandbox: Sandbox = make_sandbox(prefix, node.as_path());
    setup(&rust_sandbox);
    let rust_output: Output =
        run_program_paused(Path::new(BIN), &[], args, &rust_sandbox, extra_env, || {
            during_pause(&rust_sandbox)
        });
    assert!(!rust_sandbox.node_marker.exists());
    let ts_sandbox: Sandbox = make_sandbox(prefix, node.as_path());
    setup(&ts_sandbox);
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path.to_string_lossy().into_owned();
    let ts_output: Output = run_program_paused(
        node.as_path(),
        &[cli_text.as_str()],
        args,
        &ts_sandbox,
        extra_env,
        || during_pause(&ts_sandbox),
    );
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
        recorded_host_calls(&rust_sandbox),
        recorded_host_calls(&ts_sandbox),
        "both programs must make the same host SSH calls in order for {name}"
    );
    return (rust_output, rust_sandbox, ts_output, ts_sandbox);
}

/// Run the Rust program with the trap `node` on PATH and require a hand-over.
fn expect_handover<F: Fn(&Sandbox)>(
    name: &str,
    prefix: &str,
    args: &[&str],
    setup: F,
    extra_env: &[(&str, &str)],
    host_calls_before: usize,
    utm_calls_before: usize,
) -> Sandbox {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox(prefix, node.as_path());
    setup(&sandbox);
    let output: Output = program_command(Path::new(BIN), &[], args, &sandbox, extra_env)
        .output()
        .expect("the Rust program must start");
    assert_eq!(
        output.status.code(),
        Some(TRAP_NODE_STATUS),
        "the Rust program must hand over to Node for {name}; stderr={:?}",
        String::from_utf8_lossy(output.stderr.as_slice()),
    );
    assert!(
        sandbox.node_marker.exists(),
        "the Rust program must start Node for {name}"
    );
    assert_eq!(
        recorded_host_calls(&sandbox).len(),
        host_calls_before,
        "the Rust program must make only {host_calls_before} host SSH calls before handing over for {name}"
    );
    assert_eq!(
        recorded_utm_calls(&sandbox).len(),
        utm_calls_before,
        "the Rust program must make only {utm_calls_before} utmctl calls before handing over for {name}"
    );
    assert!(
        normalized_guest_calls(&sandbox).is_empty(),
        "the Rust program must not reach the guest before handing over for {name}"
    );
    return sandbox;
}

/// A Linux guest's command runs with both streams apart and its own status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('runs the command and keeps its streams and status', () => { ... });
/// ```
#[test]
fn runs_the_command_and_keeps_its_streams_and_status() {
    let setup = |sandbox: &Sandbox| {
        write_linux_machine(sandbox);
        write_guest_scenario(
            sandbox,
            "{\"stdout\":\"out-line\\n\",\"stderr\":\"err-line\\n\",\"exitCode\":0}",
        );
    };
    let (rust_output, rust_sandbox, _ts_output, _ts_sandbox) = check_both(
        "a command with both streams",
        "mvm-utm-exec-streams-",
        &["exec", MACHINE, "--", "uname -a"],
        setup,
        &[],
    );
    assert_eq!(rust_output.status.code(), Some(0));
    assert_eq!(rust_output.stdout.as_slice(), b"out-line\n");
    assert_eq!(rust_output.stderr.as_slice(), b"err-line\n");
    assert_eq!(
        recorded_utm_calls(&rust_sandbox),
        vec![format!("ip-address {UUID}")],
        "the address question names the note's identifier"
    );
    let guest_calls: Vec<Vec<String>> = normalized_guest_calls(&rust_sandbox);
    assert_eq!(guest_calls.len(), 1, "one guest SSH call must be logged");
    let words: &Vec<String> = &guest_calls[0];
    assert_eq!(
        words,
        &vec![
            String::from("-i"),
            format!(
                "{}/keys/{UUID}/id_ed25519",
                rust_sandbox
                    .utm_data
                    .to_str()
                    .expect("the utm data path must be UTF-8")
                    .replace(
                        rust_sandbox
                            ._root
                            .path()
                            .to_str()
                            .expect("the sandbox path must be UTF-8"),
                        "<sandbox>"
                    )
            ),
            String::from("-J"),
            String::from(HOST_ALIAS),
            String::from("-o"),
            String::from("BatchMode=yes"),
            String::from("-o"),
            String::from("StrictHostKeyChecking=no"),
            String::from("-o"),
            String::from("UserKnownHostsFile=/dev/null"),
            String::from("-o"),
            String::from("ConnectTimeout=10"),
            String::from("-l"),
            String::from("mvm"),
            String::from(ADDRESS),
            String::from("uname -a"),
        ]
    );
}

/// One word stays the whole shell line while several words are quoted one by one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands one word whole and quotes several words', () => { ... });
/// ```
#[test]
fn hands_words_to_the_guest_shell_as_today() {
    let setup = |sandbox: &Sandbox| {
        write_linux_machine(sandbox);
        write_guest_scenario(sandbox, "{\"stdout\":\"\",\"stderr\":\"\",\"exitCode\":0}");
    };
    let (_whole, whole_sandbox, _ts_whole, _ts_whole_sandbox) = check_both(
        "one word as the whole shell line",
        "mvm-utm-exec-one-word-",
        &["exec", MACHINE, "--", "grep MemTotal /proc/meminfo; nproc"],
        setup,
        &[],
    );
    assert_eq!(
        normalized_guest_calls(&whole_sandbox)[0].last(),
        Some(&String::from("grep MemTotal /proc/meminfo; nproc"))
    );
    let (_several, several_sandbox, _ts_several, _ts_several_sandbox) = check_both(
        "several words with quotes and line breaks",
        "mvm-utm-exec-several-words-",
        &[
            "exec",
            MACHINE,
            "--",
            "printf",
            "%s\\n",
            "a b",
            "it's",
            "",
            "line\nbreak",
            "\"dq\"",
        ],
        setup,
        &[],
    );
    assert_eq!(
        normalized_guest_calls(&several_sandbox)[0].last(),
        Some(&String::from(
            "'printf' '%s\\n' 'a b' 'it'\\''s' '' 'line\nbreak' '\"dq\"'"
        ))
    );
}

/// The guest's failing exit status becomes this program's exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('keeps the exit status the guest reported', () => { ... });
/// ```
#[test]
fn keeps_a_failing_exit_status() {
    for status in [1, 7, 255] {
        let setup = |sandbox: &Sandbox| {
            write_linux_machine(sandbox);
            write_guest_scenario(
                sandbox,
                format!(
                    "{{\"stdout\":\"partial\\n\",\"stderr\":\"bad\\n\",\"exitCode\":{status}}}"
                )
                .as_str(),
            );
        };
        let (rust_output, _rust_sandbox, _ts_output, _ts_sandbox) = check_both(
            "a failing guest status",
            "mvm-utm-exec-failing-",
            &["exec", MACHINE, "--", "false"],
            setup,
            &[],
        );
        assert_eq!(rust_output.status.code(), Some(status));
    }
}

/// Output that arrives in pieces before the command ends is kept whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('keeps output that arrives before the command ends', () => { ... });
/// ```
#[test]
fn keeps_output_that_arrives_before_the_command_ends() {
    let setup = |sandbox: &Sandbox| {
        write_linux_machine(sandbox);
        write_guest_scenario(
            sandbox,
            "{\"earlyStdout\":\"first-out\\n\",\"earlyStderr\":\"first-err\\n\",\"delayMs\":150,\"stdout\":\"second-out\\n\",\"stderr\":\"second-err\\n\",\"exitCode\":0}",
        );
    };
    let (rust_output, _rust_sandbox, _ts_output, _ts_sandbox) = check_both(
        "output arriving before the end",
        "mvm-utm-exec-early-output-",
        &["exec", MACHINE, "--", "true"],
        setup,
        &[],
    );
    assert_eq!(rust_output.status.code(), Some(0));
    assert_eq!(rust_output.stdout.as_slice(), b"first-out\nsecond-out\n");
    assert_eq!(rust_output.stderr.as_slice(), b"first-err\nsecond-err\n");
}

/// Ctrl-C sent to the started program alone ends both programs by SIGINT,
/// without printing the output already captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ends by sigint when the started program only is signalled', () => { ... });
/// ```
#[test]
fn ends_by_sigint_when_the_started_program_only_is_signalled() {
    let setup = |sandbox: &Sandbox| {
        write_linux_machine(sandbox);
        write_guest_scenario(
            sandbox,
            "{\"earlyStdout\":\"early\\n\",\"startedFile\":\"guest-started\",\"releaseFile\":\"guest-release\",\"doneFile\":\"guest-done\",\"holdMs\":5000,\"exitCode\":0}",
        );
    };
    let node: PathBuf = node_on_path();
    let rust_sandbox: Sandbox = make_sandbox("mvm-utm-exec-signal-", node.as_path());
    setup(&rust_sandbox);
    let ts_sandbox: Sandbox = make_sandbox("mvm-utm-exec-signal-ts-", node.as_path());
    setup(&ts_sandbox);
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path.to_string_lossy().into_owned();
    let args: [&str; 4] = ["exec", MACHINE, "--", "hold"];
    let mut rust_child = program_command(Path::new(BIN), &[], args.as_slice(), &rust_sandbox, &[])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the Rust program must start");
    let mut ts_child = program_command(
        node.as_path(),
        &[cli_text.as_str()],
        args.as_slice(),
        &ts_sandbox,
        &[],
    )
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .expect("the TypeScript program must start");
    let deadline: Instant = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline
        && !(rust_sandbox.state.join("guest-started").exists()
            && ts_sandbox.state.join("guest-started").exists())
    {
        if rust_child
            .try_wait()
            .expect("the Rust child status must be readable")
            .is_some()
            && ts_child
                .try_wait()
                .expect("the TypeScript child status must be readable")
                .is_some()
        {
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    assert!(
        rust_sandbox.state.join("guest-started").exists(),
        "the Rust program must have started the guest SSH command"
    );
    assert!(
        ts_sandbox.state.join("guest-started").exists(),
        "the TypeScript program must have started the guest SSH command"
    );
    let rust_result = unsafe { libc::kill(rust_child.id() as i32, libc::SIGINT) };
    let ts_result = unsafe { libc::kill(ts_child.id() as i32, libc::SIGINT) };
    assert_eq!(rust_result, 0);
    assert_eq!(ts_result, 0);
    let rust_output: Output = rust_child
        .wait_with_output()
        .expect("the Rust program must end");
    let ts_output: Output = ts_child
        .wait_with_output()
        .expect("the TypeScript program must end");
    assert_eq!(rust_output.status.signal(), Some(libc::SIGINT));
    assert_eq!(ts_output.status.signal(), Some(libc::SIGINT));
    assert!(
        rust_output.stdout.is_empty() && rust_output.stderr.is_empty(),
        "the Rust program must not print captured output before the command ends"
    );
    assert!(
        ts_output.stdout.is_empty() && ts_output.stderr.is_empty(),
        "the TypeScript program must not print captured output before the command ends"
    );
    fs::write(rust_sandbox.state.join("guest-release").as_path(), "")
        .expect("the Rust guest release must be writable");
    fs::write(ts_sandbox.state.join("guest-release").as_path(), "")
        .expect("the TypeScript guest release must be writable");
    let done_deadline: Instant = Instant::now() + Duration::from_secs(10);
    while Instant::now() < done_deadline
        && !(rust_sandbox.state.join("guest-done").exists()
            && ts_sandbox.state.join("guest-done").exists())
    {
        thread::sleep(Duration::from_millis(20));
    }
    assert!(
        rust_sandbox.state.join("guest-done").exists(),
        "the Rust guest command must finish after the hold is released"
    );
    assert!(
        ts_sandbox.state.join("guest-done").exists(),
        "the TypeScript guest command must finish after the hold is released"
    );
    assert!(!rust_sandbox.node_marker.exists(), "no Node may start");
}

/// A machine that is off or gone keeps the guest client's words and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers a machine that is off or gone', () => { ... });
/// ```
#[test]
fn answers_a_machine_that_is_off_or_gone() {
    let setup = |sandbox: &Sandbox| {
        write_linux_machine(sandbox);
        write_guest_scenario(
            sandbox,
            "{\"stdout\":\"\",\"stderr\":\"ssh: connect to host 192.0.2.10 port 22: Connection refused\\r\\n\",\"exitCode\":255}",
        );
    };
    let (rust_output, _rust_sandbox, _ts_output, _ts_sandbox) = check_both(
        "a machine that is off or gone",
        "mvm-utm-exec-off-",
        &["exec", MACHINE, "--", "true"],
        setup,
        &[],
    );
    assert_eq!(rust_output.status.code(), Some(255));
    assert_eq!(
        rust_output.stderr.as_slice(),
        b"ssh: connect to host 192.0.2.10 port 22: Connection refused\r\n"
    );
}

/// A name no note carries keeps today's lookup refusal and asks no guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses a name no note names', () => { ... });
/// ```
#[test]
fn refuses_a_name_no_note_names() {
    let setup = |_sandbox: &Sandbox| {};
    let (rust_output, rust_sandbox, _ts_output, _ts_sandbox) = check_both(
        "a name no note names",
        "mvm-utm-exec-no-note-",
        &["exec", "nobody", "--", "true"],
        setup,
        &[],
    );
    assert_eq!(rust_output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(rust_output.stderr.as_slice()).into_owned();
    assert_eq!(
        stderr,
        "mvm: no machine recorded in mvm's notes on this host matches name nobody; nothing is ended, and a machine UTM lists under that name without a note is somebody else's\n"
    );
    assert_eq!(recorded_host_calls(&rust_sandbox).len(), 2);
    assert!(recorded_utm_calls(&rust_sandbox).is_empty());
    assert!(normalized_guest_calls(&rust_sandbox).is_empty());
}

/// A note without a UTM identifier keeps today's refusal and asks no UTM address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses a note without a UTM identifier', () => { ... });
/// ```
#[test]
fn refuses_a_note_without_a_utm_identifier() {
    let setup = |sandbox: &Sandbox| {
        write_note(
            sandbox,
            &Note {
                attempt: "attempt-making",
                name: MACHINE,
                computer: "computer-one",
                state: "making",
                machine_id: None,
                folder_prefix: None,
            },
        );
    };
    let (rust_output, rust_sandbox, _ts_output, _ts_sandbox) = check_both(
        "a note without an identifier",
        "mvm-utm-exec-no-id-",
        &["exec", MACHINE, "--", "true"],
        setup,
        &[],
    );
    assert_eq!(rust_output.status.code(), Some(1));
    assert_eq!(
        rust_output.stderr.as_slice(),
        format!(
            "mvm: machine {MACHINE} has no UTM identifier in its note, so nothing is run in it\n"
        )
        .as_bytes()
    );
    assert_eq!(recorded_host_calls(&rust_sandbox).len(), 2);
    assert!(recorded_utm_calls(&rust_sandbox).is_empty());
}

/// `--host` is ignored on exec as today's program does,
/// choosing the one Mac offering the backend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ignores --host on exec as today does', () => { ... });
/// ```
#[test]
fn ignores_host_on_exec_as_today() {
    let setup = |sandbox: &Sandbox| {
        write_linux_machine(sandbox);
        write_guest_scenario(
            sandbox,
            "{\"stdout\":\"ok\\n\",\"stderr\":\"\",\"exitCode\":0}",
        );
    };
    let (rust_output, rust_sandbox, _ts_output, _ts_sandbox) = check_both(
        "a named host that today's exec ignores",
        "mvm-utm-exec-unknown-host-",
        &["exec", MACHINE, "--host", "no-such-host", "--", "true"],
        setup,
        &[],
    );
    assert_eq!(rust_output.status.code(), Some(0));
    assert_eq!(rust_output.stdout.as_slice(), b"ok\n");
    assert_eq!(
        recorded_utm_calls(&rust_sandbox),
        vec![format!("ip-address {UUID}")]
    );
}

/// The Mac's kept connection breaking after the notes were read keeps today's refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers a Mac connection that breaks in the middle', () => { ... });
/// ```
#[test]
fn answers_a_mac_connection_that_breaks_in_the_middle() {
    let setup = |sandbox: &Sandbox| {
        write_linux_machine(sandbox);
        write_guest_scenario(sandbox, "{\"stdout\":\"\",\"stderr\":\"\",\"exitCode\":0}");
        write_world_pause(sandbox, "notes");
    };
    let during_pause = |sandbox: &Sandbox| {
        write_world(sandbox, None);
        let path: PathBuf = sandbox.state.join(format!("{HOST_ALIAS}.json"));
        fs::write(path.as_path(), "{\"mode\":\"broke-once\"}")
            .expect("the broken world must be writable");
    };
    let (rust_output, _rust_sandbox, _ts_output, _ts_sandbox) = check_both_paused(
        "the Mac connection breaks in the middle",
        "mvm-utm-exec-broke-",
        &["exec", MACHINE, "--", "true"],
        setup,
        during_pause,
        &[],
    );
    assert_eq!(rust_output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(rust_output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains(&format!(
            "mvm: the kept SSH connection to host {HOST_ALIAS} broke before the command answered; the command may still be running there, and its result is unknown"
        )),
        "the sentence must be today's broke sentence unwrapped: {stderr:?}"
    );
}

/// A call that forwards standard input goes over whole before the host is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over --stdin before asking the host', () => { ... });
/// ```
#[test]
fn hands_over_a_stdin_call_before_asking_the_host() {
    let _sandbox: Sandbox = expect_handover(
        "a call that forwards standard input",
        "mvm-utm-exec-stdin-",
        &["exec", "--stdin", MACHINE, "--", "true"],
        |sandbox: &Sandbox| {
            write_linux_machine(sandbox);
        },
        &[],
        0,
        0,
    );
}

/// A guest UTM reports no address for goes over whole after the address question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over a guest without an address', () => { ... });
/// ```
#[test]
fn hands_over_a_guest_without_an_address() {
    let _sandbox: Sandbox = expect_handover(
        "a guest without an address",
        "mvm-utm-exec-no-address-",
        &["exec", MACHINE, "--", "true"],
        |sandbox: &Sandbox| {
            write_linux_machine(sandbox);
            fs::write(sandbox.state.join("ip-address-answer").as_path(), "")
                .expect("the empty address answer must be writable");
        },
        &[],
        3,
        1,
    );
}

/// A macOS or Windows starter note has another way in and goes over whole before any address question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over macOS and Windows starter notes', () => { ... });
/// ```
#[test]
fn hands_over_macos_and_windows_starter_notes() {
    for (prefix, name, id) in [
        ("macos", "mac-1", "uuid-mac"),
        ("windows", "win-1", "uuid-win"),
    ] {
        let name_owned: String = name.to_owned();
        let id_owned: String = id.to_owned();
        let _sandbox: Sandbox = expect_handover(
            "a starter note",
            "mvm-utm-exec-starter-",
            &["exec", name, "--", "true"],
            move |sandbox: &Sandbox| {
                write_note(
                    sandbox,
                    &Note {
                        attempt: "attempt-starter",
                        name: name_owned.as_str(),
                        computer: "computer-one",
                        state: "ready",
                        machine_id: Some(id_owned.as_str()),
                        folder_prefix: Some(prefix),
                    },
                );
            },
            &[],
            2,
            0,
        );
    }
}

/// Every pre-flight case that is not the plain one goes over whole before the host is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over pre-flight cases before asking the host', () => { ... });
/// ```
#[test]
fn hands_over_pre_flight_cases_before_asking_the_host() {
    let setup = |sandbox: &Sandbox| {
        write_linux_machine(sandbox);
    };
    expect_handover(
        "a verbose call",
        "mvm-utm-exec-verbose-",
        &["--verbose", "exec", MACHINE, "--", "true"],
        setup,
        &[],
        0,
        0,
    );
    expect_handover(
        "another logger level or destination",
        "mvm-utm-exec-logger-",
        &["exec", MACHINE, "--", "true"],
        setup,
        &[("MONOCHROMATIC_VERBOSE", "true")],
        0,
        0,
    );
    expect_handover(
        "a malformed host SSH command variable",
        "mvm-utm-exec-bad-host-ssh-",
        &["exec", MACHINE, "--", "true"],
        setup,
        &[("MVM_HOST_SSH_COMMAND", "not json")],
        0,
        0,
    );
    expect_handover(
        "a malformed utmctl command variable",
        "mvm-utm-exec-bad-utmctl-",
        &["exec", MACHINE, "--", "true"],
        setup,
        &[("MVM_UTMCTL_COMMAND", "not json")],
        0,
        0,
    );
    expect_handover(
        "a malformed guest SSH command variable",
        "mvm-utm-exec-bad-guest-ssh-",
        &["exec", MACHINE, "--", "true"],
        setup,
        &[("MVM_UTM_SSH_COMMAND", "not json")],
        0,
        0,
    );
    expect_handover(
        "a call with no command word",
        "mvm-utm-exec-no-command-",
        &["exec", MACHINE, "--"],
        setup,
        &[],
        0,
        0,
    );
    let two_hosts = |sandbox: &Sandbox| {
        write_linux_machine(sandbox);
        fs::write(
            sandbox.hosts.as_path(),
            format!(
                "{{\"hosts\":{{\"{HOST_ALIAS}\":{{\"backends\":[\"utm\"]}},\"other-mac\":{{\"backends\":[\"utm\"]}}}}}}"
            ),
        )
        .expect("the two-host hosts file must be writable");
    };
    expect_handover(
        "several hosts offering the backend",
        "mvm-utm-exec-two-hosts-",
        &["exec", MACHINE, "--", "true"],
        two_hosts,
        &[],
        0,
        0,
    );
}

/// A named host that offers the backend answers as the only host does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers a named host', () => { ... });
/// ```
#[test]
fn answers_a_named_host() {
    let setup = |sandbox: &Sandbox| {
        write_linux_machine(sandbox);
        write_guest_scenario(
            sandbox,
            "{\"stdout\":\"ok\\n\",\"stderr\":\"\",\"exitCode\":0}",
        );
    };
    let (rust_output, _rust_sandbox, _ts_output, _ts_sandbox) = check_both(
        "a named host",
        "mvm-utm-exec-host-",
        &["exec", MACHINE, "--host", HOST_ALIAS, "--", "true"],
        setup,
        &[],
    );
    assert_eq!(rust_output.status.code(), Some(0));
    assert_eq!(rust_output.stdout.as_slice(), b"ok\n");
}
