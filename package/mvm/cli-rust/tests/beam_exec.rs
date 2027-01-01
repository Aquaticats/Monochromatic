//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend beam exec <name> -- <command>`,
//!     over the Beam stand-in the TypeScript tests use,
//!     comparing both programs' streams and exit status.
//! Why:
//!     The Rust program runs the command in the Beam machine without starting Node,
//!     passes its bytes through while it runs,
//!     keeps today's exit statuses and messages,
//!     and hands over every call it cannot answer before Beam is asked.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // beam-exec.test.ts: write two identical stand-in worlds, run both programs, compare status and streams.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the trap script, signals and `/bin/sh` are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;

/// Import the JSON value type that writes the stand-in's world.
use serde_json::Value;
/// Import the filesystem calls that build the sandbox and its world file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
/// ```
use std::fs;
/// Import the buffered reader and channel writer used by the streaming case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const reader = createInterface({ input: child.stdout });
/// ```
use std::io::{
    BufRead,
    BufReader,
};
/// Import `PermissionsExt` to make the trap `node` script executable.
use std::os::unix::fs::PermissionsExt as _;
/// Import `ExitStatusExt` to read the signal that ended a program.
use std::os::unix::process::ExitStatusExt as _;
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
/// Import the channel and thread that read lines while the child is held.
use std::sync::mpsc;
/// Import the thread call that reads the child's stdout beside the test.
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

/// The two lines Beam's client prints when its process manager is unavailable,
/// copied from the test fixture in
/// `package/mvm/cli/src/backend/beam/a-client-that-lost-its-process-manager-is-not-a-failed-command.unit.test.ts:42`.
const CLIENT_GONE_WORDS: &str = "! Unable to cancel process 1076: <_InactiveRpcError of RPC that terminated with:\n        status = StatusCode.DEADLINE_EXCEEDED\n        details = \"Deadline Exceeded\"\n>\n✗ sandbox process manager address unavailable\n";

/// Beam's real refusal when a command answer is larger than it accepts,
/// copied from `REAL_OUTPUT_TOO_LARGE_REFUSAL` in
/// `package/mvm/cli/src/backend/beam/a-beam-command-whose-output-is-too-large-is-named.unit.test.ts:47`.
const REAL_OUTPUT_TOO_LARGE_REFUSAL: &str = "Error: rpc error: code = ResourceExhausted desc = grpc: received message larger than max (100000007 vs. 16777216)\n";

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

/// Build one stand-in machine record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const machine = (name) => ({ name, status: 'running', spec: { cpu: 4000, memory: 8192, cpu_tier: 'spot' } });
/// ```
fn stand_in_machine(name: &str) -> Value {
    let mut spec = serde_json::Map::new();
    spec.insert("cpu".to_owned(), Value::from(4_000));
    spec.insert("memory".to_owned(), Value::from(8_192));
    spec.insert("cpu_tier".to_owned(), Value::from("spot"));
    let mut record = serde_json::Map::new();
    record.insert("name".to_owned(), Value::from(name));
    record.insert("status".to_owned(), Value::from("running"));
    record.insert("spec".to_owned(), Value::Object(spec));
    return Value::Object(record);
}

/// Build a world holding one running `mvm-dev` machine and the chosen scenario.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const devWorld = (scenario = {}) => ({ machines: { 'mvm-dev': machine('mvm-dev') }, ...scenario });
/// ```
fn dev_world(scenario: serde_json::Map<String, Value>) -> Value {
    let mut root = serde_json::Map::new();
    let mut machines = serde_json::Map::new();
    machines.insert("mvm-dev".to_owned(), stand_in_machine("mvm-dev"));
    root.insert("machines".to_owned(), Value::Object(machines));
    for (key, field) in scenario {
        root.insert(key, field);
    }
    return Value::Object(root);
}

/// Build an empty scenario map.
fn no_scenario() -> serde_json::Map<String, Value> {
    return serde_json::Map::new();
}

