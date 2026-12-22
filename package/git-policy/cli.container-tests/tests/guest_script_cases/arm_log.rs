//! Compare the guest arm log helpers against the captured cases.

use git_policy_cli_container_tests::guest_script_arm_log::holds_line_starting_with;
use git_policy_cli_container_tests::guest_script_arm_log::missing_markers;
use git_policy_cli_container_tests::guest_script_arm_log::require_a_pulled_log_holds_text;
use git_policy_cli_container_tests::guest_script_arm_log::require_markers;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use serde_json::Value;

#[test]
fn arm_log_helpers_match_the_captured_cases_including_rejections() {
    let fixture: Value = crate::support::load_fixture("arm-log.json");
    for test_case in crate::support::cases(&fixture) {
        let name: &str = crate::support::field(test_case, "name");
        let operation: &str = crate::support::field(test_case, "operation");
        let input: &Value = &test_case["input"];
        let expected: &Value = &test_case["expected"];
        let text: &str = crate::support::field(input, "text");
        match operation {
            "holdsLineStartingWith" => {
                assert_eq!(
                    holds_line_starting_with(text, crate::support::field(input, "word")),
                    expected.as_bool().expect("expected boolean"),
                    "{name}"
                );
            }
            "missingMarkers" => {
                let markers: Vec<String> = crate::support::string_list(&input["markers"]);
                let missing: Vec<String> = missing_markers(text, &markers);
                assert_eq!(
                    crate::support::calls_value(&[missing])[0],
                    *expected,
                    "{name}"
                );
            }
            "requireMarkers" => {
                let markers: Vec<String> = crate::support::string_list(&input["markers"]);
                let checked: Result<(), GuestScriptRefusal> = require_markers(
                    text,
                    &markers,
                    crate::support::field(input, "subject"),
                    crate::support::field(input, "because"),
                );
                crate::support::assert_void_result(checked, expected);
            }
            "requireAPulledLogHoldsText" => {
                let checked: Result<(), GuestScriptRefusal> = require_a_pulled_log_holds_text(
                    text,
                    crate::support::field(input, "subject"),
                    crate::support::field(input, "because"),
                );
                crate::support::assert_void_result(checked, expected);
            }
            other => panic!("unknown arm-log operation {other}"),
        }
    }
}
