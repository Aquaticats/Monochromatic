//! What:
//!  Rust source declaration guards for the kept-evidence constants and markers.
//! Why:
//!  The fixture constants must mirror the wrapper's own Rust declarations,
//!  and a changed declaration must fail these controls.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // source readers from './scenario-phase-kill-fixture.unit.test.ts'
//! ```

use crate::scenario_kept_evidence_constants::{
    KEPT_REFERENCE_NAMESPACE,
    KEPT_REFERENCE_PRUNED_WHY_REACHED_BRANCH,
    KEPT_REFERENCE_RESCUE_SUFFIX,
    PRUNED_KEPT_REFERENCE_LOG_NAME,
    SCRATCH_REFERENCE_NAMESPACE,
};
use crate::scenario_kept_evidence_recovery_log::parse_kept_recovery_log;
use crate::scenario_kept_evidence_types::KeptRecoveryEntry;

/// Rust source that owns the scratch and kept reference names.
const REFERENCE_NAMES_SOURCE: &str = include_str!(
    "../../cli/src/what_the_wrapper_and_the_commit_helper_say_to_each_other/the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps/service_scratch_ref_names_and_values.rs"
);

/// Rust source that declares the scratch prefix.
const SCRATCH_PREFIX_SOURCE: &str = include_str!(
    "../../cli/src/the_background_commit_helper/landing_commits/side_reference_written_here.rs"
);

/// Rust source that decides which names count as kept references.
const KEPT_NAMES_SOURCE: &str = include_str!(
    "../../cli/src/a_hidden_copy_of_git_data_for_preparing_commits/the_references_kept_for_unlanded_commits/kept_reference_name.rs"
);

/// Rust source that declares the service fault points.
const FAULT_POINTS_SOURCE: &str = include_str!(
    "../../cli/src/what_the_wrapper_and_the_commit_helper_say_to_each_other/how_a_control_ends_or_holds_the_background_commit_helper/service_fault.rs"
);

/// Rust source that declares the pruned kept reference log name.
const PRUNED_LOG_SOURCE: &str = include_str!(
    "../../cli/src/a_hidden_copy_of_git_data_for_preparing_commits/the_references_kept_for_unlanded_commits/kept_reference_log.rs"
);

/// Rust source that declares the pruning reason word.
const PRUNE_ANSWERS_SOURCE: &str = include_str!(
    "../../cli/src/a_hidden_copy_of_git_data_for_preparing_commits/the_references_kept_for_unlanded_commits/kept_reference_pass_answers.rs"
);

/// Rust source that writes the keep line of a batch dropped before its intent.
const DROPPED_BATCH_SOURCE: &str = include_str!(
    "../../cli/src/the_background_commit_helper/landing_commits/service_scratch_ref_of_a_dropped_batch.rs"
);

/// Rust source that writes the keep lines of a dropped open batch.
const KEPT_COMMIT_SOURCE: &str = include_str!(
    "../../cli/src/the_background_commit_helper/landing_commits/service_land_kept_commit.rs"
);

/// The five phase-kill fault points in the order a batch reaches them.
const EXPECTED_FAULT_POINTS: [&str; 5] = [
    "after-objects",
    "after-intent",
    "after-ref",
    "after-index",
    "before-ack",
];

/// Commit that the recovery line of a scenario kept.
const RECOVERED_COMMIT: &str = "1111111111111111111111111111111111111111";

/// Service line a recovery writes when it keeps a batch killed after its objects.
fn after_objects_keep_line() -> String {
    return format!(
        "monochromatic-git-policy-cli-service: batch 1797911117350975 in the repository at /work/repo: the commit {RECOVERED_COMMIT} of a batch that did not land is kept at refs/cli-git/kept/1797911117350975 at_ms=1797911117351\n"
    );
}

/// Service line a recovery writes when it keeps a batch killed after its intent.
fn after_intent_keep_line() -> String {
    return format!(
        "monochromatic-git-policy-cli-service: batch 1797911117903277 in the repository at /work/repo is not on its branch, so its commit {RECOVERED_COMMIT} is kept at refs/cli-git/kept/1797911117903277 at_ms=1797911117903\n"
    );
}

