//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend libvirt exec <name> -- <command…>` on a Linux machine,
//!     over a `virsh` stand-in of this test's own,
//!     comparing both programs' streams,
//!     exit status and virsh calls.
//! Why:
//!     The Rust program runs the command through the guest agent without starting Node,
//!     passes the caller's words to the guest unchanged,
//!     keeps today's exit statuses and failure sentences,
//!     and hands over every call it cannot answer before libvirt is asked.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // libvirt-exec.test.ts: write two identical stand-in worlds, run both programs, compare status and streams.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the trap script and `/bin/sh` and the stand-in's execute bit are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;

/// Import the filesystem calls that build the sandbox and read the call log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
/// ```
use std::fs;
/// Import `PermissionsExt` to make the trap `node` script and the stand-in executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: chmodSync(path, 0o700).
/// ```
use std::os::unix::fs::PermissionsExt as _;
/// Import the owned path types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder and its finished output.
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
/// Import the clock types for the bounded deadline case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now() and setTimeout.
/// ```
use std::time::{
    Duration,
    Instant,
};
/// Import the disposable folder builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempSync } from 'node:fs';
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// The built `mvm` binary under test.
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// The trap `node` script's exit status,
/// chosen so only the trap can have produced it.
const TRAP_NODE_STATUS: i32 = 23;

/// The machine name every case runs its command in.
const MACHINE: &str = "dev";

/// The shell the test's Linux metadata record names.
const SHELL: &str = "/bin/bash";

/// Today's virsh deadline for a guest agent request in milliseconds,
/// from `(agentCallTimeoutSeconds + VIRSH_MARGIN_SECONDS) * 1000`
/// in `package/mvm/cli/src/agent-command.ts:385` with `package/mvm/cli/src/guest-exec.ts:95`.
const AGENT_REQUEST_DEADLINE_MS: u64 = 90_000;

/// Longest the deadline case may take for both programs together,
/// twice today's deadline,
/// which fails if a wait has no end.
const DEADLINE_CASE_BOUND_MS: u64 = 180_000;

