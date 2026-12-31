//! Compare the ported reboot lines,
//! error wrapping and recipe argument words with the captured fixtures.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('mvm-guest reboot, error and recipe fixtures', () => { ... });
//! ```

use monochromatic_empty_home as _;

// Share fixture loading and JSON summary helpers.
pub mod guest_options_support;

// Import the error module and its caught-value branches under test.
use git_policy_cli_container_tests::guest_options_error::{
    CaughtGuestValue,
    GuestDriverError,
    refusal_of,
};
// Import the guest facts record for recipe requests.
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
// Import the reboot and boot-id functions under test.
use git_policy_cli_container_tests::guest_options_reboot_request::{
    boot_id_changed,
    boot_id_in,
    boot_id_read_line,
    reboot_request_line,
    same_boot_refusal,
    shown_boot_id,
};
// Import the recipe path, request and argument-word builders under test.
use git_policy_cli_container_tests::guest_options_recipe_step::{
    GuestRecipeStepRequest,
    guest_recipe_argument_words,
    guest_recipe_path,
    guest_recipe_step_failure,
    recipe_step_request_for_chosen,
};
// Import backend resolution for the recipeStepOf environment case.
use git_policy_cli_container_tests::guest_options_backend_resolution::resolve_guest_backend;
// Import the shared test helpers.
use guest_options_support::{
    backend_of_word,
    fixture,
    normalize_recipe_words,
    object_of,
    string_array,
    string_list,
};
// Import Path for the repository root calculation.
use std::path::Path;
// Import Value for semantic JSON comparisons against fixtures.
use serde_json::Value;

/// Every captured reboot line,
/// boot-id answer and refusal matches the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(rebootRequestLine({ name, backend })).toContain('systemctl reboot');
/// ```
#[test]
fn reboot_request_cases_match_captured_values() {
    // Load the reboot fixture and check reboot request lines.
    let document: Value = fixture("reboot-request.json");
    for case in document["rebootRequestLines"]
        .as_array()
        .expect("reboot lines")
    {
        let backend = backend_of_word(case["input"]["kind"].as_str().expect("kind"));
        let name: &str = case["input"]["name"].as_str().expect("name");
        let actual: String = reboot_request_line(name, &backend);
        assert_eq!(
            Value::from(actual.as_str()),
            case["expected"],
            "rebootRequestLine {}",
            case["kind"]
        );
    }
    // Check boot-id read lines.
    for case in document["bootIdReadLines"].as_array().expect("boot lines") {
        let backend = backend_of_word(case["input"]["kind"].as_str().expect("kind"));
        let name: &str = case["input"]["name"].as_str().expect("name");
        let actual: String = boot_id_read_line(name, &backend);
        assert_eq!(
            Value::from(actual.as_str()),
            case["expected"],
            "bootIdReadLine {}",
            case["kind"]
        );
    }
    // Check boot-id answers, both accepted and refused.
    for case in document["bootIdInCases"].as_array().expect("boot id cases") {
        let answer: &str = case["input"]["answer"].as_str().expect("answer");
        let actual: Value = match boot_id_in(answer) {
            Ok(boot_id) => object_of(vec![
                ("ok", Value::Bool(true)),
                ("value", Value::from(boot_id.as_str())),
            ]),
            Err(error) => object_of(vec![
                ("ok", Value::Bool(false)),
                (
                    "error",
                    object_of(vec![
                        ("name", Value::from(error.name())),
                        ("message", Value::from(error.message())),
                    ]),
                ),
            ]),
        };
        assert_eq!(actual, case["expected"], "bootIdIn {}", case["name"]);
    }
    // Check shown boot prefixes.
    for case in document["shownBootIdCases"]
        .as_array()
        .expect("shown boot cases")
    {
        let boot_id: &str = case["input"]["bootId"].as_str().expect("boot id");
        let actual: String = shown_boot_id(boot_id);
        assert_eq!(
            Value::from(actual.as_str()),
            case["expected"],
            "shownBootId {}",
            case["name"]
        );
    }
    // Check boot-id comparison.
    for case in document["bootIdChangedCases"]
        .as_array()
        .expect("changed cases")
    {
        let before: &str = case["input"]["before"].as_str().expect("before");
        let after: &str = case["input"]["after"].as_str().expect("after");
        assert_eq!(
            Value::Bool(boot_id_changed(before, after)),
            case["expected"],
            "bootIdChanged"
        );
    }
    // Check same-boot refusal sentences.
    for case in document["sameBootRefusals"]
        .as_array()
        .expect("same boot cases")
    {
        let name: &str = case["input"]["name"].as_str().expect("name");
        let before: &str = case["input"]["before"].as_str().expect("before");
        let after: &str = case["input"]["after"].as_str().expect("after");
        let refusal: GuestDriverError = same_boot_refusal(name, before, after);
        assert_eq!(
            Value::from(refusal.message()),
            case["expected"],
            "sameBootRefusal {}",
            case["name"]
        );
        assert!(
            refusal.is_guest_driver_error(),
            "sameBootRefusal name {}",
            case["name"]
        );
    }
}

