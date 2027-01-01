//! What:
//!  Round one captured cases over step 2 declarations and signatures.
//! Why:
//!  Every branch of the declaration and signature reading keeps a named test.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-code-readings.ts
//! ```

/// Import the reference case runner.
use super::split_library_source_rounds_runner::run_case;

/// Captured case:
/// every named change of step 2 is declared with the copy-file return type.
#[test]
fn all_step_two_changes_declared_reads_done() {
    run_case("round-one-all-changes-declared");
}

/// Captured case:
/// step 2 declarations may stand across separate source files.
#[test]
fn step_two_changes_across_two_files_read_done() {
    run_case("round-one-all-changes-across-two-files");
}

/// Captured case:
/// a renamed copy-file change is absent and named.
#[test]
fn renamed_copy_file_change_is_absent_and_named() {
    run_case("round-one-copy-file-renamed");
}

/// Captured case:
/// a copy-file declaration without io::Error is absent and named.
#[test]
fn copy_file_wrong_return_is_absent_and_named() {
    run_case("round-one-copy-file-wrong-return");
}

/// Captured case:
/// a worktree name only in a comment is absent and named.
#[test]
fn worktree_name_only_in_comment_is_absent_and_named() {
    run_case("round-one-worktree-name-only-in-comment");
}

/// Captured case:
/// four absent changes are listed in plan order.
#[test]
fn four_absent_changes_are_listed_in_plan_order() {
    run_case("round-one-four-missing");
}

/// Captured case:
/// declarations only in comments and string literals count for nothing.
#[test]
fn declarations_only_in_comments_and_strings_count_for_nothing() {
    run_case("round-one-declarations-only-in-comments-and-strings");
}

/// Captured case:
/// a crate with no Rust source files reads zero files and not done.
#[test]
fn no_source_files_reads_zero_files_and_not_done() {
    run_case("round-one-no-sources");
}
