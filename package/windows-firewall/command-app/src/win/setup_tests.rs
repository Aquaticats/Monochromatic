//! Controls for setup file comparisons when the source and target folders are the same.

/// Everything in the file under test.
use super::*;

/// A path that is missing is not the same file as itself.
#[test]
fn same_file_is_false_for_missing_paths() {
    let present: PathBuf = std::env::current_exe().expect("current exe path");
    let missing: PathBuf = present.with_extension("missing-for-setup-test");
    assert!(same_file(present.as_path(), present.as_path()));
    assert!(!same_file(missing.as_path(), missing.as_path()));
}
