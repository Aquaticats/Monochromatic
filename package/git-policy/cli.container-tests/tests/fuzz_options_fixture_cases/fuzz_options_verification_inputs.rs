//! What:
//!  Controls for the verification-reader crates a fuzz build and planted-control snapshot copies.
//! Why:
//!  The ordinary wrapper snapshot stays unchanged while the fuzz copies must carry the libraries
//!  the fuzz sidecar links and the compile-time assets those libraries read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // assert.deepEqual(verificationSnapshotEntries({ packageRoot, context }), expected);
//! ```

use git_policy_cli_container_tests::crates_read_from_the_manifests::wrapper_crates_of;
use git_policy_cli_container_tests::fuzz_options_inputs::{
    FuzzInputsError,
    SnapshotEntry,
    copy_inputs,
};
use git_policy_cli_container_tests::fuzz_options_snapshot::wrapper_snapshot_entries;
use git_policy_cli_container_tests::fuzz_verification_inputs::{
    VERIFICATION_CRATE_ENTRIES,
    VERIFICATION_CRATES,
    fuzz_snapshot_entries,
    verification_snapshot_entries,
};
use std::collections::BTreeSet;
use std::fs;
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// What:
///  `path_dependency_of` reads the linked crate path from one manifest line.
/// Why:
///  The live Cargo manifest is the oracle that fails when a new path dependency is not listed.
fn path_dependency_of(line: &str) -> Option<String> {
    let marker: &str = " = { path = \"";
    let marker_at: usize = line.find(marker)?;
    if marker_at == 0 {
        return None;
    }
    let name: &str = &line[..marker_at];
    if !name
        .chars()
        .all(|character| return character.is_ascii_alphanumeric() || matches!(character, '_' | '-'))
    {
        return None;
    }
    let after: &str = &line[marker_at + marker.len()..];
    let quote_at: usize = after.find('"')?;
    if quote_at == 0 {
        return None;
    }
    return Some(after[..quote_at].to_string());
}

/// What:
///  `resolve_relative` joins a crate folder and a manifest path and resolves its parent steps lexically.
/// Why:
///  The path dependency guard compares manifest links with the package-relative crate names.
fn resolve_relative(
    crate_folder: &Path,
    relative: &str,
) -> PathBuf {
    let mut parts: Vec<String> = Vec::<String>::new();
    for component in crate_folder
        .components()
        .chain(Path::new(relative).components())
    {
        if let Component::Normal(name) = component {
            parts.push(name.to_string_lossy().into_owned());
        } else if matches!(component, Component::ParentDir) {
            parts.pop();
        }
    }
    let mut result: PathBuf = PathBuf::new();
    for part in parts {
        result.push(part);
    }
    return result;
}

/// What:
///  `linked_crates_of_fuzz` walks every path dependency the fuzz manifest reaches.
/// Why:
///  The walk finds any new verification crate the fuzz sidecar compiles transitively.
fn linked_crates_of_fuzz(package_root: &Path) -> BTreeSet<String> {
    let fuzz_crate: &str = "git-policy/cli.fuzz";
    let mut reached: BTreeSet<String> = BTreeSet::<String>::new();
    let mut pending: Vec<String> = vec![String::from(fuzz_crate)];
    while let Some(crate_folder) = pending.pop() {
        let manifest: PathBuf = package_root.join(&crate_folder).join("Cargo.toml");
        let text: String = fs::read_to_string(manifest.as_path())
            .expect("fuzz path dependency manifest is readable");
        for line in text.split('\n') {
            if let Some(relative) = path_dependency_of(line) {
                let linked: String =
                    resolve_relative(Path::new(crate_folder.as_str()), relative.as_str())
                        .to_string_lossy()
                        .into_owned();
                if linked != fuzz_crate && reached.insert(linked.clone()) {
                    pending.push(linked);
                }
            }
        }
    }
    return reached;
}

/// What:
///  `write_fixture_fuzz_source` creates the five cli.fuzz inputs the copy routine reads.
/// Why:
///  Verification-entry copy controls isolate wrapper entries from one disposable source tree.
fn write_fixture_fuzz_source(source: &Path) {
    for directory in ["src", "fuzz_targets", "seed"] {
        fs::create_dir_all(source.join(directory)).expect("fixture fuzz folder is created");
    }
    for relative in [
        "Cargo.toml",
        "Cargo.lock",
        "src/lib.rs",
        "fuzz_targets/placeholder.rs",
        "seed/placeholder.txt",
    ] {
        let path: PathBuf = source.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("fixture fuzz parent is created");
        }
        fs::write(path.as_path(), format!("fixture:{relative}\n"))
            .expect("fixture fuzz file is written");
    }
}

