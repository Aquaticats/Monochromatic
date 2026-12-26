//! What:
//!  Shared readers and comparisons for the committed bounded program fixtures.
//! Why:
//!  Every replay test normalizes the helper path and host process-limit location
//!  and compares JSON outcomes through one path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function loadFixture(name: string): unknown { return JSON.parse(readFileSync(name, 'utf8')); }
//! ```

/// Import the captured result type.
use monochromatic_mutation_test_cli_cargo_mutants::bounded_tool_captured::CapturedResult;
/// Import the bounded error type.
use monochromatic_mutation_test_cli_cargo_mutants::bounded_tool_error::BoundedToolError;
/// Import the program result type.
use monochromatic_mutation_test_cli_cargo_mutants::bounded_tool_program::ProgramResult;
/// Import the fixture script result type.
use monochromatic_mutation_test_cli_cargo_mutants::bounded_tool_run_fixture::ScriptRun;
/// Import JSON values for fixture comparison.
use serde_json::{
    Map,
    Value,
};
/// Import ordered environment entries.
use std::collections::BTreeMap;
/// Import filesystem reading.
use std::fs;
/// Import path types for fixture and helper paths.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Returns the native helper executable Cargo built for these tests.
/// Why:
///  Both captured rows and supervision controls start the same inert fixture process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.execPath;
/// ```
pub fn helper_program() -> PathBuf {
    return PathBuf::from(env!("CARGO_BIN_EXE_bounded_tool_fixture"));
}

/// What:
///  Reads one committed fixture JSON file.
/// Why:
///  Tests compare against the durable captured oracle rather than hand-built expectations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile(join(fixtureDir, name), 'utf8'));
/// ```
pub fn load_fixture(name: &str) -> Value {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("bounded-tool-programs")
        .join(name);
    let text: String = fs::read_to_string(path).expect("committed fixture is readable");
    return serde_json::from_str(text.as_str()).expect("committed fixture is valid JSON");
}

/// What:
///  Reads a required string field from a JSON object.
/// Why:
///  Fixture rows name inputs and expected text fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// row[key] as string;
/// ```
pub fn text_field<'a>(
    value: &'a Value,
    key: &str,
) -> &'a str {
    return value
        .get(key)
        .and_then(Value::as_str)
        .expect("fixture text field exists");
}

/// What:
///  Reads a required boolean field from a JSON object.
/// Why:
///  Run-program rows state whether streams are inherited.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// row[key] as boolean;
/// ```
pub fn bool_field(
    value: &Value,
    key: &str,
) -> bool {
    return value
        .get(key)
        .and_then(Value::as_bool)
        .expect("fixture boolean field exists");
}

/// What:
///  Reads an optional unsigned number as milliseconds.
/// Why:
///  Deadline and ceiling rows carry a numeric bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// row.deadlineMilliseconds === undefined ? undefined : Duration.fromMillis(row.deadlineMilliseconds);
/// ```
pub fn optional_millis(
    value: &Value,
    key: &str,
) -> Option<std::time::Duration> {
    let found: &Value = value.get(key)?;
    let milliseconds: u64 = found
        .as_u64()
        .expect("fixture millisecond field is unsigned");
    return Some(std::time::Duration::from_millis(milliseconds));
}

/// What:
///  Reads a string array field into owned OS strings.
/// Why:
///  Program arguments stay one item each and need not be UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// row.args as string[];
/// ```
pub fn argument_list(
    value: &Value,
    key: &str,
) -> Vec<std::ffi::OsString> {
    let mut arguments: Vec<std::ffi::OsString> = Vec::new();
    let Some(items) = value.get(key).and_then(Value::as_array) else {
        return arguments;
    };
    for item in items {
        arguments.push(std::ffi::OsString::from(
            item.as_str().expect("argument is text"),
        ));
    }
    return arguments;
}

/// What:
///  Reads a JSON object field into an ordered environment map.
/// Why:
///  Captured requests and fixture rows supply complete or extra environments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// row.environment as Record<string, string>;
/// ```
pub fn environment_map(
    value: &Value,
    key: &str,
) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::<String, String>::new();
    let Some(entries) = value.get(key).and_then(Value::as_object) else {
        return environment;
    };
    for (name, entry) in entries {
        environment.insert(
            name.clone(),
            String::from(entry.as_str().expect("environment value is text")),
        );
    }
    return environment;
}

/// What:
///  Reads an optional JSON object field into an ordered environment map.
/// Why:
///  A captured request with no environment inherits the caller's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// row.environment === undefined ? undefined : row.environment;
/// ```
pub fn optional_environment(
    value: &Value,
    key: &str,
) -> Option<BTreeMap<std::ffi::OsString, std::ffi::OsString>> {
    let entries = value.get(key)?.as_object()?;
    let mut environment: BTreeMap<std::ffi::OsString, std::ffi::OsString> =
        BTreeMap::<std::ffi::OsString, std::ffi::OsString>::new();
    for (name, entry) in entries {
        environment.insert(
            std::ffi::OsString::from(name),
            std::ffi::OsString::from(entry.as_str().expect("environment value is text")),
        );
    }
    return Some(environment);
}

/// What:
///  Replaces the helper executable's path with `<PROGRAM>`.
/// Why:
///  The captured rows ran against a temporary script path;
///  only its behavior is the oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split(program).join('<PROGRAM>');
/// ```
pub fn normalize_program(
    text: &str,
    program: &Path,
) -> String {
    let spelling: String = program.to_string_lossy().into_owned();
    return String::from(text)
        .split(spelling.as_str())
        .collect::<Vec<&str>>()
        .join("<PROGRAM>");
}

