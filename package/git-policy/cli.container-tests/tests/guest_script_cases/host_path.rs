//! Compare the host path helpers against the captured Node POSIX vectors.

use git_policy_cli_container_tests::guest_script_host_paths::basename_posix;
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
use serde_json::Value;

#[test]
fn host_path_helpers_match_the_captured_node_posix_vectors() {
    let fixture: Value = crate::support::load_fixture("host-path-helpers.json");
    for test_case in crate::support::cases(&fixture) {
        let name: &str = crate::support::field(test_case, "name");
        let operation: &str = crate::support::field(test_case, "operation");
        let input: &Value = &test_case["input"];
        let expected: &str = test_case["expected"].as_str().expect("expected string");
        if operation == "joinPosix" {
            let parts: Vec<String> = crate::support::string_list(&input["parts"]);
            assert_eq!(join_posix(&parts), expected, "{name}");
        } else {
            assert_eq!(operation, "basenamePosix", "{name}");
            assert_eq!(
                basename_posix(crate::support::field(input, "value")),
                expected,
                "{name}"
            );
        }
    }
}
