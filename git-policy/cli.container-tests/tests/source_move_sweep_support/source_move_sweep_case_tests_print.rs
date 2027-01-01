//! Printer and folder-report fixture case tests for the source-move sweep group.

use crate::source_move_sweep_support_print::assert_folder_report_case;
use crate::source_move_sweep_support_print::assert_missing_group_warning;
use crate::source_move_sweep_support_print::run_print_named;

#[test]
fn print_nothing_empty() {
    run_print_named("nothing-empty");
}

#[test]
fn print_nothing_single() {
    run_print_named("nothing-single");
}

#[test]
fn print_nothing_many() {
    run_print_named("nothing-many");
}

#[test]
fn print_dry_run_one() {
    run_print_named("dry-run-one");
}

#[test]
fn print_real_full() {
    run_print_named("real-full");
}

#[test]
fn print_real_minimal() {
    run_print_named("real-minimal");
}

#[test]
fn print_real_allow_and_item() {
    run_print_named("real-allow-and-item");
}

#[test]
fn print_sweep_empty() {
    run_print_named("sweep-empty");
}

#[test]
fn print_sweep_dry() {
    run_print_named("sweep-dry");
}

#[test]
fn print_sweep_real_stopped() {
    run_print_named("sweep-real-stopped");
}

#[test]
fn print_sweep_minimal_real() {
    run_print_named("sweep-minimal-real");
}

#[test]
fn print_failed_false() {
    run_print_named("failed-false");
}

#[test]
fn print_failed_stop() {
    run_print_named("failed-stop");
}

#[test]
fn print_failed_refused() {
    run_print_named("failed-refused");
}

#[test]
fn print_failed_unnamed() {
    run_print_named("failed-unnamed");
}

#[test]
fn folder_report_matches_dry_run_base() {
    assert_folder_report_case("source-folder-dry-run-base");
}

#[test]
fn folder_report_matches_real_base() {
    assert_folder_report_case("source-folder-real-base");
}

#[test]
fn folder_report_matches_nothing_to_move() {
    assert_folder_report_case("source-folder-nothing-to-move");
}

#[test]
fn missing_group_file_prints_warning_and_reads_folders() {
    assert_missing_group_warning();
}
