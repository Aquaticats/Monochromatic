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
/// Import the program finder and the real search path a child finds Node on.
use monochromatic_empty_home::{
    node_on_path,
    real_search_path,
};
/// Import the provider-neutral outcome type and gone reason.
use monochromatic_mvm_command_and_machine::sentences_and_exit_statuses::{
    GuestCommandOutcome,
    RunCommitMachineGoneReason,
};
/// Import who asked for a command and its parts.
/// What:
///     `WhoAsked` is the caller the sending reads its environment and streams from,
///     `WhoAskedParts` builds one from a test's environment and streams,
///     and `AskedToEnd` is the sending's own ending request.
///     Their siblings are the process-wide value `main` builds.
/// Why:
///     Each case reads its stand-in folder and streams from its own caller rather than the test process's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::{
    AskedToEnd,
    WhoAsked,
    WhoAskedParts,
};
/// Import the map that holds one command's environment.
use std::collections::HashMap;
/// Import the owned operating-system string type of one environment entry.
use std::ffi::OsString;
/// Import the filesystem calls that write the stand-in.
use std::fs;
/// Import the writer trait and its result for the captured streams.
use std::io::{
    self,
    Write,
};
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder that starts today's TypeScript program.
use std::process::{
    Command,
    Output,
};
/// Import the shared row list behind each captured stream.
/// What:
///     `Arc` shares one captured row list with the caller,
///     and `Mutex` guards it while a reader thread writes.
///     Their siblings are `Rc` and `RefCell`,
/// which stay inside one thread.
/// Why:
///     The streaming reader runs in another thread and the test reads the rows after the call returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: shared arrays need no lock in single-threaded JS.
/// ```
use std::sync::{
    Arc,
    Mutex,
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

/// One disposable folder holding the stand-in.
struct Sandbox {
    /// The root kept alive while the case runs.
    _root: TempDir,
    /// The stand-in file both programs start through Node.
    stand_in: PathBuf,
    /// The absolute path of Node.
    node: PathBuf,
}

/// Build one sandbox with the hand-written stand-in.
fn make_sandbox() -> Sandbox {
    let root: TempDir = Builder::new()
        .prefix("mvm-beam-sending-")
        .tempdir()
        .expect("the case folder must be creatable");
    let stand_in: PathBuf = root.path().join("beam-stand-in.mjs");
    fs::write(stand_in.as_path(), STAND_IN_SCRIPT).expect("the stand-in must be writable");
    return Sandbox {
        _root: root,
        stand_in,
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
    return vec![
        (
            "PATH".to_owned(),
            real_search_path().to_string_lossy().into_owned(),
        ),
        (
            "HOME".to_owned(),
            sandbox._root.path().to_string_lossy().into_owned(),
        ),
        ("MVM_BEAM_COMMAND".to_owned(), beam_command),
        ("MVM_STANDIN_MODE".to_owned(), mode.to_owned()),
        ("MVM_STANDIN_LISTING".to_owned(), listing.to_owned()),
    ];
}

/// One captured stream's bytes and the moment each chunk arrived.
struct Captured {
    /// The moment the case began.
    started: Instant,
    /// Each chunk's arrival time and bytes.
    rows: Arc<Mutex<Vec<(Duration, Vec<u8>)>>>,
}

/// One writing end of a captured stream.
struct RecordingWriter {
    /// The moment the case began.
    started: Instant,
    /// The shared row list this writer appends to.
    rows: Arc<Mutex<Vec<(Duration, Vec<u8>)>>>,
}

/// Writing a chunk into the captured rows.
/// What:
///     `RecordingWriter::write` records the elapsed time and copies the bytes,
///     and `flush` does nothing.
///     Its sibling is `Captured::bytes`,
/// which joins the recorded chunks.
/// Why:
///     The sending writes to the caller's stream from its reader thread,
///     and the test reads the bytes and their arrival times after the call returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writer = { write(bytes) { rows.push([Date.now() - started, Buffer.from(bytes)]); return bytes.length; }, flush() {} };
/// ```
impl Write for RecordingWriter {
    fn write(
        &mut self,
        buf: &[u8],
    ) -> io::Result<usize> {
        if !buf.is_empty() {
            let at: Duration = self.started.elapsed();
            let mut rows = match self.rows.lock() {
                // No other thread holds the rows.
                Ok(guard) => guard,
                // A panicking reader left the rows available.
                Err(poisoned) => poisoned.into_inner(),
            };
            rows.push((at, buf.to_vec()));
        }
        return Ok(buf.len());
    }

    fn flush(&mut self) -> io::Result<()> {
        return Ok(());
    }
}

/// The chunks one captured stream received.
/// What:
///     `Captured::new` starts a row list at the given moment,
///     `writer` hands one writer end to who asked,
///     `bytes` joins the recorded bytes,
///     and `rows` copies each arrival time and chunk.
///     Its sibling is `RecordingWriter`,
/// which records each chunk.
/// Why:
///     The test reads the caller's own stream without this process's standard streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Captured { constructor(started) { this.rows = []; } writer() {} bytes() {} rows() {} }
/// ```
impl Captured {
    /// Start one captured stream at the given moment.
    fn new(started: Instant) -> Captured {
        return Captured {
            started,
            rows: Arc::new(Mutex::new(Vec::new())),
        };
    }

    /// Hand one writer end of this stream to who asked.
    fn writer(&self) -> Box<dyn Write + Send> {
        return Box::new(RecordingWriter {
            started: self.started,
            rows: Arc::clone(&self.rows),
        });
    }

    /// Copy each recorded chunk and its arrival time.
    fn rows(&self) -> Vec<(Duration, Vec<u8>)> {
        let rows = match self.rows.lock() {
            // No other thread holds the rows.
            Ok(guard) => guard,
            // A panicking reader left the rows available.
            Err(poisoned) => poisoned.into_inner(),
        };
        return rows.clone();
    }

    /// Join the recorded chunks into one byte run.
    fn bytes(&self) -> Vec<u8> {
        let mut joined: Vec<u8> = Vec::new();
        for (_at, chunk) in self.rows() {
            joined.extend_from_slice(chunk.as_slice());
        }
        return joined;
    }
}

/// What one in-process sending answered.
struct SendingResult {
    /// Every byte forwarded to the caller's standard output.
    stdout: Vec<u8>,
    /// Every byte forwarded to the caller's standard error.
    stderr: Vec<u8>,
    /// Each stdout chunk with its arrival time.
    rows: Vec<(Duration, Vec<u8>)>,
    /// The provider-neutral outcome the sending answered.
    outcome: GuestCommandOutcome,
    /// Whether the first-output place was called.
    saw_first_output: bool,
}

/// Make who asked for one sending case.
/// What:
///     `who_for_case` builds the caller's environment,
/// folders and streams for one sending.
///     Its sibling is `run_rust_sending`,
/// which calls the sending with this caller.
/// Why:
///     The sending reads its environment and writes its streams from this caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whoForCase(sandbox, env, output, error) { return WhoAsked.fromParts({ ... }); }
/// ```
fn who_for_case(
    sandbox: &Sandbox,
    env: &[(String, String)],
    output: Box<dyn Write + Send>,
    error: Box<dyn Write + Send>,
) -> WhoAsked {
    // What: this case's environment map.
    // Why:  the sending and its stand-in read every variable from it.
    let mut environment: HashMap<OsString, OsString> = HashMap::new();
    for (key, value) in env {
        environment.insert(OsString::from(key.as_str()), OsString::from(value.as_str()));
    }
    // What: the caller with that environment and the two captured streams.
    // Why:  the sending reads every part from this value.
    return WhoAsked::from_parts(WhoAskedParts {
        words: Vec::new(),
        environment,
        working_folder: Some(sandbox._root.path().to_path_buf()),
        home: Some(sandbox._root.path().to_path_buf()),
        output,
        error,
        output_columns: Option::None,
        ending: AskedToEnd::new(),
    });
}

/// Run one sending in this process and answer its captured streams and outcome.
/// What:
///     `run_rust_sending` builds one caller with captured streams,
///     calls `send_script_once_to_beam`,
///     and answers every byte,
/// arrival time and the outcome.
///     Its sibling is `run_typescript`,
///which runs today's program over the same stand-in.
/// Why:
///     The control compares this crate's sending with today's program without this process's streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runRustSending(sandbox, script, env): Promise<SendingResult> { ... }
/// ```
fn run_rust_sending(
    sandbox: &Sandbox,
    script: &str,
    env: &[(String, String)],
) -> SendingResult {
    // What: the moment this case began.
    // Why:  every arrival time is measured from it.
    let started: Instant = Instant::now();
    // What: the caller's standard output capture.
    // Why:  the sending forwards command output there.
    let stdout_capture: Captured = Captured::new(started);
    // What: the caller's standard error capture.
    // Why:  the sending forwards command errors and the gone sentence there.
    let stderr_capture: Captured = Captured::new(started);
    // What: the caller with both captured streams and the case's environment.
    // Why:  the sending reads its facts and streams from this value.
    let who: WhoAsked = who_for_case(
        sandbox,
        env,
        stdout_capture.writer(),
        stderr_capture.writer(),
    );
    // What: whether the first-output place fired.
    // Why:  a start watch needs to know output started.
    let mut saw_first_output: bool = false;
    // What: what the sending answered.
    // Why:  the control asserts exit statuses, lost connections and deadline sentences on it.
    let outcome: GuestCommandOutcome = send_script_once_to_beam(&who, "dev", script, &mut || {
        saw_first_output = true;
    });
    return SendingResult {
        stdout: stdout_capture.bytes(),
        stderr: stderr_capture.bytes(),
        rows: stdout_capture.rows(),
        outcome,
        saw_first_output,
    };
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

/// Answer the exit status of an exited outcome.
fn exited_code(outcome: GuestCommandOutcome) -> i32 {
    return match outcome {
        // The command ended with this status.
        GuestCommandOutcome::Exited {
            code,
        } => code,
        // Any other outcome names a loss or no answer.
        _ => panic!("the outcome must be exited"),
    };
}

/// Ten paused lines arrive one by one,
/// and the first-output place fires early.
#[test]
fn ten_paused_lines_arrive_as_they_come() {
    let sandbox: Sandbox = make_sandbox();
    let script: &str =
        "i=1; while [ $i -le 10 ]; do echo \"line $i\"; sleep 0.03; i=$((i+1)); done";
    let env: Vec<(String, String)> = case_env(&sandbox, "execute", "[]");
    let result: SendingResult = run_rust_sending(&sandbox, script, &env);
    let expected: String = (1..=10).map(|index| format!("line {index}\n")).collect();
    assert_eq!(String::from_utf8_lossy(result.stdout.as_slice()), expected);
    assert!(result.saw_first_output, "the first-output place must fire");
    assert_eq!(exited_code(result.outcome), 0);
    let first_at: Duration = result
        .rows
        .iter()
        .find(|(_at, chunk)| return chunk.starts_with(b"line "))
        .map(|(at, _chunk)| return *at)
        .expect("the first line must arrive");
    let last_at: Duration = result
        .rows
        .last()
        .map(|(at, _chunk)| return *at)
        .expect("the last line must arrive");
    assert!(
        first_at < Duration::from_millis(400),
        "the first line must reach the caller before the last pause ends; arrived at {first_at:?}"
    );
    assert!(
        last_at - first_at >= Duration::from_millis(150),
        "the lines must arrive as they come, not together at the end; span {:?}",
        last_at - first_at
    );
    let ts_output: Output = run_typescript(&sandbox, script, &env);
    assert_eq!(ts_output.status.code(), Some(0), "today's program exits 0");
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
    let result: SendingResult = run_rust_sending(&sandbox, script, &env);
    assert_eq!(
        String::from_utf8_lossy(result.stdout.as_slice()),
        "out-line\n"
    );
    assert_eq!(
        String::from_utf8_lossy(result.stderr.as_slice()),
        "err-line\n"
    );
    assert_eq!(exited_code(result.outcome), 7);
    let ts_output: Output = run_typescript(&sandbox, script, &env);
    assert_eq!(ts_output.status.code(), Some(7));
    assert_eq!(ts_output.stdout.as_slice(), result.stdout.as_slice());
    assert_eq!(ts_output.stderr.as_slice(), result.stderr.as_slice());
}

/// Output without a last newline reaches the caller byte for byte.
#[test]
fn output_without_a_last_newline_is_forwarded_whole() {
    let sandbox: Sandbox = make_sandbox();
    let script: &str = "printf 'no-newline-at-end'";
    let env: Vec<(String, String)> = case_env(&sandbox, "execute", "[]");
    let result: SendingResult = run_rust_sending(&sandbox, script, &env);
    assert_eq!(result.stdout.as_slice(), b"no-newline-at-end");
    assert_eq!(exited_code(result.outcome), 0);
    let ts_output: Output = run_typescript(&sandbox, script, &env);
    assert_eq!(ts_output.status.code(), Some(0));
    assert_eq!(ts_output.stdout.as_slice(), result.stdout.as_slice());
}

/// A client killed in the middle answers a lost connection,
/// not a status.
#[test]
fn client_killed_in_the_middle_is_a_lost_connection() {
    let sandbox: Sandbox = make_sandbox();
    let script: &str = "ignored";
    let env: Vec<(String, String)> = case_env(&sandbox, "kill", "[]");
    let result: SendingResult = run_rust_sending(&sandbox, script, &env);
    assert_eq!(
        String::from_utf8_lossy(result.stdout.as_slice()),
        "before\n"
    );
    match result.outcome {
        // The killed client lost the connection with no status and no gone reason.
        GuestCommandOutcome::ConnectionLost {
            code,
            gone_reason,
            ..
        } => {
            assert_eq!(code, None);
            assert!(gone_reason.is_none());
        }
        // No other outcome describes a killed client.
        _ => panic!("a killed client must be a lost connection without a gone machine"),
    }
    let ts_output: Output = run_typescript(&sandbox, script, &env);
    assert_eq!(ts_output.stdout.as_slice(), result.stdout.as_slice());
}

/// The client's gone words ask the listing,
/// and a stopped machine ends 121 with its reason.
#[test]
fn gone_words_name_a_gone_machine() {
    let sandbox: Sandbox = make_sandbox();
    let script: &str = "ignored";
    let listing: String = listing_with("stopped", Some("preempted"));
    let env: Vec<(String, String)> = case_env(&sandbox, "gone", listing.as_str());
    let result: SendingResult = run_rust_sending(&sandbox, script, &env);
    assert!(
        result.stdout.is_empty(),
        "the gone client forwarded no guest output"
    );
    match result.outcome {
        // The gone listing names status 121 and Beam's spot-taken-back reason.
        GuestCommandOutcome::ConnectionLost {
            code,
            gone_reason,
            ..
        } => {
            assert_eq!(code, Some(121));
            assert_eq!(gone_reason, Some(RunCommitMachineGoneReason::SpotTakenBack));
        }
        // No other outcome describes a gone machine.
        _ => panic!("a gone machine must carry status 121 and its reason"),
    }
    assert!(
        String::from_utf8_lossy(result.stderr.as_slice()).contains("was taken back by Beam"),
        "the gone sentence must be printed: {}",
        String::from_utf8_lossy(result.stderr.as_slice())
    );
    let ts_output: Output = run_typescript(&sandbox, script, &env);
    assert_eq!(ts_output.status.code(), Some(121));
    assert_eq!(ts_output.stderr.as_slice(), result.stderr.as_slice());
}

/// The client's gone words ask the listing,
/// and a running machine ends 123 with no gone reason.
#[test]
fn gone_words_name_a_running_machine() {
    let sandbox: Sandbox = make_sandbox();
    let script: &str = "ignored";
    let listing: String = listing_with("running", None);
    let env: Vec<(String, String)> = case_env(&sandbox, "gone", listing.as_str());
    let result: SendingResult = run_rust_sending(&sandbox, script, &env);
    match result.outcome {
        // The still-running listing names status 123 and no gone reason.
        GuestCommandOutcome::ConnectionLost {
            code,
            gone_reason,
            ..
        } => {
            assert_eq!(code, Some(123));
            assert!(gone_reason.is_none());
        }
        // No other outcome describes a running machine.
        _ => panic!("a running machine must carry status 123 with no gone reason"),
    }
    assert!(
        String::from_utf8_lossy(result.stderr.as_slice()).contains("still runs"),
        "the still-running sentence must be printed: {}",
        String::from_utf8_lossy(result.stderr.as_slice())
    );
    let ts_output: Output = run_typescript(&sandbox, script, &env);
    assert_eq!(ts_output.status.code(), Some(123));
    assert_eq!(ts_output.stderr.as_slice(), result.stderr.as_slice());
}

/// A long refusal asks the guest's status file and answers that status.
#[test]
fn refused_long_output_asks_the_status_file() {
    let sandbox: Sandbox = make_sandbox();
    let script: &str = "ignored";
    let mut env: Vec<(String, String)> = case_env(&sandbox, "refuse", "[]");
    env.push(("MVM_STANDIN_STATUS_TEXT".to_owned(), "7\n".to_owned()));
    let result: SendingResult = run_rust_sending(&sandbox, script, &env);
    assert_eq!(
        String::from_utf8_lossy(result.stdout.as_slice()),
        "streamed out\n"
    );
    assert_eq!(exited_code(result.outcome), 7);
    let ts_output: Output = run_typescript(&sandbox, script, &env);
    assert_eq!(ts_output.status.code(), Some(7));
    assert_eq!(ts_output.stdout.as_slice(), result.stdout.as_slice());
    assert_eq!(ts_output.stderr.as_slice(), result.stderr.as_slice());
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
    let result: SendingResult = run_rust_sending(&sandbox, script, &env);
    assert_eq!(
        String::from_utf8_lossy(result.stdout.as_slice()),
        "streamed out\n"
    );
    assert_eq!(exited_code(result.outcome), 7);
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
    let result: SendingResult = run_rust_sending(&sandbox, script, &env);
    let elapsed: Duration = started.elapsed();
    assert_eq!(
        String::from_utf8_lossy(result.stdout.as_slice()),
        "started\n"
    );
    match result.outcome {
        // The deadline left the sending unanswered with the deadline sentence.
        GuestCommandOutcome::Unanswered {
            detail,
        } => assert!(
            detail.contains("did not finish before its deadline"),
            "the result must name the deadline: {detail}"
        ),
        // No other outcome describes a deadline that ended the sending.
        _ => panic!("a deadline must answer unanswered with its sentence"),
    }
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
    assert_eq!(ts_output.stdout.as_slice(), result.stdout.as_slice());
}
