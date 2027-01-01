//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend podman exec <name> -- <command…>`,
//!     over a Podman stand-in,
//!     comparing both programs' streams,
//!     exit status and Podman calls.
//! Why:
//!     The Rust program runs the command in the container without starting Node,
//!     passes its bytes through while it runs,
//!     keeps today's exit statuses and messages,
//!     and hands over every call it cannot answer before Podman is asked.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // podman-exec.test.ts: write two identical stand-in worlds, run both programs, compare status and streams.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the trap script, signals and `/bin/sh` are Unix calls.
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
/// Import the buffered reader and channel writer used by the streaming case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const reader = createInterface({ input: child.stdout });
/// ```
use std::io::{
    BufRead,
    BufReader,
    Write,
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

/// One case's disposable folder and its stand-in state.
struct Sandbox {
    /// The root kept alive while the case runs.
    _root: TempDir,
    /// The home folder both programs read.
    home: PathBuf,
    /// The only folder on the Rust program's `PATH`.
    bin: PathBuf,
    /// The stand-in's state folder holding the call log and any hold files.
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

/// Build one Podman stand-in script that logs every call as a JSON array of its words.
/// What:
///     `fn stand_in_body` prefixes `body` with the call-log write every stand-in shares.
///     Its sibling is `make_sandbox`,
///     which writes the joined text beside the trap `node`.
/// Why:
///     Both programs must make the same Podman call,
///     and every case's stand-in words its answer its own way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standIn = (body) => `const fs = require('node:fs'); fs.appendFileSync(...); ${body}`;
/// ```
fn stand_in_body(body: &str) -> String {
    return format!(
        "const fs = require('node:fs');\nconst dir = process.env.MVM_FAKE_PODMAN_DIR;\nfs.appendFileSync(dir + '/calls.jsonl', JSON.stringify(process.argv.slice(2)) + '\\n');\n{body}\n"
    );
}

/// Build a sandbox with a trap `node` and one Podman stand-in script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const makeSandbox = (prefix, body) => { ... };
/// ```
fn make_sandbox(
    prefix: &str,
    body: &str,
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
    let node: PathBuf = node_on_path();
    let stand_in: PathBuf = bin.join("podman-stand-in.cjs");
    fs::write(stand_in.as_path(), stand_in_body(body)).expect("the stand-in must be writable");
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
        podman_command: encoded,
    };
}

/// Write a provider record naming a run-commit command account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeCommandUserRecord = (sandbox) => writeFileSync(join(sandbox.records, 'dev.json'), JSON.stringify({ version: 1, name: 'dev', provider: 'podman', state: 'ready', attempt: 'attempt-1', createdAt: '2027-01-01T00:00:00.000Z', pid: 1, processStart: '0', commandUser: 'root' }));
/// ```
fn write_command_user_record(sandbox: &Sandbox) {
    // What: the provider-record folder both programs read.
    // Why:  the record tells exec this machine ran its run-commit command as root.
    fs::create_dir_all(sandbox.records.as_path())
        .expect("the provider-record folder must be creatable");
    // What: one valid record naming the machine and its command account.
    // Why:  today's program wraps the command with this account and checkout.
    let record: &str = "{\"version\":1,\"name\":\"dev\",\"provider\":\"podman\",\"state\":\"ready\",\"attempt\":\"attempt-1\",\"createdAt\":\"2027-01-01T00:00:00.000Z\",\"pid\":1,\"processStart\":\"0\",\"commandUser\":\"root\"}";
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
/// const programCommand = (program, words, args, sandbox, extraEnv) => spawn(program, [...words, '--backend', 'podman', ...args], { env });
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
        calls_of(rust_sandbox.state.as_path()),
        calls_of(ts_sandbox.state.as_path()),
        "both programs must make the same Podman calls for {name}"
    );
    return rust_output;
}

/// Build two sandboxes with the same stand-in and compare both programs over them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkBoth = (name, args, body, extraEnv = []) => compareRuns(name, args, makeSandbox(body), makeSandbox(body), extraEnv);
/// ```
fn check_both(
    name: &str,
    args: &[&str],
    body: &str,
    extra_env: &[(&str, &str)],
) -> (Sandbox, Sandbox, Output) {
    let rust_sandbox: Sandbox = make_sandbox("mvm-podman-exec-", body);
    let ts_sandbox: Sandbox = make_sandbox("mvm-podman-exec-ts-", body);
    let output: Output = compare_runs(name, args, &rust_sandbox, &ts_sandbox, extra_env);
    return (rust_sandbox, ts_sandbox, output);
}

