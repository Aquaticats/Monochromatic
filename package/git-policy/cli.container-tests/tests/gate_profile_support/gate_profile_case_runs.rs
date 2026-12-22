//! What:
//!  Replaying the pure fixture cases against the Rust gate syscall profile functions.
//! Why:
//!  Each captured accepted value and rejection sentence is compared before any Rust
//!  guard is trusted to replace the TypeScript one.

/// Import the shared fixture helpers and refusal assertions.
use super::{
    assert_profile_error,
    profile_text_of,
    strings,
};
/// Import the exported constants the `constants` case checks.
use git_policy_cli_container_tests::gate_profile_constants::{
    PODMAN_QUERY_DEADLINE_MILLISECONDS,
    STATMOUNT_ALLOWED_VARIABLE,
    THE_CALLS_AS_ONE_LINE_NAMES_THEM,
    THE_CALLS_THE_MOUNT_SWEEP_ASKS,
    THIS_FILE,
};
/// Import the derivation under test.
use git_policy_cli_container_tests::gate_profile_derivation::derived_seccomp_profile;
/// Import the ordered JSON value the parsed-json cases serialize.
use git_policy_cli_container_tests::gate_profile_ordered_json::GateProfileJson;
/// Import the pretty tab serializer the fixture texts use.
use git_policy_cli_container_tests::gate_profile_ordered_json_writing::pretty_json_tabs;
/// Import the parse answer record.
use git_policy_cli_container_tests::gate_profile_records::ParsedJson;
/// Import the rule editing functions.
use git_policy_cli_container_tests::gate_profile_rule_editing::{
    added_to_rule,
    in_alphabetical_order,
    mount_family_rule,
    parsed_profile,
};
/// Import the JSON parser and reported-security shape check.
use git_policy_cli_container_tests::gate_profile_rule_shapes::{
    is_reported_security,
    parsed_json,
};
/// Import the JSON fixture value type.
use serde_json::Value;

/// Return the text of one parsed JSON value with a trailing newline.
///
/// What:
///     serializes the value with tab indentation and appends a newline.
/// Why:
///     fixture expectations store `JSON.stringify(value, undefined, '\t') + '\n'`.
fn json_text_of(value: &GateProfileJson) -> String {
    let mut text: String = pretty_json_tabs(value);
    // What: `push` appends the trailing newline in place.
    // Why:  captured parsed-json and rule texts end with one.
    text.push('\n');
    return text;
}

/// Convert a fixture JSON value into the ordered JSON value through the parser.
///
/// What:
///     serializes the fixture value to compact JSON and parses it with `parsed_json`.
/// Why:
///     the shape check takes an ordered value,
///     not `serde_json::Value`.
fn ordered_value_of(value: &Value) -> GateProfileJson {
    let text: String = serde_json::to_string(value).expect("fixture value serializes");
    return match parsed_json(text.as_str()) {
        ParsedJson::Read(parsed) => parsed,
        ParsedJson::Unread(said) => panic!("fixture value did not parse: {said}"),
    };
}

/// Compare the constants case with the exported Rust constants.
///
/// What:
///     checks both call lists,
///     the variable,
///     deadline and file name.
/// Why:
///     the printed lines and refusals depend on these one sources.
fn assert_constants_case(expected: &Value) {
    let expected_calls: Vec<String> = strings(&expected["theCallsTheMountSweepAsks"]);
    let mut actual_calls: Vec<String> = Vec::new();
    for call in THE_CALLS_THE_MOUNT_SWEEP_ASKS {
        // What: `to_string` owns a copy of the borrowed static call name.
        // Why:  the compared lists have the same owned type.
        actual_calls.push((*call).to_string());
    }
    assert_eq!(actual_calls, expected_calls, "sweep call list");
    let joined_calls: String = THE_CALLS_THE_MOUNT_SWEEP_ASKS.join(" and ");
    assert_eq!(THE_CALLS_AS_ONE_LINE_NAMES_THEM, joined_calls.as_str());
    assert_eq!(
        THE_CALLS_AS_ONE_LINE_NAMES_THEM,
        expected["theCallsAsOneLineNamesThem"]
            .as_str()
            .expect("joined calls")
    );
    assert_eq!(
        STATMOUNT_ALLOWED_VARIABLE,
        expected["statmountAllowedVariable"]
            .as_str()
            .expect("allowed variable")
    );
    assert_eq!(
        PODMAN_QUERY_DEADLINE_MILLISECONDS,
        expected["podmanQueryDeadlineMilliseconds"]
            .as_u64()
            .expect("deadline expectation")
    );
    assert_eq!(
        THIS_FILE,
        expected["thisFile"]
            .as_str()
            .expect("file name expectation")
    );
}

/// Compare one parsed-json case.
///
/// What:
///     compares the read serialization or that an unread answer carries parser text.
/// Why:
///     both JSON.parse outcomes are part of the profile reader's contract.
fn assert_parsed_json_case(
    input: &Value,
    expected: &Value,
) {
    let text: &str = input["text"].as_str().expect("text input");
    let actual: ParsedJson = parsed_json(text);
    let expected_kind: &str = expected["kind"].as_str().expect("kind expectation");
    match actual {
        ParsedJson::Read(value) => {
            assert_eq!(expected_kind, "read");
            assert_eq!(
                json_text_of(&value),
                expected["text"].as_str().expect("read text expectation")
            );
        }
        ParsedJson::Unread(said) => {
            assert_eq!(expected_kind, "unread");
            assert!(!said.is_empty(), "unread answer carries parser text");
        }
    }
}