/// The text inside one `format!("...")` that a named Rust function returns.
fn format_returned_prefix(
    source: &str,
    function_name: &str,
) -> String {
    let function_marker: String = format!("fn {function_name}(");
    let function_at: usize = match source.find(function_marker.as_str()) {
        Some(index) => index,
        None => panic!("the source declares no function {function_name}"),
    };
    let returns_marker: &str = "return format!(\"";
    let returns_at: usize = match source[function_at..].find(returns_marker) {
        Some(offset) => function_at + offset,
        None => panic!("{function_name} returns no format string"),
    };
    let opens_at: usize = returns_at + returns_marker.len();
    let closes_offset: usize = match source[opens_at..].find('"') {
        Some(offset) => offset,
        None => panic!("{function_name} holds no closing quote"),
    };
    return source[opens_at..opens_at + closes_offset].to_owned();
}

/// The quoted text a named Rust constant declares.
fn declared_string(
    source: &str,
    declaration: &str,
) -> String {
    let declared_at: usize = match source.find(declaration) {
        Some(index) => index,
        None => panic!("the source declares no {declaration}"),
    };
    let opens_offset: usize = match source[declared_at + declaration.len()..].find('"') {
        Some(offset) => offset,
        None => panic!("{declaration} holds no quoted text"),
    };
    let opens_at: usize = declared_at + declaration.len() + opens_offset;
    let closes_offset: usize = match source[opens_at + 1..].find('"') {
        Some(offset) => offset,
        None => panic!("{declaration} holds no closing quote"),
    };
    return source[opens_at + 1..opens_at + 1 + closes_offset].to_owned();
}

/// The fault points a Rust `FAULT_POINTS` declaration lists as string literals.
fn fault_points_of_rust(source: &str) -> Vec<String> {
    let start: usize = match source.find("pub const FAULT_POINTS:") {
        Some(index) => index,
        None => panic!("the source declares no FAULT_POINTS"),
    };
    let list_start: usize = match source[start..].find("= &[") {
        Some(offset) => start + offset,
        None => panic!("FAULT_POINTS is not a slice literal"),
    };
    let list_end: usize = match source[list_start..].find("];") {
        Some(offset) => list_start + offset,
        None => panic!("FAULT_POINTS is not a slice literal"),
    };
    let list: &str = &source[list_start..list_end];
    let mut points: Vec<String> = Vec::new();
    let mut cursor: usize = 0;
    while cursor < list.len() {
        let open: usize = match list[cursor..].find('"') {
            Some(offset) => cursor + offset,
            None => break,
        };
        let close: usize = match list[open + 1..].find('"') {
            Some(offset) => open + 1 + offset,
            None => panic!("FAULT_POINTS holds an unclosed string"),
        };
        points.push(list[open + 1..close].to_owned());
        cursor = close + 1;
    }
    return points;
}

/// Check the kept and scratch namespaces against the wrapper's declarations.
#[test]
fn namespaces_match_rust_declarations() {
    let scratch_expected: String = format!("{SCRATCH_REFERENCE_NAMESPACE}{{seq}}");
    assert_eq!(
        format_returned_prefix(REFERENCE_NAMES_SOURCE, "scratch_ref"),
        scratch_expected,
    );
    assert_eq!(
        format_returned_prefix(REFERENCE_NAMES_SOURCE, "kept_ref"),
        format!("{KEPT_REFERENCE_NAMESPACE}{{seq}}"),
    );
    assert_eq!(
        format_returned_prefix(REFERENCE_NAMES_SOURCE, "rescue_ref"),
        format!("{KEPT_REFERENCE_NAMESPACE}{{seq}}{KEPT_REFERENCE_RESCUE_SUFFIX}"),
    );
    assert_eq!(
        declared_string(SCRATCH_PREFIX_SOURCE, "const PREFIX: &str ="),
        SCRATCH_REFERENCE_NAMESPACE,
    );
    assert_eq!(
        declared_string(KEPT_NAMES_SOURCE, "pub const KEPT_REFERENCE_PREFIX: &str ="),
        KEPT_REFERENCE_NAMESPACE,
    );
    assert_eq!(
        declared_string(KEPT_NAMES_SOURCE, "pub const RESCUE_SUFFIX: &str ="),
        KEPT_REFERENCE_RESCUE_SUFFIX,
    );
    let changed: String = REFERENCE_NAMES_SOURCE.replace(
        "refs/worktree/cli-git-service/{seq}",
        "refs/worktree/old-service/{seq}",
    );
    assert_ne!(
        format_returned_prefix(changed.as_str(), "scratch_ref"),
        scratch_expected,
    );
}

