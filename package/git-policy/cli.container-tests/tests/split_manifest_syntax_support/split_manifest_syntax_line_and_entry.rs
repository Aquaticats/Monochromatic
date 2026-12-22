//! What:
//!  Direct vectors for entry lines,
//!  walked entries,
//!  package answers and dependency matching.
//! Why:
//!  The line and package behavior of the TypeScript dependency reader is pinned byte for byte.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // crateOfDependencyLine, dependencyOn, entriesWalked, packageOf
//! ```

use crate::support;

/// Captured `crateOfDependencyLine` vectors.
#[test]
fn crate_of_dependency_line_vectors_match_capture() {
    support::check_all_crate_of_lines();
}

/// Captured `dependencyOn` vectors.
#[test]
fn dependency_on_vectors_match_capture() {
    support::check_all_dependency_ons();
}

/// Captured `entriesWalked` vectors.
#[test]
fn walked_entries_vectors_match_capture() {
    support::check_all_entries_walked();
}

/// Captured `packageOf` vectors.
#[test]
fn package_of_vectors_match_capture() {
    support::check_all_package_ofs();
}

/// Captured incomplete and rejected manifest inputs.
#[test]
fn incomplete_and_rejected_manifest_lines_match_capture() {
    for name in [
        "dependency_lines_empty",
        "dependency_lines_without_trailing_newline",
        "dependency_lines_crlf",
        "dependency_lines_malformed_entry_lines",
        "dependency_lines_incomplete_inline_tables",
        "dependency_lines_target_escaped_quote",
        "dependency_lines_quoted_empty_key",
        "dependency_lines_name_invalid_bare_unicode",
        "dependency_lines_no_header_dotted_table",
        "dependency_lines_inline_top_level_table",
        "dependency_lines_patch_and_replace",
        "dependency_lines_trailing_comment_in_inline_table",
    ] {
        support::check_dependency_lines(name);
    }
}
