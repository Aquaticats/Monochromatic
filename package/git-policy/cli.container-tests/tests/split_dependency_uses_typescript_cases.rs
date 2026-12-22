//! What:
//!  Named TypeScript unit-test cases whose behavior the split dependency uses
//!  modules own.
//! Why:
//!  Each Rust test mirrors one `it` case from the manifest uses suite or the
//!  version-bump and repair library suites and replays its captured oracle.
//!  See `fixtures/split-dependency-uses/README.md`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // it('round 5 does not read done when ...', async () => { ... });
//! ```

mod split_dependency_uses_support;

use split_dependency_uses_support::run_case;

/// TypeScript case:
/// round 5 does not read done when a lifted library's manifest lists the
/// program under its own name in `[dependencies]`.
#[test]
fn split_dependency_uses_manifest_own_name_lists_program() {
    run_case("manifest-use-own-name");
}

/// TypeScript case:
/// round 5 does not read done when a lifted library's manifest lists the
/// program under another key with its `package`.
#[test]
fn split_dependency_uses_manifest_renamed_key_lists_program() {
    run_case("manifest-use-renamed");
}

/// TypeScript case:
/// round 5 does not read done when a lifted library's manifest lists the
/// program under a key written `workspace = true`,
/// whose shared entry holds
/// its `package`.
#[test]
fn split_dependency_uses_manifest_workspace_entry_lists_program() {
    run_case("manifest-use-workspace");
}

/// TypeScript case:
/// round 5 does not read done when a lifted library's manifest lists the
/// program in `[dev-dependencies]` only.
#[test]
fn split_dependency_uses_manifest_dev_dependency_lists_program() {
    run_case("manifest-use-dev-only");
}

/// TypeScript case:
/// round 5 does not read done when a lifted library's manifest lists a
/// library the order puts below its own.
#[test]
fn split_dependency_uses_manifest_below_library_is_forbidden() {
    run_case("manifest-use-below");
}

/// TypeScript case:
/// round 5 reads done when a lifted library's manifest lists a library the
/// order puts above its own.
#[test]
fn split_dependency_uses_manifest_above_library_is_allowed() {
    run_case("manifest-use-above");
}

/// TypeScript case:
/// round 5 reads done when a lifted library's manifest lists a crate whose
/// name only begins with the program's.
#[test]
fn split_dependency_uses_manifest_fuzz_prefix_is_other() {
    run_case("manifest-use-fuzz-package");
}

/// TypeScript case:
/// round 5 reads a package folder with sources and no manifest as not there,
/// as it did before.
#[test]
fn split_dependency_uses_manifest_absent_package_has_no_uses() {
    run_case("manifest-use-absent-package");
}

/// TypeScript case:
/// round 5 does not read done when a lifted library's file writes
/// `extern crate monochromatic_git_policy_cli as program;` and the manifest
/// lists the program.
#[test]
fn split_dependency_uses_manifest_extern_alias_lists_program() {
    run_case("manifest-use-extern-alias");
}

/// TypeScript case:
/// round 5 does not read done when a lifted library's file writes
/// `use monochromatic_git_policy_cli as program;` and reaches `program::a::B`.
#[test]
fn split_dependency_uses_manifest_use_alias_lists_program() {
    run_case("manifest-use-use-alias");
}

/// TypeScript case:
/// round 5 does not read done when a lifted library's file names the program
/// only by a bare `use monochromatic_git_policy_cli;`.
#[test]
fn split_dependency_uses_manifest_bare_use_lists_program() {
    run_case("manifest-use-bare-use");
}

/// TypeScript case:
/// round 5 does not read done when a lifted library's manifest renames the
/// program as `program` and the file writes `program::a::B`.
#[test]
fn split_dependency_uses_manifest_renamed_file_lists_program() {
    run_case("manifest-use-renamed-file");
}

/// TypeScript case:
/// round 5 does not read done when a lifted library's manifest spreads the
/// entry that renames the program over several lines.
#[test]
fn split_dependency_uses_manifest_spanning_entry_is_unplaced() {
    run_case("manifest-use-spans-lines");
}

/// TypeScript case:
/// round 5 does not read done when the shared entry a `workspace = true` key
/// points at is spread over several lines.
#[test]
fn split_dependency_uses_manifest_shared_spanning_entry_is_unplaced() {
    run_case("manifest-use-shared-spans-lines");
}

/// TypeScript case:
/// round 5 reads done when an entry of another crate closes its inline table
/// on its line or lists its features over several lines in a table of its own.
#[test]
fn split_dependency_uses_manifest_other_entry_closes_on_line() {
    run_case("manifest-use-other-closes-on-line");
}

/// TypeScript case:
/// reports the library file that names a program module,
/// under the level.
#[test]
fn split_dependency_uses_version_bump_lifted_crates_under_level() {
    run_case("lifted-crates-typescript-version-bump-under-level");
}

/// TypeScript case:
/// reports the same library file one level up,
/// by the row keyed with the
/// level.
#[test]
fn split_dependency_uses_version_bump_lifted_crates_one_level_up() {
    run_case("lifted-crates-typescript-version-bump-one-level-up");
}

/// TypeScript case:
/// reports no path of a library file that names no program module,
/// in either shape.
#[test]
fn split_dependency_uses_version_bump_lifted_crates_no_program() {
    run_case("lifted-crates-typescript-version-bump-no-program-under-level");
    run_case("lifted-crates-typescript-version-bump-no-program-one-level-up");
}

/// TypeScript case:
/// reads no library file in a tree that holds none,
/// which the first case
/// refuses.
#[test]
fn split_dependency_uses_version_bump_lifted_crates_no_library_file() {
    run_case("lifted-crates-typescript-version-bump-no-library-file");
}

/// TypeScript case:
/// reports a lifted library file that names a program module by the program
/// crate's name.
#[test]
fn split_dependency_uses_version_bump_lifted_crates_lifted_file() {
    run_case("lifted-crates-typescript-version-bump-lifted-file");
}

/// TypeScript case:
/// reports the library test file that names a program module,
/// under the level.
#[test]
fn split_dependency_uses_repair_lifted_crates_under_level() {
    run_case("lifted-crates-typescript-repair-under-level");
}

/// TypeScript case:
/// reports the same library test file one level up,
/// by the row keyed with the
/// level.
#[test]
fn split_dependency_uses_repair_lifted_crates_one_level_up() {
    run_case("lifted-crates-typescript-repair-one-level-up");
}

/// TypeScript case:
/// reports no path of a library test file that names no program module,
/// in either shape.
#[test]
fn split_dependency_uses_repair_lifted_crates_no_program() {
    run_case("lifted-crates-typescript-repair-no-program-under-level");
    run_case("lifted-crates-typescript-repair-no-program-one-level-up");
}

/// TypeScript case:
/// reads no library test file in a tree that holds none,
/// which the first case
/// refuses.
#[test]
fn split_dependency_uses_repair_lifted_crates_no_library_file() {
    run_case("lifted-crates-typescript-repair-no-library-file");
}

/// TypeScript case:
/// reads the library's test file in its own package,
/// and reports the program
/// crate's name it writes.
#[test]
fn split_dependency_uses_repair_lifted_crates_lifted_file() {
    run_case("lifted-crates-typescript-repair-lifted-file");
}