/// Run the Rust program with the trap `node` on PATH and require a hand-over before Podman.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const expectHandover = (name, args, extraEnv) => { ... };
/// ```
fn expect_handover(
    name: &str,
    args: &[&str],
    extra_env: &[(&str, &str)],
) -> Output {
    let sandbox: Sandbox = make_sandbox("mvm-podman-exec-handover-", "process.exit(0);");
    let output: Output = program_command(Path::new(BIN), &[], args, &sandbox, extra_env)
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

/// A command's exit status and both streams are forwarded unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('runs the command and keeps its streams and status', () => { ... });
/// ```
#[test]
fn runs_the_command_and_keeps_its_streams_and_status() {
    let body: &str = "process.stdout.write('out-line\\n'); process.stderr.write('err-line\\n'); process.exit(7);";
    let (rust_sandbox, _ts_sandbox, output) = check_both(
        "a command with both streams",
        &["exec", "dev", "--", "uname -a"],
        body,
        &[],
    );
    assert_eq!(output.status.code(), Some(7));
    assert_eq!(output.stdout.as_slice(), b"out-line\n");
    assert_eq!(output.stderr.as_slice(), b"err-line\n");
    assert_eq!(
        calls_of(rust_sandbox.state.as_path()),
        vec![vec![
            String::from("exec"),
            String::from("mvm-dev"),
            String::from("/bin/sh"),
            String::from("-c"),
            String::from("uname -a"),
        ]]
    );
}

/// Several caller words are quoted for the container's shell as today's program quotes them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('quotes several words for the container shell', () => { ... });
/// ```
#[test]
fn quotes_several_words_for_the_container_shell() {
    let body: &str = "process.stdout.write('quoted\\n');";
    let (rust_sandbox, _ts_sandbox, output) = check_both(
        "several words with a quote",
        &["exec", "dev", "--", "printf", "%s", "it's"],
        body,
        &[],
    );
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        calls_of(rust_sandbox.state.as_path()),
        vec![vec![
            String::from("exec"),
            String::from("mvm-dev"),
            String::from("/bin/sh"),
            String::from("-c"),
            String::from("'printf' '%s' 'it'\\''s'"),
        ]]
    );
}

