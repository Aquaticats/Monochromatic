//! Sidecar tests for the guest arm log helpers.

use super::*;

fn markers() -> Vec<String> {
    return vec![String::from("ARM started"), String::from("ARM done")];
}

#[test]
fn finds_the_word_that_begins_the_first_line() {
    assert!(holds_line_starting_with(
        "SKIPPED: no ZFS here\nok",
        "SKIPPED"
    ));
}

#[test]
fn finds_the_word_that_begins_a_line_after_a_newline() {
    assert!(holds_line_starting_with("ok\nSKIP\nmore", "SKIP"));
}

#[test]
fn finds_the_word_that_begins_a_last_line_with_no_newline_after_it() {
    assert!(holds_line_starting_with("ok\nSKIP", "SKIP"));
}

#[test]
fn does_not_count_a_word_that_only_stands_inside_a_line() {
    assert!(!holds_line_starting_with(
        "the arm printed SKIPPED once\nok",
        "SKIPPED"
    ));
}

#[test]
fn does_not_count_the_word_in_the_middle_of_a_line_that_begins_with_another() {
    assert!(!holds_line_starting_with(
        "DOCTOR-GUEST SKIP inside\n",
        "SKIP"
    ));
}

#[test]
fn does_not_count_an_indented_word_as_a_line_begins_with_that_space() {
    assert!(!holds_line_starting_with("  SKIPPED\n", "SKIPPED"));
}

#[test]
fn finds_nothing_in_an_empty_log() {
    assert!(!holds_line_starting_with("", "SKIPPED"));
}

#[test]
fn reads_a_word_that_is_longer_than_the_line_as_no_match() {
    assert!(!holds_line_starting_with("SKIP\n", "SKIPPED"));
}

#[test]
fn answers_nothing_when_the_log_holds_every_marker() {
    let wanted: Vec<String> = vec![
        String::from("FORCEDACT phase=path-holder-asked"),
        String::from("FORCEDACT phase=arm-finished"),
    ];
    let text: &str = "FORCEDACT phase=path-holder-asked\nFORCEDACT phase=arm-finished\n";
    assert_eq!(missing_markers(text, &wanted), Vec::<String>::new());
}

#[test]
fn names_the_markers_the_log_lacks_in_the_order_the_driver_listed_them() {
    let wanted: Vec<String> = vec![
        String::from("FORCEDACT phase=path-holder-asked"),
        String::from("FORCEDACT phase=arm-finished"),
        String::from("FORCEDACT phase=none"),
    ];
    let missing: Vec<String> = missing_markers("FORCEDACT phase=arm-finished\n", &wanted);
    assert_eq!(
        missing,
        vec![
            String::from("FORCEDACT phase=path-holder-asked"),
            String::from("FORCEDACT phase=none"),
        ]
    );
}

#[test]
fn names_every_marker_of_an_empty_log() {
    let wanted: Vec<String> = vec![
        String::from("SLOT-STATE done"),
        String::from("REPAIR pruned registration=gone"),
    ];
    assert_eq!(missing_markers("", &wanted), wanted);
}

#[test]
fn reads_a_marker_inside_a_longer_line_as_printed() {
    let wanted: Vec<String> = vec![String::from("DEFERRED done")];
    assert_eq!(
        missing_markers("     1  DEFERRED done\n", &wanted),
        Vec::<String>::new()
    );
}

#[test]
fn passes_a_log_that_carries_every_marker() {
    let wanted: Vec<String> = markers();
    let checked: Result<(), GuestScriptRefusal> = require_markers(
        "ARM started\nARM done\n",
        &wanted,
        "the arm log",
        "the arm did not run",
    );
    assert!(checked.is_ok());
}

#[test]
fn names_the_first_marker_the_log_lacks_and_why_a_missing_marker_fails() {
    let wanted: Vec<String> = markers();
    let refused: GuestScriptRefusal = require_markers(
        "ARM started\n",
        &wanted,
        "the arm log",
        "the arm did not run",
    )
    .expect_err("a missing marker refuses");
    assert_eq!(
        refused.message(),
        "the arm log lacks ARM done; the arm did not run"
    );
    assert_eq!(refused.name(), "GuestDriverError");
}

#[test]
fn refuses_with_the_guest_drivers_own_error_class_for_markers() {
    let wanted: Vec<String> = markers();
    let refused: GuestScriptRefusal = require_markers(
        "",
        &wanted,
        "the pulled lock log",
        "the guest ran the arm without performing it",
    )
    .expect_err("an empty log refuses");
    assert_eq!(
        refused.message(),
        "the pulled lock log lacks ARM started; the guest ran the arm without performing it"
    );
    assert_eq!(refused.name(), "GuestDriverError");
}

#[test]
fn passes_a_log_that_holds_the_arms_own_lines() {
    let checked: Result<(), GuestScriptRefusal> = require_a_pulled_log_holds_text(
        "ARM started\nARM done\nDONE=0\n",
        "the pulled build log",
        "the guest wrote nothing to it",
    );
    assert!(checked.is_ok());
}

#[test]
fn refuses_a_log_that_holds_nothing_at_all_naming_the_log_and_why() {
    let refused: GuestScriptRefusal = require_a_pulled_log_holds_text(
        "",
        "the pulled build log",
        "the guest wrote nothing to it, so a slow step is not the explanation",
    )
    .expect_err("empty text refuses");
    assert_eq!(
        refused.message(),
        "the pulled build log holds no text at all; the guest wrote nothing to it, so a slow step is not the explanation"
    );
    assert_eq!(refused.name(), "GuestDriverError");
}
