//! What:
//!  Round twelve captured cases over the unbounded wait ledger.
//! Why:
//!  Empty ledgers,
//!  entries,
//!  missing folders,
//!  missing guards,
//!  lifted package ledgers and rejection paths each keep a named test.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-round-twelve.ts
//! ```

/// Import the reference case runner.
use super::split_library_source_rounds_runner::run_case;

/// Captured case:
/// an empty program ledger with its guard reads done.
#[test]
fn empty_ledger_with_guard_reads_done() {
    run_case("round-twelve-empty-ledger-with-guard");
}

/// Captured case:
/// entries in two ledger files are counted and named in walk order.
#[test]
fn two_ledgers_with_entries_are_counted_and_named() {
    run_case("round-twelve-two-ledgers-with-entries");
}

/// Captured case:
/// a missing ledger folder reports a tool failure and reads not done.
#[test]
fn missing_ledger_folder_reports_tool_failure() {
    run_case("round-twelve-no-ledger-folder");
}

/// Captured case:
/// an empty ledger without its guard reads not done.
#[test]
fn empty_ledger_without_guard_reads_not_done() {
    run_case("round-twelve-empty-ledger-no-guard");
}

/// Captured case:
/// a ledger file in a lifted package is counted and named with its library.
#[test]
fn package_ledger_file_is_counted_and_named_with_its_library() {
    run_case("round-twelve-package-ledger");
}

/// Captured case:
/// an empty ledger file in a lifted package leaves the round done.
#[test]
fn package_empty_ledger_leaves_round_done() {
    run_case("round-twelve-package-empty-ledger");
}

/// Captured case:
/// a deeper subfolder of the ledger folder is not read as the ledger folder.
#[test]
fn nested_ledger_subfolder_is_ignored() {
    run_case("round-twelve-nested-ledger-subfolder-ignored");
}

/// Captured case:
/// a missing program ledger folder is reported before package ledgers.
#[test]
fn missing_program_ledger_folder_is_reported_before_package_ledgers() {
    run_case("round-twelve-no-ledger-folder-with-package-ledger");
}

/// Captured rejection:
/// an unreadable program ledger file stops the reading.
#[test]
fn unreadable_program_ledger_file_is_refused() {
    run_case("round-twelve-unreadable-ledger-file");
}

/// Captured rejection:
/// an unreadable package ledger file stops the reading.
#[test]
fn unreadable_package_ledger_file_is_refused() {
    run_case("round-twelve-unreadable-package-ledger");
}

/// Captured rejection:
/// an unreadable package source stops the package ledger reading.
#[test]
fn unreadable_package_source_is_refused_by_package_ledger_reading() {
    run_case("round-twelve-unreadable-package-source");
}
