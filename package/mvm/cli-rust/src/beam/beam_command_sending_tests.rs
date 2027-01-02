//! What:
//!     Controls for `send_script_once_to_beam` over a hand-written Beam CLI stand-in,
//!     comparing this crate's sending with today's `streamBeamCommand` on the same input.
//! Why:
//!     The one sending must stream lines as they come,
//!     keep byte-exact output and status,
//!     tell a gone machine from a running one,
//!     stop at its deadline and treat a killed client as a lost connection.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // beam-command-sending.unit.test.ts: run both programs against one stand-in.
//! ```

/// Import the function under test.
use super::send_script_once_to_beam;
/// Import the provider-neutral outcome type.
use monochromatic_mvm_command_and_machine::sentences_and_exit_statuses::GuestCommandOutcome;
/// Import the filesystem calls that write the stand-in and its listing.
use std::fs;
/// Import the buffered reader and write trait for captured streams.
use std::io::{
    BufRead,
    BufReader,
    Read as _,
    Write as _,
};
/// Import the owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder and its stream handles.
use std::process::{
    Child,
    Command,
    Output,
    Stdio,
};
/// Import the clock types for measuring arrival and deadlines.
use std::time::{
    Duration,
    Instant,
};
/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// The hand-written stand-in for the `beam` CLI used by these controls only.
/// It reaches no provider and makes no claim about real Beam replies;
/// each mode is chosen by `MVM_STANDIN_MODE`,
/// and `execute` runs the wrapped guest shell script locally so pauses,
/// bytes and statuses arrive as they would.
const STAND_IN_SCRIPT: &str = r#"import { spawn } from 'node:child_process';
const args = process.argv.slice(2);
const mode = process.env.MVM_STANDIN_MODE ?? 'execute';
const marker = '__MVM_BEAM_STREAM_END_5c2f0a__';
if (args.includes('vm') && args.includes('list')) {
  process.stdout.write(`${process.env.MVM_STANDIN_LISTING ?? '[]'}\n`);
  process.exit(0);
}
const dash = args.indexOf('--');
const words = dash >= 0 ? args.slice(dash + 1) : [];
const wrapped = words[2] ?? '';
if (args.includes('--json')) {
  if (wrapped.includes('command-status')) {
    process.stdout.write(`${JSON.stringify({ exit_code: 0, stderr: '', stdout: process.env.MVM_STANDIN_STATUS_TEXT ?? '' })}\n`);
    process.exit(0);
  }
  process.stdout.write(`${JSON.stringify({ exit_code: 0, stderr: '', stdout: '' })}\n`);
  process.exit(0);
}
if (mode === 'kill') {
  process.stdout.write('before\n');
  setTimeout(() => { process.kill(process.pid, 'SIGKILL'); }, 30);
} else if (mode === 'sleep') {
  process.stdout.write('started\n');
  setInterval(() => {}, 1000);
} else if (mode === 'gone') {
  process.stderr.write(marker);
  process.stderr.write('! Unable to cancel process 1076: <_InactiveRpcError of RPC that terminated with:\n        status = StatusCode.DEADLINE_EXCEEDED\n        details = "Deadline Exceeded"\n>\n\u2717 sandbox process manager address unavailable\n');
  process.exitCode = 1;
} else if (mode === 'refuse') {
  process.stdout.write('streamed out\n');
  process.stderr.write('streamed err\n');
  process.stderr.write('Error: rpc error: code = ResourceExhausted desc = grpc: received message larger than max (100000007 vs. 16777216)\n');
  process.exitCode = 1;
} else {
  const child = spawn('sh', ['-c', wrapped], { stdio: ['ignore', 'inherit', 'inherit'] });
  child.on('exit', (code) => { process.exitCode = code ?? 1; });
}
"#;

/// The line the child test prints before it calls the sending,
/// so the parent separates the harness's own words from the forwarded streams.
const CHILD_SENTINEL: &str = "MVM_OUTPUT_BEGIN\n";