/// What:
///  Replaces the host control-group location in a process-limit message.
/// Why:
///  The control group directory and task count belong to the host and vary between machines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// message.replace(/was reached: .*?\. Raise the limit/, 'was reached: <LOCATION>. Raise the limit');
/// ```
pub fn normalize_location(text: &str) -> String {
    let marker: &str = "was reached: ";
    let end_marker: &str = ". Raise the limit";
    let Some(start) = text.find(marker) else {
        return String::from(text);
    };
    let after: usize = start + marker.len();
    let Some(relative_end) = text.get(after..).and_then(|rest| {
        return rest.find(end_marker);
    }) else {
        return String::from(text);
    };
    let end: usize = after + relative_end;
    let prefix: &str = text.get(..after).unwrap_or_default();
    let suffix: &str = text.get(end..).unwrap_or_default();
    return format!("{prefix}<LOCATION>{suffix}");
}

/// What:
///  Builds a JSON object from borrowed keys and values.
/// Why:
///  Outcomes are compared as JSON without the `json!` macro.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(entries);
/// ```
pub fn object_value(entries: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::<String, Value>::new();
    for (key, item) in entries {
        map.insert(String::from(key), item);
    }
    return Value::Object(map);
}

/// What:
///  Builds an error outcome JSON object with normalized program and location.
/// Why:
///  Rejected rows compare error class name and exact message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: false, error: { name: error.name, message: error.message } };
/// ```
pub fn error_value(
    error: &BoundedToolError,
    program: &Path,
) -> Value {
    let normalized: String =
        normalize_location(normalize_program(error.message().as_str(), program).as_str());
    return object_value(vec![
        ("ok", Value::Bool(false)),
        (
            "error",
            object_value(vec![
                ("name", Value::String(String::from(error.name()))),
                ("message", Value::String(normalized)),
            ]),
        ),
    ]);
}

/// What:
///  Builds the JSON value of one program result.
/// Why:
///  The `run-program.json` rows compare status and exact standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ status: result.status, stderr: result.stderr });
/// ```
pub fn program_value(result: ProgramResult) -> Value {
    return object_value(vec![
        ("status", Value::from(result.status)),
        ("stderr", Value::String(result.stderr)),
    ]);
}

/// What:
///  Builds the JSON value of one captured result.
/// Why:
///  The `run-captured.json` rows compare status,
///  signal and both streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ status, signal, stdout, stderr });
/// ```
pub fn captured_value(result: CapturedResult) -> Value {
    return object_value(vec![
        ("status", Value::from(result.status)),
        ("signal", Value::String(result.signal)),
        ("stdout", Value::String(result.stdout)),
        ("stderr", Value::String(result.stderr)),
    ]);
}

/// What:
///  Builds the JSON value of one fixture result.
/// Why:
///  The `run-fixture-program.json` rows compare output and all recorded artifacts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ status, stdout, stderr, calls, containerfiles, evidenceFiles });
/// ```
pub fn script_run_value(result: ScriptRun) -> Value {
    let calls: Vec<Value> = result
        .calls
        .into_iter()
        .map(|call| {
            return Value::Array(call.into_iter().map(Value::String).collect());
        })
        .collect();
    let containerfiles: Vec<Value> = result
        .containerfiles
        .into_iter()
        .map(Value::String)
        .collect();
    let evidence_files: Vec<Value> = result
        .evidence_files
        .into_iter()
        .map(|(path, text)| {
            return Value::Array(vec![Value::String(path), Value::String(text)]);
        })
        .collect();
    return object_value(vec![
        ("status", Value::from(result.status)),
        ("stdout", Value::String(result.stdout)),
        ("stderr", Value::String(result.stderr)),
        ("calls", Value::Array(calls)),
        ("containerfiles", Value::Array(containerfiles)),
        ("evidenceFiles", Value::Array(evidence_files)),
    ]);
}

/// What:
///  Builds a success outcome JSON object around one value.
/// Why:
///  Every fixture row states whether the call succeeded before stating its result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: true, value };
/// ```
pub fn success_value(value: Value) -> Value {
    return object_value(vec![("ok", Value::Bool(true)), ("value", value)]);
}

/// What:
///  Tells whether a process is alive and not a zombie.
/// Why:
///  A killed descendant that the host has not reaped still appears in `/proc`,
///  yet it no longer runs and must not fail a cleanup control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.readFileSync(`/proc/${pid}/stat`, 'utf8').split(') ')[1][0] !== 'Z';
/// ```
pub fn process_runs(pid: u32) -> bool {
    let stat_path: String = format!("/proc/{pid}/stat");
    let text: String = match fs::read_to_string(stat_path) {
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
///  Waits until a process no longer runs or a deadline passes.
/// Why:
///  Group cleanup is asynchronous for a moment after the signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (Date.now() < deadline) { if (!processRuns(pid)) return true; await sleep(20); }
/// ```
pub fn wait_gone(
    pid: u32,
    deadline: std::time::Duration,
) -> bool {
    let began: std::time::Instant = std::time::Instant::now();
    loop {
        if !process_runs(pid) {
            return true;
        }
        if began.elapsed() >= deadline {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}
