//! Sidecar tests for path text,
//! lexical resolution and manifest presence.

use super::*;
use serde_json::Value;
use std::os::unix::fs::symlink;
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
        ("//", ""),
        (".", "."),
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

fn fixture_path(name: &str) -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/sidecar-lock-checks")
        .join(name);
}

fn read_fixture_json(name: &str) -> Value {
    let bytes: Vec<u8> = std::fs::read(fixture_path(name)).expect("fixture file is readable");
    return serde_json::from_slice(&bytes).expect("fixture file is valid JSON");
}

fn materialize_entries(
    root: &Path,
    entries: &[Value],
) {
    for entry in entries {
        let kind: &str = entry
            .get("kind")
            .and_then(Value::as_str)
            .expect("entry kind");
        let relative: &str = entry
            .get("path")
            .and_then(Value::as_str)
            .expect("entry path");
        let path: PathBuf = root.join(relative);
        match kind {
            "directory" => {
                std::fs::create_dir_all(&path).expect("fixture directory exists");
            }
            "file" => {
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent).expect("fixture file parent exists");
                }
                let text: &str = entry
                    .get("text")
                    .and_then(Value::as_str)
                    .expect("file text");
                std::fs::write(&path, text).expect("fixture file written");
            }
            "symlink" => {
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent).expect("fixture symlink parent exists");
                }
                let target: &str = entry
                    .get("target")
                    .and_then(Value::as_str)
                    .expect("symlink target");
                symlink(target, &path).expect("fixture symlink exists");
            }
            _ => {
                panic!("unknown fixture entry kind {kind}");
            }
        }
    }
}

#[test]
fn sidecar_directories_matches_the_captured_traversal_cases() {
    let fixture: Value = read_fixture_json("traversal-cases.json");
    let Some(cases) = fixture.get("cases").and_then(Value::as_array) else {
        panic!("fixture holds a cases array");
    };
    let target: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&target).expect("target folder exists");
    let scratch = tempfile::tempdir_in(&target).expect("scratch folder is created");
    let root_text: String = scratch.path().to_string_lossy().into_owned();
    let mut seen: usize = 0;
    for case in cases {
        seen += 1;
        let id: &str = case.get("id").and_then(Value::as_str).expect("case id");
        let input = case.get("input").expect("case input");
        let template: &str = input
            .get("packageDirectory")
            .and_then(Value::as_str)
            .expect("package directory template");
        let entries: &Vec<Value> = input
            .get("entries")
            .and_then(Value::as_array)
            .expect("entry list");
        let tree_name: &str = template.split('/').nth(2).expect("tree name in template");
        let tree_root: PathBuf = scratch.path().join("trees").join(tree_name);
        materialize_entries(tree_root.as_path(), entries.as_slice());
        let package_directory: PathBuf =
            PathBuf::from(template.replace("<fixture>", root_text.as_str()));
        let result = sidecar_directories(package_directory.as_path());
        let expected = case.get("expected").expect("case expected");
        if let Some(expected_paths) = expected.get("value").and_then(Value::as_array) {
            match result {
                Ok(paths) => {
                    let mut actual: Vec<String> = Vec::new();
                    for path in paths {
                        actual.push(
                            path.to_string_lossy()
                                .replace(root_text.as_str(), "<fixture>"),
                        );
                    }
                    let expected_text: Vec<String> = expected_paths
                        .iter()
                        .map(|value| -> String {
                            return value.as_str().expect("expected path text").to_string();
                        })
                        .collect();
                    assert_eq!(actual, expected_text, "{id}");
                }
                Err(error) => {
                    panic!("case {id} expected paths, got error {error}");
                }
            }
            continue;
        }
        let expected_name: &str = expected
            .get("error")
            .and_then(|error| -> Option<&Value> {
                return error.get("name");
            })
            .and_then(Value::as_str)
            .expect("expected error name");
        match result {
            Ok(_) => {
                panic!("case {id} expected refusal {expected_name}");
            }
            Err(error) => {
                assert_eq!(error.name(), expected_name, "{id}");
            }
        }
    }
    assert!(seen > 0, "captured traversal cases ran");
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