/// The child test name the parent runs with `--exact`.
const CHILD_TEST_NAME: &str = "beam::beam_command_sending::tests::child_sends_one_script_entry";

/// One disposable folder holding the stand-in and the child's outcome file.
struct Sandbox {
    /// The root kept alive while the case runs.
    _root: TempDir,
    /// The stand-in file both programs start through Node.
    stand_in: PathBuf,
    /// Where the child test writes its outcome words.
    outcome_path: PathBuf,
    /// The absolute path of Node.
    node: PathBuf,
}

/// Find Node on this test process's `PATH`.
fn node_on_path() -> PathBuf {
    let path = std::env::var_os("PATH").expect("this test needs PATH to find Node");
    for folder in std::env::split_paths(path.as_os_str()) {
        let candidate: PathBuf = folder.join("node");
        if candidate.is_file() {
            return candidate;
        }
    }
    panic!("no executable node on PATH");
}

/// Build one sandbox with the hand-written stand-in.
fn make_sandbox() -> Sandbox {
    let root: TempDir = Builder::new()
        .prefix("mvm-beam-sending-")
        .tempdir()
        .expect("the case folder must be creatable");
    let stand_in: PathBuf = root.path().join("beam-stand-in.mjs");
    fs::write(stand_in.as_path(), STAND_IN_SCRIPT).expect("the stand-in must be writable");
    let outcome_path: PathBuf = root.path().join("outcome.txt");
    return Sandbox {
        _root: root,
        stand_in,
        outcome_path,
        node: node_on_path(),
    };
}

/// The environment words both programs read for one case.
fn case_env(
    sandbox: &Sandbox,
    mode: &str,
    listing: &str,
) -> Vec<(String, String)> {
    let beam_command: String = serde_json::to_string(&[
        sandbox.node.to_str().expect("the Node path must be UTF-8"),
        sandbox
            .stand_in
            .to_str()
            .expect("the stand-in path must be UTF-8"),
    ])
    .expect("the stand-in command must encode as JSON");
    let mut env: Vec<(String, String)> = vec![
        ("PATH".to_owned(), std::env::var("PATH").unwrap_or_default()),
        (
            "HOME".to_owned(),
            sandbox._root.path().to_string_lossy().into_owned(),
        ),
        ("MVM_BEAM_COMMAND".to_owned(), beam_command),
        ("MVM_STANDIN_MODE".to_owned(), mode.to_owned()),
        ("MVM_STANDIN_LISTING".to_owned(), listing.to_owned()),
    ];
    if let Ok(timeout) = std::env::var("MVM_BEAM_STREAM_EXEC_TIMEOUT_MS") {
        env.push(("MVM_BEAM_STREAM_EXEC_TIMEOUT_MS".to_owned(), timeout));
    }
    return env;
}

/// Run the Rust child test that calls one sending and collects its streams.
fn run_rust_child(
    sandbox: &Sandbox,
    script: &str,
    env: &[(String, String)],
) -> (Output, String) {
    let mut command: Command =
        Command::new(std::env::current_exe().expect("the test binary path must be readable"));
    command.args(["--exact", CHILD_TEST_NAME, "--nocapture"]);
    for (key, value) in env {
        command.env(key.as_str(), value.as_str());
    }
    command.env("MVM_TEST_CHILD", "1");
    command.env("MVM_TEST_SCRIPT", script);
    command.env(
        "MVM_TEST_OUTCOME",
        sandbox
            .outcome_path
            .to_str()
            .expect("the outcome path must be UTF-8"),
    );
    let output: Output = command.output().expect("the child test must start");
    let outcome: String = fs::read_to_string(sandbox.outcome_path.as_path()).unwrap_or_default();
    return (output, outcome);
}

