use std::collections::BTreeMap;

use crate::gate_manifest_fixture_support::apply_setup;
use crate::gate_manifest_fixture_support::cases;
use crate::gate_manifest_fixture_support::environment_from_value;
use crate::gate_manifest_fixture_support::io_error_from_code;
use crate::gate_manifest_fixture_support::normalize_root_value;
use crate::gate_manifest_fixture_support::object_value;
use crate::gate_manifest_fixture_support::path_error_value;
use crate::gate_manifest_fixture_support::path_input_text;
use crate::gate_manifest_fixture_support::read_fixture;
use crate::gate_manifest_fixture_support::scratch;
use crate::gate_manifest_fixture_support::string_field;
use git_policy_cli_container_tests::gate_manifest_paths::CheckoutSearch;
use git_policy_cli_container_tests::gate_manifest_paths::PathKind;
use git_policy_cli_container_tests::gate_manifest_paths::default_gate_log_directory;
use git_policy_cli_container_tests::gate_manifest_paths::gate_log_directory_of;
use git_policy_cli_container_tests::gate_manifest_paths::gate_log_path;
use git_policy_cli_container_tests::gate_manifest_paths::gate_repository_of;
use git_policy_cli_container_tests::gate_manifest_paths::gate_worktree_name_of;
use git_policy_cli_container_tests::gate_manifest_paths::gate_worktree_path;
use git_policy_cli_container_tests::gate_manifest_paths::is_missing_path_error;
use git_policy_cli_container_tests::gate_manifest_paths::path_kind_of;
use git_policy_cli_container_tests::gate_manifest_paths::repository_holding_checkout;
use serde_json::Value;

fn kind_text(kind: PathKind) -> &'static str {
    if kind == PathKind::Missing {
        return "missing";
    }
    if kind == PathKind::Folder {
        return "folder";
    }
    return "other";
}

#[test]
fn gate_manifest_path_cases_match_captured_values_and_refusals() {
    let fixture: Value = read_fixture("paths.json");
    for case in cases(&fixture) {
        let name: &str = case["name"].as_str().expect("case name is text");
        let operation: &str = case["operation"].as_str().expect("operation is text");
        let directory = scratch(name);
        let base = directory.path();
        if let Some(setup) = case["input"]["setup"].as_array() {
            apply_setup(base, setup.as_slice());
        }
        let input = &case["input"];
        if operation == "path-kind-of" {
            let raw_path: &str = input["path"].as_str().expect("path is text");
            let path: String = path_input_text(base, raw_path);
            let actual = match path_kind_of(path.as_str()) {
                Ok(kind) => Value::String(kind_text(kind).to_string()),
                Err(error) => path_error_value(&error, base, true),
            };
            assert_eq!(actual, case["expected"], "case {name}");
            continue;
        }
        if operation == "is-missing-path-error" {
            let code: Option<&str> = input["error"]["code"].as_str();
            let error = io_error_from_code(code);
            assert_eq!(
                Value::Bool(is_missing_path_error(&error)),
                case["expected"],
                "case {name}"
            );
            continue;
        }
        if operation == "repository-holding-checkout" {
            let from: String = path_input_text(base, input["from"].as_str().expect("from is text"));
            let actual = match repository_holding_checkout(from.as_str()) {
                Ok(CheckoutSearch::Found {
                    checkout,
                }) => {
                    let value = object_value(vec![
                        ("kind", Value::String("found".to_string())),
                        ("checkout", Value::String(checkout)),
                    ]);
                    normalize_root_value(&value, base)
                }
                Ok(CheckoutSearch::None) => {
                    object_value(vec![("kind", Value::String("none".to_string()))])
                }
                Err(error) => path_error_value(&error, base, true),
            };
            assert_eq!(actual, case["expected"], "case {name}");
            continue;
        }
        if operation == "gate-repository-of" {
            let environment: BTreeMap<String, String> =
                environment_from_value(&input["environment"], base);
            let named_raw: Option<&str> = input["named"].as_str();
            let named: Option<String> = named_raw.map(|value| return path_input_text(base, value));
            let from: String = path_input_text(base, input["from"].as_str().expect("from is text"));
            let actual = match gate_repository_of(&environment, named.as_deref(), from.as_str()) {
                Ok(path) => normalize_root_value(&Value::String(path), base),
                Err(error) => path_error_value(&error, base, false),
            };
            assert_eq!(actual, case["expected"], "case {name}");
            continue;
        }
        if operation == "gate-log-directory-of" {
            let environment: BTreeMap<String, String> =
                environment_from_value(&input["environment"], base);
            let home: String = path_input_text(base, input["home"].as_str().expect("home is text"));
            let named: Option<String> = input["named"]
                .as_str()
                .map(|value| return path_input_text(base, value));
            let path: String = gate_log_directory_of(&environment, home.as_str(), named.as_deref())
                .expect("gate log directory resolves");
            let actual = normalize_root_value(&Value::String(path), base);
            assert_eq!(actual, case["expected"], "case {name}");
            continue;
        }
        if operation == "gate-worktree-name-of" {
            let environment: BTreeMap<String, String> =
                environment_from_value(&input["environment"], base);
            let actual = Value::String(gate_worktree_name_of(&environment));
            assert_eq!(actual, case["expected"], "case {name}");
            continue;
        }
        if operation == "gate-worktree-path" {
            let repository: String = path_input_text(
                base,
                input["repository"].as_str().expect("repository is text"),
            );
            let worktree: String =
                path_input_text(base, input["worktree"].as_str().expect("worktree is text"));
            let path: String = gate_worktree_path(repository.as_str(), worktree.as_str())
                .expect("worktree path resolves");
            let actual = normalize_root_value(&Value::String(path), base);
            assert_eq!(actual, case["expected"], "case {name}");
            continue;
        }
        if operation == "gate-log-path" {
            let log_directory: String = path_input_text(
                base,
                input["logDirectory"]
                    .as_str()
                    .expect("logDirectory is text"),
            );
            let unit_name: String = string_field(input, "unitName");
            let path: String = gate_log_path(log_directory.as_str(), unit_name.as_str())
                .expect("gate log path resolves");
            let actual = normalize_root_value(&Value::String(path), base);
            assert_eq!(actual, case["expected"], "case {name}");
            continue;
        }
        if operation == "default-gate-log-directory" {
            let home: String = path_input_text(base, input["home"].as_str().expect("home is text"));
            let actual = Value::String(default_gate_log_directory(home.as_str()));
            assert_eq!(actual, case["expected"], "case {name}");
            continue;
        }
        panic!("unknown path operation {operation}");
    }
}