/// One case's disposable folder and its stand-in state.
struct Sandbox {
    /// The root kept alive while the case runs.
    _root: TempDir,
    /// The home folder both programs read.
    home: PathBuf,
    /// The only folder on the Rust program's `PATH`.
    bin: PathBuf,
    /// The stand-in's state folder holding its call log and scenario.
    state: PathBuf,
    /// The provider-record folder both programs read through `MVM_PROVIDER_RECORDS_DIR`.
    records: PathBuf,
    /// The file the trap `node` writes when anything starts it.
    node_marker: PathBuf,
    /// The file the trap `node` writes its arguments to.
    node_args: PathBuf,
    /// The `MVM_VIRSH_COMMAND` and `MVM_QEMU_IMG_COMMAND` JSON array naming the Virsh stand-in.
    virsh_command: String,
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

/// The stand-in `virsh` script both programs start.
/// What:
///     `STAND_IN` logs every call as a JSON array,
///     answers the daemon question,
///     emulates the guest agent's `guest-exec` and `guest-exec-status`,
///     and answers `domstate` from the test's scenario.
///     Its failures' texts are written to libvirt's shape:
///     some copied from `package/mvm/cli/src/fixture.fake-virsh.ts` and one from
///     `package/mvm/cli/src/a-plain-bake-waits-as-long-as-its-guest-works.unit.test.ts`,
///     and this test's own where marked beside the case.
/// Why:
///     Each case scripts the guest's answer without a real machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standIn = (scenario) => `...script answering list, domstate and qemu-agent-command...`;
/// ```
const STAND_IN: &str = r#"
const fs = require('node:fs');
const path = require('node:path');
const directory = process.env.MVM_FAKE_VIRSH_DIR;
const args = process.argv.slice(2);
fs.appendFileSync(path.join(directory, 'calls.jsonl'), JSON.stringify(args) + '\n');
const scenario = JSON.parse(fs.readFileSync(path.join(directory, 'scenario.json'), 'utf8'));
function fail(text) {
  process.stderr.write(text + '\n');
  process.exit(1);
}
const subcommand = args[2];
if (subcommand === 'list') {
  if (scenario.daemonAbsent === true) fail('error: failed to connect to the hypervisor');
  process.exit(0);
}
if (subcommand === 'domstate') {
  if (typeof scenario.domstateFailure === 'string') fail(scenario.domstateFailure);
  process.stdout.write((scenario.state ?? 'running') + '\n');
  process.exit(0);
}
if (subcommand === 'qemu-agent-command') {
  const message = JSON.parse(args[args.length - 1]);
  if (scenario.hangOn === message.execute) {
    setInterval(() => {}, 1000);
  } else if (message.execute === 'guest-exec') {
    if (typeof scenario.launchFailure === 'string') fail(scenario.launchFailure);
    const command = message.arguments.arg[1];
    const found = /'(mvm-exec-marker-[0-9a-f]{32})'/.exec(command);
    if (found === null) fail('error: fake virsh: launch command carries no marker');
    const pid = scenario.pid ?? 1000;
    fs.writeFileSync(
      path.join(directory, 'guest-state.json'),
      JSON.stringify({ pid, marker: found[1], polls: scenario.runningPolls ?? 0 }),
    );
    process.stdout.write(JSON.stringify({ return: { pid } }) + '\n');
    process.exit(0);
  } else if (message.execute === 'guest-exec-status') {
    if (typeof scenario.statusFailure === 'string') fail(scenario.statusFailure);
    const statePath = path.join(directory, 'guest-state.json');
    if (!fs.existsSync(statePath)) {
      fail("error: guest agent command failed: unable to execute QEMU agent command 'guest-exec-status': PID " + message.arguments.pid + ' does not exist');
    }
    const guest = JSON.parse(fs.readFileSync(statePath, 'utf8'));
    if (guest.polls > 0) {
      guest.polls -= 1;
      fs.writeFileSync(statePath, JSON.stringify(guest));
      process.stdout.write(JSON.stringify({ return: { exited: false } }) + '\n');
      process.exit(0);
    }
    fs.unlinkSync(statePath);
    const output = scenario.withoutMarker === true
      ? (scenario.stdout ?? '')
      : guest.marker + '\n' + (scenario.stdout ?? '');
    process.stdout.write(JSON.stringify({
      return: {
        exited: true,
        exitcode: scenario.exitCode ?? 0,
        'out-data': Buffer.from(output, 'utf8').toString('base64'),
        'err-data': Buffer.from(scenario.stderr ?? '', 'utf8').toString('base64'),
      },
    }) + '\n');
    process.exit(0);
  } else {
    fail('error: fake virsh: unknown agent command ' + message.execute);
  }
} else {
  fail('error: fake virsh: unexpected subcommand ' + subcommand);
}
"#;

/// Build a sandbox with a trap `node`,
/// a Linux metadata record and one stand-in `virsh` scenario.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const makeSandbox = (scenario) => { ... };
/// ```
fn make_sandbox(
    prefix: &str,
    scenario: &str,
) -> Sandbox {
    let root: TempDir = Builder::new()
        .prefix(prefix)
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the sandbox must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let bin: PathBuf = root.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("the bin folder must be creatable");
    let state: PathBuf = root.path().join("virsh-state");
    fs::create_dir_all(state.as_path()).expect("the state folder must be creatable");
    fs::write(state.join("scenario.json").as_path(), scenario)
        .expect("the scenario must be writable");
    let records: PathBuf = root.path().join("provider-records");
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
    let machine_folder: PathBuf = home
        .join(".local")
        .join("share")
        .join("mvm")
        .join("vms")
        .join(MACHINE);
    fs::create_dir_all(machine_folder.as_path()).expect("the machine folder must be creatable");
    fs::write(
        machine_folder.join("meta.json").as_path(),
        format!(
            "{{\"createdAt\":\"2027-01-01T00:00:00.000Z\",\"defaultUser\":\"user\",\"image\":\"ubuntu\",\"osFamily\":\"linux\",\"shell\":\"{SHELL}\"}}"
        ),
    )
    .expect("the metadata record must be writable");
    let node: PathBuf = node_on_path();
    let stand_in: PathBuf = root.path().join("virsh-stand-in.cjs");
    fs::write(stand_in.as_path(), STAND_IN).expect("the stand-in must be writable");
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
        node_marker,
        node_args,
        virsh_command: encoded,
    };
}