/// Strip the child's harness words up to the sentinel from its standard output.
fn forwarded_stdout(
    output: &[u8],
    sentinel: &str,
) -> Vec<u8> {
    let needle: &[u8] = sentinel.as_bytes();
    for at in 0..output.len() {
        if output[at..].starts_with(needle) {
            return output[at + needle.len()..].to_vec();
        }
    }
    panic!("the child's sentinel was missing from its output");
}

/// Run today's `streamBeamCommand` through Node on the same stand-in and words.
fn run_typescript(
    sandbox: &Sandbox,
    script: &str,
    env: &[(String, String)],
) -> Output {
    let module_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/src/backend/beam/stream-beam-command.ts");
    let module_url: String = format!(
        "file://{}",
        module_path.to_str().expect("the module path must be UTF-8")
    );
    let eval: &str = "const { streamBeamCommand } = await import(process.env.MVM_TEST_MODULE); const code = await streamBeamCommand({ name: 'dev', words: ['sh', '-c', process.env.MVM_TEST_SCRIPT] }); process.exitCode = code;";
    let mut command: Command = Command::new(sandbox.node.as_path());
    command.args(["--input-type=module-typescript", "--eval", eval]);
    for (key, value) in env {
        command.env(key.as_str(), value.as_str());
    }
    command.env("MVM_TEST_MODULE", module_url.as_str());
    command.env("MVM_TEST_SCRIPT", script);
    return command.output().expect("today's program must start");
}

/// A machine listing naming `mvm-dev` with the given status and reason.
fn listing_with(
    status: &str,
    reason: Option<&str>,
) -> String {
    let mut record = serde_json::Map::new();
    record.insert("name".to_owned(), serde_json::Value::from("mvm-dev"));
    record.insert("status".to_owned(), serde_json::Value::from(status));
    if let Some(words) = reason {
        record.insert("stop_reason".to_owned(), serde_json::Value::from(words));
    }
    return serde_json::Value::Array(vec![serde_json::Value::Object(record)]).to_string();
}

/// The names the child asks for,
/// run with this process's test name.
fn child_sends_one_script() {
    if std::env::var_os("MVM_TEST_CHILD").is_none() {
        return;
    }
    let script: String = std::env::var("MVM_TEST_SCRIPT").expect("the script must be set");
    let outcome_path: String =
        std::env::var("MVM_TEST_OUTCOME").expect("the outcome path must be set");
    let started: Instant = Instant::now();
    let mut first_ms: Option<u128> = None;
    // What: the line separating the harness header from forwarded output.
    // Why:  the parent reads only bytes after this line as the sending's output.
    let mut stdout = std::io::stdout().lock();
    let _ = stdout.write_all(CHILD_SENTINEL.as_bytes());
    let _ = stdout.flush();
    drop(stdout);
    let outcome: GuestCommandOutcome =
        send_script_once_to_beam("dev", script.as_str(), &mut || {
            if first_ms.is_none() {
                first_ms = Some(started.elapsed().as_millis());
            }
        });
    let words: String = match outcome {
        GuestCommandOutcome::Exited {
            code,
        } => format!("exited {code}"),
        GuestCommandOutcome::ConnectionLost {
            code,
            gone_reason,
            detail,
        } => format!("connection-lost {code:?} {gone_reason:?} {detail}"),
        GuestCommandOutcome::Unanswered {
            detail,
        } => format!("unanswered {detail}"),
    };
    fs::write(
        outcome_path.as_str(),
        format!("{words}\nfirst_ms={}\n", first_ms.unwrap_or(u128::MAX)),
    )
    .expect("the outcome file must be writable");
    std::process::exit(0);
}

/// The child test registry entry the parent starts.
#[test]
fn child_sends_one_script_entry() {
    child_sends_one_script();
}

