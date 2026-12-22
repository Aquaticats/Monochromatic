//! What:
//!  Replays the captured `copySnapshotEntries` cases.
//! Why:
//!  Copying must keep modes,
//!  exact file bytes,
//!  relative and broken links,
//!  refusal counts and merge behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import './native-wrapper-snapshot.unit.test.ts';
//! ```

use git_policy_cli_container_tests::source_snapshot_wrapper::{
    SnapshotEntry,
    copy_snapshot_entries,
};
use serde_json::Value;
use std::path::PathBuf;

use crate::source_snapshot_support::{
    array,
    assert_outcome,
    boolean,
    field,
    mkdir_mode,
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
fn copy_snapshot_entries_match_captured_trees_and_refusals() {
    let fixture: Value = read_fixture("copies.json");

    // A tree with a relative link, an outside link and a broken link.
    {
        let case: &Value = copy_case(&fixture, "snapshot-tree-with-relative-outside-and-broken-links");
        let scratch = scratch_dir("source-snapshot-copy-links-");
        let root: PathBuf = scratch.path().to_path_buf();
        let source: PathBuf = root.join("input/source/folder");
        mkdir_mode(&source.join("uses"), 0o755);
        mkdir_mode(&source.join("target"), 0o755);
        write_mode(&source.join("plain.txt"), "plain\n", 0o600);
        write_mode(
            &source.join("target/file.rs"),
            "// a source file\n",
            0o644,
        );
        write_mode(&source.join("run.sh"), "#!/bin/sh\nexit 0\n", 0o755);
        std::os::unix::fs::symlink("../target", source.join("uses/target"))
            .expect("relative link is made");
        std::os::unix::fs::symlink("../../outside", source.join("outside-link"))
            .expect("outside link is made");
        std::os::unix::fs::symlink("missing-target", source.join("broken-link"))
            .expect("broken link is made");
        mkdir_mode(&root.join("input/outside"), 0o755);
        write_mode(
            &root.join("input/outside/secret.txt"),
            "secret\n",
            0o644,
        );
        let context: PathBuf = root.join("context");
        let result = copy_snapshot_entries(
            context.as_path(),
            &[SnapshotEntry {
                from: source,
                to: context.join("folder"),
            }],
        );
        assert_outcome(field(case, "outcome"), result, root.as_path());
        assert_eq!(tree_manifest(&context), *field(case, "contextTree"));
        assert_eq!(
            boolean(field(case, "linkResolvesInside")),
            context.join("folder/uses/target/file.rs").exists()
        );
        assert_eq!(
            boolean(field(case, "outsideTargetCopied")),
            context.join("folder/outside/secret.txt").exists()
        );
    }

    // One executable file keeps its mode and content.
    {
        let case: &Value = copy_case(&fixture, "single-executable-file");
        let scratch = scratch_dir("source-snapshot-copy-file-");
        let root: PathBuf = scratch.path().to_path_buf();
        let source: PathBuf = root.join("input/run.sh");
        write_mode(&source, "#!/bin/sh\nexit 0\n", 0o755);
        let context: PathBuf = root.join("context");
        let result = copy_snapshot_entries(
            context.as_path(),
            &[SnapshotEntry {
                from: source,
                to: context.join("bin/run.sh"),
            }],
        );
        assert_outcome(field(case, "outcome"), result, root.as_path());
        assert_eq!(tree_manifest(&context), *field(case, "contextTree"));
    }

    // Existing files are overwritten and existing directories are merged.
    {
        let case: &Value = copy_case(
            &fixture,
            "overwrites-existing-file-and-merges-existing-directory",
        );
        let scratch = scratch_dir("source-snapshot-copy-merge-");
        let root: PathBuf = scratch.path().to_path_buf();
        write_mode(&root.join("input/a"), "new\n", 0o644);
        write_mode(&root.join("input/d/new.txt"), "new-dir\n", 0o644);
        write_mode(&root.join("context/a"), "old\n", 0o644);
        write_mode(&root.join("context/d/old.txt"), "old-dir\n", 0o600);
        let context: PathBuf = root.join("context");
        let result = copy_snapshot_entries(
            context.as_path(),
            &[
                SnapshotEntry {
                    from: root.join("input/a"),
                    to: context.join("a"),
                },
                SnapshotEntry {
                    from: root.join("input/d"),
                    to: context.join("d"),
                },
            ],
        );
        assert_outcome(field(case, "outcome"), result, root.as_path());
        assert_eq!(tree_manifest(&context), *field(case, "contextTree"));
    }

    // Two missing sources are reported together with their count.
    {
        let case: &Value = copy_case(&fixture, "two-missing-sources-refusal");
        let scratch = scratch_dir("source-snapshot-copy-missing-");
        let root: PathBuf = scratch.path().to_path_buf();
        let context: PathBuf = root.join("context");
        let result = copy_snapshot_entries(
            context.as_path(),
            &[
                SnapshotEntry {
                    from: root.join("missingA"),
                    to: context.join("a"),
                },
                SnapshotEntry {
                    from: root.join("missingB"),
                    to: context.join("b"),
                },
            ],
        );
        assert_outcome(field(case, "outcome"), result, root.as_path());
        assert_eq!(tree_manifest(&context), *field(case, "contextTree"));
    }

    // A file copied onto an existing directory is refused.
    {
        let case: &Value = copy_case(&fixture, "file-onto-existing-directory-refusal");
        let scratch = scratch_dir("source-snapshot-copy-dir-");
        let root: PathBuf = scratch.path().to_path_buf();
        write_mode(&root.join("input/a"), "new\n", 0o644);
        mkdir_mode(&root.join("context/a"), 0o755);
        let context: PathBuf = root.join("context");
        let result = copy_snapshot_entries(
            context.as_path(),
            &[SnapshotEntry {
                from: root.join("input/a"),
                to: context.join("a"),
            }],
        );
        assert_outcome(field(case, "outcome"), result, root.as_path());
        assert_eq!(tree_manifest(&context), *field(case, "contextTree"));
    }
}
