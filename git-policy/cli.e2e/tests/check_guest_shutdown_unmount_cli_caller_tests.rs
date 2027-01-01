//! What:
//!  CLI caller controls for the shutdown-unmount driver binary and its discriminating option,
//!  ordering and failure paths.
//! Why:
//!  The real binary is the user boundary,
//!  and the shared option scan's first-occurrence and default rules plus the
//!  backend-before-step ordering are compatibility requirements.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const run = await runGateCommand({ program: process.execPath, args: [driver, ...argv], environment });
//! ```

use monochromatic_empty_home as _;

/// Include the disposable case workspace helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { workspaceFromCase } from './case_workspace.ts';
/// ```
#[path = "check_guest_shutdown_unmount_support/case_workspace.rs"]
mod case_workspace;

/// Include the captured comparison helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertCaseMatches } from './case_comparison.ts';
/// ```
#[path = "check_guest_shutdown_unmount_support/case_comparison.rs"]
mod case_comparison;

/// Include the binary caller helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runBinary } from './binary_caller.ts';
/// ```
#[path = "check_guest_shutdown_unmount_support/binary_caller.rs"]
mod binary_caller;

/// Include the binary outcome comparison helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { actualFromBinary } from './binary_comparison.ts';
/// ```
#[path = "check_guest_shutdown_unmount_support/binary_comparison.rs"]
mod binary_comparison;

/// Import the driver defaults under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEFAULT_GUEST_NAME, defaultLogDirectory } from './driver.ts';
/// ```
use git_policy_cli_e2e::check_guest_shutdown_unmount_driver::{
    DEFAULT_GUEST_NAME,
    default_log_directory,
};

/// Import path types for the default log folder assertion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use std::path::Path;

/// Import the JSON value type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text);
/// ```
use serde_json::Value;

/// What:
///  Read the captured driver reference corpus.
/// Why:
///  The CLI caller controls compare against the committed TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('driver_cases.json', 'utf8'));
/// ```
fn driver_document() -> Value {
    return serde_json::from_str(include_str!(
        "../fixtures/guest-shutdown-unmount/driver_cases.json"
    ))
    .expect("the driver reference corpus is JSON");
}

/// What:
///  Find the first recorded call of one stand-in program.
/// Why:
///  The discriminating tests assert on one recipe or listing invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// calls.find((call) => call.program === program);
/// ```
fn first_call<'calls>(
    calls: &'calls [Value],
    program: &str,
) -> &'calls Value {
    return calls
        .iter()
        .find(|call| return call.get("program").and_then(Value::as_str) == Some(program))
        .expect("the expected program call was recorded");
}

/// What:
///  Read the argument word that follows one flag-shaped word.
/// Why:
///  The recipe call records `--name` and its chosen guest name in one list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// args[args.indexOf(flag) + 1];
/// ```
fn word_after_flag(
    call: &Value,
    flag: &str,
) -> String {
    let arguments = call
        .get("args")
        .and_then(Value::as_array)
        .expect("the call has argument words");
    let position = arguments
        .iter()
        .position(|word| return word.as_str() == Some(flag))
        .expect("the flag is in the recorded arguments");
    return arguments
        .get(position + 1)
        .and_then(Value::as_str)
        .expect("the flag has a following word")
        .to_owned();
}

/// What:
///  Find one captured case by name.
/// Why:
///  The discriminating controls derive from a captured successful create case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// cases.find((testCase) => testCase.name === name);
/// ```
fn captured_case<'document>(
    document: &'document Value,
    name: &str,
) -> &'document Value {
    return document
        .get("cases")
        .and_then(Value::as_array)
        .expect("the fixture has cases")
        .iter()
        .find(|case| return case.get("name").and_then(Value::as_str) == Some(name))
        .expect("the named case exists");
}

