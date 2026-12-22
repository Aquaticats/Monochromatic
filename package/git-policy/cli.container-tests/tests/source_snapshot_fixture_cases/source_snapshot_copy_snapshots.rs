//! What:
//!  Replays the captured wrapper,
//!  end-to-end and gate source snapshot copies.
//! Why:
//!  The snapshot must keep every manifest byte,
//!  resolve repository root files from the working directory,
//!  pick the captured settings name and report missing entries.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import './native-wrapper-snapshot.unit.test.ts';
//! ```

use git_policy_cli_container_tests::source_snapshot_test_tree::copy_source_snapshot;
use git_policy_cli_container_tests::source_snapshot_wrapper::{
    SnapshotEntry,
    copy_end_to_end_snapshot,
    copy_wrapper_snapshot,
};
use serde_json::Value;
use std::path::PathBuf;

use crate::source_snapshot_support::{
    array,
    assert_outcome,
    copied_paths,
    field,
    materialize_package_tree,
    materialize_source_root_files,
    read_fixture,
    scratch_dir,
    string,
    tree_manifest,
    write_mode,
};

fn copy_case<'a>(
    fixture: &'a Value,
    name: &str,
) -> &'a Value {
    for case in array(field(fixture, "cases")) {
        if string(field(case, "name")) == name {
            return case;
        }
    }
    panic!("fixture case {name} exists");
}

#[test]
fn wrapper_and_end_to_end_snapshots_match_captured_cases() {
    let fixture: Value = read_fixture("copies.json");

    // The wrapper tree plus one harness entry.
    {
        let case: &Value = copy_case(&fixture, "wrapper-snapshot-with-additional-entry");
        let scratch = scratch_dir("source-snapshot-wrapper-");
        let root: PathBuf = scratch.path().to_path_buf();
        materialize_package_tree(root.as_path());
        write_mode(&root.join("input/extra-marker.txt"), "extra marker\n", 0o644);
        let context: PathBuf = root.join("context");
        let entry = SnapshotEntry {
            from: root.join("input/extra-marker.txt"),
            to: context.join("extra-marker.txt"),
        };
        let result = copy_wrapper_snapshot(
            root.join("package").as_path(),
            context.as_path(),
            &[entry],
        );
        assert_outcome(field(case, "outcome"), result, root.as_path());
        assert_eq!(tree_manifest(&context), *field(case, "contextTree"));
    }

    // A missing harness entry still copies the wrapper entries.
    {
        let case: &Value = copy_case(
            &fixture,
            "wrapper-snapshot-missing-additional-entry-refusal",
        );
        let scratch = scratch_dir("source-snapshot-wrapper-extra-");
        let root: PathBuf = scratch.path().to_path_buf();
        materialize_package_tree(root.as_path());
        let context: PathBuf = root.join("context");
        let entry = SnapshotEntry {
            from: root.join("missing-extra.txt"),
            to: context.join("missing-extra.txt"),
        };
        let result = copy_wrapper_snapshot(
            root.join("package").as_path(),
            context.as_path(),
            &[entry],
        );
        assert_outcome(field(case, "outcome"), result, root.as_path());
        assert_eq!(copied_paths(&context), *field(case, "copiedPaths"));
    }

    // A missing wrapper entry is counted and the other entries still land.
    {
        let case: &Value = copy_case(
            &fixture,
            "wrapper-snapshot-missing-wrapper-entry-refusal",
        );
        let scratch = scratch_dir("source-snapshot-wrapper-entry-");
        let root: PathBuf = scratch.path().to_path_buf();
        materialize_package_tree(root.as_path());
        std::fs::remove_file(root.join("package/git-policy/cli/Cargo.lock"))
            .expect("fixture lock is removed");
        let context: PathBuf = root.join("context");
        let result = copy_wrapper_snapshot(
            root.join("package").as_path(),
            context.as_path(),
            &[],
        );
        assert_outcome(field(case, "outcome"), result, root.as_path());
        assert_eq!(copied_paths(&context), *field(case, "copiedPaths"));
    }

    // The end-to-end snapshot is exactly the wrapper tree.
    {
        let case: &Value = copy_case(&fixture, "end-to-end-snapshot-copies-wrapper-tree");
        let scratch = scratch_dir("source-snapshot-e2e-");
        let root: PathBuf = scratch.path().to_path_buf();
        materialize_package_tree(root.as_path());
        let context: PathBuf = root.join("context");
        let result = copy_end_to_end_snapshot(
            root.join("package").as_path(),
            context.as_path(),
        );
        assert_outcome(field(case, "outcome"), result, root.as_path());
        assert_eq!(tree_manifest(&context), *field(case, "contextTree"));
    }
}

#[test]
fn source_snapshot_matches_captured_settings_and_root_file_cases() {
    let fixture: Value = read_fixture("copies.json");

    // Current settings win and both root files are copied.
    {
        let case: &Value = copy_case(
            &fixture,
            "source-snapshot-current-settings-and-planning-data",
        );
        let scratch = scratch_dir("source-snapshot-source-current-");
        let root: PathBuf = scratch.path().to_path_buf();
        materialize_package_tree(root.as_path());
        materialize_source_root_files(root.as_path(), "current");
        let context: PathBuf = root.join("context");
        let result = copy_source_snapshot(
            root.join("package").as_path(),
            root.as_path(),
            root.join("package/git-policy/cli").as_path(),
            context.as_path(),
        );
        assert_outcome(field(case, "outcome"), result, root.as_path());
        assert_eq!(tree_manifest(&context), *field(case, "contextTree"));
    }

    // The earlier settings name is used when only it exists.
    {
        let case: &Value = copy_case(&fixture, "source-snapshot-earlier-settings");
        let scratch = scratch_dir("source-snapshot-source-earlier-");
        let root: PathBuf = scratch.path().to_path_buf();
        materialize_package_tree(root.as_path());
        materialize_source_root_files(root.as_path(), "earlier");
        let context: PathBuf = root.join("context");
        let result = copy_source_snapshot(
            root.join("package").as_path(),
            root.as_path(),
            root.join("package/git-policy/cli").as_path(),
            context.as_path(),
        );
        assert_outcome(field(case, "outcome"), result, root.as_path());
        assert_eq!(tree_manifest(&context), *field(case, "contextTree"));
    }

    // Missing settings files fall back to the current name for the copy refusal.
    {
        let case: &Value = copy_case(&fixture, "source-snapshot-missing-settings-refusal");
        let scratch = scratch_dir("source-snapshot-source-missing-");
        let root: PathBuf = scratch.path().to_path_buf();
        materialize_package_tree(root.as_path());
        materialize_source_root_files(root.as_path(), "missing");
        let context: PathBuf = root.join("context");
        let result = copy_source_snapshot(
            root.join("package").as_path(),
            root.as_path(),
            root.join("package/git-policy/cli").as_path(),
            context.as_path(),
        );
        assert_outcome(field(case, "outcome"), result, root.as_path());
        assert_eq!(copied_paths(&context), *field(case, "copiedPaths"));
    }
}