/// Write a provider record naming a run-commit command account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeCommandUserRecord = (sandbox) => writeFileSync(join(sandbox.records, 'dev.json'), JSON.stringify({ version: 1, name: 'dev', provider: 'libvirt', state: 'ready', attempt: 'attempt-1', createdAt: '2027-01-01T00:00:00.000Z', pid: 1, processStart: '0', commandUser: 'root' }));
/// ```
fn write_command_user_record(sandbox: &Sandbox) {
    // What: the provider-record folder both programs read.
    // Why:  the record tells exec this machine ran its run-commit command as root.
    fs::create_dir_all(sandbox.records.as_path())
        .expect("the provider-record folder must be creatable");
    // What: one valid record naming the machine and its command account.
    // Why:  today's program wraps the command with this account and checkout.
    let record: &str = "{\"version\":1,\"name\":\"dev\",\"provider\":\"libvirt\",\"state\":\"ready\",\"attempt\":\"attempt-1\",\"createdAt\":\"2027-01-01T00:00:00.000Z\",\"pid\":1,\"processStart\":\"0\",\"commandUser\":\"root\"}";
    fs::write(sandbox.records.join("dev.json").as_path(), record)
        .expect("the provider record must be writable");
}

/// Put a marker-writing wrapper around the real Node on the test's PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const installNodeWrapper = (sandbox, node) => writeFileSync(join(sandbox.bin, 'node'), `#!/bin/sh\nprintf 'started\\n' >> "${sandbox.nodeMarker}"\nexec "${node}" "$@"\n`);
/// ```
fn install_node_wrapper(
    sandbox: &Sandbox,
    node: &Path,
) {
    // What: a stand-in `node` that records the hand-over and then runs the real Node.
    // Why:  the Rust program must hand over and its answer must match today's program's.
    let script: String = format!(
        "#!/bin/sh\nprintf 'started\\n' >> \"{}\"\nexec \"{}\" \"$@\"\n",
        sandbox.node_marker.display(),
        node.display(),
    );
    let path: PathBuf = sandbox.bin.join("node");
    fs::write(path.as_path(), script).expect("the node wrapper must be writable");
    fs::set_permissions(path.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the node wrapper must be executable");
}

/// Build the command that runs one of the two programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const programCommand = (program, words, args, sandbox, extraEnv) => spawn(program, [...words, '--backend', 'libvirt', ...args], { env });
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
    command.args(["--backend", "libvirt"]);
    command.args(args);
    command.env_clear();
    command.env("HOME", sandbox.home.as_os_str());
    command.env("PATH", sandbox.bin.as_os_str());
    command.env("MVM_VIRSH_COMMAND", sandbox.virsh_command.as_str());
    command.env("MVM_QEMU_IMG_COMMAND", sandbox.virsh_command.as_str());
    command.env("MVM_FAKE_VIRSH_DIR", sandbox.state.as_os_str());
    command.env("MVM_PROVIDER_RECORDS_DIR", sandbox.records.as_os_str());
    for (name, value) in extra_env {
        command.env(name, value);
    }
    return file_sink_off::with_file_sink_off(command);
}

/// Replace every launch marker with one placeholder so two runs compare alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutMarkers = (text) => text.replace(/mvm-exec-marker-[0-9a-f]{32}/g, 'mvm-exec-marker-<marker>');
/// ```
fn without_markers(text: &str) -> String {
    let mut result: String = String::new();
    let mut rest: &str = text;
    while let Some(index) = rest.find("mvm-exec-marker-") {
        result.push_str(&rest[..index]);
        result.push_str("mvm-exec-marker-<marker>");
        let after: &str = &rest[index + "mvm-exec-marker-".len()..];
        let digits: usize = after
            .bytes()
            .take(32)
            .take_while(u8::is_ascii_hexdigit)
            .count();
        rest = &after[digits..];
    }
    result.push_str(rest);
    return result;
}

/// Replace what only one sandbox names,
/// its folder and its launch markers,
/// so two runs compare alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reported = (bytes, sandbox) => withoutMarkers(bytes).replaceAll(sandbox.root, '<sandbox>');
/// ```
fn reported(
    bytes: &[u8],
    sandbox: &Sandbox,
) -> String {
    let text: String = String::from_utf8_lossy(bytes).into_owned();
    let root: &str = sandbox
        ._root
        .path()
        .to_str()
        .expect("the sandbox path must be UTF-8");
    return without_markers(text.replace(root, "<sandbox>").as_str());
}