/// The first line reaches the caller while the stand-in still holds the second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('prints the first line before the second exists', () => { ... });
/// ```
#[test]
fn prints_the_first_line_before_the_second_exists() {
    let body: &str = "process.stdout.write('first\\n'); const timer = setInterval(() => { if (fs.existsSync(dir + '/hold-released')) { clearInterval(timer); process.stdout.write('second\\n'); } }, 20);";
    let sandbox: Sandbox = make_sandbox("mvm-podman-exec-stream-", body);
    let mut child = program_command(
        Path::new(BIN),
        &[],
        &["exec", "dev", "--", "echo first-and-second"],
        &sandbox,
        &[],
    )
    .stdout(Stdio::piped())
    .stderr(Stdio::null())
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
    while Instant::now() < deadline && !sandbox.state.join("calls.jsonl").exists() {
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
    fs::write(sandbox.state.join("hold-released").as_path(), "")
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('passes invalid utf8 bytes unchanged', () => { ... });
/// ```
#[test]
fn passes_invalid_utf8_bytes_unchanged() {
    let body: &str = "process.stdout.write(Buffer.from([0x61, 0xff, 0xfe, 0x62])); process.stderr.write(Buffer.from([0x80, 0x65, 0x72, 0x72, 0xc3])); process.exitCode = 5;";
    let sandbox: Sandbox = make_sandbox("mvm-podman-exec-bytes-", body);
    let output: Output = program_command(
        Path::new(BIN),
        &[],
        &["exec", "dev", "--", "bytes-command"],
        &sandbox,
        &[],
    )
    .output()
    .expect("the Rust program must start");
    assert!(!sandbox.node_marker.exists(), "no Node may start");
    assert_eq!(output.status.code(), Some(5));
    assert_eq!(output.stdout.as_slice(), b"a\xff\xfeb");
    assert_eq!(output.stderr.as_slice(), b"\x80err\xc3");
}

/// Podman's own error words and status reach the caller when the container is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('keeps podmans status and error when the container is gone', () => { ... });
/// ```
#[test]
fn keeps_podmans_status_when_the_container_is_gone() {
    let body: &str =
        "process.stderr.write('Error: no such container: mvm-dev\\n'); process.exit(125);";
    let (_rust_sandbox, _ts_sandbox, output) = check_both(
        "a container that is gone",
        &["exec", "dev", "--", "true"],
        body,
        &[],
    );
    assert_eq!(output.status.code(), Some(125));
    assert_eq!(
        output.stderr.as_slice(),
        b"Error: no such container: mvm-dev\n"
    );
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
    let body: &str = "process.stdout.write('out-line\\n');";
    let args: [&str; 5] = ["exec", "dev", "--", "uname", "-a"];
    // What: the sandbox the Rust program runs over.
    // Why:  its wrapper proves the hand-over and the real Node answers the call.
    let rust_sandbox: Sandbox = make_sandbox("mvm-podman-exec-user-", body);
    write_command_user_record(&rust_sandbox);
    install_node_wrapper(&rust_sandbox, node.as_path());
    // What: an identical sandbox for today's program.
    // Why:  both runs must see the same stand-in and record.
    let ts_sandbox: Sandbox = make_sandbox("mvm-podman-exec-user-ts-", body);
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
        calls_of(rust_sandbox.state.as_path()),
        calls_of(ts_sandbox.state.as_path()),
        "both programs must make the same Podman calls for a command-user machine"
    );
}

/// Without `--stdin` the command reads an empty input,
/// as today's program gives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reads an empty input without stdin', () => { ... });
/// ```
#[test]
fn reads_an_empty_input_without_stdin() {
    let body: &str = "let data = ''; process.stdin.on('data', (chunk) => { data += chunk.toString(); }); process.stdin.on('end', () => { process.stdout.write(data + 'after\\n'); });";
    let rust_sandbox: Sandbox = make_sandbox("mvm-podman-exec-stdin-", body);
    let ts_sandbox: Sandbox = make_sandbox("mvm-podman-exec-stdin-ts-", body);
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let mut rust_child = program_command(
        Path::new(BIN),
        &[],
        &["exec", "dev", "--", "cat"],
        &rust_sandbox,
        &[],
    )
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .expect("the Rust program must start");
    rust_child
        .stdin
        .as_mut()
        .expect("stdin must be piped")
        .write_all(b"hello-from-input\n")
        .expect("the input must be writable");
    drop(rust_child.stdin.take());
    let rust_output: Output = rust_child
        .wait_with_output()
        .expect("the Rust program must finish");
    let mut ts_child = program_command(
        node.as_path(),
        &[cli_text.as_str()],
        &["exec", "dev", "--", "cat"],
        &ts_sandbox,
        &[],
    )
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .expect("the TypeScript program must start");
    ts_child
        .stdin
        .as_mut()
        .expect("stdin must be piped")
        .write_all(b"hello-from-input\n")
        .expect("the input must be writable");
    drop(ts_child.stdin.take());
    let ts_output: Output = ts_child
        .wait_with_output()
        .expect("the TypeScript program must finish");
    assert!(!rust_sandbox.node_marker.exists(), "no Node may start");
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
        )
    );
    assert_eq!(rust_output.stdout.as_slice(), b"after\n");
    assert_eq!(
        calls_of(rust_sandbox.state.as_path()),
        calls_of(ts_sandbox.state.as_path())
    );
}

/// `--stdin` is handed over to today's program before Podman is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over stdin before podman', () => { expectHandover('stdin', ['exec', '--stdin', 'dev', '--', 'cat'], []); });
/// ```
#[test]
fn hands_over_stdin_before_podman() {
    expect_handover(
        "a call forwarding standard input",
        &["exec", "--stdin", "dev", "--", "cat"],
        &[],
    );
}

/// An invalid machine name is handed over before Podman is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over an invalid name', () => { expectHandover('invalid name', ['exec', 'Bad_Name', '--', 'true'], []); });
/// ```
#[test]
fn hands_over_an_invalid_machine_name_before_podman() {
    expect_handover(
        "an invalid machine name",
        &["exec", "Bad_Name", "--", "true"],
        &[],
    );
}

/// A malformed Podman command variable is handed over before Podman is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over a malformed command variable', () => { expectHandover('malformed variable', ['exec', 'dev', '--', 'true'], [['MVM_PODMAN_COMMAND', 'not json']]); });
/// ```
#[test]
fn hands_over_a_malformed_podman_command_before_podman() {
    expect_handover(
        "a malformed Podman command variable",
        &["exec", "dev", "--", "true"],
        &[("MVM_PODMAN_COMMAND", "not json")],
    );
}

/// An exec with no command word is handed over before Podman is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over an exec with no command', () => { expectHandover('no command', ['exec', 'dev', '--'], []); });
/// ```
#[test]
fn hands_over_an_exec_with_no_command_before_podman() {
    expect_handover("an exec with no command", &["exec", "dev", "--"], &[]);
}