/// Every captured refusal and error-wrapping case matches the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(refusalOf({ caught: 'plain refusal' }).message).toBe('plain refusal');
/// ```
#[test]
fn error_module_matches_captured_outcomes() {
    // Load the error fixture and check the GuestDriverError naming.
    let document: Value = fixture("error.json");
    let guest_error = GuestDriverError::new("x");
    let actual_error: Value = object_of(vec![
        ("name", Value::from(guest_error.name())),
        ("message", Value::from(guest_error.message())),
        ("string", Value::from(guest_error.to_string().as_str())),
        ("isError", Value::Bool(guest_error.is_guest_driver_error())),
    ]);
    assert_eq!(
        actual_error, document["guestDriverError"],
        "GuestDriverError fixture"
    );
    // Check each caught-value branch.
    for case in document["refusalCases"].as_array().expect("refusal cases") {
        let kind: &str = case["input"]["kind"].as_str().expect("caught kind");
        let text: &str = case["input"]["text"]
            .as_str()
            .or_else(|| return case["input"]["message"].as_str())
            .unwrap_or("");
        let (caught, same_object, cause_is_caught): (CaughtGuestValue, bool, bool) = match kind {
            "error" => (
                CaughtGuestValue::Error(GuestDriverError::with_name("Error", text)),
                true,
                false,
            ),
            "guest-driver-error" => (
                CaughtGuestValue::Error(GuestDriverError::new(text)),
                true,
                false,
            ),
            "string" => (
                CaughtGuestValue::NotAnError(String::from(text)),
                false,
                true,
            ),
            "number" => (
                CaughtGuestValue::NotAnError(String::from(text)),
                false,
                true,
            ),
            "null" => (
                CaughtGuestValue::NotAnError(String::from("null")),
                false,
                true,
            ),
            "undefined" => (
                CaughtGuestValue::NotAnError(String::from("undefined")),
                false,
                true,
            ),
            "boolean" => (
                CaughtGuestValue::NotAnError(String::from(text)),
                false,
                true,
            ),
            "object-to-string" => (
                CaughtGuestValue::NotAnError(String::from(text)),
                false,
                true,
            ),
            "array" => (
                CaughtGuestValue::NotAnError(String::from(text)),
                false,
                true,
            ),
            _ => panic!("unknown caught kind {kind}"),
        };
        let refusal: GuestDriverError = refusal_of(caught);
        let cause_text: Value = match refusal.cause_text() {
            Some(cause) => Value::from(cause),
            None => Value::Null,
        };
        let actual: Value = object_of(vec![
            ("isSameObject", Value::Bool(same_object)),
            (
                "isGuestDriverError",
                Value::Bool(refusal.is_guest_driver_error()),
            ),
            ("name", Value::from(refusal.name())),
            ("message", Value::from(refusal.message())),
            ("string", Value::from(refusal.to_string().as_str())),
            ("causeText", cause_text),
            ("causeIsCaught", Value::Bool(cause_is_caught)),
        ]);
        assert_eq!(actual, case["expected"], "refusalOf {}", case["name"]);
    }
}

