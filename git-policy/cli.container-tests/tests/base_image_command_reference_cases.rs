//! Reference case replays and negative controls for the base image command group.

use monochromatic_empty_home as _;

mod base_image_command_support;

#[test]
fn base_image_command_fixture_index_digests_match() {
    base_image_command_support::index_cases::fixture_index_digests_match();
}

#[test]
fn captured_build_test_image_cases_match() {
    base_image_command_support::cli_cases::captured_build_test_image_cases_match();
}

#[test]
fn captured_download_control_cases_match() {
    base_image_command_support::cli_cases::captured_download_control_cases_match();
}

#[test]
fn captured_base_image_cases_match() {
    base_image_command_support::library_cases::captured_base_image_cases_match();
}

#[test]
fn captured_fuzz_base_image_cases_match() {
    base_image_command_support::fuzz_cases::captured_fuzz_base_image_cases_match();
}

#[test]
fn resolver_covers_every_cpu_level_and_fallback() {
    base_image_command_support::controls::resolver_covers_every_cpu_level_and_fallback();
}

#[test]
fn resolver_falls_back_when_loader_is_unavailable() {
    base_image_command_support::controls::resolver_falls_back_when_loader_is_unavailable();
}

#[test]
fn resolver_refuses_non_x86_64_without_alpine_variant() {
    base_image_command_support::controls::resolver_refuses_non_x86_64_without_alpine_variant();
}

#[test]
fn fuzz_deadline_defaults_are_the_captured_constants() {
    base_image_command_support::controls::fuzz_deadline_defaults_are_the_captured_constants();
}

#[test]
fn build_test_image_rejects_invalid_limit_values() {
    base_image_command_support::controls::build_test_image_rejects_invalid_limit_values();
}

#[test]
fn build_test_image_repeated_limit_options_use_the_last_value() {
    base_image_command_support::controls::build_test_image_repeated_limit_options_use_the_last_value();
}

#[test]
fn stand_in_uses_the_recorded_cachyos_answer_for_another_cpu_level() {
    base_image_command_support::controls::stand_in_uses_the_recorded_cachyos_answer_for_another_cpu_level();
}

#[test]
fn command_start_failure_names_the_step() {
    base_image_command_support::controls::command_start_failure_names_the_step();
}

#[test]
fn deadline_stops_the_stand_in_and_its_child() {
    base_image_command_support::controls::deadline_stops_the_stand_in_and_its_child();
}
