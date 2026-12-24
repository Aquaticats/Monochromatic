//! Captured path and environment cases for the gate scope port.

use std::fs;
use std::os::unix::fs::PermissionsExt;

use crate::gate_scope_fixture_support::{
    NormalizeContext,
    case_name,
    fixture_cases,
    materialize_input,
    normalize_value,
    prepare_base,
    read_fixture,
    replace_root,
    scratch_dir,
};
use crate::gate_scope_json_support::{
    capture_json,
    gate_path_environment,
    object,
    text,
    text_list,
};

use git_policy_cli_container_tests::gate_scope_paths::{
    CHECKOUT_MARKER_NAME,
    CheckoutSearch,
    DEFAULT_GATE_WORKTREE_NAME,
    GATE_LOG_FOLDER_SEGMENTS,
    GATE_WORKTREE_ENVIRONMENT_VARIABLE,
    GATE_WORKTREES_FOLDER_SEGMENTS,
    GIT_DEADLINE_MILLISECONDS,
    GIT_PROGRAM,
    LOG_DIRECTORY_ENVIRONMENT_VARIABLE,
    PathKind,
    REPOSITORY_ENVIRONMENT_VARIABLE,
    default_gate_log_directory,
    gate_log_directory_of,
    gate_log_path,
    gate_repository_of,
    gate_worktree_name_of,
    gate_worktree_path,
    path_kind_of,
    promptless_git_settings,
    repository_holding_checkout,
};
use serde_json::Value;

fn path_kind_text(kind: PathKind) -> &'static str {
    return match kind {
        PathKind::Missing => "missing",
        PathKind::Folder => "folder",
        PathKind::Other => "other",
    };
}

fn checkout_search_json(
    found: &Result<
        CheckoutSearch,
        git_policy_cli_container_tests::gate_verdict_error::NativeGateError,
    >
) -> Value {
    return match found {
        Ok(CheckoutSearch::Found {
            checkout,
        }) => object(vec![
            ("kind", text("found")),
            ("checkout", text(checkout.as_str())),
        ]),
        Ok(CheckoutSearch::None) => object(vec![("kind", text("none"))]),
        Err(error) => capture_json(Err(error.clone())),
    };
}