/// The recipe path,
/// argument words and failure sentence match the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(guestRecipePath()).toContain('/package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts');
/// ```
#[test]
fn recipe_step_matches_captured_paths_and_argument_words() {
    // Load the recipe fixture and resolve the repository root.
    let document: Value = fixture("recipe-step.json");
    let repo_root = std::fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.."))
        .expect("repository root");
    let repo_root_text: String = repo_root.to_string_lossy().into_owned();
    // Compare the recipe path relative to the repository root.
    let recipe_path = guest_recipe_path();
    let relative: String = match recipe_path.strip_prefix(&repo_root) {
        Ok(rest) => rest.to_string_lossy().into_owned(),
        Err(_) => panic!("recipe path must sit under the repository root"),
    };
    let actual_path: Value = object_of(vec![
        ("relativeToRepo", Value::from(relative.as_str())),
        ("exists", Value::Bool(recipe_path.exists())),
    ]);
    assert_eq!(
        actual_path, document["guestRecipePath"],
        "guestRecipePath fixture"
    );
    // Check each captured recipe step's argument words.
    for case in document["recipeStepCases"]
        .as_array()
        .expect("recipe cases")
    {
        let case_input = &case["input"];
        let case_request = GuestRecipeStepRequest {
            name: case_input["name"].as_str().expect("name").to_owned(),
            log_directory: case_input["logDirectory"]
                .as_str()
                .expect("log dir")
                .to_owned(),
            step: case_input["step"].as_str().expect("step").to_owned(),
            extra_argument_words: string_array(&case_input["extraArgumentWords"]),
        };
        let case_backend = backend_of_word(case_input["backendKind"].as_str().expect("kind"));
        let case_words: Vec<String> = normalize_recipe_words(
            guest_recipe_argument_words(&case_request, &case_backend),
            repo_root_text.as_str(),
        );
        let case_actual: Value = object_of(vec![
            ("outcome", object_of(vec![("ok", Value::Bool(true))])),
            ("argumentWords", string_list(&case_words)),
        ]);
        assert_eq!(
            case_actual, case["expected"],
            "recipe case {}",
            case["name"]
        );
    }
    // Check the recorded failure path's words and refusal sentence.
    let failure = &document["failureCase"];
    let failure_input = &failure["input"];
    let failure_request = GuestRecipeStepRequest {
        name: failure_input["name"].as_str().expect("name").to_owned(),
        log_directory: failure_input["logDirectory"]
            .as_str()
            .expect("log dir")
            .to_owned(),
        step: failure_input["step"].as_str().expect("step").to_owned(),
        extra_argument_words: string_array(&failure_input["extraArgumentWords"]),
    };
    let failure_backend = backend_of_word(failure_input["backendKind"].as_str().expect("kind"));
    let failure_words: Vec<String> = normalize_recipe_words(
        guest_recipe_argument_words(&failure_request, &failure_backend),
        repo_root_text.as_str(),
    );
    let status: i32 = failure_input["exitCode"].as_i64().expect("exit code") as i32;
    let refusal = guest_recipe_step_failure(failure_request.step.as_str(), status);
    let actual_failure: Value = object_of(vec![
        (
            "outcome",
            object_of(vec![
                ("ok", Value::Bool(false)),
                (
                    "error",
                    object_of(vec![
                        ("name", Value::from(refusal.name())),
                        ("message", Value::from(refusal.message())),
                    ]),
                ),
            ]),
        ),
        ("argumentWords", string_list(&failure_words)),
    ]);
    assert_eq!(actual_failure, failure["expected"], "recipe failure case");
    // Check recipeStepOf's chosen-facts request and environment backend.
    let closure = &document["recipeStepOfCase"];
    let closure_input = &closure["input"];
    let chosen = GuestFacts {
        name: closure_input["chosen"]["name"]
            .as_str()
            .expect("chosen name")
            .to_owned(),
        log_dir: closure_input["chosen"]["logDir"]
            .as_str()
            .expect("chosen log dir")
            .to_owned(),
    };
    let extra: Vec<String> = string_array(&closure_input["extraArgumentWords"]);
    let environment_backend: Option<&str> = closure_input["environmentBackend"].as_str();
    let closure_backend = match resolve_guest_backend(None, environment_backend) {
        Ok(resolved_backend) => resolved_backend,
        Err(error) => panic!("environment backend refused: {}", error.message()),
    };
    let closure_request = recipe_step_request_for_chosen(
        closure_input["step"].as_str().expect("step"),
        &extra,
        &chosen,
    );
    let closure_words: Vec<String> = normalize_recipe_words(
        guest_recipe_argument_words(&closure_request, &closure_backend),
        repo_root_text.as_str(),
    );
    let actual_closure: Value = object_of(vec![
        ("outcome", object_of(vec![("ok", Value::Bool(true))])),
        ("argumentWords", string_list(&closure_words)),
    ]);
    assert_eq!(actual_closure, closure["expected"], "recipeStepOf case");
}
