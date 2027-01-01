//! Pure fixture case tests for the source-move sweep group.

use crate::source_move_sweep_support_pure::run_pure_named;

#[test]
fn bottom_first_dependencies() {
    run_pure_named("bottom-first-dependencies");
}

#[test]
fn bottom_first_cycle_and_missing() {
    run_pure_named("bottom-first-cycle-and-missing");
}

#[test]
fn folder_uses_tree() {
    run_pure_named("folder-uses-tree");
}

#[test]
fn folders_placed_target_exclusion() {
    run_pure_named("folders-placed-target-exclusion");
}

#[test]
fn folders_placed_dedup_sorted() {
    run_pure_named("folders-placed-dedup-sorted");
}

#[test]
fn folders_named_union() {
    run_pure_named("folders-named-union");
}

#[test]
fn unnamed_folders_sorted() {
    run_pure_named("unnamed-folders-sorted");
}

#[test]
fn resolved_source_folders() {
    run_pure_named("resolved-source-folders");
}

#[test]
fn segments_of_paths() {
    run_pure_named("segments-of-paths");
}

#[test]
fn folders_standing_two_levels() {
    run_pure_named("folders-standing-two-levels");
}

#[test]
fn folders_holding_placed_rust() {
    run_pure_named("folders-holding-placed-rust");
}

#[test]
fn folders_that_hold_rust() {
    run_pure_named("folders-that-hold-rust");
}

#[test]
fn already_empty_answer() {
    run_pure_named("already-empty-answer");
}

#[test]
fn already_refused() {
    run_pure_named("already-refused");
}

#[test]
fn already_split() {
    run_pure_named("already-split");
}

#[test]
fn already_removed() {
    run_pure_named("already-removed");
}

#[test]
fn already_placement_refused() {
    run_pure_named("already-placement-refused");
}

#[test]
fn already_same_path() {
    run_pure_named("already-same-path");
}

#[test]
fn already_source_gone_target_stands() {
    run_pure_named("already-source-gone-target-stands");
}

#[test]
fn already_source_stands() {
    run_pure_named("already-source-stands");
}

#[test]
fn already_both_gone() {
    run_pure_named("already-both-gone");
}

#[test]
fn named_folders_with_group() {
    run_pure_named("named-folders-with-group");
}

#[test]
fn named_folders_without_group() {
    run_pure_named("named-folders-without-group");
}

#[test]
fn row_folders() {
    run_pure_named("row-folders");
}

#[test]
fn target_folders() {
    run_pure_named("target-folders");
}

#[test]
fn refusal_move() {
    run_pure_named("refusal-move");
}

#[test]
fn refusal_placement_data() {
    run_pure_named("refusal-placement-data");
}

#[test]
fn refusal_other() {
    run_pure_named("refusal-other");
}

#[test]
fn options_defaults() {
    run_pure_named("options-defaults");
}

#[test]
fn options_all() {
    run_pure_named("options-all");
}

#[test]
fn options_equals() {
    run_pure_named("options-equals");
}

#[test]
fn options_missing_value() {
    run_pure_named("options-missing-value");
}

#[test]
fn options_unknown() {
    run_pure_named("options-unknown");
}

#[test]
fn options_positional() {
    run_pure_named("options-positional");
}

#[test]
fn options_bool_value() {
    run_pure_named("options-bool-value");
}

#[test]
fn options_repeated_single() {
    run_pure_named("options-repeated-single");
}

#[test]
fn refusal_of_group_record_is_not_a_refusal() {
    use git_policy_cli_container_tests::source_move_sweep_failure::CaughtRefusal;
    use git_policy_cli_container_tests::source_move_sweep_failure::SweepFailure;
    use git_policy_cli_container_tests::source_move_sweep_failure::refusal_of;
    assert_eq!(
        refusal_of(&SweepFailure::GroupRecord("group".to_string())),
        CaughtRefusal::NotARefusal
    );
}

#[test]
fn runner_parsers_reject_unknown_and_positional_words() {
    use git_policy_cli_container_tests::source_move_sweep_file_words::parse_source_file_words;
    use git_policy_cli_container_tests::source_move_sweep_folder_runner::parse_source_folder_words;
    use git_policy_cli_container_tests::source_move_sweep_options::WordDefaults;
    let defaults = WordDefaults {
        crate_root: "/crate".to_string(),
        repository_root: "/repo".to_string(),
    };
    let unknown: Vec<String> = vec!["--unknown".to_string()];
    let positional: Vec<String> = vec!["word".to_string()];
    let missing: Vec<String> = vec!["--source-folder".to_string()];
    assert_eq!(
        parse_source_file_words(&defaults, &unknown)
            .expect_err("unknown file option is refused")
            .message,
        "Unknown option '--unknown'"
    );
    assert_eq!(
        parse_source_folder_words(&defaults, &positional)
            .expect_err("positional folder word is refused")
            .message,
        "Unexpected argument 'word'. This command does not take positional arguments"
    );
    assert_eq!(
        parse_source_folder_words(&defaults, &missing)
            .expect_err("missing folder option value is refused")
            .message,
        "Option '--source-folder <value>' argument missing"
    );
}