/// A verbose call is handed over before Podman is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over a verbose call', () => { expectHandover('verbose', ['--verbose', 'exec', 'dev', '--', 'true'], []); });
/// ```
#[test]
fn hands_over_a_verbose_call_before_podman() {
    expect_handover(
        "a verbose call",
        &["--verbose", "exec", "dev", "--", "true"],
        &[],
    );
}

/// A logger that speaks differently is handed over before Podman is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('hands over another logger setting', () => { expectHandover('logger', ['exec', 'dev', '--', 'true'], [['MONOCHROMATIC_VERBOSE', 'true']]); });
/// ```
#[test]
fn hands_over_another_logger_setting_before_podman() {
    expect_handover(
        "another logger setting",
        &["exec", "dev", "--", "true"],
        &[("MONOCHROMATIC_VERBOSE", "true")],
    );
}

/// A missing Podman program prints today's two-line sentence and exits one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('names a missing podman', () => { ... });
/// ```
#[test]
fn names_a_missing_podman_program() {
    let (_rust_sandbox, _ts_sandbox, output) = check_both(
        "a missing Podman program",
        &["exec", "dev", "--", "true"],
        "process.exit(0);",
        &[("MVM_PODMAN_COMMAND", "[\"mvm-no-such-podman-command\"]")],
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("was not found in any directory of PATH"),
        "the sentence must name the missing program: {stderr:?}"
    );
    assert!(
        stderr.contains("The podman route needs the Podman command"),
        "the sentence must give today's remedy: {stderr:?}"
    );
}

/// Ctrl-C sent to the started program alone ends both programs by SIGINT,
/// while the command in the container keeps running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ends by sigint and leaves the container command running', () => { ... });
/// ```
#[test]
fn ends_by_sigint_when_the_started_program_only_is_signalled() {
    let body: &str = "fs.writeFileSync(dir + '/started', ''); const timer = setInterval(() => { if (fs.existsSync(dir + '/hold-released')) { clearInterval(timer); fs.writeFileSync(dir + '/done', ''); } }, 20);";
    let rust_sandbox: Sandbox = make_sandbox("mvm-podman-exec-signal-", body);
    let ts_sandbox: Sandbox = make_sandbox("mvm-podman-exec-signal-ts-", body);
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let mut rust_child = program_command(
        Path::new(BIN),
        &[],
        &["exec", "dev", "--", "hold"],
        &rust_sandbox,
        &[],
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
        &[],
    )
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()
    .expect("the TypeScript program must start");
    let deadline: Instant = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline
        && !(rust_sandbox.state.join("started").exists()
            && ts_sandbox.state.join("started").exists())
    {
        if rust_child
            .try_wait()
            .expect("the Rust child status must be readable")
            .is_some()
        {
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    assert!(
        rust_sandbox.state.join("started").exists(),
        "the Rust program must have started Podman"
    );
    assert!(
        ts_sandbox.state.join("started").exists(),
        "the TypeScript program must have started Podman"
    );
    let rust_result = unsafe { libc::kill(rust_child.id() as i32, libc::SIGINT) };
    let ts_result = unsafe { libc::kill(ts_child.id() as i32, libc::SIGINT) };
    assert_eq!(rust_result, 0);
    assert_eq!(ts_result, 0);
    let rust_status = rust_child.wait().expect("the Rust program must end");
    let ts_status = ts_child.wait().expect("the TypeScript program must end");
    assert_eq!(rust_status.signal(), Some(libc::SIGINT));
    assert_eq!(ts_status.signal(), Some(libc::SIGINT));
    assert!(
        !rust_sandbox.state.join("done").exists(),
        "the command in the container must still run after the program is signalled"
    );
    fs::write(rust_sandbox.state.join("hold-released").as_path(), "")
        .expect("the hold release file must be writable");
    fs::write(ts_sandbox.state.join("hold-released").as_path(), "")
        .expect("the hold release file must be writable");
    let done_deadline: Instant = Instant::now() + Duration::from_secs(10);
    while Instant::now() < done_deadline
        && !(rust_sandbox.state.join("done").exists() && ts_sandbox.state.join("done").exists())
    {
        thread::sleep(Duration::from_millis(20));
    }
    assert!(
        rust_sandbox.state.join("done").exists(),
        "the command in the container must finish after the hold is released"
    );
    assert!(!rust_sandbox.node_marker.exists(), "no Node may start");
}