/// Check the pruned log name and pruning reason against the wrapper's declarations.
#[test]
fn pruned_log_and_reason_match_rust_declarations() {
    assert_eq!(
        declared_string(
            PRUNED_LOG_SOURCE,
            "pub const PRUNED_KEPT_REFERENCE_LOG: &str =",
        ),
        PRUNED_KEPT_REFERENCE_LOG_NAME,
    );
    let changed_log: String = PRUNED_LOG_SOURCE.replace(
        "\"monochromatic-git-policy-cli-kept-references.jsonl\"",
        "\"other.jsonl\"",
    );
    assert_ne!(
        declared_string(
            changed_log.as_str(),
            "pub const PRUNED_KEPT_REFERENCE_LOG: &str =",
        ),
        PRUNED_KEPT_REFERENCE_LOG_NAME,
    );
    assert_eq!(
        declared_string(
            PRUNE_ANSWERS_SOURCE,
            "WhyPruned::ReachedABranch => return",
        ),
        KEPT_REFERENCE_PRUNED_WHY_REACHED_BRANCH,
    );
}

/// Check the keep-line markers against the wrapper's sources and parsed lines.
#[test]
fn keep_lines_match_rust_sources_and_failure_is_not_kept() {
    assert!(DROPPED_BATCH_SOURCE.contains(
        "batch {} {}: the commit {tip} of a batch that did not land is kept at {kept}",
    ));
    assert!(KEPT_COMMIT_SOURCE.contains(
        "batch {} {repository} is not on its branch, so its commit {} is kept at {kept}",
    ));
    assert!(KEPT_COMMIT_SOURCE.contains(
        "batch {} {repository} is not on its branch, and its commit {} is already kept at {kept}",
    ));
    assert_eq!(
        parse_kept_recovery_log(after_objects_keep_line().as_str()),
        vec![KeptRecoveryEntry {
            reference: String::from("refs/cli-git/kept/1797911117350975"),
            commit: String::from(RECOVERED_COMMIT),
        }],
    );
    assert_eq!(
        parse_kept_recovery_log(after_intent_keep_line().as_str()),
        vec![KeptRecoveryEntry {
            reference: String::from("refs/cli-git/kept/1797911117903277"),
            commit: String::from(RECOVERED_COMMIT),
        }],
    );
    let failure_line: String = format!(
        "monochromatic-git-policy-cli-service: batch 7 in the repository at /work/repo: the commit {RECOVERED_COMMIT} of a batch that did not land could not be kept at refs/cli-git/kept/7 at_ms=1\n"
    );
    assert_eq!(parse_kept_recovery_log(failure_line.as_str()), Vec::new());
    let changed_source: String = DROPPED_BATCH_SOURCE.replace(
        "a batch that did not land is kept at {kept}",
        "a batch that did not land is left at {kept}",
    );
    assert!(!changed_source.contains("a batch that did not land is kept at {kept}"));
}

/// Check the phase-kill fault points against the wrapper's declaration.
#[test]
fn fault_points_match_rust_list_and_reject_change() {
    let expected: Vec<String> = EXPECTED_FAULT_POINTS
        .iter()
        .map(|point| return (*point).to_owned())
        .collect();
    assert_eq!(fault_points_of_rust(FAULT_POINTS_SOURCE), expected);
    let changed: String = FAULT_POINTS_SOURCE.replace("\"after-intent\"", "\"after-other\"");
    assert_ne!(fault_points_of_rust(changed.as_str()), expected);
}

/// Check that the comment of the fault variable says both halves of what a release build does with it.
///
/// The wrapper's own rule
/// (`no_document_says_a_marker_is_compiled_into_the_release_tests.rs`)
/// reads its own sources only,
/// because the gate's copy of the tree leaves this crate out.
#[test]
fn the_fault_variable_says_what_a_release_build_holds() {
    let source: &str = include_str!("concurrent_service_model.rs");
    let words: String = source.replace("\n///", "");
    assert!(words.contains("stands in the release executable"));
    assert!(words.contains("the read of the variable does not"));
    assert!(!words.contains("compiled into the release executable"));
}