/// What:
///  Replay every captured case that does not reach the snapshot push through the actual binary.
/// Why:
///  The binary caller boundary covers clap,
///  streams,
///  exit status and stand-in `PATH` for options,
///  validation and all non-run steps without copying the checkout's large sources into each case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of cases.filter(noTar)) { await runBinary(testCase); }
/// ```
#[test]
fn existing_cli_caller_cases_match_through_the_binary() {
    let document: Value = driver_document();
    let cases: &Vec<Value> = document
        .get("cases")
        .and_then(Value::as_array)
        .expect("the driver fixture has cases");
    let mut checked: usize = 0;
    let mut expected_binary_cases: usize = 0;
    for case in cases {
        let expected: &Value = case.get("expected").expect("the case has expected fields");
        let reaches_snapshot_push: bool = expected
            .get("calls")
            .and_then(Value::as_array)
            .expect("the expected calls are an array")
            .iter()
            .any(|call| return call.get("program").and_then(Value::as_str) == Some("tar"));
        if reaches_snapshot_push {
            continue;
        }
        expected_binary_cases += 1;
        let workspace = case_workspace::workspace_from_case(case);
        let outcome = binary_caller::run_binary(&workspace);
        assert!(
            outcome.problem.is_none(),
            "the binary did not start: {:?}",
            outcome.problem
        );
        let actual = binary_comparison::actual_from_binary(&outcome, &workspace);
        case_comparison::assert_case_matches(case, expected, &actual);
        checked += 1;
    }
    assert!(
        expected_binary_cases > 0,
        "the binary replay named no cases"
    );
    assert_eq!(
        checked, expected_binary_cases,
        "every non-run captured case ran through the binary"
    );
}

/// What:
///  Check that backend resolution and step validation precede the log folder
///  and the child environment.
/// Why:
///  The TypeScript module resolves its backend at load time and validates the step before `mkdir`,
///  and the captured negative paths record no log folder on either refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const backend = guestBackend(); // may throw before steps.get(...)
/// if (!steps.has(chosen.step)) throw new GuestDriverError(...); // before mkdir
/// ```
#[test]
fn validation_order_refuses_backend_and_step_before_making_the_log_folder() {
    let no_backend_input: Value = serde_json::from_str(
        r#"{"argv":["bogus","--log-dir","<case>/logs"],"backend":null,"checkHome":false,"answers":{},"shared":{}}"#,
    )
    .expect("the no-backend input is JSON");
    let no_backend_workspace =
        case_workspace::workspace_from_input("validation-no-backend", &no_backend_input);
    let (no_backend_result, no_backend_reporter) =
        case_workspace::run_library(&no_backend_workspace);
    let no_backend_console: String = no_backend_reporter.stderr_lines.join("\n");
    let no_backend_actual = case_comparison::actual_from_library(
        no_backend_result,
        no_backend_reporter.stdout.as_str(),
        no_backend_console.as_str(),
        &no_backend_workspace,
    );
    assert_eq!(no_backend_actual.status, 1, "missing backend status");
    let no_backend_error = no_backend_actual
        .error
        .expect("the missing backend produced a refusal");
    assert_eq!(no_backend_error.0, "Error", "missing backend class");
    assert!(
        no_backend_error.1.starts_with("no backend named:"),
        "missing backend sentence: {}",
        no_backend_error.1
    );
    assert!(
        !no_backend_workspace.case_dir.join("logs").exists(),
        "no log folder before backend resolution"
    );
    let unknown_step_input: Value = serde_json::from_str(
        r#"{"argv":["bogus","--log-dir","<case>/logs"],"backend":"ovh","checkHome":false,"answers":{},"shared":{}}"#,
    )
    .expect("the unknown-step input is JSON");
    let unknown_step_workspace =
        case_workspace::workspace_from_input("validation-unknown-step", &unknown_step_input);
    let (unknown_step_result, unknown_step_reporter) =
        case_workspace::run_library(&unknown_step_workspace);
    let unknown_step_console: String = unknown_step_reporter.stderr_lines.join("\n");
    let unknown_step_actual = case_comparison::actual_from_library(
        unknown_step_result,
        unknown_step_reporter.stdout.as_str(),
        unknown_step_console.as_str(),
        &unknown_step_workspace,
    );
    assert_eq!(unknown_step_actual.status, 1, "unknown step status");
    let unknown_step_error = unknown_step_actual
        .error
        .expect("the unknown step produced a refusal");
    assert_eq!(
        unknown_step_error.0, "GuestDriverError",
        "unknown step class"
    );
    assert_eq!(
        unknown_step_error.1, "unknown step 'bogus'; use create, prepare, run, destroy, all",
        "unknown step sentence"
    );
    assert!(
        !unknown_step_workspace.case_dir.join("logs").exists(),
        "no log folder before step validation"
    );
}

