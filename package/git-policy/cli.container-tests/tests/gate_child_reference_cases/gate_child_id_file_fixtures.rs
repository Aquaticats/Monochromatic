//! What:
//!  Replays the captured container ID file wait and announcement fixtures.
//! Why:
//!  The corpus freezes pre-written,
//!  trimmed,
//!  empty,
//!  late-written,
//!  client-ended,
//!  deadline and unreadable-file answers and the printed announcement lines.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(await containerIdWhenWritten(case.input)).toEqual(case.expected);
//! ```

use super::gate_child_fixture_support::FixtureNaming;
use super::gate_child_fixture_support::assert_runtime_tail;
use super::gate_child_fixture_support::materialize_root;
use super::gate_child_fixture_support::naming_from_fixture;
use super::gate_child_fixture_support::normalize_root;
use super::gate_child_fixture_support::object_value;
use super::gate_child_fixture_support::read_fixture;
use super::gate_child_fixture_support::scratch_dir;
use git_policy_cli_container_tests::gate_child_container_id_file::GateChildContainerIdWait;
use git_policy_cli_container_tests::gate_child_container_id_file::GateChildWait;
use git_policy_cli_container_tests::gate_child_container_id_file::announce_container_id;
use git_policy_cli_container_tests::gate_child_container_id_file::container_id_when_written;
use git_policy_cli_container_tests::gate_child_error::NativeVerificationError;
use serde_json::Value;
use std::fs;
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::time::Duration;
use tokio::sync::watch;

/// The fixture wait seam that performs the captured side effect before waiting.
struct FixtureWait {
    /// The wait action word from the fixture input.
    action: String,
    /// The ID file the write actions write.
    cid_file: PathBuf,
}

/// Write the fixture ID and return a completed future for write actions,
/// or sleep for the no-action case.
impl GateChildWait for FixtureWait {
    /// Return the interval future after performing any captured synchronous write.
    fn wait<'a>(
        &'a mut self,
        milliseconds: u64,
    ) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        let id: String = "3f2a9c1e".repeat(8);
        match self.action.as_str() {
            "write-async" | "write-sync" => {
                let _written: std::io::Result<()> =
                    fs::write(self.cid_file.as_path(), format!("{id}\n"));
                return Box::pin(async {});
            }
            _ => {
                let span: Duration = Duration::from_millis(milliseconds);
                return Box::pin(async move {
                    tokio::time::sleep(span).await;
                });
            }
        }
    }
}

/// Build the watch receiver with the fixture's initial client settlement.
fn settlement(ended: bool) -> (watch::Sender<bool>, watch::Receiver<bool>) {
    let (sender, receiver) = watch::channel(false);
    if ended {
        let _sent: Result<(), watch::error::SendError<bool>> = sender.send(true);
        let _ = receiver.borrow();
    }
    return (sender, receiver);
}

/// Place the fixture's initial ID file state under one disposable case directory.
fn materialize_initial_file(
    cid_file: &str,
    initial: Option<&str>,
) {
    let Some(text) = initial else {
        return;
    };
    let path: PathBuf = PathBuf::from(cid_file);
    if text == "directory" {
        fs::create_dir_all(path.as_path()).expect("cid directory is made");
        return;
    }
    fs::write(path.as_path(), text).expect("initial ID file writes");
}

/// Build the JSON outcome value for one wait answer or refusal.
fn wait_value(
    result: &Result<GateChildContainerIdWait, NativeVerificationError>,
    root: &std::path::Path,
) -> Value {
    return match result {
        Ok(GateChildContainerIdWait::Written {
            id,
        }) => object_value(vec![
            ("ok", Value::Bool(true)),
            (
                "value",
                object_value(vec![
                    ("kind", Value::String(String::from("written"))),
                    ("id", Value::String(id.clone())),
                ]),
            ),
        ]),
        Ok(GateChildContainerIdWait::ClientEnded) => object_value(vec![
            ("ok", Value::Bool(true)),
            (
                "value",
                object_value(vec![(
                    "kind",
                    Value::String(String::from("client-ended")),
                )]),
            ),
        ]),
        Ok(GateChildContainerIdWait::Deadline) => object_value(vec![
            ("ok", Value::Bool(true)),
            (
                "value",
                object_value(vec![("kind", Value::String(String::from("deadline")))]),
            ),
        ]),
        Err(error) => object_value(vec![
            ("ok", Value::Bool(false)),
            (
                "error",
                object_value(vec![
                    ("name", Value::String(error.name().to_owned())),
                    (
                        "message",
                        Value::String(normalize_root(error.message(), root)),
                    ),
                ]),
            ),
        ]),
    };
}

