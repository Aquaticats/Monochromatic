//! Option parsing and validation cases of the start-probe driver.

use monochromatic_empty_home as _;

use git_policy_cli_e2e::check_guest_start_probe_fixture::{
    DEFAULT_GUEST_NAME,
    default_log_dir,
};
use git_policy_cli_e2e::check_guest_start_probe_options::{
    KNOWN_STEPS,
    parse_options,
    parse_options_with_defaults,
    unknown_step_refusal,
};

#[test]
fn options_defaults_and_flags_match_capture() {
    let defaults = parse_options(&[String::from("create")]);
    assert_eq!(defaults.step, "create");
    assert_eq!(defaults.name, DEFAULT_GUEST_NAME);
    assert_eq!(defaults.log_dir, default_log_dir());
    assert!(!defaults.keep_guest);
    assert!(!defaults.no_build);
    let custom = parse_options_with_defaults(
        &[
            String::from("green"),
            String::from("--name"),
            String::from("first"),
            String::from("--name"),
            String::from("second"),
            String::from("--log-dir"),
            String::from("logs"),
            String::from("--log-dir"),
            String::from("other"),
            String::from("--keep-guest"),
            String::from("--no-build"),
        ],
        "default-name",
        "default-logs",
    );
    assert_eq!(custom.step, "green");
    assert_eq!(custom.name, "first");
    assert_eq!(custom.log_dir, "logs");
    assert!(custom.keep_guest);
    assert!(custom.no_build);
    let last_word = parse_options_with_defaults(
        &[String::from("create"), String::from("--name")],
        "default-name",
        "default-logs",
    );
    assert_eq!(last_word.name, "default-name");
    let flag_before_step = parse_options_with_defaults(
        &[String::from("--no-build"), String::from("green")],
        "default-name",
        "default-logs",
    );
    assert_eq!(flag_before_step.step, "--no-build");
    assert!(!flag_before_step.no_build);
    let expected_refusal: String = format!("unknown step 'wrong'; use {}", KNOWN_STEPS.join(", "));
    let refusal = unknown_step_refusal("wrong");
    assert_eq!(refusal.name(), "Error");
    assert_eq!(refusal.message(), expected_refusal.as_str());
}
