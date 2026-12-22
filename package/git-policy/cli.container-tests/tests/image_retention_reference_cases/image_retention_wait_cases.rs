//! What:
//!  Replays the container ID file wait and announcement cases of the committed corpus.
//! Why:
//!  The wait must read written IDs,
//!  stop when the client settles,
//!  report its deadline,
//!  refuse an unreadable file and print the same lines as TypeScript.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // replay containerIdWhenWritten and announceContainerId cases
//! ```

/// Import the ported ID file functions and constants.
use git_policy_cli_container_tests::image_retention_container_id_file::{
    CONTAINER_ID_DEADLINE_MILLISECONDS,
    ContainerIdWait,
    announce_container_id,
    container_id_when_written,
    container_id_when_written_with,
};
/// Import the gate identity builder used by announcement cases.
use git_policy_cli_container_tests::image_retention_gate_identity::{
    GateContainerRole,
    gate_container_identity_of,
};
/// Import the shared JSON value tree.
use serde_json::Value;
/// Import shared future and interior mutability helpers for the wait closures.
use std::cell::RefCell;
use std::future::Future;
use std::future::Ready;
use std::pin::Pin;
use std::rc::Rc;
/// Import filesystem and path types for disposable ID files.
use std::fs;
use std::path::Path;
use std::path::PathBuf;
/// Import the shared corpus helpers.
use crate::image_retention_corpus_values::{
    assert_error,
    assert_ok,
    disposable_parent,
    field,
    group_cases,
    integer,
    numbers_value,
    object,
    strings_value,
    text,
};

/// Build the captured outcome shape for one wait result.
///
/// What:
///     records the outcome kind,
///     the ID for a written outcome,
///     and the wait milliseconds when the fixture records them.
/// Why:
///     expected records from TypeScript hold exactly these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ kind: waited.kind, ...(waited.id ? { id: waited.id } : {}), ...(calls ? { waitMillisecondsCalled: calls } : {}) });
/// ```
fn wait_value(
    waited: &ContainerIdWait,
    wait_calls: Option<&[u64]>,
) -> Value {
    // What: `entries` collects the named outcome fields.
    // Why:  object turns the ordered pairs into JSON.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries: [string, Value][] = [['kind', waited.kind]];
    // ```
    let mut entries: Vec<(&str, Value)> =
        vec![("kind", Value::String(waited.kind().to_owned()))];
    if let Some(id) = waited.id() {
        entries.push(("id", Value::String(id.to_owned())));
    }
    if let Some(calls) = wait_calls {
        entries.push(("waitMillisecondsCalled", numbers_value(calls)));
    }
    return object(entries);
}

/// Replace a disposable case root with the fixture placeholder.
///
/// What:
///     replaces every occurrence of the case directory text with `<root>`.
/// Why:
///     captured messages and lines never store a host path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split(caseDir).join('<root>');
/// ```
fn normalize_root(
    text_value: &str,
    case_root: &Path,
) -> String {
    return text_value.replace(case_root.to_string_lossy().as_ref(), "<root>");
}

/// Normalize an ID-file refusal sentence to its stable fixture prefix.
///
/// What:
///     replaces the case root and then the operating-system detail after the stable marker.
/// Why:
///     the captured fixture stores `<root>` and `<os error>` placeholders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rooted = message.split(caseDir).join('<root>');
/// return rooted.slice(0, markerEnd) + '<os error>';
/// ```
fn normalize_id_message(
    message: &str,
    case_root: &Path,
) -> String {
    let rooted: String = normalize_root(message, case_root);
    let marker: &str = "so the container cannot be named by its ID: ";
    let Some(index) = rooted.find(marker) else {
        panic!("ID file refusal carries its stable marker: {rooted}");
    };
    let keep: usize = index + marker.len();
    return format!("{}<os error>", &rooted[..keep]);
}

/// Build a client future that is either already settled or never settles.
///
/// What:
///     returns a boxed future whose `resolved` flag chooses `ready` or `pending`.
/// Why:
///     one boxed type lets both captured client states share the same call path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ended = resolved ? Promise.resolve() : new Promise(() => {});
/// ```
fn ended_future(resolved: bool) -> Pin<Box<dyn Future<Output = ()>>> {
    if resolved {
        return Box::pin(std::future::ready(()));
    }
    return Box::pin(std::future::pending::<()>());
}

