//! Controls for setup file comparisons when the source and target folders are the same.

/// What:
///     `use super::*` imports every name of `setup.rs`,
///     including the private ones.
/// Why:
///     The test calls the private `same_file` helper on paths that do not exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as setup from './setup.ts';
/// ```
use super::*;

/// A path that is missing is not the same file as itself.
#[test]
fn same_file_is_false_for_missing_paths() {
    let present: PathBuf = std::env::current_exe().expect("current exe path");
    let missing: PathBuf = present.with_extension("missing-for-setup-test");
    assert!(same_file(present.as_path(), present.as_path()));
    assert!(!same_file(missing.as_path(), missing.as_path()));
}
