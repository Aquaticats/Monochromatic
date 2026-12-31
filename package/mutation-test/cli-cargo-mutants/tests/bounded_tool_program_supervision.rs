//! What:
//!  Real process controls for the supervised program runner:
//!  stdin bytes and working directory,
//!  a deadline stuck child,
//!  cancellation of a running wait,
//!  a lingering descendant holding output,
//!  output past the capture bound,
//!  a refused start and the compatibility shell entry.
//! Why:
//!  Each negative branch of the runner needs a real disposable child with a deadline and no host load.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runCaptured({ program: 'node', args: ['-e', script] });
//! ```

use monochromatic_empty_home as _;

/// Import the typed request and runner under test.
use monochromatic_mutation_test_cli_cargo_mutants::bounded_tool_command_request::BoundedToolRequest;
/// Import the fixture directory layout.
use monochromatic_mutation_test_cli_cargo_mutants::bounded_tool_fixture_directory::BoundedToolFixture;
/// Import the captured output bound.
use monochromatic_mutation_test_cli_cargo_mutants::bounded_tool_output::CAPTURED_OUTPUT_LIMIT;
/// Import the compatibility shell runner.
use monochromatic_mutation_test_cli_cargo_mutants::bounded_tool_run_fixture::run_shell_command;
/// Import process kill for cleanup of a controlled descendant.
use rustix::process::{
    Pid,
    Signal,
    kill_process,
};
/// Import ordered environment maps.
use std::collections::BTreeMap;
/// Import owned OS strings for arguments and environment keys.
use std::ffi::OsString;
/// Import filesystem reading for recorded pids.
use std::fs;
/// Import path types for fixture files.
use std::path::{
    Path,
    PathBuf,
};
/// Import durations and the monotonic clock.
use std::time::{
    Duration,
    Instant,
};

/// What:
///  Returns the native helper executable Cargo built for these tests.
/// Why:
///  Controls start one native process with chosen inert modes and no shell or Node script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.execPath;
/// ```
fn helper_program() -> PathBuf {
    return PathBuf::from(env!("CARGO_BIN_EXE_bounded_tool_fixture"));
}

/// What:
///  Builds the complete environment map of one fixture.
/// Why:
///  The helper writes its pid under `FAKE_DIR` when a control needs to clean it up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(Object.entries(fake.environment));
/// ```
fn fixture_environment(fixture: &BoundedToolFixture) -> BTreeMap<OsString, OsString> {
    let mut environment: BTreeMap<OsString, OsString> = BTreeMap::<OsString, OsString>::new();
    for (name, value) in &fixture.environment {
        environment.insert(OsString::from(name), OsString::from(value));
    }
    return environment;
}

/// What:
///  Builds one request with the fixture environment for a helper mode.
/// Why:
///  Each control varies only its mode,
///  input and deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ program: helper, args: [mode], environment: fixture.environment });
/// ```
fn helper_request(
    fixture: &BoundedToolFixture,
    arguments: Vec<OsString>,
    standard_input: Option<Vec<u8>>,
    deadline: Option<Duration>,
) -> BoundedToolRequest {
    return BoundedToolRequest {
        program: helper_program().into_os_string(),
        arguments,
        working_directory: Some(fixture.working_directory.clone()),
        environment: Some(fixture_environment(fixture)),
        standard_input,
        deadline,
    };
}

/// What:
///  Tells whether a process is alive and not a zombie.
/// Why:
///  A killed descendant that the host has not reaped still appears in `/proc`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.readFileSync(`/proc/${pid}/stat`, 'utf8').split(') ')[1][0] !== 'Z';
/// ```
fn process_runs(pid: u32) -> bool {
    let text: String = match fs::read_to_string(format!("/proc/{pid}/stat")) {
        Ok(value) => value,
        Err(_) => return false,
    };
    let Some(close) = text.rfind(')') else {
        return false;
    };
    let after: &str = match text.get(close + 1..) {
        Some(value) => value.trim_start(),
        None => return false,
    };
    return !after.starts_with('Z');
}

/// What:
///  Kills one process directly when a failing control must not leak it.
/// Why:
///  Cleanup stays local to the disposable child the control started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { process.kill(pid, 'SIGKILL'); } catch {}
/// ```
fn kill_alone(pid: u32) {
    let raw: i32 = match i32::try_from(pid) {
        Ok(value) => value,
        Err(_) => return,
    };
    let Some(process) = Pid::from_raw(raw) else {
        return;
    };
    let _sent: Result<(), rustix::io::Errno> = kill_process(process, Signal::KILL);
}

