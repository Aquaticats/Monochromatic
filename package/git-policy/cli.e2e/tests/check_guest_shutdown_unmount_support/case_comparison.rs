//! What:
//!  Converting one driver run's actual output into the captured corpus shape
//!  and checking every captured case against it.
//! Why:
//!  The corpus is the durable oracle for options,
//!  command order,
//!  log paths,
//!  errors,
//!  file modes and stores.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(actual).toEqual(testCase.expected);
//! ```

/// Import the case workspace and runner records.
/// What:
///     `CaseWorkspace` holds the case's temporary paths and environment,
///     and the actual-run record carries the observed fields.
/// Why:
///     Both the library and binary entries produce one common record for
///     comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const actual = await observeRun(workspace);
/// ```
use super::case_workspace::{
    CaseWorkspace,
    read_text_file,
};

/// Import the shared guest refusal type.
/// What:
///     `GuestScriptRefusal` is the library entry's error channel.
/// Why:
///     The library replay reports its refusal class name and exact sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError(message);
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// Import filesystem and path helpers.
/// What:
///     `fs` reads directory entries and metadata,
///     and `Path`/`PathBuf` address the case's logs and stores.
/// Why:
///     The captured artifact comparison reads the real files the run wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs';
/// ```
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};

/// Import the JSON value type.
/// What:
///     `Value` builds and compares the captured JSON records.
/// Why:
///     Both the corpus and actual observations are JSON values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(JSON.stringify(actual));
/// ```
use serde_json::Value;

/// What:
///  One run's observed status,
///  streams,
///  error,
///  calls,
///  logs and stores.
/// Why:
///  The test compares these fields with one captured case's expected record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ActualRun = { status; stdout; consoleStderr; error; calls; logs; checkHomeStore; startedHomeStore };
/// ```
pub struct ActualRun {
    /// What:
    ///  The exit status of the run.
    /// Why:
    ///  Every captured case checks success or failure status.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// status: number;
    /// ```
    pub status: i32,
    /// What:
    ///  The run's standard output.
    /// Why:
    ///  The keep-guest line is the only captured standard output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stdout: string;
    /// ```
    pub stdout: String,
    /// What:
    ///  The `git-policy ` standard-error lines joined with newlines.
    /// Why:
    ///  The captured corpus keeps those console lines apart from stack traces.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// consoleStderr: string;
    /// ```
    pub console_stderr: String,
    /// What:
    ///  The refusal name and message when the run failed,
    ///  or absent on success.
    /// Why:
    ///  The corpus checks both the TypeScript error class name and the exact
    ///  sentence including multiple failure lines.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error?: { name: string; message: string };
    /// ```
    pub error: Option<(String, String)>,
    /// What:
    ///  The recorded `mvm`,
    ///  `node` and `tar` invocations in order.
    /// Why:
    ///  The corpus pins command ordering,
    ///  arguments and the recipe child's environment.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// calls: readonly CallRecord[];
    /// ```
    pub calls: Vec<Value>,
    /// What:
    ///  The log folder's existence,
    ///  mode,
    ///  entries,
    ///  entry modes and file texts.
    /// Why:
    ///  The corpus pins every guest,
    ///  host and pulled log path and its content.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// logs: { exists; mode; entries; files };
    /// ```
    pub logs: Value,
    /// What:
    ///  The machine store paths written under a named `CHECK_HOME`.
    /// Why:
    ///  The check-home case must write its store inside the named folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// checkHomeStore: string[];
    /// ```
    pub check_home_store: Vec<String>,
    /// What:
    ///  The machine store paths written under the started home.
    /// Why:
    ///  The inherited-home case must write its store there and the check-home
    ///  case must write nothing there.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startedHomeStore: string[];
    /// ```
    pub started_home_store: Vec<String>,
}

/// What:
///  Replace the temporary case and repository paths with their corpus
///  placeholders.
/// Why:
///  The captured records store no machine or temporary path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll(caseDir, '<case>').replaceAll(repoRoot, '<repo>');
/// ```
pub fn normalize_text(
    text: &str,
    workspace: &CaseWorkspace,
) -> String {
    let case_text: String = workspace.case_dir.to_string_lossy().into_owned();
    let repo_text: String = workspace.repository_root.to_string_lossy().into_owned();
    let case_normalized: String = text.replace(case_text.as_str(), "<case>");
    return case_normalized.replace(repo_text.as_str(), "<repo>");
}

/// What:
///  Normalize every string inside one JSON value.
/// Why:
///  Call arguments and log contents carry temporary paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const normalized = JSON.parse(normalizeText(JSON.stringify(value)));
/// ```
pub fn normalize_value(
    value: &Value,
    workspace: &CaseWorkspace,
) -> Value {
    return match value {
        Value::String(text) => Value::String(normalize_text(text.as_str(), workspace)),
        Value::Array(items) => {
            let mut normalized_items: Vec<Value> = Vec::new();
            for item in items {
                normalized_items.push(normalize_value(item, workspace));
            }
            Value::Array(normalized_items)
        }
        Value::Object(fields) => {
            let mut normalized_fields = serde_json::Map::new();
            for (key, field_value) in fields {
                normalized_fields.insert(key.clone(), normalize_value(field_value, workspace));
            }
            Value::Object(normalized_fields)
        }
        _other => value.clone(),
    };
}