/// Parse one static JSON test value.
fn json_value(text: &str) -> Value {
    return serde_json::from_str(text).expect("the test JSON must parse");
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

/// Write a provider record naming a run-commit command account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeCommandUserRecord = (sandbox) => writeFileSync(join(sandbox.records, 'dev.json'), JSON.stringify({ version: 1, name: 'dev', provider: 'beam', state: 'ready', attempt: 'attempt-1', createdAt: '2027-01-01T00:00:00.000Z', pid: 1, processStart: '0', commandUser: 'root' }));
/// ```
fn write_command_user_record(sandbox: &Sandbox) {
    // What: the provider-record folder both programs read.
    // Why:  the record tells exec this machine ran its run-commit command as root.
    fs::create_dir_all(sandbox.records.as_path())
        .expect("the provider-record folder must be creatable");
    // What: one valid record naming the machine and its command account.
    // Why:  today's program wraps the command with this account and checkout.
    let record: &str = "{\"version\":1,\"name\":\"dev\",\"provider\":\"beam\",\"state\":\"ready\",\"attempt\":\"attempt-1\",\"createdAt\":\"2027-01-01T00:00:00.000Z\",\"pid\":1,\"processStart\":\"0\",\"commandUser\":\"root\"}";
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
    return file_sink_off::with_file_sink_off(command);
}

/// Read the stand-in's call log,
/// or empty text when it was never called.
fn calls_log(state: &Path) -> String {
    return fs::read_to_string(state.join("calls.jsonl")).unwrap_or_default();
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
) {
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let rust_sandbox: Sandbox = make_sandbox("mvm-beam-exec-", world_value.clone());
    let ts_sandbox: Sandbox = make_sandbox("mvm-beam-exec-ts-", world_value);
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
}

/// Encode bytes as standard base64 for the stand-in world.
fn base64_of(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    let mut index: usize = 0;
    while index < bytes.len() {
        let a: u32 = u32::from(bytes[index]);
        let b: u32 = if index + 1 < bytes.len() {
            u32::from(bytes[index + 1])
        } else {
            0
        };
        let c: u32 = if index + 2 < bytes.len() {
            u32::from(bytes[index + 2])
        } else {
            0
        };
        let triple: u32 = (a << 16) | (b << 8) | c;
        out.push(ALPHABET[((triple >> 18) & 63) as usize] as char);
        out.push(ALPHABET[((triple >> 12) & 63) as usize] as char);
        if index + 1 < bytes.len() {
            out.push(ALPHABET[((triple >> 6) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        if index + 2 < bytes.len() {
            out.push(ALPHABET[(triple & 63) as usize] as char);
        } else {
            out.push('=');
        }
        index += 3;
    }
    return out;
}

/// A command's exit status and both streams are forwarded unchanged.
#[test]
fn returns_the_guest_exit_status_and_both_streams() {
    let mut scenario = no_scenario();
    scenario.insert(
        "execReply".to_owned(),
        json_value(r#"{"exit_code": 7, "stdout": "out-line\n", "stderr": "err-line\n"}"#),
    );
    check_both(
        "a command with both streams",
        &["exec", "dev", "--", "uname -a"],
        dev_world(scenario),
    );
}

/// Several caller words are quoted for the guest's shell as today's program quotes them.
#[test]
fn quotes_several_words_for_the_guest_shell() {
    let mut scenario = no_scenario();
    scenario.insert(
        "execReply".to_owned(),
        json_value(r#"{"exit_code": 0, "stdout": "quoted\n", "stderr": ""}"#),
    );
    check_both(
        "several words with a quote",
        &["exec", "dev", "--", "printf", "%s", "it's"],
        dev_world(scenario),
    );
}

/// The first line reaches the caller while the stand-in still holds the second.
#[test]
fn prints_the_first_line_before_the_second_exists() {
    let node: PathBuf = node_on_path();
    let out_bytes: &[u8] = b"first\nsecond\n";
    let mut scenario = no_scenario();
    let mut bytes_reply = serde_json::Map::new();
    bytes_reply.insert("contains".to_owned(), Value::from("first-and-second"));
    bytes_reply.insert("exit_code".to_owned(), Value::from(0));
    bytes_reply.insert("holdAfterFirstStdoutLine".to_owned(), Value::from(true));
    bytes_reply.insert("stdoutBase64".to_owned(), Value::from(base64_of(out_bytes)));
    bytes_reply.insert("stderrBase64".to_owned(), Value::from(""));
    scenario.insert("execBytes".to_owned(), Value::Object(bytes_reply));
    let sandbox: Sandbox = make_sandbox("mvm-beam-exec-stream-", dev_world(scenario));
    let mut child = program_command(
        Path::new(BIN),
        &[],
        &["exec", "dev", "--", "echo first-and-second"],
        &sandbox,
        node.as_path(),
    )
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .expect("the Rust program must start");
    let stdout = child.stdout.take().expect("stdout must be piped");
    let (sender, receiver) = mpsc::channel();
    let reader = thread::spawn(move || {
        let mut buffered = BufReader::new(stdout);
        loop {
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
    let deadline: Instant = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline
        && !calls_log(sandbox.state.as_path()).contains("first-and-second")
    {
        thread::sleep(Duration::from_millis(20));
    }
    let first = receiver
        .recv_timeout(Duration::from_secs(10))
        .expect("the first line must arrive while the stand-in is held");
    assert_eq!(first, "first\n");
    assert!(
        receiver.try_recv().is_err(),
        "the second line must not exist while the stand-in is held"
    );
    fs::write(sandbox.state.join("holds-released").as_path(), "")
        .expect("the hold release file must be writable");
    let second = receiver
        .recv_timeout(Duration::from_secs(10))
        .expect("the second line must arrive after the hold is released");
    assert_eq!(second, "second\n");
    let status = child.wait().expect("the Rust program must finish");
    reader.join().expect("the reader thread must finish");
    assert_eq!(status.code(), Some(0));
    assert!(!sandbox.node_marker.exists(), "no Node may start");
}

/// Bytes that are no valid UTF-8 reach the caller unchanged.
#[test]
fn passes_invalid_utf8_bytes_unchanged() {
    let node: PathBuf = node_on_path();
    let out_bytes: &[u8] = b"a\xff\xfeb";
    let err_bytes: &[u8] = b"\x80err\xc3";
    let mut scenario = no_scenario();
    let mut bytes_reply = serde_json::Map::new();
    bytes_reply.insert("contains".to_owned(), Value::from("bytes-command"));
    bytes_reply.insert("exit_code".to_owned(), Value::from(5));
    bytes_reply.insert("stdoutBase64".to_owned(), Value::from(base64_of(out_bytes)));
    bytes_reply.insert("stderrBase64".to_owned(), Value::from(base64_of(err_bytes)));
    scenario.insert("execBytes".to_owned(), Value::Object(bytes_reply));
    let sandbox: Sandbox = make_sandbox("mvm-beam-exec-bytes-", dev_world(scenario));
    let output: Output = program_command(
        Path::new(BIN),
        &[],
        &["exec", "dev", "--", "bytes-command"],
        &sandbox,
        node.as_path(),
    )
    .output()
    .expect("the Rust program must start");
    assert!(!sandbox.node_marker.exists(), "no Node may start");
    assert_eq!(output.status.code(), Some(5));
    assert_eq!(output.stdout.as_slice(), out_bytes);
    assert_eq!(output.stderr.as_slice(), err_bytes);
}

/// A machine whose record names a run-commit command user is handed to today's program.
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
    let mut scenario = no_scenario();
    scenario.insert(
        "execReply".to_owned(),
        json_value(r#"{"exit_code": 0, "stdout": "out-line\n", "stderr": ""}"#),
    );
    let args: [&str; 4] = ["exec", "dev", "--", "uname -a"];
    // What: the sandbox the Rust program runs over.
    // Why:  its wrapper proves the hand-over and the real Node answers the call.
    let rust_sandbox: Sandbox = make_sandbox("mvm-beam-exec-user-", dev_world(scenario.clone()));
    write_command_user_record(&rust_sandbox);
    install_node_wrapper(&rust_sandbox, node.as_path());
    // What: an identical sandbox for today's program.
    // Why:  both runs must see the same stand-in and record.
    let ts_sandbox: Sandbox = make_sandbox("mvm-beam-exec-user-ts-", dev_world(scenario));
    write_command_user_record(&ts_sandbox);
    let rust_output: Output =
        program_command(Path::new(BIN), &[], &args, &rust_sandbox, node.as_path())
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
        node.as_path(),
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
        "the two programs must answer the command-user machine alike"
    );
    assert_eq!(
        calls_log(rust_sandbox.state.as_path()),
        calls_log(ts_sandbox.state.as_path()),
        "both programs must make the same Beam calls for a command-user machine"
    );
}

/// `--stdin` is handed over to today's program before Beam is asked.
#[test]
fn hands_over_stdin_before_beam() {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox("mvm-beam-exec-stdin-", dev_world(no_scenario()));
    let output: Output = program_command(
        Path::new(BIN),
        &[],
        &["exec", "--stdin", "dev", "--", "cat"],
        &sandbox,
        node.as_path(),
    )
    .output()
    .expect("the Rust program must start");
    assert_eq!(output.status.code(), Some(TRAP_NODE_STATUS));
    assert!(sandbox.node_marker.exists(), "the call must be handed over");
    assert!(
        !sandbox.state.join("calls.jsonl").exists(),
        "Beam must not be asked before the hand-over"
    );
}

/// An invalid machine name is handed over before Beam is asked.
#[test]
fn hands_over_an_invalid_machine_name_before_beam() {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox("mvm-beam-exec-name-", dev_world(no_scenario()));
    let output: Output = program_command(
        Path::new(BIN),
        &[],
        &["exec", "Bad_Name", "--", "uname -a"],
        &sandbox,
        node.as_path(),
    )
    .output()
    .expect("the Rust program must start");
    assert_eq!(output.status.code(), Some(TRAP_NODE_STATUS));
    assert!(sandbox.node_marker.exists(), "the call must be handed over");
    assert!(
        !sandbox.state.join("calls.jsonl").exists(),
        "Beam must not be asked before the hand-over"
    );
}

/// A malformed Beam command variable is handed over before Beam is asked.
#[test]
fn hands_over_a_malformed_beam_command_before_beam() {
    let node: PathBuf = node_on_path();
    let sandbox: Sandbox = make_sandbox("mvm-beam-exec-config-", dev_world(no_scenario()));
    let output: Output = program_command(
        Path::new(BIN),
        &[],
        &["exec", "dev", "--", "uname -a"],
        &sandbox,
        node.as_path(),
    )
    .env("MVM_BEAM_COMMAND", "not json")
    .output()
    .expect("the Rust program must start");
    assert_eq!(output.status.code(), Some(TRAP_NODE_STATUS));
    assert!(sandbox.node_marker.exists(), "the call must be handed over");
    assert!(
        !sandbox.state.join("calls.jsonl").exists(),
        "Beam must not be asked before the hand-over"
    );
}

/// A machine the listing no longer names ends 121 with the gone sentence.
#[test]
fn ends_121_with_the_gone_sentence_when_the_machine_is_gone() {
    let mut scenario = no_scenario();
    scenario.insert(
        "clientEndsWithGoneWords".to_owned(),
        json_value(r#"{"whenCommandIncludes": "gone-command", "machineAfter": {"remove": true}}"#),
    );
    check_both(
        "a gone machine",
        &["exec", "dev", "--", "gone-command"],
        dev_world(scenario),
    );
}

/// A machine that still runs ends 123 with the lost-connection sentence.
#[test]
fn ends_123_with_the_lost_connection_sentence_when_the_machine_still_runs() {
    let mut scenario = no_scenario();
    scenario.insert(
        "clientEndsWithGoneWords".to_owned(),
        json_value(r#"{"whenCommandIncludes": "gone-words-command"}"#),
    );
    check_both(
        "a machine that still runs",
        &["exec", "dev", "--", "gone-words-command"],
        dev_world(scenario),
    );
}

/// A command that prints the gone words itself keeps its own output and status.
#[test]
fn keeps_the_command_status_when_the_command_prints_the_gone_words_itself() {
    let mut scenario = no_scenario();
    let mut reply = serde_json::Map::new();
    reply.insert("contains".to_owned(), Value::from("prints-gone-words"));
    reply.insert("exit_code".to_owned(), Value::from(1));
    reply.insert("stderr".to_owned(), Value::from(CLIENT_GONE_WORDS));
    reply.insert("stdout".to_owned(), Value::from(""));
    scenario.insert(
        "execContainsReplies".to_owned(),
        Value::Array(vec![Value::Object(reply)]),
    );
    check_both(
        "a command printing the gone words itself",
        &["exec", "dev", "--", "prints-gone-words"],
        dev_world(scenario),
    );
}

/// Why a machine is gone is quoted masked,
/// as today's program masks it.
#[test]
fn masks_addresses_in_the_reason_a_machine_is_gone() {
    let mut scenario = no_scenario();
    scenario.insert(
        "clientEndsWithGoneWords".to_owned(),
        json_value(r#"{"whenCommandIncludes": "gone-with-reason", "machineAfter": {"status": "stopped", "stopReason": "provider vm-0123456789abcdef at 203.0.113.7 ended it"}}"#),
    );
    check_both(
        "a gone machine with a provider identifier and an address",
        &["exec", "dev", "--", "gone-with-reason"],
        dev_world(scenario),
    );
}

/// An answer larger than Beam passes on names the command and keeps its two ends.
#[test]
fn names_a_command_whose_output_is_larger_than_beam_passes_on() {
    let long_filler: String = "a".repeat(10_000);
    let mut scenario = no_scenario();
    scenario.insert(
        "execRefusal".to_owned(),
        Value::from(format!(
            "{REAL_OUTPUT_TOO_LARGE_REFUSAL}{long_filler}\nLAST WORDS"
        )),
    );
    check_both(
        "a command whose output is too large",
        &["exec", "dev", "--", "yes A | head -c 100000000"],
        dev_world(scenario),
    );
}

/// A command stopped at its deadline says so with status one.
#[test]
fn ends_a_command_that_never_answers_at_its_deadline() {
    let node: PathBuf = node_on_path();
    let mut scenario = no_scenario();
    scenario.insert("execHeld".to_owned(), Value::from(true));
    let sandbox: Sandbox = make_sandbox("mvm-beam-exec-hang-", dev_world(scenario));
    let output: Output = program_command(
        Path::new(BIN),
        &[],
        &["exec", "dev", "--", "hold"],
        &sandbox,
        node.as_path(),
    )
    .env("MVM_BEAM_STREAM_EXEC_TIMEOUT_MS", "1000")
    .output()
    .expect("the Rust program must start");
    assert!(!sandbox.node_marker.exists(), "no Node may start");
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("did not finish before its deadline"),
        "the refusal must name the deadline: {stderr:?}"
    );
}

/// Ctrl-C sent to the started program alone ends both programs by SIGINT.
#[test]
fn ends_by_sigint_when_the_started_program_only_is_signalled() {
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let mut scenario = no_scenario();
    scenario.insert("execHeld".to_owned(), Value::from(true));
    let world_value: Value = dev_world(scenario);
    let rust_sandbox: Sandbox = make_sandbox("mvm-beam-exec-signal-", world_value.clone());
    let ts_sandbox: Sandbox = make_sandbox("mvm-beam-exec-signal-ts-", world_value);
    let mut rust_child = program_command(
        Path::new(BIN),
        &[],
        &["exec", "dev", "--", "hold"],
        &rust_sandbox,
        node.as_path(),
    )
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()
    .expect("the Rust program must start");
    let mut ts_child = program_command(
        node.as_path(),
        &[cli_text.as_str()],
        &["exec", "dev", "--", "hold"],
        &ts_sandbox,
        node.as_path(),
    )
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()
    .expect("the TypeScript program must start");
    let deadline: Instant = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline
        && !(calls_log(rust_sandbox.state.as_path()).contains("hold")
            && calls_log(ts_sandbox.state.as_path()).contains("hold"))
    {
        thread::sleep(Duration::from_millis(20));
    }
    assert!(
        calls_log(rust_sandbox.state.as_path()).contains("hold"),
        "the Rust program must have started Beam"
    );
    assert!(
        calls_log(ts_sandbox.state.as_path()).contains("hold"),
        "the TypeScript program must have started Beam"
    );
    let rust_result = unsafe { libc::kill(rust_child.id() as i32, libc::SIGINT) };
    let ts_result = unsafe { libc::kill(ts_child.id() as i32, libc::SIGINT) };
    assert_eq!(rust_result, 0);
    assert_eq!(ts_result, 0);
    let rust_status = rust_child.wait().expect("the Rust program must end");
    let ts_status = ts_child.wait().expect("the TypeScript program must end");
    assert_eq!(rust_status.signal(), Some(libc::SIGINT));
    assert_eq!(ts_status.signal(), Some(libc::SIGINT));
    fs::write(rust_sandbox.state.join("holds-released").as_path(), "").expect("release");
    fs::write(ts_sandbox.state.join("holds-released").as_path(), "").expect("release");
    assert!(!rust_sandbox.node_marker.exists(), "no Node may start");
}

/// A command that prints Beam's refusal words itself keeps its own output and status.
/// What:
///     This checks the Rust program alone,
///     because today's `--json` path reads the command's own text as Beam's refusal.
/// Why:
///     The marker says whether Beam's own client answered or the command ended by itself.
#[test]
fn keeps_a_command_that_prints_beams_refusal_words_itself() {
    let node: PathBuf = node_on_path();
    let mut scenario = no_scenario();
    let mut reply = serde_json::Map::new();
    reply.insert("contains".to_owned(), Value::from("prints-refusal-words"));
    reply.insert("exit_code".to_owned(), Value::from(7));
    reply.insert(
        "stderr".to_owned(),
        Value::from(
            "resourceexhausted desc = grpc: received message larger than max\nstill on stderr\n",
        ),
    );
    reply.insert(
        "stdout".to_owned(),
        Value::from("resourceexhausted received message larger than max\n"),
    );
    scenario.insert(
        "execContainsReplies".to_owned(),
        Value::Array(vec![Value::Object(reply)]),
    );
    let sandbox: Sandbox = make_sandbox("mvm-beam-exec-refusal-words-", dev_world(scenario));
    let output: Output = program_command(
        Path::new(BIN),
        &[],
        &["exec", "dev", "--", "prints-refusal-words"],
        &sandbox,
        node.as_path(),
    )
    .output()
    .expect("the Rust program must start");
    assert!(!sandbox.node_marker.exists(), "no Node may start");
    assert_eq!(output.status.code(), Some(7));
    assert_eq!(
        output.stdout.as_slice(),
        b"resourceexhausted received message larger than max\n"
    );
    assert_eq!(
        output.stderr.as_slice(),
        b"resourceexhausted desc = grpc: received message larger than max\nstill on stderr\n"
    );
}

/// A short standard-error line reaches the caller while the stand-in holds the rest.
#[test]
fn prints_a_short_stderr_line_before_the_marker_arrives() {
    let node: PathBuf = node_on_path();
    let mut scenario = no_scenario();
    let mut bytes_reply = serde_json::Map::new();
    bytes_reply.insert("contains".to_owned(), Value::from("short-stderr"));
    bytes_reply.insert("exit_code".to_owned(), Value::from(0));
    bytes_reply.insert("holdAfterFirstStderrLine".to_owned(), Value::from(true));
    bytes_reply.insert("stdoutBase64".to_owned(), Value::from(base64_of(b"")));
    bytes_reply.insert(
        "stderrBase64".to_owned(),
        Value::from(base64_of(b"building\nrest\n")),
    );
    scenario.insert("execBytes".to_owned(), Value::Object(bytes_reply));
    let sandbox: Sandbox = make_sandbox("mvm-beam-exec-stderr-hold-", dev_world(scenario));
    let mut child = program_command(
        Path::new(BIN),
        &[],
        &["exec", "dev", "--", "short-stderr"],
        &sandbox,
        node.as_path(),
    )
    .stdout(Stdio::null())
    .stderr(Stdio::piped())
    .spawn()
    .expect("the Rust program must start");
    let stderr = child.stderr.take().expect("stderr must be piped");
    let (sender, receiver) = mpsc::channel();
    let reader = thread::spawn(move || {
        let mut buffered = BufReader::new(stderr);
        loop {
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
    let deadline: Instant = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline && !calls_log(sandbox.state.as_path()).contains("short-stderr")
    {
        thread::sleep(Duration::from_millis(20));
    }
    let first_result = receiver.recv_timeout(Duration::from_secs(5));
    fs::write(sandbox.state.join("holds-released").as_path(), "")
        .expect("the hold release file must be writable");
    let second = receiver.recv_timeout(Duration::from_secs(10));
    let status = child.wait().expect("the Rust program must finish");
    reader.join().expect("the reader thread must finish");
    assert_eq!(
        first_result.expect("the short stderr line must arrive while the stand-in is held"),
        "building\n"
    );
    assert_eq!(
        second.expect("the rest of stderr must arrive after release"),
        "rest\n"
    );
    assert_eq!(status.code(), Some(0));
}

/// A child that holds both output pipes does not keep the program waiting forever.
#[test]
fn ends_when_beam_leaves_a_child_holding_the_pipes() {
    let node: PathBuf = node_on_path();
    let mut scenario = no_scenario();
    scenario.insert(
        "execReply".to_owned(),
        json_value(r#"{"exit_code": 0, "stdout": "done\n", "stderr": ""}"#),
    );
    scenario.insert("execLeavesChildHoldingPipes".to_owned(), Value::from(true));
    let sandbox: Sandbox = make_sandbox("mvm-beam-exec-held-pipe-", dev_world(scenario));
    let mut child = program_command(
        Path::new(BIN),
        &[],
        &["exec", "dev", "--", "hold-child"],
        &sandbox,
        node.as_path(),
    )
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()
    .expect("the Rust program must start");
    let deadline: Instant = Instant::now() + Duration::from_secs(20);
    let mut exited_before_release: bool = false;
    while Instant::now() < deadline {
        if child
            .try_wait()
            .expect("the child status must be readable")
            .is_some()
        {
            exited_before_release = true;
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    fs::write(sandbox.state.join("holds-released").as_path(), "")
        .expect("the hold release file must be writable");
    let status = child.wait().expect("the Rust program must finish");
    let done_deadline: Instant = Instant::now() + Duration::from_secs(10);
    while Instant::now() < done_deadline && !sandbox.state.join("holding-child-done").exists() {
        thread::sleep(Duration::from_millis(20));
    }
    assert!(
        exited_before_release,
        "the program must end after its bounded pipe wait without the hold being released"
    );
    assert_eq!(status.code(), Some(0));
    assert!(
        sandbox.state.join("holding-child-done").exists(),
        "the holding child must end after the hold release"
    );
}

/// A gone standard-output reader ends the program and Beam instead of reading until the hour.
#[test]
fn ends_when_the_standard_output_reader_is_gone() {
    let node: PathBuf = node_on_path();
    let mut scenario = no_scenario();
    scenario.insert(
        "execLineSpam".to_owned(),
        json_value(r#"{"contains": "spam-lines", "delayMs": 20, "line": "spam line\n"}"#),
    );
    let sandbox: Sandbox = make_sandbox("mvm-beam-exec-closed-out-", dev_world(scenario));
    let mut child = program_command(
        Path::new(BIN),
        &[],
        &["exec", "dev", "--", "spam-lines"],
        &sandbox,
        node.as_path(),
    )
    .stdout(Stdio::piped())
    .stderr(Stdio::null())
    .spawn()
    .expect("the Rust program must start");
    let stdout = child.stdout.take().expect("stdout must be piped");
    let mut reader = BufReader::new(stdout);
    let mut first_line = String::new();
    reader
        .read_line(&mut first_line)
        .expect("the first line must be readable");
    assert_eq!(first_line, "spam line\n");
    drop(reader);
    let deadline: Instant = Instant::now() + Duration::from_secs(6);
    let mut exited_before_release: bool = false;
    while Instant::now() < deadline {
        if child
            .try_wait()
            .expect("the child status must be readable")
            .is_some()
        {
            exited_before_release = true;
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    fs::write(sandbox.state.join("holds-released").as_path(), "")
        .expect("the hold release file must be writable");
    let status = child.wait().expect("the Rust program must finish");
    assert!(
        exited_before_release,
        "the program must end when its standard-output reader is gone"
    );
    assert_eq!(status.code(), Some(1));
}

/// A large output on both streams does not stay whole in the program's memory.
#[test]
fn keeps_no_more_than_a_bounded_tail_of_each_output() {
    let node: PathBuf = node_on_path();
    let chunk: String = "x".repeat(4096);
    let mut repeated = serde_json::Map::new();
    repeated.insert("chunk".to_owned(), Value::from(chunk.as_str()));
    repeated.insert("contains".to_owned(), Value::from("large-both-streams"));
    repeated.insert("repeats".to_owned(), Value::from(8_192));
    let mut scenario = no_scenario();
    scenario.insert("execRepeatedOutput".to_owned(), Value::Object(repeated));
    let sandbox: Sandbox = make_sandbox("mvm-beam-exec-large-", dev_world(scenario));
    let mut child = program_command(
        Path::new(BIN),
        &[],
        &["exec", "dev", "--", "large-both-streams"],
        &sandbox,
        node.as_path(),
    )
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()
    .expect("the Rust program must start");
    let process_id: u32 = child.id();
    let deadline: Instant = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline && !sandbox.state.join("stream-written").exists() {
        thread::sleep(Duration::from_millis(20));
    }
    assert!(
        sandbox.state.join("stream-written").exists(),
        "the stand-in must finish writing both streams"
    );
    let mut most_kib: u64 = 0;
    for _sample in 0..25 {
        let status_text: String = fs::read_to_string(format!("/proc/{process_id}/status"))
            .expect("the started program's status must be readable");
        for line in status_text.lines() {
            if let Some(rest) = line.strip_prefix("VmRSS:") {
                let kib: u64 = rest
                    .split_whitespace()
                    .next()
                    .and_then(|word| return word.parse().ok())
                    .unwrap_or(0);
                if kib > most_kib {
                    most_kib = kib;
                }
            }
        }
        thread::sleep(Duration::from_millis(20));
    }
    fs::write(sandbox.state.join("holds-released").as_path(), "")
        .expect("the hold release file must be writable");
    let status = child.wait().expect("the Rust program must finish");
    assert_eq!(status.code(), Some(0));
    assert!(
        most_kib < 40_000,
        "the program kept more than a bounded tail: {most_kib} KiB resident"
    );
}

/// A slow standard-output reader that pauses longer than the pipe bound still gets every byte.
#[cfg(target_os = "linux")]
#[test]
fn delivers_every_byte_to_a_reader_that_pauses_longer_than_the_pipe_bound() {
    const PIPE_BYTES: i32 = 4_096;
    let node: PathBuf = node_on_path();
    let out_bytes: Vec<u8> = vec![b'a'; (PIPE_BYTES as usize) * 2];
    let mut bytes_reply = serde_json::Map::new();
    bytes_reply.insert("contains".to_owned(), Value::from("slow-reader"));
    bytes_reply.insert("exit_code".to_owned(), Value::from(0));
    bytes_reply.insert(
        "stdoutBase64".to_owned(),
        Value::from(base64_of(out_bytes.as_slice())),
    );
    bytes_reply.insert("stderrBase64".to_owned(), Value::from(""));
    let mut scenario = no_scenario();
    scenario.insert("execBytes".to_owned(), Value::Object(bytes_reply));
    let sandbox: Sandbox = make_sandbox("mvm-beam-exec-slow-reader-", dev_world(scenario));
    let mut child = program_command(
        Path::new(BIN),
        &[],
        &["exec", "dev", "--", "slow-reader"],
        &sandbox,
        node.as_path(),
    )
    .stdout(Stdio::piped())
    .stderr(Stdio::null())
    .spawn()
    .expect("the Rust program must start");
    let mut stdout = child.stdout.take().expect("stdout must be piped");
    let pipe_size: i32 = unsafe {
        libc::fcntl(
            std::os::unix::io::AsRawFd::as_raw_fd(&stdout),
            libc::F_SETPIPE_SZ,
            PIPE_BYTES,
        )
    };
    assert_eq!(pipe_size, PIPE_BYTES);
    thread::sleep(Duration::from_millis(3_500));
    assert!(
        child
            .try_wait()
            .expect("the child status must be readable")
            .is_none(),
        "the program must still be waiting to write to the slow reader"
    );
    let mut received: Vec<u8> = Vec::new();
    std::io::Read::read_to_end(&mut stdout, &mut received).expect("the output must be readable");
    let status = child.wait().expect("the Rust program must finish");
    assert_eq!(status.code(), Some(0));
    assert_eq!(received.len(), out_bytes.len());
    assert_eq!(received, out_bytes);
}

/// A failed standard-output write other than a closed pipe is named and exits 1.
#[test]
fn reports_a_standard_output_write_error_and_exits_one() {
    let node: PathBuf = node_on_path();
    let mut scenario = no_scenario();
    scenario.insert(
        "execReply".to_owned(),
        json_value(r#"{"exit_code": 0, "stdout": "written\n", "stderr": ""}"#),
    );
    let sandbox: Sandbox = make_sandbox("mvm-beam-exec-dev-full-", dev_world(scenario));
    let full: fs::File = fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("the test needs /dev/full");
    let mut child = program_command(
        Path::new(BIN),
        &[],
        &["exec", "dev", "--", "write-full"],
        &sandbox,
        node.as_path(),
    )
    .stdout(Stdio::from(full))
    .stderr(Stdio::piped())
    .spawn()
    .expect("the Rust program must start");
    let mut stderr = child.stderr.take().expect("stderr must be piped");
    let mut error_text = String::new();
    std::io::Read::read_to_string(&mut stderr, &mut error_text)
        .expect("the error output must be readable");
    let status = child.wait().expect("the Rust program must finish");
    assert_eq!(status.code(), Some(1));
    assert_eq!(
        error_text.lines().count(),
        1,
        "one line expected: {error_text:?}"
    );
    assert!(
        error_text.contains("No space left on device"),
        "the line must give the reason: {error_text:?}"
    );
}

/// Stderr held for a possible refusal prints all of a command's own long text.
#[test]
fn prints_all_held_stderr_when_it_grows_past_the_bound() {
    let node: PathBuf = node_on_path();
    let text: String = format!(
        "resourceexhausted received message larger than max\n{}END\n",
        "a".repeat(20_000)
    );
    let mut reply = serde_json::Map::new();
    reply.insert("contains".to_owned(), Value::from("long-own-stderr"));
    reply.insert("exit_code".to_owned(), Value::from(0));
    reply.insert("stderr".to_owned(), Value::from(text.as_str()));
    reply.insert("stdout".to_owned(), Value::from(""));
    let mut scenario = no_scenario();
    scenario.insert(
        "execContainsReplies".to_owned(),
        Value::Array(vec![Value::Object(reply)]),
    );
    let sandbox: Sandbox = make_sandbox("mvm-beam-exec-long-stderr-", dev_world(scenario));
    let output: Output = program_command(
        Path::new(BIN),
        &[],
        &["exec", "dev", "--", "long-own-stderr"],
        &sandbox,
        node.as_path(),
    )
    .output()
    .expect("the Rust program must start");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stdout.as_slice(), b"");
    assert_eq!(output.stderr, text.as_bytes());
}