/// What:
///  `write_verification_package_tree` materializes every verification entry under a fake package root.
/// Why:
///  Missing-entry controls remove one real required path and require the copy refusal to count it.
fn write_verification_package_tree(package_root: &Path) {
    for crate_entry in VERIFICATION_CRATE_ENTRIES {
        for name in crate_entry.names {
            let target: PathBuf = package_root.join(crate_entry.crate_folder).join(name);
            if *name == "src" {
                fs::create_dir_all(target.as_path()).expect("fixture source folder is created");
                fs::write(target.join("lib.rs"), "pub fn fixture() {}\n")
                    .expect("fixture source file is written");
            } else {
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent).expect("fixture file parent is created");
                }
                fs::write(target.as_path(), format!("fixture:{name}\n"))
                    .expect("fixture file is written");
            }
        }
    }
}

#[test]
fn verification_crates_match_the_fuzz_manifest_path_dependencies() {
    let package_root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let reached: BTreeSet<String> = linked_crates_of_fuzz(package_root.as_path());
    let mut expected: BTreeSet<String> = BTreeSet::<String>::new();
    let wrapper_crates: Vec<String> = wrapper_crates_of(package_root.as_path());
    expected.extend(wrapper_crates.iter().cloned());
    for crate_name in VERIFICATION_CRATES {
        expected.insert(String::from(*crate_name));
    }
    assert_eq!(reached, expected);
    for verification_crate in VERIFICATION_CRATES {
        assert!(
            !wrapper_crates
                .iter()
                .any(|folder| return folder == verification_crate)
        );
        assert!(
            VERIFICATION_CRATE_ENTRIES
                .iter()
                .any(|entry| return entry.crate_folder == *verification_crate)
        );
    }
}

#[test]
fn verification_snapshot_entries_match_the_expected_table() {
    let expected_table: &[(&str, &[&str])] = &[
        ("fs-path/core-rust", &["Cargo.toml", "Cargo.lock", "src"]),
        (
            "git-policy/cli.container-tests",
            &[
                "Cargo.toml",
                "Cargo.lock",
                "src",
                "red-only-on-a-bare-machine.txt",
            ],
        ),
        (
            "git-policy/cli.e2e",
            &[
                "Cargo.toml",
                "Cargo.lock",
                "src",
                "fixtures/concurrent-commit-suite/current-service/catalog.json",
            ],
        ),
        (
            "git-policy/cli.mutation",
            &["Cargo.toml", "Cargo.lock", "src"],
        ),
        (
            "mutation-test/cli-cargo-mutants",
            &["Cargo.toml", "Cargo.lock", "src"],
        ),
        (
            "test-harness/empty-home-rust",
            &["Cargo.toml", "Cargo.lock", "src"],
        ),
    ];
    assert_eq!(VERIFICATION_CRATE_ENTRIES.len(), expected_table.len());
    for (index, (crate_folder, names)) in expected_table.iter().enumerate() {
        let actual = VERIFICATION_CRATE_ENTRIES
            .get(index)
            .expect("verification table row exists");
        assert_eq!(actual.crate_folder, *crate_folder);
        assert_eq!(actual.names, *names);
    }
    let package_root: &Path = Path::new("/fixture-package");
    let root: &Path = Path::new("/fixture-root");
    let context: PathBuf = root.join("snapshot-context");
    let actual: Vec<SnapshotEntry> = verification_snapshot_entries(package_root, context.as_path());
    let mut expected: Vec<SnapshotEntry> = Vec::<SnapshotEntry>::new();
    for (crate_folder, names) in expected_table {
        for name in *names {
            expected.push(SnapshotEntry {
                from: package_root.join(crate_folder).join(name),
                to: context.join("package").join(crate_folder).join(name),
            });
        }
    }
    assert_eq!(actual, expected);
    let combined: Vec<SnapshotEntry> = fuzz_snapshot_entries(package_root, context.as_path());
    let wrapper: Vec<SnapshotEntry> = wrapper_snapshot_entries(package_root, context.as_path());
    let expected_combined: Vec<SnapshotEntry> =
        wrapper.into_iter().chain(actual.into_iter()).collect();
    assert_eq!(combined, expected_combined);
}

