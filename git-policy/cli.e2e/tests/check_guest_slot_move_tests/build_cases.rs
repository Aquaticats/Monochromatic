//! What:
//!  Replays the captured slot-state build cases and checks the snapshot copy bytes.
//! Why:
//!  The crate build script and detached build behavior must match the TypeScript reference,
//!  and the copied sample sources must stay unchanged.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(await buildDetached({ chosen })).toEqual(expected);
//! ```

use crate::check_guest_slot_move_support::case::{
    SAMPLE_MANIFEST_FIXTURE,
    SAMPLE_RUST_FIXTURE,
    fresh_case,
    prepare_case,
};
use crate::check_guest_slot_move_support::fixture_io::{
    field,
    fixture_build,
    fixture_driver,
    repo_root,
};
use crate::check_guest_slot_move_support::run_cases::{
    find_case,
    run_build_case,
};
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
use git_policy_cli_e2e::check_guest_slot_move_error::CheckGuestSlotMoveError;
use git_policy_cli_e2e::check_guest_slot_move_snapshot::prepare_wrapper_snapshot;
use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

/// Every captured build case matches the Rust library's normalized record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(actual, name).toEqual(testCase.expected);
/// ```
#[test]
fn build_fixture_cases_match_captured_records() {
    let document: Value = fixture_build();
    let repo: PathBuf = repo_root();
    let cases = document["cases"]
        .as_array()
        .expect("build cases are a list");
    for test_case in cases {
        let name: &str = field(test_case, "name");
        let input: &Value = &test_case["input"];
        let expected: &Value = &test_case["expected"];
        let scratch = fresh_case("slot-state-build-");
        let actual: Value = run_build_case(input, scratch.path(), repo.as_path());
        assert_eq!(actual, *expected, "build case {name}");
    }
}

/// The snapshot copy keeps sample source bytes and modes and a relative symlink target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(readFileSync(copiedManifest, 'utf8')).toBe(SAMPLE_MANIFEST_FIXTURE);
/// ```
#[test]
fn snapshot_copy_keeps_sample_source_bytes_modes_and_relative_links() {
    let driver_document: Value = fixture_driver();
    let case_entry: &Value = find_case(&driver_document, "all-keep-guest-ovh-success");
    let input: &Value = &case_entry["input"];
    let repo: PathBuf = repo_root();
    let scratch = fresh_case("slot-state-snapshot-");
    let case_dir = scratch.path();
    prepare_case(input, case_dir, repo.as_path());
    let package_root: PathBuf = case_dir.join("package-root");
    let log_dir: String = case_dir.join("logs").to_string_lossy().into_owned();
    let context: String = prepare_wrapper_snapshot(package_root.as_path(), log_dir.as_str())
        .expect("snapshot is prepared");
    let context_path = PathBuf::from(context.as_str());
    let metadata = fs::metadata(context_path.as_path()).expect("context exists");
    assert_eq!(metadata.permissions().mode() & 0o777, FOLDER_MODE);
    let manifest: PathBuf = context_path.join("package/git-policy/cli/Cargo.toml");
    let source: PathBuf = context_path.join("package/git-policy/cli/src/lib.rs");
    let link: PathBuf = context_path.join("package/git-policy/cli/src/relative-link.rs");
    assert_eq!(
        fs::read_to_string(manifest.as_path()).expect("manifest copied"),
        SAMPLE_MANIFEST_FIXTURE
    );
    assert_eq!(
        fs::read_to_string(source.as_path()).expect("source copied"),
        SAMPLE_RUST_FIXTURE
    );
    assert_eq!(
        fs::read_link(link.as_path()).expect("link copied"),
        PathBuf::from("lib.rs")
    );
    let source_mode = fs::metadata(source.as_path()).expect("source metadata");
    assert_eq!(source_mode.permissions().mode() & 0o777, 0o644);
}

/// The snapshot copy refuses a missing wrapper entry with its own error class and count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeVerificationError(`Copying 1 snapshot entries into ${context} failed.`);
/// ```
#[test]
fn snapshot_copy_refuses_a_missing_wrapper_entry() {
    let driver_document: Value = fixture_driver();
    let case_entry: &Value = find_case(&driver_document, "all-keep-guest-ovh-success");
    let input: &Value = &case_entry["input"];
    let repo: PathBuf = repo_root();
    let scratch = fresh_case("slot-state-snapshot-failure-");
    let case_dir = scratch.path();
    prepare_case(input, case_dir, repo.as_path());
    let package_root: PathBuf = case_dir.join("package-root");
    let manifest: PathBuf = package_root.join("git-policy/cli/Cargo.toml");
    fs::remove_file(manifest.as_path()).expect("sample manifest is removed");
    let log_dir: String = case_dir.join("logs").to_string_lossy().into_owned();
    let context: String = join_posix(&[log_dir.clone(), String::from("snapshot")]);
    let result = prepare_wrapper_snapshot(package_root.as_path(), log_dir.as_str());
    let error: CheckGuestSlotMoveError = match result {
        Ok(_) => panic!("missing snapshot entry must refuse"),
        Err(error) => error,
    };
    assert_eq!(error.name(), "NativeVerificationError");
    assert_eq!(
        error.message(),
        format!("Copying 1 snapshot entries into {context} failed.")
    );
}