#[tokio::test]
async fn id_file_wait_fixture_cases_match() {
    let fixture: Value = read_fixture("container-id-file.json");
    let cases: &Vec<Value> = fixture["waitCases"].as_array().expect("wait cases");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let tree = scratch_dir("id-wait-");
        let cid_file: String =
            materialize_root(input["cidFile"].as_str().expect("cid file"), tree.path());
        let initial: Option<&str> = input["initialFile"].as_str();
        materialize_initial_file(cid_file.as_str(), initial);
        let (_sender, mut receiver) = settlement(input["ended"].as_bool().expect("ended flag"));
        let deadline: u64 = input["deadlineMilliseconds"]
            .as_u64()
            .expect("deadline milliseconds");
        let mut wait: FixtureWait = FixtureWait {
            action: input["waitAction"].as_str().expect("wait action").to_owned(),
            cid_file: PathBuf::from(cid_file.as_str()),
        };
        let result = container_id_when_written(
            cid_file.as_str(),
            &mut receiver,
            deadline,
            &mut wait,
        )
        .await;
        let actual: Value = wait_value(&result, tree.path());
        if expected["ok"].as_bool() == Some(false) {
            assert_eq!(actual["ok"], expected["ok"], "wait case {name} ok");
            assert_eq!(
                actual["error"]["name"], expected["error"]["name"],
                "wait case {name} error name"
            );
            let actual_message: &str = actual["error"]["message"]
                .as_str()
                .expect("actual message");
            let expected_message: &str = expected["error"]["message"]
                .as_str()
                .expect("expected message");
            assert_runtime_tail(actual_message, expected_message);
        } else {
            assert_eq!(actual, *expected, "wait case {name}");
        }
    }
}

#[tokio::test]
async fn announce_fixture_cases_match() {
    let fixture: Value = read_fixture("container-id-file.json");
    let cases: &Vec<Value> = fixture["announceCases"]
        .as_array()
        .expect("announce cases");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let tree = scratch_dir("id-announce-");
        let cid_file: String =
            materialize_root(input["cidFile"].as_str().expect("cid file"), tree.path());
        let initial: Option<&str> = input["initialFile"].as_str();
        materialize_initial_file(cid_file.as_str(), initial);
        let (_sender, mut receiver) = settlement(input["ended"].as_bool().expect("ended flag"));
        let deadline: u64 = input["deadlineMilliseconds"]
            .as_u64()
            .expect("deadline milliseconds");
        let naming: FixtureNaming = naming_from_fixture(&input["naming"]);
        let mut wait: FixtureWait = FixtureWait {
            action: String::from("none"),
            cid_file: PathBuf::from(cid_file.as_str()),
        };
        let mut printed: Vec<String> = Vec::new();
        let mut started: Vec<String> = Vec::new();
        let mut lines_sink = |line: &str| printed.push(line.to_owned());
        let mut started_sink = |id: &str| started.push(id.to_owned());
        let result = announce_container_id(
            &naming.identity,
            cid_file.as_str(),
            &mut receiver,
            deadline,
            &mut wait,
            &naming,
            &mut lines_sink,
            Some(&mut started_sink),
        )
        .await;
        assert!(result.is_ok(), "announce case {name} answers");
        let actual: Value = object_value(vec![
            (
                "lines",
                Value::Array(
                    printed
                        .into_iter()
                        .map(|line| return Value::String(line))
                        .collect(),
                ),
            ),
            (
                "started",
                Value::Array(
                    started
                        .into_iter()
                        .map(|id| return Value::String(id))
                        .collect(),
                ),
            ),
        ]);
        assert_eq!(actual, *expected, "announce case {name}");
    }
}