/// What:
///  Waits for one recorded pid file to appear.
/// Why:
///  Cancellation waits until the helper's descendant exists before aborting the wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (Date.now() < end) { try { return Number(readFileSync(path)); } catch {} await sleep(20); }
/// ```
async fn wait_pid_file(
    path: &Path,
    deadline: Duration,
) -> Option<u32> {
    let began: Instant = Instant::now();
    loop {
        if let Ok(text) = fs::read_to_string(path)
            && let Ok(number) = text.trim().parse::<u32>()
        {
            return Some(number);
        }
        if began.elapsed() >= deadline {
            return None;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// What:
///  Waits until a process no longer runs or a bounded deadline passes.
/// Why:
///  Cleanup after a kill settles a moment after the signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (Date.now() < end) { if (!processRuns(pid)) return true; await sleep(20); } return false;
/// ```
async fn wait_gone(
    pid: u32,
    deadline: Duration,
) -> bool {
    let began: Instant = Instant::now();
    loop {
        if !process_runs(pid) {
            return true;
        }
        if began.elapsed() >= deadline {
            return false;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// What:
///  Checks the typed request API with standard-input bytes,
///  arguments and working directory on tokio.
/// Why:
///  The Git crate needs one reusable call shape without a shell or temp file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runBoundedTool({ program, args: ['echo-stdin'], cwd, input: bytes });
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn request_runs_with_cwd_args_and_stdin_bytes() {
    let fixture: BoundedToolFixture = BoundedToolFixture::create().expect("fixture directory");
    let input: Vec<u8> = b"hello\0stdin\n".to_vec();
    let request: BoundedToolRequest = helper_request(
        &fixture,
        vec![OsString::from("echo-stdin")],
        Some(input.clone()),
        Some(Duration::from_secs(5)),
    );
    let echoed = request.run_awaiting().await.expect("helper echoes stdin");
    assert_eq!(echoed.status, 0);
    assert_eq!(echoed.standard_output, input);
    let cwd_request: BoundedToolRequest = helper_request(
        &fixture,
        vec![OsString::from("print-cwd")],
        None,
        Some(Duration::from_secs(5)),
    );
    let printed = cwd_request.run_awaiting().await.expect("helper prints cwd");
    assert_eq!(printed.status, 0);
    let expected_dir = fs::canonicalize(fixture.working_directory.as_path())
        .expect("fixture working directory is real");
    let actual_dir =
        fs::canonicalize(printed.standard_output_text()).expect("printed directory is real");
    assert_eq!(actual_dir, expected_dir);
}

/// What:
///  Checks that a stuck child ignoring `SIGTERM` is ended at its deadline
///  and the bounded partial output survives.
/// Why:
///  The deadline branch must not hang and must return the capture taken before the stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = await runWithDeadline(100); assert.equal(result.partial.stdout, 'partial');
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn deadline_ends_stuck_child_and_keeps_bounded_partial_output() {
    let fixture: BoundedToolFixture = BoundedToolFixture::create().expect("fixture directory");
    let request: BoundedToolRequest = helper_request(
        &fixture,
        vec![OsString::from("write-stuck"), OsString::from("partial")],
        None,
        Some(Duration::from_millis(100)),
    );
    let began: Instant = Instant::now();
    let result = request.run_awaiting().await;
    let waited: Duration = began.elapsed();
    let error = result.expect_err("the deadline ends the stuck child");
    assert_eq!(error.name(), "CargoMutantsToolingError");
    assert!(
        error
            .message()
            .contains("was still running after 100 ms; stopped waiting and requested SIGKILL."),
        "{}",
        error.message()
    );
    let partial = error
        .partial_output()
        .expect("deadline keeps partial output");
    assert_eq!(partial.standard_output, b"partial".to_vec());
    assert!(waited < Duration::from_secs(8), "waited {waited:?}");
    let pid_text: String =
        fs::read_to_string(fixture.directory.join("self.pid")).expect("helper recorded its pid");
    let pid: u32 = pid_text.trim().parse().expect("pid is a number");
    assert!(
        wait_gone(pid, Duration::from_secs(2)).await,
        "stuck child ended"
    );
}

/// What:
///  Checks that aborting a running wait ends its child and descendant.
/// Why:
///  Dropping the future must run synchronous cleanup rather than leak the process tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handle = spawn(run()); handle.abort(); assert.equal(processRuns(descendant), false);
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn cancellation_drop_ends_child_tree_and_descendant() {
    let fixture: BoundedToolFixture = BoundedToolFixture::create().expect("fixture directory");
    let request: BoundedToolRequest =
        helper_request(&fixture, vec![OsString::from("spawn-and-wait")], None, None);
    let task = tokio::spawn(async move {
        return request.run_awaiting().await;
    });
    let pid_file: PathBuf = fixture.directory.join("descendant.pid");
    let descendant: Option<u32> = wait_pid_file(pid_file.as_path(), Duration::from_secs(2)).await;
    let pid: u32 = descendant.expect("helper recorded its descendant");
    task.abort();
    let _cancelled: Result<
        Result<
            monochromatic_mutation_test_cli_cargo_mutants::bounded_tool_output::BoundedToolOutput,
            monochromatic_mutation_test_cli_cargo_mutants::bounded_tool_error::BoundedToolError,
        >,
        tokio::task::JoinError,
    > = task.await;
    let ended: bool = wait_gone(pid, Duration::from_secs(2)).await;
    if !ended {
        kill_alone(pid);
    }
    assert!(ended, "descendant ended with the cancelled wait");
}

/// What:
///  Checks that a descendant holding output open does not hold the wait.
/// Why:
///  The capture uses anonymous files,
///  so only the child's end bounds the wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = await runInFixture({ program: 'node', args: ['linger'] }); assert.equal(result.stdout, 'parent');
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn lingering_descendant_holding_output_does_not_hold_the_wait() {
    let fixture: BoundedToolFixture = BoundedToolFixture::create().expect("fixture directory");
    let request: BoundedToolRequest = helper_request(
        &fixture,
        vec![OsString::from("linger-output")],
        None,
        Some(Duration::from_secs(2)),
    );
    let began: Instant = Instant::now();
    let output = request.run_awaiting().await.expect("parent run finishes");
    let waited: Duration = began.elapsed();
    assert_eq!(output.status, 0);
    assert_eq!(output.standard_output, b"parent".to_vec());
    assert!(waited < Duration::from_secs(1), "waited {waited:?}");
    let pid_file: PathBuf = fixture.directory.join("descendant.pid");
    let pid: u32 = wait_pid_file(pid_file.as_path(), Duration::from_secs(1))
        .await
        .expect("descendant recorded");
    assert!(process_runs(pid), "the descendant still holds the stream");
    kill_alone(pid);
    let _ended: bool = wait_gone(pid, Duration::from_secs(2)).await;
}

/// What:
///  Checks that output past the bound keeps only the last limit bytes.
/// Why:
///  A large stream must not grow the returned result past `CAPTURED_OUTPUT_LIMIT`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = await run(limit + 1024); assert.equal(result.stdout.length, limit);
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn output_past_the_capture_limit_keeps_only_bounded_tail() {
    let fixture: BoundedToolFixture = BoundedToolFixture::create().expect("fixture directory");
    let count: u64 = (CAPTURED_OUTPUT_LIMIT as u64) + 1024;
    let request: BoundedToolRequest = helper_request(
        &fixture,
        vec![
            OsString::from("large-output"),
            OsString::from(count.to_string()),
        ],
        None,
        Some(Duration::from_secs(10)),
    );
    let output = request.run_awaiting().await.expect("large output run");
    assert_eq!(output.status, 0);
    assert_eq!(output.standard_output.len(), CAPTURED_OUTPUT_LIMIT);
    assert_eq!(output.standard_output.first(), Some(&b'a'));
    assert!(
        output.notes.iter().any(|note| {
            return note.contains("bytes at the start");
        }),
        "capture notes name omitted bytes: {:?}",
        output.notes
    );
}

/// What:
///  Checks that a refused start returns a typed error at once.
/// Why:
///  The start branch must not hang or lose the Node-compatible sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await assert.rejects(run({ program: 'definitely-not-an-installed-program' }), /spawn .* ENOENT/);
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn failed_start_reports_missing_program() {
    let mut request: BoundedToolRequest =
        BoundedToolRequest::new("definitely-not-an-installed-program");
    request.deadline = Some(Duration::from_secs(1));
    let began: Instant = Instant::now();
    let error = request
        .run_awaiting()
        .await
        .expect_err("missing program is refused");
    assert_eq!(error.name(), "Error");
    assert_eq!(
        error.message(),
        "spawn definitely-not-an-installed-program ENOENT"
    );
    assert!(began.elapsed() < Duration::from_secs(1));
}

/// What:
///  Checks the compatibility shell entry point on a fixed builtin command.
/// Why:
///  `runShellCommand` remains available for callers that name `sh -c` commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runShellCommand({ fake, command: 'printf out; printf err >&2', workingDirectory });
/// ```
#[test]
fn shell_entry_runs_a_fixed_short_command() {
    let fixture: BoundedToolFixture = BoundedToolFixture::create().expect("fixture directory");
    let extra: BTreeMap<String, String> = BTreeMap::<String, String>::new();
    let run = run_shell_command(
        &fixture,
        "printf out; printf err >&2",
        fixture.working_directory.as_path(),
        &extra,
        Some(Duration::from_secs(5)),
    )
    .expect("shell command runs");
    assert_eq!(run.status, 0);
    assert_eq!(run.stdout, "out");
    assert_eq!(run.stderr, "err");
}