/// What:
///  Build one JSON object from its fields.
/// Why:
///  The comparison uses JSON values without the implicit unwrap of `json!`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = { name, kind, mode };
/// ```
fn object_value(fields: Vec<(&str, Value)>) -> Value {
    let mut map = serde_json::Map::new();
    for (key, field_value) in fields {
        map.insert(key.to_owned(), field_value);
    }
    return Value::Object(map);
}

/// What:
///  Read one record file's JSON lines and normalize their paths.
/// Why:
///  The stand-ins append one call record per line in invocation order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync(callsPath, 'utf8').split('\n').filter(Boolean).map((line) => JSON.parse(line));
/// ```
pub fn collect_calls(workspace: &CaseWorkspace) -> Vec<Value> {
    let text: String = read_text_file(workspace.calls_path.as_path());
    let mut calls: Vec<Value> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        let parsed: Value = serde_json::from_str(line).expect("each call record is JSON");
        calls.push(normalize_value(&parsed, workspace));
    }
    return calls;
}

/// What:
///  Collect the log folder's existence,
///  mode,
///  entries,
///  entry modes and normalized file texts.
/// Why:
///  The corpus pins the exact artifacts a run leaves on the host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const logs = { exists: existsSync(logsDir), mode, entries, files };
/// ```
pub fn collect_logs(workspace: &CaseWorkspace) -> Value {
    let logs_dir: PathBuf = workspace.case_dir.join("logs");
    if !logs_dir.exists() {
        return object_value(vec![
            ("exists", Value::Bool(false)),
            ("mode", Value::Null),
            ("entries", Value::Array(Vec::new())),
            ("files", Value::Object(serde_json::Map::new())),
        ]);
    }
    let metadata = fs::metadata(logs_dir.as_path()).expect("the log folder metadata is readable");
    let mode_text: String = format!("{:o}", metadata.mode() & 0o777);
    let mut names: Vec<String> = Vec::new();
    for directory_entry in fs::read_dir(logs_dir.as_path()).expect("the log folder is readable") {
        let readable_entry = directory_entry.expect("a log entry is readable");
        names.push(readable_entry.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    let mut entries: Vec<Value> = Vec::new();
    let mut files = serde_json::Map::new();
    for name in names {
        let full_path: PathBuf = logs_dir.join(name.as_str());
        let entry_metadata: fs::Metadata =
            fs::metadata(full_path.as_path()).expect("the log entry metadata is readable");
        let entry_mode: String = format!("{:o}", entry_metadata.mode() & 0o777);
        if entry_metadata.is_dir() {
            entries.push(object_value(vec![
                ("name", Value::String(name)),
                ("kind", Value::String(String::from("dir"))),
                ("mode", Value::String(entry_mode)),
            ]));
            continue;
        }
        entries.push(object_value(vec![
            ("name", Value::String(name.clone())),
            ("kind", Value::String(String::from("file"))),
            ("mode", Value::String(entry_mode)),
        ]));
        let content: String = read_text_file(full_path.as_path());
        files.insert(
            name,
            Value::String(normalize_text(content.as_str(), workspace)),
        );
    }
    return object_value(vec![
        ("exists", Value::Bool(true)),
        ("mode", Value::String(mode_text)),
        ("entries", Value::Array(entries)),
        ("files", Value::Object(files)),
    ]);
}

/// What:
///  List every machine-store path below one home,
///  each directory with a trailing slash.
/// Why:
///  The check-home cases observe where the stand-in store landed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readdirSync(store, { recursive: true }).toSorted();
/// ```
pub fn store_paths(home: &Path) -> Vec<String> {
    let store: PathBuf = home.join(".local").join("share").join("mvm").join("vms");
    if !store.exists() {
        return Vec::new();
    }
    let mut found: Vec<String> = Vec::new();
    let mut pending: Vec<(PathBuf, String)> = vec![(store, String::new())];
    while let Some((folder, prefix)) = pending.pop() {
        let mut names: Vec<String> = Vec::new();
        for store_entry in fs::read_dir(folder.as_path()).expect("the store folder is readable") {
            let readable_entry = store_entry.expect("a store entry is readable");
            names.push(readable_entry.file_name().to_string_lossy().into_owned());
        }
        names.sort();
        let mut children: Vec<(PathBuf, String)> = Vec::new();
        for name in names {
            let full_path: PathBuf = folder.join(name.as_str());
            let relative: String = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{prefix}/{name}")
            };
            let metadata =
                fs::metadata(full_path.as_path()).expect("the store entry metadata is readable");
            if metadata.is_dir() {
                found.push(format!("{relative}/"));
                children.push((full_path, relative));
            } else {
                found.push(relative);
            }
        }
        for child in children.into_iter().rev() {
            pending.push(child);
        }
    }
    return found;
}

/// What:
///  Read the stores of both a named check home and the started home.
/// Why:
///  Every captured case records whether the machine store landed in either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ checkHomeStore: pathsUnder(checkHome), startedHomeStore: pathsUnder(startedHome) });
/// ```
pub fn collect_stores(workspace: &CaseWorkspace) -> (Vec<String>, Vec<String>) {
    let check_home_store: Vec<String> =
        store_paths(workspace.case_dir.join("check-home").join("home").as_path());
    let started_home_store: Vec<String> =
        store_paths(workspace.case_dir.join("started-home").as_path());
    return (check_home_store, started_home_store);
}

/// What:
///  Turn one library entry result and reporter into the common run record.
/// Why:
///  The library replay uses the same driver body with a disposable package
///  tree and in-memory reporter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const actual = actualFromLibraryResult({ result, reporter, workspace });
/// ```
pub fn actual_from_library(
    result: Result<(), GuestScriptRefusal>,
    stdout: &str,
    console_stderr: &str,
    workspace: &CaseWorkspace,
) -> ActualRun {
    let (status, error) = match result {
        Ok(()) => (0, None),
        Err(refusal) => {
            let normalized: String = normalize_text(refusal.message(), workspace);
            (1, Some((refusal.name().to_owned(), normalized)))
        }
    };
    let (check_home_store, started_home_store) = collect_stores(workspace);
    return ActualRun {
        status,
        stdout: normalize_text(stdout, workspace),
        console_stderr: normalize_text(console_stderr, workspace),
        error,
        calls: collect_calls(workspace),
        logs: collect_logs(workspace),
        check_home_store,
        started_home_store,
    };
}

/// What:
///  Convert one expected string array from the fixture into a list.
/// Why:
///  The store assertions compare ordered string lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = expected as string[];
/// ```
fn string_list(value: &Value) -> Vec<String> {
    let mut strings: Vec<String> = Vec::new();
    for item in value.as_array().expect("the value is an array") {
        strings.push(
            item.as_str()
                .expect("the array item is a string")
                .to_owned(),
        );
    }
    return strings;
}

/// What:
///  Check one actual run against one captured case's expected record.
/// Why:
///  A difference in status,
///  streams,
///  error,
///  calls,
///  logs,
///  modes or stores is a port finding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(actual).toEqual(testCase.expected);
/// ```
pub fn assert_case_matches(
    case: &Value,
    expected: &Value,
    actual: &ActualRun,
) {
    let case_name: &str = case
        .get("name")
        .and_then(Value::as_str)
        .expect("the case has a name");
    let expected_status: i64 = expected
        .get("status")
        .and_then(Value::as_i64)
        .expect("the expected status is a number");
    assert_eq!(
        i64::from(actual.status),
        expected_status,
        "status differs for case {case_name}"
    );
    let expected_stdout: &str = expected
        .get("stdout")
        .and_then(Value::as_str)
        .expect("the expected stdout is text");
    assert_eq!(
        actual.stdout, expected_stdout,
        "stdout differs for case {case_name}"
    );
    let expected_console: &str = expected
        .get("consoleStderr")
        .and_then(Value::as_str)
        .expect("the expected console stderr is text");
    assert_eq!(
        actual.console_stderr, expected_console,
        "console stderr differs for case {case_name}"
    );
    let expected_error: &Value = expected
        .get("error")
        .expect("the expected error field exists");
    match (actual.error.as_ref(), expected_error) {
        (None, Value::Null) => {}
        (Some((actual_name, actual_message)), Value::Object(fields)) => {
            let expected_name: &str = fields
                .get("name")
                .and_then(Value::as_str)
                .expect("the expected error name is text");
            let expected_message: &str = fields
                .get("message")
                .and_then(Value::as_str)
                .expect("the expected error message is text");
            assert_eq!(
                actual_name, expected_name,
                "error name differs for case {case_name}: actual message {:?}",
                actual_message
            );
            assert_eq!(
                actual_message, expected_message,
                "error message differs for case {case_name}"
            );
        }
        (actual_error, expected_value) => {
            panic!(
                "error presence differs for case {case_name}: actual {actual_error:?}, expected {expected_value}"
            );
        }
    }
    let expected_calls: &Value = expected
        .get("calls")
        .expect("the expected calls field exists");
    assert_eq!(
        Value::Array(actual.calls.clone()),
        *expected_calls,
        "calls differ for case {case_name}"
    );
    let expected_logs: &Value = expected
        .get("logs")
        .expect("the expected logs field exists");
    assert_eq!(
        &actual.logs, expected_logs,
        "logs differ for case {case_name}"
    );
    let expected_check_store: Vec<String> = string_list(
        expected
            .get("checkHomeStore")
            .expect("the expected checkHomeStore field exists"),
    );
    assert_eq!(
        actual.check_home_store, expected_check_store,
        "check-home store differs for case {case_name}"
    );
    let expected_started_store: Vec<String> = string_list(
        expected
            .get("startedHomeStore")
            .expect("the expected startedHomeStore field exists"),
    );
    assert_eq!(
        actual.started_home_store, expected_started_store,
        "started-home store differs for case {case_name}"
    );
}