/// What:
///  Check the shared first-occurrence flag rule and the default guest name.
/// Why:
///  The TypeScript command line keeps the first occurrence of a flag and
///  uses the driver's default guest name when none names one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// guestDriverOptions({ argv: ['create', '--name', 'first', '--name', 'second', '--log-dir', dir], defaultName, defaultLogDir });
/// ```
#[test]
fn duplicate_flags_and_the_default_guest_name_follow_the_reference_cli() {
    let document: Value = driver_document();
    let base_case: &Value = captured_case(&document, "create-not-listed");
    let base_input: Value = base_case.get("input").expect("the case has input").clone();
    let mut duplicate_input: Value = base_input.clone();
    duplicate_input["argv"] = serde_json::from_str(
        r#"["create","--name","first","--name","second","--log-dir","<case>/logs"]"#,
    )
    .expect("the duplicate-flag argv is JSON");
    let duplicate_workspace =
        case_workspace::workspace_from_input("first-flag-wins", &duplicate_input);
    let (duplicate_result, _duplicate_reporter) = case_workspace::run_library(&duplicate_workspace);
    assert!(
        duplicate_result.is_ok(),
        "first flag occurrence still creates the guest: {duplicate_result:?}"
    );
    let duplicate_calls = case_comparison::collect_calls(&duplicate_workspace);
    let duplicate_node = first_call(duplicate_calls.as_slice(), "node");
    assert_eq!(
        word_after_flag(duplicate_node, "--name"),
        "first",
        "the first --name occurrence wins"
    );
    let mut default_input: Value = base_input;
    default_input["argv"] = serde_json::from_str(r#"["create","--log-dir","<case>/logs"]"#)
        .expect("the default-name argv is JSON");
    let default_workspace =
        case_workspace::workspace_from_input("default-guest-name", &default_input);
    let (default_result, _default_reporter) = case_workspace::run_library(&default_workspace);
    assert!(
        default_result.is_ok(),
        "the default guest name creates a guest"
    );
    let default_calls = case_comparison::collect_calls(&default_workspace);
    let default_node = first_call(default_calls.as_slice(), "node");
    assert_eq!(
        word_after_flag(default_node, "--name"),
        DEFAULT_GUEST_NAME,
        "the default guest name reaches the recipe"
    );
}

/// What:
///  Check the default log folder resolves to the Git wrapper package's target folder.
/// Why:
///  The TypeScript driver's omitted `--log-dir` resolves beside its own package's target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(defaultLogDirectory()).toBe(resolve(packageRoot, 'git-policy/cli/target/shutdown-unmount-guest-logs'));
/// ```
#[test]
fn default_log_directory_matches_the_typescript_package_target() {
    let resolved: String =
        default_log_directory().expect("the default log folder resolves lexically");
    let package_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("the package root exists above the sidecar");
    let expected = package_root
        .join("git-policy")
        .join("cli")
        .join("target")
        .join("shutdown-unmount-guest-logs");
    assert_eq!(resolved, expected.to_string_lossy(), "default log folder");
}

/// What:
///  Check a create recipe refusal names its step and status and keeps the captured log folder.
/// Why:
///  `create` is not covered by a captured recipe failure,
///  and this discriminating case proves its refusal and log path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await create({ chosen }); // recipe create exits 9
/// ```
#[test]
fn create_recipe_failure_is_named_and_keeps_the_log_folder() {
    let document: Value = driver_document();
    let base_case: &Value = captured_case(&document, "create-not-listed");
    let mut input: Value = base_case.get("input").expect("the case has input").clone();
    input["answers"] = serde_json::from_str(
        r#"{"list":{"status":0,"stdout":""},"recipeFailures":{"create zh-r1":9}}"#,
    )
    .expect("the create failure answers are JSON");
    let workspace = case_workspace::workspace_from_input("create-recipe-fail", &input);
    let (result, reporter) = case_workspace::run_library(&workspace);
    let console_text: String = reporter.stderr_lines.join("\n");
    let actual = case_comparison::actual_from_library(
        result,
        reporter.stdout.as_str(),
        console_text.as_str(),
        &workspace,
    );
    assert_eq!(actual.status, 1, "create recipe failure status");
    let error = actual
        .error
        .expect("the create recipe failure is a refusal");
    assert_eq!(error.0, "GuestDriverError", "create recipe failure class");
    assert_eq!(
        error.1, "the guest recipe's create step exited 9",
        "create recipe failure sentence"
    );
    let logs = case_comparison::collect_logs(&workspace);
    assert_eq!(logs["exists"], Value::Bool(true), "log folder exists");
    assert_eq!(
        logs["mode"],
        Value::String(String::from("700")),
        "log folder mode"
    );
    let calls = case_comparison::collect_calls(&workspace);
    let node_call = first_call(calls.as_slice(), "node");
    assert_eq!(
        word_after_flag(node_call, "--name"),
        "zh-r1",
        "the recipe create call names the guest"
    );
}
