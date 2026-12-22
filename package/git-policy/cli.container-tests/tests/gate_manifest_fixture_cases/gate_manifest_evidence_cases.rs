use crate::gate_manifest_fixture_support::apply_setup;
use crate::gate_manifest_fixture_support::cases;
use crate::gate_manifest_fixture_support::object_value;
use crate::gate_manifest_fixture_support::read_fixture;
use crate::gate_manifest_fixture_support::role_of;
use crate::gate_manifest_fixture_support::scratch;
use crate::gate_manifest_fixture_support::string_field;
use crate::gate_manifest_fixture_support::token_path;
use git_policy_cli_container_tests::gate_manifest::GateContainerRole;
use git_policy_cli_container_tests::gate_manifest_evidence_directory::AppendedLogText;
use git_policy_cli_container_tests::gate_manifest_evidence_directory::appended_log_text;
use git_policy_cli_container_tests::gate_manifest_evidence_directory::evidence_directory_of;
use git_policy_cli_container_tests::gate_manifest_evidence_directory::read_container_id;
use git_policy_cli_container_tests::gate_manifest_io_error::GateManifestIoError;
use serde_json::Value;

fn error_value(error: &GateManifestIoError) -> Value {
    let mut error_object = serde_json::Map::new();
    error_object.insert("name".to_string(), Value::String(error.name().to_string()));
    if let Some(code) = error.code() {
        error_object.insert("code".to_string(), Value::String(code.to_string()));
    }
    return object_value(vec![
        ("ok", Value::Bool(false)),
        ("error", Value::Object(error_object)),
    ]);
}

#[test]
fn gate_manifest_evidence_directory_line_cases_match_captured_values() {
    let fixture: Value = read_fixture("evidence-directory.json");
    for case in cases(&fixture) {
        let name: &str = case["name"].as_str().expect("case name is text");
        let operation: &str = case["operation"].as_str().expect("operation is text");
        if operation != "evidence-directory-of" {
            continue;
        }
        let log_text: &str = case["input"]["logText"].as_str().expect("log text is text");
        let actual = match evidence_directory_of(log_text) {
            Some(value) => object_value(vec![
                ("kind", Value::String("value".to_string())),
                ("value", Value::String(value)),
            ]),
            None => object_value(vec![(
                "kind",
                Value::String("no-evidence-directory".to_string()),
            )]),
        };
        assert_eq!(actual, case["expected"], "case {name}");
    }
}

#[test]
fn gate_manifest_evidence_action_cases_match_captured_reads() {
    let fixture: Value = read_fixture("evidence-directory.json");
    for case in cases(&fixture) {
        let name: &str = case["name"].as_str().expect("case name is text");
        let operation: &str = case["operation"].as_str().expect("operation is text");
        if operation != "evidence-actions" {
            continue;
        }
        let directory = scratch(name);
        let base = directory.path();
        let steps = case["input"]["steps"].as_array().expect("steps is a list");
        let mut actuals: Vec<Value> = Vec::new();
        let mut last_from: Option<u64> = None;
        for step in steps {
            let action: &str = step["action"].as_str().expect("action is text");
            if action == "mkdir"
                || action == "writeFile"
                || action == "appendFile"
                || action == "truncateFile"
                || action == "symlink"
            {
                apply_setup(base, std::slice::from_ref(step));
                continue;
            }
            if action == "readAppended" {
                let from_byte: u64 = if step["fromByte"].is_string() {
                    last_from.expect("previous offset exists")
                } else {
                    step["fromByte"]
                        .as_u64()
                        .expect("fromByte is a whole number")
                };
                let log_path: String =
                    token_path(base, step["logPath"].as_str().expect("logPath is text"));
                match appended_log_text(log_path.as_str(), from_byte) {
                    Ok(reading) => {
                        last_from = Some(reading.from_byte);
                        let AppendedLogText {
                            text,
                            from_byte: next_offset,
                        } = reading;
                        actuals.push(object_value(vec![
                            ("ok", Value::Bool(true)),
                            (
                                "value",
                                object_value(vec![
                                    ("text", Value::String(text)),
                                    (
                                        "fromByte",
                                        Value::Number(serde_json::Number::from(next_offset)),
                                    ),
                                ]),
                            ),
                        ]));
                    }
                    Err(error) => {
                        actuals.push(error_value(&error));
                    }
                }
                continue;
            }
            if action == "readContainerId" {
                let raw_evidence: &str = step["evidence"].as_str().expect("evidence is text");
                let evidence: Option<String> = if raw_evidence == "<no-evidence-directory>" {
                    None
                } else {
                    Some(token_path(base, raw_evidence))
                };
                let role: GateContainerRole = role_of(string_field(step, "role").as_str());
                match read_container_id(evidence.as_deref(), role) {
                    Ok(None) => {
                        actuals.push(object_value(vec![(
                            "kind",
                            Value::String("no-container-id".to_string()),
                        )]));
                    }
                    Ok(Some(value)) => {
                        actuals.push(object_value(vec![
                            ("kind", Value::String("value".to_string())),
                            ("value", Value::String(value)),
                        ]));
                    }
                    Err(error) => {
                        actuals.push(error_value(&error));
                    }
                }
                continue;
            }
            panic!("unknown evidence action {action}");
        }
        assert_eq!(Value::Array(actuals), case["expected"], "case {name}");
    }
}
