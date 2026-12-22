//! What:
//!  Command edge branches not reached by the captured cases:
//!  the default repository,
//!  a JSON write failure,
//!  a reading failure,
//!  repeated flags with `=`,
//!  and flags after the `--` separator.
//! Why:
//!  These branches answer with a refusal or an error path that must stay a
//!  status-one refusal rather than a panic or an accepted command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gateOptions and runGateMain rejection paths
//! ```

use crate::support;
use git_policy_cli_container_tests::crate_loop_command::{
    CommandOutcome,
    RefusalKind,
    parse_loops_options,
    run_command,
};
use std::path::PathBuf;

#[test]
fn command_uses_the_default_repository_and_reports_write_and_read_failures() {
    let (_temporary, root) = support::write_tree("one-folder", None);
    let root_text: String = root.to_string_lossy().into_owned();
    let explicit: Vec<String> = vec!["--repository".to_string(), root_text.clone()];
    let explicit_outcome: CommandOutcome = run_command(&explicit, &root, &root);
    let default_outcome: CommandOutcome = run_command(&[], &root, &root);
    assert_eq!(explicit_outcome.status, 0);
    assert_eq!(default_outcome.status, 0);
    assert_eq!(default_outcome.stdout, explicit_outcome.stdout);
    assert_eq!(default_outcome.stderr, "");
    let bad_json: Vec<String> = vec![
        "--repository".to_string(),
        root_text.clone(),
        "--json".to_string(),
        root.join("missing-folder/out.json")
            .to_string_lossy()
            .into_owned(),
    ];
    let write_failure: CommandOutcome = run_command(&bad_json, &root, &root);
    assert_eq!(write_failure.status, 1);
    assert!(write_failure.stderr.starts_with("split:loops:"));
    let missing_root: PathBuf = root.join("absent-tree");
    let bad_repository: Vec<String> = vec![
        "--repository".to_string(),
        missing_root.to_string_lossy().into_owned(),
    ];
    let read_failure: CommandOutcome = run_command(&bad_repository, &root, &root);
    assert_eq!(read_failure.status, 1);
    assert!(read_failure.stderr.starts_with("split:loops:"));
}

#[test]
fn parse_options_handles_equals_and_separator_forms() {
    let attached: Vec<String> = vec![
        "--repository=a".to_string(),
        "--json=b".to_string(),
    ];
    let parsed = parse_loops_options(&attached).expect("attached values parse");
    assert_eq!(parsed.repository.as_deref(), Some("a"));
    assert_eq!(parsed.json.as_deref(), Some("b"));
    let repeated: Vec<String> = vec![
        "--repository=a".to_string(),
        "--repository=b".to_string(),
    ];
    let repeated_refusal = parse_loops_options(&repeated).expect_err("repeated flag is refused");
    assert_eq!(repeated_refusal.kind, RefusalKind::Repeated);
    assert_eq!(repeated_refusal.option.as_deref(), Some("--repository"));
    assert_eq!(
        repeated_refusal.message,
        "--repository is given twice, so which of the two values names the gate is unknown."
    );
    let repeated_json: Vec<String> = vec![
        "--json=x".to_string(),
        "--json=y".to_string(),
    ];
    let json_refusal = parse_loops_options(&repeated_json).expect_err("repeated json is refused");
    assert_eq!(json_refusal.kind, RefusalKind::Repeated);
    assert_eq!(json_refusal.option.as_deref(), Some("--json"));
    let after_separator: Vec<String> = vec![
        "--".to_string(),
        "--repository".to_string(),
        "x".to_string(),
    ];
    let separator_refusal = parse_loops_options(&after_separator).expect_err("separator positional is refused");
    assert_eq!(separator_refusal.kind, RefusalKind::Positional);
    let missing: Vec<String> = vec!["--json".to_string()];
    let missing_refusal = parse_loops_options(&missing).expect_err("missing value is refused");
    assert_eq!(missing_refusal.kind, RefusalKind::MissingValue);
    assert_eq!(missing_refusal.option.as_deref(), Some("--json"));
}