/// Run one captured containerIdWhenWritten case.
///
/// What:
///     materializes the captured file state,
///     runs the wait with the captured client and interval mode,
///     and asserts the captured outcome.
/// Why:
///     every accepted and rejected wait path is a durable oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const waited = await containerIdWhenWritten({ cidFile, ended, deadlineMilliseconds, wait });
/// assert.deepEqual(record(waited), testCase.expected);
/// ```
async fn replay_wait_case(case: &Value) {
    let id: &str = text(field(case, "id"));
    let input: &Value = field(case, "input");
    let expected: &Value = field(case, "expected");
    let parent: PathBuf = disposable_parent();
    let case_dir = tempfile::tempdir_in(parent.as_path()).expect("wait case folder is made");
    let cid_path: PathBuf = case_dir.path().join("cid");
    let expected_id: Option<String> = expected
        .get("value")
        .and_then(|value| return value.get("id"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    let file_state: &str = text(field(input, "fileState"));
    match file_state {
        "written" => {
            let content: String = match input.get("fileContent").and_then(Value::as_str) {
                Some(given) => given.to_owned(),
                None => format!(
                    "{}\n",
                    expected_id.as_deref().expect("written case holds an ID")
                ),
            };
            fs::write(cid_path.as_path(), content).expect("captured ID file is written");
        }
        "empty" => {
            fs::write(cid_path.as_path(), "").expect("empty captured ID file is written");
        }
        "directory" => {
            fs::create_dir_all(cid_path.as_path()).expect("captured directory ID path is made");
        }
        "missing" => {}
        other => panic!("case {id}: unknown file state {other}"),
    }
    let ended = ended_future(text(field(input, "ended")) == "resolved");
    let deadline: u64 = match input.get("deadlineMilliseconds") {
        Some(value) => integer(value),
        None => CONTAINER_ID_DEADLINE_MILLISECONDS,
    };
    let wait_mode: &str = text(field(input, "wait"));
    let wait_calls: Rc<RefCell<Vec<u64>>> = Rc::new(RefCell::new(Vec::new()));
    let result: Result<ContainerIdWait, _> = match wait_mode {
        "none" | "return" => {
            let calls: Rc<RefCell<Vec<u64>>> = Rc::clone(&wait_calls);
            let wait = move |milliseconds: u64| -> Ready<()> {
                calls.borrow_mut().push(milliseconds);
                return std::future::ready(());
            };
            let mut now = || -> u64 {
                return 0;
            };
            container_id_when_written_with(
                cid_path.as_path(),
                ended,
                deadline,
                wait,
                &mut now,
            )
            .await
        }
        "write-id" => {
            let calls: Rc<RefCell<Vec<u64>>> = Rc::clone(&wait_calls);
            let id_text: String = expected_id.expect("write-id case holds an expected ID");
            let write_path: PathBuf = cid_path.clone();
            let wait = move |milliseconds: u64| -> Ready<()> {
                calls.borrow_mut().push(milliseconds);
                fs::write(write_path.as_path(), format!("{}\n", id_text))
                    .expect("wait callback writes the captured ID");
                return std::future::ready(());
            };
            let mut now = || -> u64 {
                return 0;
            };
            container_id_when_written_with(
                cid_path.as_path(),
                ended,
                deadline,
                wait,
                &mut now,
            )
            .await
        }
        "default" => {
            container_id_when_written(cid_path.as_path(), ended, deadline).await
        }
        other => panic!("case {id}: unknown wait mode {other}"),
    };
    match result {
        Ok(waited) => {
            let expected_value: &Value = field(expected, "value");
            let recorded_calls: Option<Vec<u64>> =
                if expected_value.get("waitMillisecondsCalled").is_some() {
                    Some(wait_calls.borrow().clone())
                } else {
                    None
                };
            let actual: Value = wait_value(&waited, recorded_calls.as_deref());
            assert_ok(id, expected, actual);
        }
        Err(error) => {
            let actual_message: String =
                normalize_id_message(error.to_string().as_str(), case_dir.path());
            assert_error(id, expected, error.name(), actual_message.as_str());
        }
    }
}

/// Replay every captured container ID wait case.
///
/// What:
///     filters the corpus to `containerIdWhenWritten` cases and awaits each replay.
/// Why:
///     all wait outcomes and the unreadable ID file refusal must match TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of cases) await replayWaitCase(testCase);
/// ```
#[tokio::test]
async fn replays_container_id_when_written_cases() {
    let cases: Vec<Value> = group_cases("container-id-file");
    let mut processed: usize = 0;
    for case in &cases {
        if text(field(case, "operation")) != "containerIdWhenWritten" {
            continue;
        }
        processed += 1;
        replay_wait_case(case).await;
    }
    assert!(processed > 0, "captured wait cases ran");
}

/// Replay the container ID deadline constant and announcement cases.
///
/// What:
///     checks the exported deadline and runs every captured announcement with its file state.
/// Why:
///     the printed lines and started IDs are the user-visible terms of this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of cases) {
///   if (testCase.operation === 'containerIdDeadlineMilliseconds') assert.equal(constant, testCase.expected.value);
///   else await announceContainerId(...);
/// }
/// ```
#[tokio::test]
async fn replays_deadline_constant_and_announcement_cases() {
    let cases: Vec<Value> = group_cases("container-id-file");
    let mut processed: usize = 0;
    for case in &cases {
        let id: &str = text(field(case, "id"));
        let operation: &str = text(field(case, "operation"));
        let expected: &Value = field(case, "expected");
        if operation == "containerIdDeadlineMilliseconds" {
            assert_ok(
                id,
                expected,
                Value::from(CONTAINER_ID_DEADLINE_MILLISECONDS),
            );
            processed += 1;
            continue;
        }
        if operation != "announceContainerId" {
            continue;
        }
        processed += 1;
        let input: &Value = field(case, "input");
        let parent: PathBuf = disposable_parent();
        let case_dir =
            tempfile::tempdir_in(parent.as_path()).expect("announce case folder is made");
        let cid_path: PathBuf = case_dir.path().join("suite.cid");
        if text(field(input, "fileState")) == "written" {
            let expected_started: &Value = field(field(expected, "value"), "started");
            let first_id: &Value = expected_started
                .as_array()
                .expect("started IDs are an array")
                .first()
                .expect("written announcement records an ID");
            fs::write(cid_path.as_path(), format!("{}\n", text(first_id)))
                .expect("announcement ID file is written");
        }
        let ended = ended_future(text(field(input, "ended")) == "resolved");
        let deadline: u64 = match input.get("deadlineMilliseconds") {
            Some(value) => integer(value),
            None => CONTAINER_ID_DEADLINE_MILLISECONDS,
        };
        let identity = gate_container_identity_of("native-HZPg8O", GateContainerRole::Suite);
        let mut lines: Vec<String> = Vec::new();
        let mut started: Vec<String> = Vec::new();
        let outcome: ContainerIdWait = announce_container_id(
            &identity,
            cid_path.as_path(),
            ended,
            deadline,
            |started_id: String| -> Ready<()> {
                started.push(started_id);
                return std::future::ready(());
            },
            |line: &str| {
                lines.push(line.to_owned());
            },
        )
        .await
        .expect("captured announcement succeeds");
        if outcome.kind() == "written" {
            assert_eq!(
                outcome.id(),
                started.first().map(String::as_str),
                "case {id}: the started callback receives the written ID"
            );
        } else {
            assert!(
                started.is_empty(),
                "case {id}: no started ID is recorded without a written outcome"
            );
        }
        let normalized_lines: Vec<String> = lines
            .iter()
            .map(|line| return normalize_root(line.as_str(), case_dir.path()))
            .collect();
        let actual: Value = object(vec![
            ("lines", strings_value(normalized_lines.as_slice())),
            ("started", strings_value(started.as_slice())),
        ]);
        assert_ok(id, expected, actual);
    }
    assert!(processed > 0, "captured announcement cases ran");
}
