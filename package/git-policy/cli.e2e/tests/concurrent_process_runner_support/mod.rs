//! What:
//!  Fixture loading,
//!  command building and result comparison for the concurrent process runner tests.
//! Why:
//!  The runner test executes the committed TypeScript capture corpus against the real native helper.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import cases from '../fixtures/concurrent-process/runner_cases.json' with { type: 'json' };
//! ```

/// Import the public command,
/// error and outcome types under test.
/// What:
///     `CommandSpec`,
/// `FixtureCommandError` and `ProcessOutcome` are the boundary records.
/// Why:
///     The runner controls build requests and compare the shared outcome shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FixtureCommandError, type CommandSpec, type ProcessOutcome } from 'git-policy-cli-e2e';
/// ```
use git_policy_cli_e2e::concurrent_process::{
    CommandSpec,
    FixtureCommandError,
    ProcessOutcome,
};

/// Import the filesystem and path types used to materialize each case root.
/// What:
///     `fs` creates the shared test root and `Path` addresses it.
/// Why:
///     Every runner case runs in a disposable folder produced by `tempfile`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtemp } from 'node:fs/promises';
/// ```
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// Import the async-aware lock and guard that serialize tests sharing the process-wide group registry.
/// What:
///     One static `tokio::sync::Mutex<()>` makes each test hold the runner lock for its whole body.
/// Why:
///     `killActiveGroups` affects every group in this process,
///     and a threaded run must not let one test kill another test's child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runnerLock = new Mutex();
/// ```
use tokio::sync::{
    Mutex,
    MutexGuard,
};

/// Import the duration and clock used by bounded waits in test support.
/// What:
///     `Duration` bounds file waits and `Instant` checks the deadline.
/// Why:
///     No test support wait may run forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Date.now() + timeoutMs;
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import the JSON value type used to read the committed capture fixtures.
/// What:
///     `Value` is any parsed JSON document.
/// Why:
///     The fixture file holds objects,
///     arrays,
///     strings and numbers without a hand-written record type for every row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = JSON.parse(text);
/// ```
use serde_json::Value;

/// What:
///  The one lock that serializes all tests which start child processes.
/// Why:
///  The active group registry is process-wide and `killActiveGroups` kills every recorded group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runnerLock = new Mutex();
/// ```
static RUNNER_LOCK: Mutex<()> = Mutex::const_new(());

/// What:
///  Acquire the process-wide runner test lock.
/// Why:
///  Each runner test keeps its children and active-group snapshots isolated from sibling tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runnerLock.acquire();
/// ```
pub async fn lock_runner() -> MutexGuard<'static, ()> {
    return RUNNER_LOCK.lock().await;
}

/// What:
///  Return the path of the built native helper executable.
/// Why:
///  The captured cases run the helper program instead of Node or a shell script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const program = process.execPath;
/// ```
pub fn helper_binary() -> PathBuf {
    return PathBuf::from(env!("CARGO_BIN_EXE_concurrent_process_helper_program"));
}

/// What:
///  Create one disposable case root under the package test target folder.
/// Why:
///  Scratch folders stay in the build directory and are removed when the temp guard drops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdtemp(join(targetTmp, prefix));
/// ```
pub fn fresh_root(prefix: &str) -> tempfile::TempDir {
    let base: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(base.as_path()).expect("the test scratch root is made");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("the disposable case root is made");
}

/// What:
///  Read the committed runner capture document.
/// Why:
///  The test compares the Rust runner against the exact TypeScript cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('runner_cases.json', 'utf8'));
/// ```
pub fn runner_fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../../fixtures/concurrent-process/runner_cases.json"
    ))
    .expect("the runner capture fixture is JSON");
}

/// What:
///  Replace the fixture placeholders with the case's real paths.
/// Why:
///  The capture stores `<root>` and `<program>` so no temporary path is committed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll('<root>', root).replaceAll('<program>', program);
/// ```
pub fn materialize(
    text: &str,
    root: &Path,
    program: &Path,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    let program_text: String = program.to_string_lossy().into_owned();
    return text
        .replace("<root>", root_text.as_str())
        .replace("<program>", program_text.as_str());
}

/// What:
///  Replace the real case paths with the fixture placeholders.
/// Why:
///  Actual stream and error text compares with the normalized capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll(program, '<program>').replaceAll(root, '<root>');
/// ```
pub fn normalize_text(
    text: &str,
    root: &Path,
    program: &Path,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    let program_text: String = program.to_string_lossy().into_owned();
    return text
        .replace(program_text.as_str(), "<program>")
        .replace(root_text.as_str(), "<root>");
}

/// What:
///  Read a JSON string array into owned strings.
/// Why:
///  Command arguments and expected output strings are stored as JSON arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.map(item => String(item));
/// ```
pub fn string_list(value: &Value) -> Vec<String> {
    let items: &Vec<Value> = value.as_array().expect("the value is a JSON array");
    let mut strings: Vec<String> = Vec::new();
    for item in items {
        strings.push(
            item.as_str()
                .expect("every array item is a string")
                .to_owned(),
        );
    }
    return strings;
}

