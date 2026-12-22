//! Sidecar tests for lexical absolute path resolution.
//! These hold the Node path.resolve behavior the TypeScript checks rely on.

use super::*;
use std::path::Path;

/// Absolute inputs stay absolute and lose `.` and `..` components.
#[test]
fn an_absolute_path_is_normalized_lexically() {
    let resolved: PathBuf =
        resolve_path(Path::new("/w/bin/../dist/./a.tar.gz")).expect("absolute path resolves");
    assert_eq!(resolved, PathBuf::from("/w/dist/a.tar.gz"));
}

/// The root path stays the root after normalization.
#[test]
fn the_root_path_stays_the_root() {
    let resolved: PathBuf = resolve_path(Path::new("/")).expect("root path resolves");
    assert_eq!(resolved, PathBuf::from("/"));
}

/// A relative input is joined to the process's current directory.
#[test]
fn a_relative_path_is_made_absolute_against_the_current_directory() {
    let current: PathBuf = std::env::current_dir().expect("current directory is readable");
    let resolved: PathBuf =
        resolve_path(Path::new("child/../file")).expect("relative path resolves");
    assert_eq!(resolved, current.join("file"));
}
