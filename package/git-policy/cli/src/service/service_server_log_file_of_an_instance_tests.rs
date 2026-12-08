//! Controls of the file a service's output goes to:
//! its name,
//! beside the files of its instance.

use super::*;

/// What:
///  A folder of this control's own under the test fixtures.
/// Why:
///  Nothing here reads the home folder or a runtime folder of the machine that runs the suite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = join(fixtureRoot(), `service-log-${name}`);
/// ```
fn folder(name: &str) -> std::path::PathBuf {
    let root: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_support_shared_by_both_test_targets::fixture_root()
            .join(format!("service-log-{name}"));
    std::fs::create_dir_all(&root).expect("fixture folder");
    return root;
}

/// What:
///  The file is named after the instance,
///  in the folder the caller gives.
/// Why:
///  Two worktrees' services write two files,
///  and the one a start that did not greet names is the one of the worktree the commit was for.
#[test]
fn the_file_is_named_after_the_instance() {
    let root: std::path::PathBuf = folder("path");
    assert_eq!(path(root.as_path(), "3f9a"), root.join("3f9a.log"));
    assert_ne!(
        path(root.as_path(), "3f9a"),
        path(root.as_path(), "4b0c"),
        "each instance has its own file"
    );
    assert!(
        path(root.as_path(), "3f9a").ends_with(format!("3f9a{LOG_ENDING}")),
        "the ending is the one the name says"
    );
}
