//! Controls for reading a recording that names the path of this checkout.

use monochromatic_empty_home as _;

#[path = "recordings_that_name_the_repository_path/recording_as_read_in_this_checkout.rs"]
mod recording_as_read_in_this_checkout;

use git_policy_cli_container_tests::remote_prepare_machine_constants::RENTED_REPOSITORY_DIR;
use recording_as_read_in_this_checkout::recording_as_read_in_this_checkout;
use serde_json::Value;

/// The placeholder the replays write for the checkout.
const PLACEHOLDER: &str = "<repo>";

/// A script that names the repository folder twice,
/// as a recording holds it in a list.
fn script_naming(repository: &str) -> Value {
    return Value::Array(vec![Value::String(format!(
        "repository={repository}\ncd \"{repository}/package\""
    ))]);
}

#[test]
fn a_checkout_at_the_rented_path_reads_the_placeholder() {
    assert_eq!(
        recording_as_read_in_this_checkout(
            &script_naming(RENTED_REPOSITORY_DIR),
            RENTED_REPOSITORY_DIR,
            PLACEHOLDER,
        ),
        script_naming(PLACEHOLDER)
    );
}

#[test]
fn a_checkout_path_with_quotes_is_found_too() {
    let quoted_path: &str = "/work/a \"quoted\" checkout";
    assert_eq!(
        recording_as_read_in_this_checkout(&script_naming(quoted_path), quoted_path, PLACEHOLDER),
        script_naming(PLACEHOLDER)
    );
}

#[test]
fn a_checkout_elsewhere_reads_the_recording_unchanged() {
    assert_eq!(
        recording_as_read_in_this_checkout(
            &script_naming(RENTED_REPOSITORY_DIR),
            "/work/another-checkout",
            PLACEHOLDER,
        ),
        script_naming(RENTED_REPOSITORY_DIR)
    );
}