/// Ten paused lines arrive one by one,
/// and the first-output place fires early.
#[test]
fn ten_paused_lines_arrive_as_they_come() {
    let sandbox: Sandbox = make_sandbox();
    let script: &str =
        "i=1; while [ $i -le 10 ]; do echo \"line $i\"; sleep 0.03; i=$((i+1)); done";
    let env: Vec<(String, String)> = case_env(&sandbox, "execute", "[]");
    let mut command: Command =
        Command::new(std::env::current_exe().expect("the test binary path must be readable"));
    command.args(["--exact", CHILD_TEST_NAME, "--nocapture"]);
    for (key, value) in &env {
        command.env(key.as_str(), value.as_str());
    }
    command.env("MVM_TEST_CHILD", "1");
    command.env("MVM_TEST_SCRIPT", script);
    command.env(
        "MVM_TEST_OUTCOME",
        sandbox
            .outcome_path
            .to_str()
            .expect("the outcome path must be UTF-8"),
    );
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    let mut child: Child = command.spawn().expect("the child test must start");
    let started: Instant = Instant::now();
    let stdout_pipe = child.stdout.take().expect("stdout must be piped");
    let mut reader = BufReader::new(stdout_pipe);
    let mut line: String = String::new();
    let mut first_line_seconds: Option<f64> = None;
    let mut last_line_seconds: f64 = 0.0;
    let mut seen: usize = 0;
    loop {
        line.clear();
        let count: usize = reader
            .read_line(&mut line)
            .expect("stdout must be readable");
        if count == 0 {
            break;
        }
        if line.starts_with("line ") {
            let at: f64 = started.elapsed().as_secs_f64();
            if first_line_seconds.is_none() {
                first_line_seconds = Some(at);
            }
            last_line_seconds = at;
            seen += 1;
        }
    }
    let mut stderr_pipe = child.stderr.take().expect("stderr must be piped");
    let mut stderr_words: String = String::new();
    let _ = stderr_pipe.read_to_string(&mut stderr_words);
    let status = child.wait().expect("the child test must end");
    assert!(status.success(), "the child test must pass");
    assert_eq!(seen, 10, "ten lines must reach the caller");
    let first_at: f64 = first_line_seconds.expect("the first line must arrive");
    assert!(
        first_at < 0.40,
        "the first line must reach the caller before the last pause ends; arrived at {first_at}s"
    );
    assert!(
        last_line_seconds - first_at >= 0.15,
        "the lines must arrive as they come, not together at the end; span {}s",
        last_line_seconds - first_at
    );
    let outcome: String = fs::read_to_string(sandbox.outcome_path.as_path()).expect("outcome read");
    assert!(
        outcome.starts_with("exited 0\n"),
        "the outcome must be exited 0: {outcome}"
    );
    assert!(
        !outcome.contains(&format!("first_ms={}", u128::MAX)),
        "the first-output place must fire: {outcome}"
    );
    let ts_output: Output = run_typescript(&sandbox, script, &env);
    assert_eq!(ts_output.status.code(), Some(0), "today's program exits 0");
    let expected: String = (1..=10).map(|index| format!("line {index}\n")).collect();
    assert_eq!(
        String::from_utf8_lossy(ts_output.stdout.as_slice()),
        expected
    );
}

/// A guest status of 7 is the command's own ending,
/// never a loss.
#[test]
fn status_seven_ends_with_that_status() {
    let sandbox: Sandbox = make_sandbox();
    let script: &str = "printf 'out-line\\n'; printf 'err-line\\n' >&2; exit 7";
    let env: Vec<(String, String)> = case_env(&sandbox, "execute", "[]");
    let (output, outcome) = run_rust_child(&sandbox, script, &env);
    let stdout: Vec<u8> = forwarded_stdout(output.stdout.as_slice(), CHILD_SENTINEL);
    assert_eq!(String::from_utf8_lossy(stdout.as_slice()), "out-line\n");
    assert_eq!(
        String::from_utf8_lossy(output.stderr.as_slice()),
        "err-line\n"
    );
    assert!(
        outcome.starts_with("exited 7\n"),
        "status 7 must be the ending: {outcome}"
    );
    let ts_output: Output = run_typescript(&sandbox, script, &env);
    assert_eq!(ts_output.status.code(), Some(7));
    assert_eq!(ts_output.stdout.as_slice(), stdout.as_slice());
    assert_eq!(ts_output.stderr.as_slice(), output.stderr.as_slice());
}