/// Read the stand-in's call log as one word list per call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const calls = (state) => readFileSync(join(state, 'calls.jsonl'), 'utf8').trim().split('\n').filter(Boolean).map(JSON.parse);
/// ```
fn calls_of(state: &Path) -> Vec<Vec<String>> {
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

/// The call log with every marker replaced,
/// so two runs compare alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const normalizedCalls = (state) => calls(state).map((words) => words.map(withoutMarkers));
/// ```
fn normalized_calls(state: &Path) -> Vec<Vec<String>> {
    let mut normalized: Vec<Vec<String>> = Vec::new();
    for call in calls_of(state) {
        let mut words: Vec<String> = Vec::new();
        for word in call {
            words.push(without_markers(word.as_str()));
        }
        normalized.push(words);
    }
    return normalized;
}

/// Run both programs over two sandboxes holding the same stand-in and compare their answers.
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
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let rust_output: Output = program_command(Path::new(BIN), &[], args, rust_sandbox, extra_env)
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
        ts_sandbox,
        extra_env,
    )
    .output()
    .expect("the TypeScript program must start");
    assert_eq!(
        (
            rust_output.status.code(),
            reported(rust_output.stdout.as_slice(), rust_sandbox),
            reported(rust_output.stderr.as_slice(), rust_sandbox),
        ),
        (
            ts_output.status.code(),
            reported(ts_output.stdout.as_slice(), ts_sandbox),
            reported(ts_output.stderr.as_slice(), ts_sandbox),
        ),
        "the two programs must answer {name} alike; rust stdout={:?} stderr={:?} ts stdout={:?} stderr={:?}",
        String::from_utf8_lossy(rust_output.stdout.as_slice()),
        String::from_utf8_lossy(rust_output.stderr.as_slice()),
        String::from_utf8_lossy(ts_output.stdout.as_slice()),
        String::from_utf8_lossy(ts_output.stderr.as_slice()),
    );
    assert_eq!(
        normalized_calls(rust_sandbox.state.as_path()),
        normalized_calls(ts_sandbox.state.as_path()),
        "both programs must make the same virsh calls for {name}"
    );
    return rust_output;
}

/// Build two sandboxes with the same stand-in and compare both programs over them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkBoth = (name, args, scenario, extraEnv = []) => compareRuns(name, args, makeSandbox(scenario), makeSandbox(scenario), extraEnv);
/// ```
fn check_both(
    name: &str,
    args: &[&str],
    scenario: &str,
    extra_env: &[(&str, &str)],
) -> (Sandbox, Sandbox, Output) {
    let rust_sandbox: Sandbox = make_sandbox("mvm-libvirt-exec-", scenario);
    let ts_sandbox: Sandbox = make_sandbox("mvm-libvirt-exec-ts-", scenario);
    let output: Output = compare_runs(name, args, &rust_sandbox, &ts_sandbox, extra_env);
    return (rust_sandbox, ts_sandbox, output);
}

/// Run the Rust program with the trap `node` on PATH and require a hand-over before virsh.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const expectHandover = (name, args, extraEnv, mutate) => { ... };
/// ```
fn expect_handover(
    name: &str,
    args: &[&str],
    extra_env: &[(&str, &str)],
    prepare: fn(&Sandbox),
    asks_daemon: bool,
) -> Output {
    let sandbox: Sandbox = make_sandbox("mvm-libvirt-exec-handover-", "{}");
    prepare(&sandbox);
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
    if asks_daemon {
        let calls: Vec<Vec<String>> = calls_of(sandbox.state.as_path());
        assert!(
            calls.len() == 1 && calls[0].get(2) == Some(&String::from("list")),
            "the Rust program must only ask whether the daemon answers before handing over for {name}: {calls:?}"
        );
    } else {
        assert!(
            calls_of(sandbox.state.as_path()).is_empty(),
            "the Rust program must not start virsh before handing over for {name}"
        );
    }
    return output;
}