#[test]
fn real_verification_inputs_copy_into_a_disposable_context() {
    let package_root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = tempfile::Builder::new()
        .prefix("fuzz-verification-real-")
        .tempdir_in(Path::new(env!("CARGO_TARGET_TMPDIR")))
        .expect("real verification scratch is created");
    let context: PathBuf = root.path().join("context");
    fs::create_dir_all(context.as_path()).expect("real verification context is created");
    let entries: Vec<SnapshotEntry> =
        fuzz_snapshot_entries(package_root.as_path(), context.as_path());
    for entry in &entries {
        assert!(
            entry.from.exists(),
            "real snapshot source exists: {}",
            entry.from.display()
        );
    }
    let source: PathBuf = package_root.join("git-policy/cli.fuzz");
    copy_inputs(source.as_path(), context.as_path(), entries.as_slice())
        .expect("real fuzz snapshot copies into the disposable context");
    for crate_entry in VERIFICATION_CRATE_ENTRIES {
        for name in crate_entry.names {
            let copied: PathBuf = context
                .join("package")
                .join(crate_entry.crate_folder)
                .join(name);
            assert!(copied.exists(), "copied real path {}", copied.display());
        }
    }
    let catalog: PathBuf = context.join(
        "package/git-policy/cli.e2e/fixtures/concurrent-commit-suite/current-service/catalog.json",
    );
    let text: String = fs::read_to_string(catalog.as_path()).expect("copied catalog is readable");
    let value: serde_json::Value =
        serde_json::from_str(text.as_str()).expect("copied catalog is JSON");
    assert!(value.is_array(), "copied catalog remains a JSON array");
    let wrapper_entries: Vec<SnapshotEntry> =
        wrapper_snapshot_entries(package_root.as_path(), context.as_path());
    let wrapper_manifest: PathBuf = context.join("package").join("git-policy/cli/Cargo.toml");
    assert!(
        wrapper_manifest.exists(),
        "ordinary wrapper entries still copy"
    );
    for entry in &wrapper_entries {
        assert!(
            entry.from.exists(),
            "wrapper entry {}",
            entry.from.display()
        );
        for verification_crate in VERIFICATION_CRATES {
            assert!(
                !entry
                    .from
                    .starts_with(package_root.join(verification_crate))
            );
        }
    }
}

#[test]
fn a_missing_verification_entry_is_refused_and_counted() {
    let root = tempfile::Builder::new()
        .prefix("fuzz-verification-missing-")
        .tempdir_in(Path::new(env!("CARGO_TARGET_TMPDIR")))
        .expect("missing verification scratch is created");
    let package_root: PathBuf = root.path().join("package");
    write_verification_package_tree(package_root.as_path());
    let source: PathBuf = root.path().join("source");
    write_fixture_fuzz_source(source.as_path());
    let mut entry_index: usize = 0;
    for crate_entry in VERIFICATION_CRATE_ENTRIES {
        for name in crate_entry.names {
            let target: PathBuf = package_root.join(crate_entry.crate_folder).join(name);
            if *name == "src" {
                fs::remove_dir_all(target.as_path()).expect("fixture source folder is removed");
            } else {
                fs::remove_file(target.as_path()).expect("fixture file is removed");
            }
            let context: PathBuf = root.path().join(format!("context-{entry_index}"));
            fs::create_dir_all(context.as_path()).expect("missing-entry context is created");
            let entries: Vec<SnapshotEntry> =
                verification_snapshot_entries(package_root.as_path(), context.as_path());
            let error: FuzzInputsError =
                match copy_inputs(source.as_path(), context.as_path(), entries.as_slice()) {
                    Ok(()) => panic!("missing entry {} must be refused", target.display()),
                    Err(caught) => caught,
                };
            assert_eq!(
                error,
                FuzzInputsError::SnapshotEntriesFailed {
                    count: 1,
                    context: context.clone(),
                },
                "missing entry {} is counted once",
                target.display()
            );
            assert_eq!(error.name(), "NativeVerificationError");
            if *name == "src" {
                fs::create_dir_all(target.as_path()).expect("fixture source folder is restored");
                fs::write(target.join("lib.rs"), "pub fn fixture() {}\n")
                    .expect("fixture source file is restored");
            } else {
                fs::write(target.as_path(), format!("fixture:{name}\n"))
                    .expect("fixture file is restored");
            }
            entry_index += 1;
        }
    }
    let entries_of_the_table: usize = VERIFICATION_CRATE_ENTRIES
        .iter()
        .map(|entry| return entry.names.len())
        .sum();
    assert_eq!(entry_index, entries_of_the_table);
}