#[test]
fn path_fixture_cases_match() {
    let fixture: Value = read_fixture("paths.json");
    for case in fixture_cases(&fixture) {
        let name: &str = case_name(case);
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        match case["operation"].as_str().expect("operation is text") {
            "path-constants" => {
                let settings = promptless_git_settings();
                let settings_json: Value = Value::Object(
                    settings
                        .iter()
                        .map(|(key, value)| {
                            return (key.clone(), text(value.as_str()));
                        })
                        .collect(),
                );
                let actual = object(vec![
                    (
                        "gitDeadlineMilliseconds",
                        Value::from(GIT_DEADLINE_MILLISECONDS),
                    ),
                    ("gitProgram", text(GIT_PROGRAM)),
                    ("promptlessGitSettings", settings_json),
                    (
                        "gateWorktreesFolderSegments",
                        text_list(&GATE_WORKTREES_FOLDER_SEGMENTS.map(String::from)),
                    ),
                    ("defaultGateWorktreeName", text(DEFAULT_GATE_WORKTREE_NAME)),
                    (
                        "gateLogFolderSegments",
                        text_list(&GATE_LOG_FOLDER_SEGMENTS.map(String::from)),
                    ),
                    (
                        "repositoryEnvironmentVariable",
                        text(REPOSITORY_ENVIRONMENT_VARIABLE),
                    ),
                    (
                        "logDirectoryEnvironmentVariable",
                        text(LOG_DIRECTORY_ENVIRONMENT_VARIABLE),
                    ),
                    (
                        "gateWorktreeEnvironmentVariable",
                        text(GATE_WORKTREE_ENVIRONMENT_VARIABLE),
                    ),
                    ("checkoutMarkerName", text(CHECKOUT_MARKER_NAME)),
                ]);
                assert_eq!(expected, &actual, "{name}");
            }
            "default-gate-log-directory" => {
                let scratch = scratch_dir("paths-default");
                prepare_base(scratch.path());
                let home: String =
                    replace_root(input["home"].as_str().expect("home"), scratch.path());
                let value: String = default_gate_log_directory(home.as_str());
                let actual = object(vec![("path", text(value.as_str()))]);
                let context = NormalizeContext::root(scratch.path());
                assert_eq!(expected, &normalize_value(&actual, &context), "{name}");
            }
            "gate-worktree-path" => {
                let value = gate_worktree_path(
                    input["repository"].as_str().expect("repository"),
                    input["worktree"].as_str().expect("worktree"),
                )
                .expect("worktree path resolves");
                assert_eq!(expected["path"], text(value.as_str()), "{name}");
            }
            "gate-log-path" => {
                let value = gate_log_path(
                    input["logDirectory"].as_str().expect("logDirectory"),
                    input["unitName"].as_str().expect("unitName"),
                )
                .expect("log path resolves");
                assert_eq!(expected["path"], text(value.as_str()), "{name}");
            }
            "path-kind-of" => {
                let scratch = scratch_dir("paths-kind");
                prepare_base(scratch.path());
                materialize_input(scratch.path(), input);
                let blocked: Vec<String> = match input.get("unreadableDirectories") {
                    Some(_found) => crate::gate_scope_fixture_support::string_list(
                        &input["unreadableDirectories"],
                    ),
                    None => Vec::new(),
                };
                for relative in &blocked {
                    fs::set_permissions(
                        scratch.path().join(relative),
                        fs::Permissions::from_mode(0o000),
                    )
                    .expect("blocked folder mode changes");
                }
                let target: String =
                    replace_root(input["path"].as_str().expect("path"), scratch.path());
                let result = path_kind_of(target.as_str());
                let actual: Value = match result {
                    Ok(kind) => object(vec![
                        ("ok", Value::Bool(true)),
                        ("value", text(path_kind_text(kind))),
                    ]),
                    Err(error) => capture_json(Err(error)),
                };
                let mut context = NormalizeContext::root(scratch.path());
                context.runtime_error = true;
                assert_eq!(expected, &normalize_value(&actual, &context), "{name}");
                for relative in &blocked {
                    fs::set_permissions(
                        scratch.path().join(relative),
                        fs::Permissions::from_mode(0o755),
                    )
                    .expect("blocked folder mode restores");
                }
            }
            "repository-holding-checkout" => {
                let scratch = scratch_dir("paths-checkout");
                prepare_base(scratch.path());
                materialize_input(scratch.path(), input);
                let from: String =
                    replace_root(input["from"].as_str().expect("from"), scratch.path());
                let found = repository_holding_checkout(from.as_str());
                let actual: Value = checkout_search_json(&found);
                let context = NormalizeContext::root(scratch.path());
                assert_eq!(expected, &normalize_value(&actual, &context), "{name}");
            }
            "gate-repository-of" => {
                let scratch = scratch_dir("paths-repository");
                prepare_base(scratch.path());
                materialize_input(scratch.path(), input);
                let environment = gate_path_environment(input);
                let from_text: &str = input
                    .get("from")
                    .and_then(Value::as_str)
                    .unwrap_or("/no-such-checkout-gate-fixture/repo");
                let from: String = replace_root(from_text, scratch.path());
                let named: Option<String> =
                    input.get("named").and_then(Value::as_str).map(String::from);
                let result = gate_repository_of(&environment, named.as_deref(), from.as_str());
                let actual: Value = match result {
                    Ok(value) => capture_json(Ok(text(value.as_str()))),
                    Err(error) => capture_json(Err(error)),
                };
                let context = NormalizeContext::root(scratch.path());
                assert_eq!(expected, &normalize_value(&actual, &context), "{name}");
            }
            "gate-log-directory-of" => {
                let scratch = scratch_dir("paths-log-directory");
                prepare_base(scratch.path());
                let environment = gate_path_environment(input);
                let home: String =
                    replace_root(input["home"].as_str().expect("home"), scratch.path());
                let named: Option<String> =
                    input.get("named").and_then(Value::as_str).map(String::from);
                let result = gate_log_directory_of(&environment, home.as_str(), named.as_deref())
                    .expect("log directory resolves");
                let actual = object(vec![("path", text(result.as_str()))]);
                let context = NormalizeContext::root(scratch.path());
                assert_eq!(expected, &normalize_value(&actual, &context), "{name}");
            }
            "gate-worktree-name-of" => {
                let environment = gate_path_environment(input);
                let worktree: String = gate_worktree_name_of(&environment);
                assert_eq!(expected["worktree"], text(worktree.as_str()), "{name}");
            }
            other => panic!("paths fixture operation {other} is unknown"),
        }
    }
}