/// A machine whose record names a run-commit command user is handed to today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands a command-user machine to today\'s program', () => { ... });
/// ```
#[test]
fn hands_a_command_user_machine_to_todays_program() {
    // What: the node path both programs' stand-ins already use.
    // Why:  the Rust program's hand-over must run the same real Node.
    let node: PathBuf = node_on_path();
    // What: today's TypeScript program path.
    // Why:  the control runs it directly.
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let scenario: &str =
        "{\"stdout\":\"out-line\\n\",\"stderr\":\"err-line\\n\",\"exitCode\":0,\"runningPolls\":1}";
    let args: [&str; 4] = ["exec", "dev", "--", "uname -a"];
    // What: the sandbox the Rust program runs over.
    // Why:  its wrapper proves the hand-over and the real Node answers the call.
    let rust_sandbox: Sandbox = make_sandbox("mvm-libvirt-exec-user-", scenario);
    write_command_user_record(&rust_sandbox);
    install_node_wrapper(&rust_sandbox, node.as_path());
    // What: an identical sandbox for today's program.
    // Why:  both runs must see the same stand-in and record.
    let ts_sandbox: Sandbox = make_sandbox("mvm-libvirt-exec-user-ts-", scenario);
    write_command_user_record(&ts_sandbox);
    let rust_output: Output = program_command(Path::new(BIN), &[], &args, &rust_sandbox, &[])
        .output()
        .expect("the Rust program must start");
    assert!(
        rust_sandbox.node_marker.exists(),
        "the Rust program must hand a command-user machine over to Node"
    );
    let ts_output: Output = program_command(
        node.as_path(),
        &[cli_text.as_str()],
        &args,
        &ts_sandbox,
        &[],
    )
    .output()
    .expect("the TypeScript program must start");
    assert_eq!(
        (
            rust_output.status.code(),
            reported(rust_output.stdout.as_slice(), &rust_sandbox),
            reported(rust_output.stderr.as_slice(), &rust_sandbox),
        ),
        (
            ts_output.status.code(),
            reported(ts_output.stdout.as_slice(), &ts_sandbox),
            reported(ts_output.stderr.as_slice(), &ts_sandbox),
        ),
        "the two programs must answer the command-user machine alike"
    );
    assert_eq!(
        normalized_calls(rust_sandbox.state.as_path()),
        normalized_calls(ts_sandbox.state.as_path()),
        "both programs must make the same virsh calls for a command-user machine"
    );
}

/// The guest's captured standard output,
/// error and status come back apart and unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('runs the command and keeps its streams and status', () => { ... });
/// ```
#[test]
fn runs_the_command_and_keeps_its_streams_and_status() {
    let scenario: &str =
        "{\"stdout\":\"out-line\\n\",\"stderr\":\"err-line\\n\",\"exitCode\":0,\"runningPolls\":1}";
    let (rust_sandbox, _ts_sandbox, output) = check_both(
        "a command with both streams",
        &["exec", MACHINE, "--", "uname -a"],
        scenario,
        &[],
    );
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stdout.as_slice(), b"out-line\n");
    assert_eq!(output.stderr.as_slice(), b"err-line\n");
    let calls: Vec<Vec<String>> = normalized_calls(rust_sandbox.state.as_path());
    assert_eq!(
        calls.first(),
        Some(&vec![
            String::from("--connect"),
            String::from("qemu:///session"),
            String::from("list"),
            String::from("--all"),
        ]),
        "the daemon question comes first"
    );
    let launch: &Vec<String> = calls
        .iter()
        .find(|words| {
            return words.iter().any(|word| {
                return word.contains("guest-exec");
            });
        })
        .expect("one launch call must be logged");
    assert!(
        launch.contains(&String::from("--timeout")) && launch.contains(&String::from("60")),
        "the launch asks libvirt to wait up to 60 seconds: {launch:?}"
    );
    assert_eq!(launch.get(5), Some(&String::from("mvm-dev")));
    assert!(launch[6].contains(&format!(
        "{{\"execute\":\"guest-exec\",\"arguments\":{{\"arg\":[\"-c\",\"printf '%s\\\\n' 'mvm-exec-marker-<marker>'\\nuname -a\"],\"capture-output\":true,\"path\":\"{SHELL}\"}}}}"
    )));
}

