//! Sidecar tests for path text, lexical resolution and manifest presence.

use super::*;
use std::path::Path;
use std::path::PathBuf;

#[test]
fn basename_text_matches_the_captured_directory_spellings() {
    for (directory, expected) in [
        ("/repo/package/git-policy/cli.fuzz", "cli.fuzz"),
        ("/repo/package/git-policy/cli.fuzz/", "cli.fuzz"),
        ("cli.fuzz/", "cli.fuzz"),
        ("cli.fuzz//", "cli.fuzz"),
        ("/repo/package/", "package"),
        ("/repo/package", "package"),
        ("/", ""),
        ("", ""),
    ] {
        assert_eq!(basename_text(directory), expected, "{directory:?}");
    }
}

#[test]
fn resolve_path_removes_dot_and_dot_dot_segments_without_touching_the_filesystem() {
    assert_eq!(
        resolve_path(Path::new("/repo/package/a/../b/./")).expect("absolute path resolves"),
        PathBuf::from("/repo/package/b")
    );
    assert_eq!(
        resolve_path(Path::new("/")).expect("root resolves"),
        PathBuf::from("/")
    );
    assert_eq!(
        resolve_path(Path::new("/../../repo/package")).expect("parent above root stays at root"),
        PathBuf::from("/repo/package")
    );
}

#[test]
fn a_symlinked_manifest_counts_and_a_directory_manifest_does_not() {
    let target: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&target).expect("target folder exists");
    let scratch = tempfile::tempdir_in(&target).expect("scratch folder is created");
    let root: &Path = scratch.path();
    let file_crate: PathBuf = root.join("file-crate");
    std::fs::create_dir_all(&file_crate).expect("file crate folder exists");
    std::fs::write(file_crate.join("Cargo.toml"), "[package]\n").expect("manifest written");
    assert!(
        holds_manifest_at(file_crate.as_path()).expect("manifest lookup reads"),
        "regular manifest file counts"
    );
    let directory_crate: PathBuf = root.join("directory-crate");
    std::fs::create_dir_all(directory_crate.join("Cargo.toml")).expect("manifest directory exists");
    assert!(
        !holds_manifest_at(directory_crate.as_path()).expect("manifest lookup reads"),
        "a directory named Cargo.toml is not a file"
    );
    let linked_crate: PathBuf = root.join("linked-crate");
    std::fs::create_dir_all(&linked_crate).expect("linked crate folder exists");
    std::os::unix::fs::symlink(
        file_crate.join("Cargo.toml"),
        linked_crate.join("Cargo.toml"),
    )
    .expect("manifest symlink exists");
    assert!(
        holds_manifest_at(linked_crate.as_path()).expect("manifest lookup reads"),
        "stat follows a manifest symlink"
    );
    let missing_crate: PathBuf = root.join("missing-crate");
    std::fs::create_dir_all(&missing_crate).expect("missing crate folder exists");
    assert!(
        !holds_manifest_at(missing_crate.as_path()).expect("manifest lookup reads"),
        "missing manifest is absent"
    );
}
