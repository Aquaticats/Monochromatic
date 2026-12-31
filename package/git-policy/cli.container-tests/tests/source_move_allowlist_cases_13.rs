//! Captured source-move allow-list cases batch 13.

use monochromatic_empty_home as _;

#[path = "source_move_allowlist_support/source_move_allowlist_support.rs"]
mod source_move_allowlist_support;

/// Captured case:
/// text-names-folder-exact.
#[test]
fn source_move_allowlist_text_names_folder_exact() {
    source_move_allowlist_support::run_case("text-names-folder-exact");
}

/// Captured case:
/// text-names-folder-module-file.
#[test]
fn source_move_allowlist_text_names_folder_module_file() {
    source_move_allowlist_support::run_case("text-names-folder-module-file");
}

/// Captured case:
/// text-names-folder-no-lookbehind.
#[test]
fn source_move_allowlist_text_names_folder_no_lookbehind() {
    source_move_allowlist_support::run_case("text-names-folder-no-lookbehind");
}

/// Captured case:
/// text-names-folder-source-root.
#[test]
fn source_move_allowlist_text_names_folder_source_root() {
    source_move_allowlist_support::run_case("text-names-folder-source-root");
}

/// Captured case:
/// text-names-folder-too-long-name.
#[test]
fn source_move_allowlist_text_names_folder_too_long_name() {
    source_move_allowlist_support::run_case("text-names-folder-too-long-name");
}

/// Captured case:
/// text-names-folder-two-lines.
#[test]
fn source_move_allowlist_text_names_folder_two_lines() {
    source_move_allowlist_support::run_case("text-names-folder-two-lines");
}

/// Captured case:
/// use-proof-below-only.
#[test]
fn source_move_allowlist_use_proof_below_only() {
    source_move_allowlist_support::run_case("use-proof-below-only");
}

/// Captured case:
/// use-proof-module-and-mod.
#[test]
fn source_move_allowlist_use_proof_module_and_mod() {
    source_move_allowlist_support::run_case("use-proof-module-and-mod");
}

/// Captured case:
/// use-proof-moved-left.
#[test]
fn source_move_allowlist_use_proof_moved_left() {
    source_move_allowlist_support::run_case("use-proof-moved-left");
}

/// Captured case:
/// use-proof-moved-right.
#[test]
fn source_move_allowlist_use_proof_moved_right() {
    source_move_allowlist_support::run_case("use-proof-moved-right");
}