/// Several caller words reach the guest's shell as the same words,
/// each quoted on its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('quotes several words for the guest shell', () => { ... });
/// ```
#[test]
fn quotes_several_words_for_the_guest_shell() {
    let scenario: &str = "{\"stdout\":\"\",\"stderr\":\"\",\"exitCode\":0}";
    let (rust_sandbox, _ts_sandbox, output) = check_both(
        "several words with spaces, quotes, a newline, an empty word and a leading dash",
        &[
            "exec",
            MACHINE,
            "--",
            "printf",
            "%s\\n",
            "a b",
            "it's",
            "",
            "-n",
            "line\nbreak",
            "\"dq\"",
        ],
        scenario,
        &[],
    );
    assert_eq!(output.status.code(), Some(0));
    let calls: Vec<Vec<String>> = normalized_calls(rust_sandbox.state.as_path());
    let launch: &Vec<String> = calls
        .iter()
        .find(|words| {
            return words.iter().any(|word| {
                return word.contains("guest-exec");
            });
        })
        .expect("one launch call must be logged");
    let payload: &String = &launch[6];
    let request: serde_json::Value =
        serde_json::from_str(payload.as_str()).expect("the launch payload must be JSON");
    let script: &str = request["arguments"]["arg"][1]
        .as_str()
        .expect("the launch carries the guest's shell words");
    assert_eq!(
        script,
        "printf '%s\\n' 'mvm-exec-marker-<marker>'\n'printf' '%s\\n' 'a b' 'it'\\''s' '' '-n' 'line\nbreak' '\"dq\"'",
        "the caller's words must reach the guest quoted"
    );
}

/// The guest's exit status 0,
/// 1 or 255 becomes this program's exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('keeps the exit status the guest reported', () => { ... });
/// ```
#[test]
fn keeps_the_exit_status_the_guest_reported() {
    for status in [0, 1, 255] {
        let scenario: String = format!("{{\"stdout\":\"\",\"stderr\":\"\",\"exitCode\":{status}}}");
        let (_rust_sandbox, _ts_sandbox, output) = check_both(
            "a guest exit status",
            &["exec", MACHINE, "--", "true"],
            scenario.as_str(),
            &[],
        );
        assert_eq!(
            output.status.code(),
            Some(status),
            "the program must end with the guest command's status {status}"
        );
        assert_eq!(output.stdout.as_slice(), b"");
        assert_eq!(output.stderr.as_slice(), b"");
    }
}

/// A machine that is off answers with today's unconfirmed-start sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers a machine that is off', () => { ... });
/// ```
#[test]
fn answers_a_machine_that_is_off() {
    // What: the stand-in's answer for a domain that is not running,
    //       written to libvirt's shape as `package/mvm/cli/src/fixture.fake-virsh.ts:1572` does.
    // Why:  today's program reads it as no answer from the guest agent.
    let scenario: &str =
        "{\"launchFailure\":\"error: Requested operation is not valid: domain is not running\"}";
    let (_rust_sandbox, _ts_sandbox, output) = check_both(
        "a machine that is off",
        &["exec", MACHINE, "--", "true"],
        scenario,
        &[],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout.as_slice(), b"");
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.starts_with(
            "mvm: The guest agent in mvm-dev did not confirm that the command started: "
        ),
        "the sentence must say the start was not confirmed: {stderr:?}"
    );
    assert!(
        stderr.contains("error: Requested operation is not valid: domain is not running"),
        "the sentence must quote what virsh reported: {stderr:?}"
    );
}

/// A name nobody has answers with today's unconfirmed-start sentence naming the unknown domain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers a name nobody has', () => { ... });
/// ```
#[test]
fn answers_a_name_nobody_has() {
    // What: the stand-in's answer for a domain libvirt does not know,
    //       written to libvirt's shape as `package/mvm/cli/src/fixture.fake-virsh.ts:1538` does.
    // Why:  today's program reads it as no answer from the guest agent.
    let scenario: &str = "{\"launchFailure\":\"error: failed to get domain 'mvm-dev'\"}";
    let (_rust_sandbox, _ts_sandbox, output) = check_both(
        "a name nobody has",
        &["exec", MACHINE, "--", "true"],
        scenario,
        &[],
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("error: failed to get domain 'mvm-dev'"),
        "the sentence must quote what virsh reported: {stderr:?}"
    );
}

/// A guest agent that never answers answers with today's unconfirmed-start sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers an agent that never answers', () => { ... });
/// ```
#[test]
fn answers_an_agent_that_never_answers() {
    // What: the stand-in's answer for an agent that is not connected,
    //       copied from `package/mvm/cli/src/a-plain-bake-waits-as-long-as-its-guest-works.unit.test.ts:511`.
    // Why:  today's program reads it as no answer from the guest agent.
    let scenario: &str = "{\"launchFailure\":\"error: Guest agent is not responding: QEMU guest agent is not connected\"}";
    let (_rust_sandbox, _ts_sandbox, output) = check_both(
        "an agent that never answers",
        &["exec", MACHINE, "--", "true"],
        scenario,
        &[],
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("The guest agent in mvm-dev did not confirm that the command started: No answer to guest-exec came back from the guest agent in mvm-dev (libvirt waited up to 60 seconds)."),
        "the sentence must name the request and its timeout: {stderr:?}"
    );
}

