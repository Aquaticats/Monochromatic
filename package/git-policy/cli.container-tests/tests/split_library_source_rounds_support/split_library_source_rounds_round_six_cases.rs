//! What:
//!  Round six captured cases,
//!  including every named TypeScript test over lifted packages.
//! Why:
//!  Each named test keeps a Rust test of the same coverage,
//!  and extra cases pin the remaining branches and rejection paths.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-round-six-over-the-lifted-packages.unit.test.ts
//! ```

/// Import the reference case runner.
use super::split_library_source_rounds_runner::run_case;

/// TypeScript test:
/// reads not done when a lifted package's own module holds a pub use,
/// and names that file and its package.
#[test]
fn reads_not_done_when_a_lifted_packages_own_module_holds_a_pub_use_and_names_that_file_and_its_package() {
    run_case("round-six-lifted-module-re-export");
}

/// TypeScript test:
/// reads done with the line taken out,
/// and its count is the crate's files plus the package's.
#[test]
fn reads_done_with_the_line_taken_out_and_its_count_is_the_crates_files_plus_the_packages() {
    run_case("round-six-lifted-clean");
}

/// TypeScript test:
/// reads not done when a lifted library's lib.rs holds a pub use,
/// and names that file and its package.
#[test]
fn reads_not_done_when_a_lifted_librarys_lib_rs_holds_a_pub_use_and_names_that_file_and_its_package() {
    run_case("round-six-lifted-root");
}

/// TypeScript test:
/// reads not done when the crate's own lib.rs holds a pub use,
/// and names the file as lib.rs.
#[test]
fn reads_not_done_when_the_crates_own_lib_rs_holds_a_pub_use_and_names_the_file_as_lib_rs() {
    run_case("round-six-crate-root");
}

/// TypeScript test:
/// reads done with a pub use inside a folder's mod.rs,
/// which is the one index file it leaves alone.
#[test]
fn reads_done_with_a_pub_use_inside_a_folders_mod_rs_which_is_the_one_index_file_it_leaves_alone() {
    run_case("round-six-folder-index");
}

/// TypeScript test:
/// reads what it read before a package existed,
/// with the same count and the same sentence.
#[test]
fn reads_what_it_read_before_a_package_existed_with_the_same_count_and_the_same_sentence() {
    run_case("round-six-no-package");
}

/// TypeScript test:
/// reads a package folder whose manifest declares no package as not there,
/// and counts the crate alone.
#[test]
fn reads_a_package_folder_whose_manifest_declares_no_package_as_not_there_and_counts_the_crate_alone() {
    run_case("round-six-no-declared-package");
}

/// Captured case:
/// a package folder with sources and no manifest is named as not there.
#[test]
fn package_folder_without_manifest_is_read_as_not_there() {
    run_case("round-six-package-folder-no-manifest");
}

/// Captured case:
/// a crate finding with no lifted package prints the crate-alone sentence.
#[test]
fn crate_finding_with_no_lifted_package_prints_the_crate_alone_sentence() {
    run_case("round-six-crate-finding-no-package");
}

/// Captured case:
/// invalid decision JSON is read as no lifted package rather than a refusal.
#[test]
fn invalid_decision_json_is_read_as_no_lifted_package() {
    run_case("round-six-decision-invalid-json");
}

/// Captured case:
/// a direct uses folder file is filtered out while a nested uses file counts,
/// and a linked folder is not walked.
#[test]
fn direct_uses_is_filtered_nested_uses_counts_and_link_is_not_walked() {
    run_case("round-six-uses-filtered-and-symlink-not-walked");
}

/// Captured case:
/// multiple packages and files keep deterministic order and ellipsis.
#[test]
fn multiple_packages_and_files_keep_deterministic_order_and_ellipsis() {
    run_case("round-six-two-packages-many-files");
}

/// Captured case:
/// inline module bodies,
/// literals and comments do not count while a block-comment body above a
/// file module counts.
#[test]
fn inline_bodies_literals_and_comments_are_ignored_where_the_rule_says() {
    run_case("round-six-inline-body-and-literal-ignored");
}

/// Captured rejection:
/// an unreadable package source stops the reading with its path and code.
#[test]
fn unreadable_package_source_is_refused_with_path_and_code() {
    run_case("round-six-unreadable-package-source");
}

/// Captured rejection:
/// an unreadable crate source stops the reading with its path and code.
#[test]
fn unreadable_crate_source_is_refused_with_path_and_code() {
    run_case("round-six-unreadable-crate-source");
}