/// Output without a last newline reaches the caller byte for byte.
#[test]
fn output_without_a_last_newline_is_forwarded_whole() {
    let sandbox: Sandbox = make_sandbox();
    let script: &str = "printf 'no-newline-at-end'";
    let env: Vec<(String, String)> = case_env(&sandbox, "execute", "[]");
    let (output, outcome) = run_rust_child(&sandbox, script, &env);
    let stdout: Vec<u8> = forwarded_stdout(output.stdout.as_slice(), CHILD_SENTINEL);
    assert_eq!(stdout.as_slice(), b"no-newline-at-end");
    assert!(
        outcome.starts_with("exited 0\n"),
        "the status must be zero: {outcome}"
    );
    let ts_output: Output = run_typescript(&sandbox, script, &env);
    assert_eq!(ts_output.status.code(), Some(0));
    assert_eq!(ts_output.stdout.as_slice(), stdout.as_slice());
}

/// A client killed in the middle answers a lost connection,
/// not a status.
#[test]
fn client_killed_in_the_middle_is_a_lost_connection() {
    let sandbox: Sandbox = make_sandbox();
    let script: &str = "ignored";
    let env: Vec<(String, String)> = case_env(&sandbox, "kill", "[]");
    let (output, outcome) = run_rust_child(&sandbox, script, &env);
    let stdout: Vec<u8> = forwarded_stdout(output.stdout.as_slice(), CHILD_SENTINEL);
    assert_eq!(String::from_utf8_lossy(stdout.as_slice()), "before\n");
    assert!(
        outcome.starts_with("connection-lost None None "),
        "a killed client must be a lost connection without a gone machine: {outcome}"
    );
    let ts_output: Output = run_typescript(&sandbox, script, &env);
    assert_eq!(ts_output.stdout.as_slice(), stdout.as_slice());
}