/// A virsh call that never ends is stopped at its deadline and answers today's sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ends a request at its deadline', () => { ... });
/// ```
#[test]
fn ends_a_request_at_its_deadline() {
    let scenario: &str = "{\"hangOn\":\"guest-exec\"}";
    let rust_sandbox: Sandbox = make_sandbox("mvm-libvirt-exec-hang-", scenario);
    let ts_sandbox: Sandbox = make_sandbox("mvm-libvirt-exec-hang-ts-", scenario);
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let args: [&str; 4] = ["exec", MACHINE, "--", "true"];
    let started: Instant = Instant::now();
    let rust_child = program_command(Path::new(BIN), &[], args.as_slice(), &rust_sandbox, &[])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the Rust program must start");
    let ts_child = program_command(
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
    let rust_output: Output = rust_child
        .wait_with_output()
        .expect("the Rust program must end");
    let ts_output: Output = ts_child
        .wait_with_output()
        .expect("the TypeScript program must end");
    let elapsed: Duration = started.elapsed();
    assert!(
        !rust_sandbox.node_marker.exists(),
        "the Rust program must answer without starting Node"
    );
    assert_eq!(
        (
            rust_output.status.code(),
            reported(rust_output.stderr.as_slice(), &rust_sandbox),
        ),
        (
            ts_output.status.code(),
            reported(ts_output.stderr.as_slice(), &ts_sandbox),
        ),
        "the two programs must answer a hanging request alike; rust stderr={:?} ts stderr={:?}",
        String::from_utf8_lossy(rust_output.stderr.as_slice()),
        String::from_utf8_lossy(ts_output.stderr.as_slice()),
    );
    assert_eq!(rust_output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(rust_output.stderr.as_slice()).into_owned();
    assert!(
        stderr.starts_with("mvm: virsh did not finish within 90 seconds and was stopped; libvirt's session daemon is missing or not answering.\nCommand did not finish within 90000 ms and was stopped: "),
        "the sentence must name the deadline: {stderr:?}"
    );
    assert!(
        elapsed.as_millis() >= (AGENT_REQUEST_DEADLINE_MS as u128),
        "both programs must wait for today's deadline, took {} ms",
        elapsed.as_millis()
    );
    assert!(
        elapsed.as_millis() <= (DEADLINE_CASE_BOUND_MS as u128),
        "the wait must end at the deadline, took {} ms",
        elapsed.as_millis()
    );
}

/// A result that carries no launch marker is refused with today's attribution sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses a result without the marker', () => { ... });
/// ```
#[test]
fn refuses_a_result_without_the_marker() {
    let scenario: &str =
        "{\"withoutMarker\":true,\"stdout\":\"older output\\n\",\"stderr\":\"\",\"exitCode\":0}";
    let rust_sandbox: Sandbox = make_sandbox("mvm-libvirt-exec-discard-", scenario);
    let ts_sandbox: Sandbox = make_sandbox("mvm-libvirt-exec-discard-ts-", scenario);
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let args: [&str; 4] = ["exec", MACHINE, "--", "true"];
    let rust_output: Output =
        program_command(Path::new(BIN), &[], args.as_slice(), &rust_sandbox, &[])
            .output()
            .expect("the Rust program must start");
    assert!(
        !rust_sandbox.node_marker.exists(),
        "the Rust program must answer without starting Node"
    );
    let ts_output: Output = program_command(
        node.as_path(),
        &[cli_text.as_str()],
        args.as_slice(),
        &ts_sandbox,
        &[],
    )
    .output()
    .expect("the TypeScript program must start");
    let rust_stderr: String =
        without_markers(&String::from_utf8_lossy(rust_output.stderr.as_slice()));
    let ts_stderr: String = without_markers(&String::from_utf8_lossy(ts_output.stderr.as_slice()));
    // What: today's warning line that logs the discarded result, which this program does not print.
    // Why:  the failure sentence below it must still be today's word for word.
    let ts_failure: String = ts_stderr
        .lines()
        .skip_while(|line| {
            return line.starts_with("[warn]");
        })
        .collect::<Vec<&str>>()
        .join("\n");
    assert_eq!(rust_output.status.code(), ts_output.status.code());
    assert_eq!(rust_stderr, format!("{ts_failure}\n"));
    assert_eq!(rust_output.status.code(), Some(1));
    assert!(
        rust_stderr.starts_with(
            "mvm: No result in mvm-dev can be tied to the command started as guest process 1000."
        ),
        "the sentence must name the guest and process: {rust_stderr:?}"
    );
    assert!(
        rust_stderr.contains("Discarded result 1: exit status 0"),
        "the sentence must list the discarded result: {rust_stderr:?}"
    );
}

/// Keep the Linux metadata record a hand-over case starts from.
fn keep_linux_record(_sandbox: &Sandbox) {}

/// A Windows metadata record prepares a hand-over case.
fn write_windows_record(sandbox: &Sandbox) {
    let machine_folder: PathBuf = sandbox
        .home
        .join(".local")
        .join("share")
        .join("mvm")
        .join("vms")
        .join(MACHINE);
    fs::write(
        machine_folder.join("meta.json").as_path(),
        "{\"createdAt\":\"2027-01-01T00:00:00.000Z\",\"defaultUser\":\"user\",\"image\":\"windows\",\"osFamily\":\"windows\",\"shell\":\"powershell.exe\"}",
    )
    .expect("the Windows metadata record must be writable");
}

/// A ReactOS metadata record prepares a hand-over case.
fn write_reactos_record(sandbox: &Sandbox) {
    let machine_folder: PathBuf = sandbox
        .home
        .join(".local")
        .join("share")
        .join("mvm")
        .join("vms")
        .join(MACHINE);
    fs::write(
        machine_folder.join("meta.json").as_path(),
        "{\"createdAt\":\"2027-01-01T00:00:00.000Z\",\"defaultUser\":\"user\",\"image\":\"reactos\",\"osFamily\":\"reactos\",\"shell\":\"cmd.exe\"}",
    )
    .expect("the ReactOS metadata record must be writable");
}

/// A missing metadata record prepares a hand-over case.
fn remove_record(sandbox: &Sandbox) {
    let machine_folder: PathBuf = sandbox
        .home
        .join(".local")
        .join("share")
        .join("mvm")
        .join("vms")
        .join(MACHINE);
    fs::remove_file(machine_folder.join("meta.json").as_path())
        .expect("the metadata record must be removable");
}

/// Every form this program cannot answer is handed over before virsh is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over every form it cannot answer before virsh', () => { ... });
/// ```
#[test]
fn hands_over_before_virsh_when_the_call_is_not_answered() {
    let malformed: [(&str, &str); 1] = [("MVM_VIRSH_COMMAND", "not json")];
    expect_handover(
        "a call that forwards standard input",
        &["exec", "--stdin", MACHINE, "--", "true"],
        &[],
        keep_linux_record,
        false,
    );
    expect_handover(
        "an invalid machine name",
        &["exec", "Bad_Name!", "--", "true"],
        &[],
        keep_linux_record,
        false,
    );
    expect_handover(
        "a call with no command word",
        &["exec", MACHINE, "--"],
        &[],
        keep_linux_record,
        false,
    );
    expect_handover(
        "a verbose call",
        &["exec", "--verbose", MACHINE, "--", "true"],
        &[],
        keep_linux_record,
        false,
    );
    expect_handover(
        "a call with a malformed virsh command variable",
        &["exec", MACHINE, "--", "true"],
        malformed.as_slice(),
        keep_linux_record,
        false,
    );
    expect_handover(
        "a Windows machine",
        &["exec", MACHINE, "--", "true"],
        &[],
        write_windows_record,
        false,
    );
    expect_handover(
        "a ReactOS machine",
        &["exec", MACHINE, "--", "true"],
        &[],
        write_reactos_record,
        false,
    );
    expect_handover(
        "a machine whose metadata record is absent",
        &["exec", MACHINE, "--", "true"],
        &[],
        remove_record,
        false,
    );
    expect_handover(
        "a call when no session daemon answers",
        &["exec", MACHINE, "--", "true"],
        &[],
        |sandbox: &Sandbox| {
            fs::write(
                sandbox.state.join("scenario.json").as_path(),
                "{\"daemonAbsent\":true}",
            )
            .expect("the scenario must be writable");
        },
        true,
    );
}