/// What:
///  Read a fixture numbers array into exact bytes.
/// Why:
///  The binary capture stores bytes as JSON numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from(value);
/// ```
pub fn byte_list(value: &Value) -> Vec<u8> {
    let items: &Vec<Value> = value.as_array().expect("the bytes are a JSON array");
    let mut bytes: Vec<u8> = Vec::new();
    for item in items {
        let number: u64 = item.as_u64().expect("every byte is an unsigned integer");
        bytes.push(u8::try_from(number).expect("every byte fits one unsigned byte"));
    }
    return bytes;
}

/// What:
///  Build a `CommandSpec` from one captured input record.
/// Why:
///  Runner cases store the command,
///  arguments,
///  working directory,
///  complete environment and input in one JSON object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { command: materialize(input.command), args: input.args, cwd: materialize(input.cwd), env: input.env, ...(input.input === null ? {} : { input: input.input }) };
/// ```
pub fn spec_from_input(
    input: &Value,
    root: &Path,
    program: &Path,
) -> CommandSpec {
    let command_text: &str = input["command"].as_str().expect("the command is a string");
    let cwd_text: &str = input["cwd"].as_str().expect("the cwd is a string");
    let arguments: Vec<String> = string_list(&input["args"])
        .into_iter()
        .map(|argument| return materialize(argument.as_str(), root, program))
        .collect();
    let mut environment: std::collections::BTreeMap<String, String> =
        std::collections::BTreeMap::new();
    let environment_object = input["env"].as_object().expect("the env is a JSON object");
    for (name, value) in environment_object {
        environment.insert(
            name.clone(),
            value
                .as_str()
                .expect("every environment value is a string")
                .to_owned(),
        );
    }
    let input_value: Option<String> = match input.get("input") {
        Some(value) if !value.is_null() => Some(
            value
                .as_str()
                .expect("the input is text or null")
                .to_owned(),
        ),
        _ => None,
    };
    return CommandSpec {
        command: PathBuf::from(materialize(command_text, root, program)),
        args: arguments,
        cwd: PathBuf::from(materialize(cwd_text, root, program)),
        env: environment,
        input: input_value,
    };
}

/// What:
///  Convert one settled outcome into the normalized fixture object.
/// Why:
///  Duration is the only variable field and is checked as a rounded nonnegative number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { exitCode, ...(signal ? { signal } : {}), stdout, stderr, durationMs: '<duration>' };
/// ```
pub fn normalized_outcome(
    outcome: &ProcessOutcome,
    root: &Path,
    program: &Path,
) -> Value {
    assert!(
        outcome.duration_ms.is_finite() && outcome.duration_ms >= 0.0,
        "the duration is a finite nonnegative number"
    );
    assert_eq!(
        outcome.duration_ms.fract(),
        0.0,
        "the duration is rounded to whole milliseconds"
    );
    assert_eq!(
        outcome.exit_code.fract(),
        0.0,
        "the exit code is a whole number"
    );
    let mut object: serde_json::Map<String, Value> = serde_json::Map::new();
    let exit_code = outcome.exit_code as i64;
    object.insert(String::from("exitCode"), Value::from(exit_code));
    if let Some(signal) = outcome.signal.as_ref() {
        object.insert(String::from("signal"), Value::String(signal.clone()));
    }
    object.insert(
        String::from("stdout"),
        Value::String(normalize_text(outcome.stdout.as_str(), root, program)),
    );
    object.insert(
        String::from("stderr"),
        Value::String(normalize_text(outcome.stderr.as_str(), root, program)),
    );
    object.insert(
        String::from("durationMs"),
        Value::String(String::from("<duration>")),
    );
    return Value::Object(object);
}

/// What:
///  Compare one actual outcome with its captured expected object.
/// Why:
///  Every runner case shares the same field comparison and case name in failure messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(normalizeOutcome(actual)).toEqual(expected);
/// ```
pub fn assert_outcome(
    actual: &ProcessOutcome,
    expected: &Value,
    root: &Path,
    program: &Path,
    case_name: &str,
) {
    let normalized: Value = normalized_outcome(actual, root, program);
    assert_eq!(&normalized, expected, "case {case_name} outcome");
}

/// What:
///  Compare one actual boundary error text with its captured error object.
/// Why:
///  Rejected cases pin the exact message,
///  and `FixtureCommandError` cases also pin the error class name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(normalize(message)).toBe(expected.message);
/// ```
pub fn assert_error(
    actual: &str,
    expected: &Value,
    root: &Path,
    program: &Path,
    case_name: &str,
) {
    let expected_message: &str = expected["message"]
        .as_str()
        .expect("the captured error has a message");
    assert_eq!(
        normalize_text(actual, root, program),
        expected_message,
        "case {case_name} error message"
    );
    if expected["name"].as_str() == Some("FixtureCommandError") {
        let error: FixtureCommandError = FixtureCommandError::new(actual.to_owned());
        assert_eq!(
            error.name(),
            "FixtureCommandError",
            "case {case_name} error name"
        );
    }
}

/// What:
///  Wait until a marker path appears or a deadline passes.
/// Why:
///  The held-pipe case waits for the descendant's leader-gone marker before killing the group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (!existsSync(path)) { if (Date.now() >= deadline) return false; await sleep(5); }
/// ```
pub fn wait_for_path(
    path: &Path,
    timeout: Duration,
) -> bool {
    let deadline: Instant = Instant::now() + timeout;
    while !path.exists() {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    return true;
}