/// Compare one reported-security shape case.
///
/// What:
///     converts the fixture value and compares `is_reported_security`.
/// Why:
///     the check accepts arrays as records and rejects wrong optional field types.
fn assert_reported_security_case(
    input: &Value,
    expected: &Value,
) {
    let value: GateProfileJson = ordered_value_of(&input["value"]);
    assert_eq!(
        is_reported_security(&value),
        expected["result"].as_bool().expect("result expectation")
    );
}

/// Compare one parsed-profile case.
///
/// What:
///     compares the parsed profile serialization or the refusal.
/// Why:
///     malformed JSON and malformed profile shapes must refuse with their file named.
fn assert_parsed_profile_case(
    input: &Value,
    expected: &Value,
) {
    let text: String = profile_text_of(input);
    let path: &str = input["profilePath"].as_str().expect("profilePath input");
    match parsed_profile(text.as_str(), path) {
        Ok(profile) => {
            assert_eq!(
                profile.json_text(),
                expected["text"].as_str().expect("profile text expectation")
            );
        }
        Err(error) => {
            assert_profile_error(&error, expected, None);
        }
    }
}

/// Compare one mount-family-rule case.
///
/// What:
///     parses the profile,
///     selects its mount rule and compares the rule serialization or refusal.
/// Why:
///     narrowed,
///     wrong-action and absent mount rules all refuse in the same sentence.
fn assert_mount_rule_case(
    input: &Value,
    expected: &Value,
) {
    let text: String = profile_text_of(input);
    let path: &str = input["profilePath"].as_str().expect("profilePath input");
    let parsed = match parsed_profile(text.as_str(), path) {
        Ok(found) => found,
        Err(error) => {
            assert_profile_error(&error, expected, None);
            return;
        }
    };
    match mount_family_rule(&parsed, path) {
        Ok(rule) => {
            assert_eq!(
                rule.json_text(),
                expected["text"].as_str().expect("rule text expectation")
            );
        }
        Err(error) => {
            assert_profile_error(&error, expected, None);
        }
    }
}

/// Compare one added-to-rule case.
///
/// What:
///     parses,
///     selects the rule,
///     replaces names and compares the profile serialization or refusal.
/// Why:
///     every other rule,
///     field and field order must survive the edit.
fn assert_added_to_rule_case(
    input: &Value,
    expected: &Value,
) {
    let text: String = profile_text_of(input);
    let path: &str = input["profilePath"].as_str().expect("profilePath input");
    let parsed = match parsed_profile(text.as_str(), path) {
        Ok(found) => found,
        Err(error) => {
            assert_profile_error(&error, expected, None);
            return;
        }
    };
    let rule = match mount_family_rule(&parsed, path) {
        Ok(found) => found,
        Err(error) => {
            assert_profile_error(&error, expected, None);
            return;
        }
    };
    let names: Vec<String> = strings(&input["names"]);
    let updated = added_to_rule(&parsed, &rule, names.as_slice());
    assert_eq!(
        updated.json_text(),
        expected["text"].as_str().expect("profile text expectation")
    );
}

/// Compare one alphabetical-order case.
///
/// What:
///     compares the sorted names including duplicates and ASCII collation order.
/// Why:
///     the TypeScript sorts with `localeCompare(..., 'en')`.
fn assert_alphabetical_case(
    input: &Value,
    expected: &Value,
) {
    let names: Vec<String> = strings(&input["names"]);
    let name: &str = input["name"].as_str().expect("name input");
    let sorted: Vec<String> = in_alphabetical_order(names.as_slice(), name);
    assert_eq!(sorted, strings(&expected["names"]));
}

/// Compare one derived-profile case.
///
/// What:
///     compares the exact derived text and added call list,
///     or the refusal.
/// Why:
///     the derived profile bytes are the artifact the gate hands podman.
fn assert_derived_case(
    input: &Value,
    expected: &Value,
) {
    let text: String = profile_text_of(input);
    let path: &str = input["profilePath"].as_str().expect("profilePath input");
    match derived_seccomp_profile(text.as_str(), path) {
        Ok(derived) => {
            assert_eq!(
                derived.text,
                expected["text"].as_str().expect("derived text expectation")
            );
            assert_eq!(derived.added, strings(&expected["added"]));
        }
        Err(error) => {
            assert_profile_error(&error, expected, None);
        }
    }
}

/// Run one pure fixture case and assert its outcome.
///
/// What:
///     dispatches each pure operation to its comparison helper.
/// Why:
///     the fixture document names operations as text.
pub fn run_pure_case(case: &Value) {
    let name: &str = case["name"].as_str().expect("case name");
    let operation: &str = case["operation"].as_str().expect("case operation");
    let input: &Value = &case["input"];
    let expected: &Value = &case["expected"];
    match operation {
        "constants" => assert_constants_case(expected),
        "parsed-json" => assert_parsed_json_case(input, expected),
        "is-reported-security" => assert_reported_security_case(input, expected),
        "parsed-profile" => assert_parsed_profile_case(input, expected),
        "mount-family-rule" => assert_mount_rule_case(input, expected),
        "added-to-rule" => assert_added_to_rule_case(input, expected),
        "in-alphabetical-order" => assert_alphabetical_case(input, expected),
        "derived-seccomp-profile" => assert_derived_case(input, expected),
        _ => panic!("unhandled pure operation {operation} in case {name}"),
    }
}
