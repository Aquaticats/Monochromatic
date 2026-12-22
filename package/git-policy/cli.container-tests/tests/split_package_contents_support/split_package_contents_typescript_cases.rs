//! What:
//!  TypeScript unit-test cases whose behavior crosses the split package contents boundary.
//! Why:
//!  Each named TypeScript control maps to the captured corpus cases that cover its branches.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Executed by the five live TypeScript unit suites named in the corpus README.
//! ```

use crate::support::run_case;

/// TypeScript case:
/// every one of the thirteen rounds reads done on the fixture with no fault planted
/// (`the-crate-split-rounds-left-read-from-the-tree.unit.test.ts`).
#[test]
fn split_package_contents_typescript_unplanted_fixture_reads_done() {
    run_case("program-packages-good");
    run_case("facts-holds-all");
    run_case("facts-pinned-path-ok");
}

/// TypeScript case:
/// round 5 does not read done when a file the placing gives a lifted library names the program
/// (`the-crate-split-rounds-left-read-from-the-tree.unit.test.ts`).
#[test]
fn split_package_contents_typescript_round_five_lifted_file_names_program() {
    run_case("facts-program-paths-found");
}

/// TypeScript case:
/// round 5 does not read done when a file the placing gives a lifted library names a library
/// the order puts below its own
/// (`the-crate-split-rounds-left-read-from-the-tree.unit.test.ts`).
#[test]
fn split_package_contents_typescript_round_five_lifted_file_names_later_library() {
    run_case("facts-names-sibling-in-code-unpinned");
}

/// TypeScript case:
/// round 10 does not read done when the test-folders library holds a file that declares no package
/// (`the-crate-split-rounds-left-read-from-the-tree.unit.test.ts`).
#[test]
fn split_package_contents_typescript_round_ten_manifest_declares_no_package() {
    run_case("facts-manifest-stays-false");
}

/// TypeScript case:
/// round 10 does not read done when the test-folders library holds no README.md beside its
/// manifest
/// (`the-crate-split-rounds-left-read-from-the-tree.unit.test.ts`).
#[test]
fn split_package_contents_typescript_round_ten_missing_readme() {
    run_case("facts-no-readme");
    run_case("why-readme-missing-only");
}

/// TypeScript case:
/// round 11 does not read done when a library's manifest holds no path dependency pinned to one
/// version for a crate its files name
/// (`the-crate-split-rounds-left-read-from-the-tree.unit.test.ts`).
#[test]
fn split_package_contents_typescript_round_eleven_unpinned_library_dependency() {
    run_case("facts-names-sibling-in-code-unpinned");
    run_case("facts-unpinned-missing-path");
    run_case("facts-unpinned-missing-pin");
    run_case("facts-unpinned-version-without-equals");
    run_case("why-unpinned-many");
}

/// TypeScript case:
/// round 11 does not read done when a library's manifest depends on the program
/// (`the-crate-split-rounds-left-read-from-the-tree.unit.test.ts`).
#[test]
fn split_package_contents_typescript_round_eleven_manifest_depends_on_program() {
    run_case("facts-program-dependency-direct");
    run_case("facts-program-dependency-folded-renamed");
    run_case("why-program-dependency-many");
}

/// TypeScript case:
/// round 11 does not read done when a file of a lifted package writes the program crate's name
/// (`the-crate-split-rounds-left-read-from-the-tree.unit.test.ts`).
#[test]
fn split_package_contents_typescript_round_eleven_package_file_writes_program_crate() {
    run_case("facts-program-paths-found");
    run_case("facts-program-paths-multiple-order");
    run_case("why-program-paths-four");
}

/// TypeScript case:
/// every library the plan lifts reads lifted in a tree where its files have left the program
/// crate
/// (`the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`).
#[test]
fn split_package_contents_typescript_libraries_read_lifted_with_package_facts() {
    run_case("facts-holds-all");
    run_case("source-count-rust-sources");
}

/// TypeScript case:
/// a library whose files have left with no manifest does not read lifted
/// (`the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`).
#[test]
fn split_package_contents_typescript_library_without_manifest_reads_not_lifted() {
    run_case("facts-manifest-stays-false");
}

/// TypeScript case:
/// a package that holds no source of its own does not read lifted
/// (`the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`).
#[test]
fn split_package_contents_typescript_package_without_source_reads_not_lifted() {
    run_case("source-count-missing-folder");
    run_case("source-count-folder-without-rust");
}

/// TypeScript case:
/// a library the plan's data gives no file does not read lifted,
/// and the line names the plan's data
/// (`the-crate-split-rounds-left-whether-a-library-the-plan-gives-no-file-has-left.unit.test.ts`).
#[test]
fn split_package_contents_typescript_library_with_no_plan_row_keeps_package_facts() {
    run_case("facts-holds-all");
    run_case("source-count-rust-sources");
}

/// TypeScript case:
/// every placed file standing at the path its row names reads lifted,
/// and both lines read done
/// (`the-crate-split-rounds-left-whether-a-lifted-file-stands-at-the-path-its-placement-names.unit.test.ts`).
#[test]
fn split_package_contents_typescript_placed_file_standing_reads_lifted() {
    run_case("facts-holds-all");
    run_case("facts-pinned-path-ok");
    run_case("source-count-rust-sources");
}

/// TypeScript case:
/// round 13 reads done when a lifted library's file names a crate only in a comment,
/// and no line is named as one the library took
/// (`the-crate-split-rounds-left-round-thirteen-reads-the-programs-manifest.unit.test.ts`).
#[test]
fn split_package_contents_typescript_round_thirteen_library_comment_names_no_crate() {
    run_case("facts-names-sibling-in-comment-ignored");
}

/// TypeScript case:
/// round 13 does not read done when a lifted library's file names sysinfo,
/// no program file names it,
/// and the manifest holds sysinfo,
/// and the line names the crate the library took
/// (`the-crate-split-rounds-left-round-thirteen-reads-the-programs-manifest.unit.test.ts`).
#[test]
fn split_package_contents_typescript_round_thirteen_library_code_names_dependency() {
    run_case("facts-names-sibling-in-code-unpinned");
    run_case("facts-names-sibling-in-literal-ignored");
}

/// TypeScript case:
/// round 13 reads done when a lifted library's file's code names path_bytes only and the
/// manifest holds the bytes line,
/// and no line is named as one the library took
/// (`the-crate-split-rounds-left-round-thirteen-reads-the-programs-manifest.unit.test.ts`).
#[test]
fn split_package_contents_typescript_round_thirteen_library_code_boundary() {
    run_case("facts-own-crate-path-ignored");
    run_case("facts-program-paths-substring-boundary");
}