/// The client's gone words ask the listing,
/// and a stopped machine ends 121 with its reason.
#[test]
fn gone_words_name_a_gone_machine() {
    let sandbox: Sandbox = make_sandbox();
    let script: &str = "ignored";
    let listing: String = listing_with("stopped", Some("preempted"));
    let env: Vec<(String, String)> = case_env(&sandbox, "gone", listing.as_str());
    let (output, outcome) = run_rust_child(&sandbox, script, &env);
    let stdout: Vec<u8> = forwarded_stdout(output.stdout.as_slice(), CHILD_SENTINEL);
    assert!(
        stdout.is_empty(),
        "the gone client forwarded no guest output"
    );
    assert!(
        outcome.starts_with("connection-lost Some(121) Some(SpotTakenBack) "),
        "a gone machine must carry status 121 and its reason: {outcome}"
    );
    let ts_output: Output = run_typescript(&sandbox, script, &env);
    assert_eq!(ts_output.status.code(), Some(121));
    assert_eq!(ts_output.stderr.as_slice(), output.stderr.as_slice());
    assert!(
        String::from_utf8_lossy(output.stderr.as_slice()).contains("was taken back by Beam"),
        "the gone sentence must be printed: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
}

/// The client's gone words ask the listing,
/// and a running machine ends 123 with no gone reason.
#[test]
fn gone_words_name_a_running_machine() {
    let sandbox: Sandbox = make_sandbox();
    let script: &str = "ignored";
    let listing: String = listing_with("running", None);
    let env: Vec<(String, String)> = case_env(&sandbox, "gone", listing.as_str());
    let (output, outcome) = run_rust_child(&sandbox, script, &env);
    assert!(
        outcome.starts_with("connection-lost Some(123) None "),
        "a running machine must carry status 123 with no gone reason: {outcome}"
    );
    let ts_output: Output = run_typescript(&sandbox, script, &env);
    assert_eq!(ts_output.status.code(), Some(123));
    assert_eq!(ts_output.stderr.as_slice(), output.stderr.as_slice());
    assert!(
        String::from_utf8_lossy(output.stderr.as_slice()).contains("still runs"),
        "the still-running sentence must be printed: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
}

/// A long refusal asks the guest's status file and answers that status.
#[test]
fn refused_long_output_asks_the_status_file() {
    let sandbox: Sandbox = make_sandbox();
    let script: &str = "ignored";
    let mut env: Vec<(String, String)> = case_env(&sandbox, "refuse", "[]");
    env.push(("MVM_STANDIN_STATUS_TEXT".to_owned(), "7\n".to_owned()));
    let (output, outcome) = run_rust_child(&sandbox, script, &env);
    let stdout: Vec<u8> = forwarded_stdout(output.stdout.as_slice(), CHILD_SENTINEL);
    assert_eq!(String::from_utf8_lossy(stdout.as_slice()), "streamed out\n");
    assert!(
        outcome.starts_with("exited 7\n"),
        "the guest status file's status must answer: {outcome}"
    );
    let ts_output: Output = run_typescript(&sandbox, script, &env);
    assert_eq!(ts_output.status.code(), Some(7));
    assert_eq!(ts_output.stdout.as_slice(), stdout.as_slice());
    assert_eq!(ts_output.stderr.as_slice(), output.stderr.as_slice());
}

/// A question timeout below one millisecond keeps the default bound,
/// as every other limit does.
#[test]
fn a_question_timeout_below_one_millisecond_keeps_the_default() {
    let sandbox: Sandbox = make_sandbox();
    let script: &str = "ignored";
    let mut env: Vec<(String, String)> = case_env(&sandbox, "refuse", "[]");
    env.push(("MVM_STANDIN_STATUS_TEXT".to_owned(), "7\n".to_owned()));
    env.push((
        "MVM_BEAM_MACHINE_QUESTION_TIMEOUT_MS".to_owned(),
        "0.5".to_owned(),
    ));
    let (output, outcome) = run_rust_child(&sandbox, script, &env);
    let stdout: Vec<u8> = forwarded_stdout(output.stdout.as_slice(), CHILD_SENTINEL);
    assert_eq!(String::from_utf8_lossy(stdout.as_slice()), "streamed out\n");
    assert!(
        outcome.starts_with("exited 7\n"),
        "a bound below one millisecond must keep the default and read the status file: {outcome}"
    );
}

/// A one-second deadline stops the sending and names the deadline.
#[test]
fn a_one_second_deadline_stops_the_sending() {
    let sandbox: Sandbox = make_sandbox();
    let script: &str = "ignored";
    let mut env: Vec<(String, String)> = case_env(&sandbox, "sleep", "[]");
    env.push((
        "MVM_BEAM_STREAM_EXEC_TIMEOUT_MS".to_owned(),
        "1000".to_owned(),
    ));
    let started: Instant = Instant::now();
    let (output, outcome) = run_rust_child(&sandbox, script, &env);
    let elapsed: Duration = started.elapsed();
    let stdout: Vec<u8> = forwarded_stdout(output.stdout.as_slice(), CHILD_SENTINEL);
    assert_eq!(String::from_utf8_lossy(stdout.as_slice()), "started\n");
    assert!(
        outcome.contains("did not finish before its deadline"),
        "the result must name the deadline: {outcome}"
    );
    assert!(
        elapsed < Duration::from_secs(10),
        "the deadline must end the sending promptly: {elapsed:?}"
    );
    let ts_started: Instant = Instant::now();
    let ts_output: Output = run_typescript(&sandbox, script, &env);
    let ts_elapsed: Duration = ts_started.elapsed();
    assert!(
        ts_elapsed >= Duration::from_millis(800) && ts_elapsed < Duration::from_secs(8),
        "today's program stops at the same deadline: {ts_elapsed:?}"
    );
    assert_eq!(ts_output.stdout.as_slice(), stdout.as_slice());
}
