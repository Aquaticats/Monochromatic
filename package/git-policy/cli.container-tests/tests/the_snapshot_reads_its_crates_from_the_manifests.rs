//! What:
//!  Controls for the crates a container snapshot copies,
//!  read from the manifests.
//! Why:
//!  A new path dependency of any crate the wrapper needs must reach the containers with no change here,
//!  and Cargo must be able to load the workspace from the snapshot alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // test('a new path dependency is copied', ...); test('cargo metadata loads the snapshot', ...);
//! ```

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::container_image_base_image_constants::repository_root;
use git_policy_cli_container_tests::crates_read_from_the_manifests::wrapper_crates_of;
use git_policy_cli_container_tests::fuzz_options_snapshot::wrapper_snapshot_entries;
use git_policy_cli_container_tests::remote_prepare_gate_images_context::copy_source_snapshot_from;
use git_policy_cli_container_tests::source_snapshot_wrapper::copy_snapshot_entries;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

/// What:
///  A folder of its own under the build folder,
///  removed when the returned value is dropped.
/// Why:
///  Each test writes its own repository or context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scratch = mkdtempSync(join(buildTmp, 'snapshot-crates-'));
/// ```
fn scratch_folder() -> tempfile::TempDir {
    return tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("a scratch folder");
}

/// What:
///  Write a made-up crate:
///  a manifest with the given dependency tables,
///  a lock and one source file.
///  `&str` borrows text.
/// Why:
///  The snapshot reads nothing else of a crate that its rule requires.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeCrate(packageRoot: string, folder: string, tables: string): void
/// ```
fn write_crate(
    package_root: &Path,
    folder: &str,
    tables: &str,
) {
    let source: PathBuf = package_root.join(folder).join("src");
    fs::create_dir_all(&source).expect("the crate folder is made");
    fs::write(source.join("lib.rs"), "").expect("the source is written");
    fs::write(package_root.join(folder).join("Cargo.lock"), "").expect("the lock is written");
    fs::write(
        package_root.join(folder).join("Cargo.toml"),
        format!("[package]\nname = \"made-up\"\nversion = \"0.0.0\"\n{tables}"),
    )
    .expect("the manifest is written");
}

/// What:
///  Make a wrapper that needs `chain/first`,
///  which needs `chain/second`,
///  give `chain/second` one more dependency in `table`,
///  copy the snapshot,
///  and check the new crate arrived.
/// Why:
///  The new dependency sits two steps from the wrapper,
///  where no list here names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expectCopied(table: string): void
/// ```
fn a_new_dependency_is_copied(table: &str) {
    let scratch = scratch_folder();
    let package_root: PathBuf = scratch.path().join("package");
    let context: PathBuf = scratch.path().join("context");
    for name in [
        ".config",
        "README.md",
        "SPEC.md",
        "clippy.toml",
        "e2e",
        "layout-allow-list",
        "layout-placement",
    ] {
        let path: PathBuf = package_root.join("git-policy/cli").join(name);
        fs::create_dir_all(&path).expect("the wrapper's extra entry is made");
    }
    write_crate(
        &package_root,
        "git-policy/cli",
        "[dependencies]\nfirst = { path = \"../../chain/first\" }\n",
    );
    write_crate(
        &package_root,
        "chain/first",
        "[dependencies]\nsecond = { path = \"../second\" }\nserde = \"1\"\n",
    );
    // The new dependency points back at the wrapper too, so a cycle has to end.
    write_crate(
        &package_root,
        "chain/second",
        &format!("[{table}]\nadded = {{ path = \"../../added/core\" }}\n"),
    );
    write_crate(
        &package_root,
        "added/core",
        "[dev-dependencies]\nback = { path = \"../../git-policy/cli\" }\n",
    );
    let entries = wrapper_snapshot_entries(&package_root, &context);
    copy_snapshot_entries(&context, &entries).expect("every entry copies");
    for name in ["Cargo.toml", "Cargo.lock", "src/lib.rs"] {
        let copied: PathBuf = context.join("package/added/core").join(name);
        assert!(copied.is_file(), "[{table}] left out {}", copied.display());
    }
}

#[test]
fn a_new_dependency_of_a_crate_of_the_chain_is_copied() {
    a_new_dependency_is_copied("dependencies");
}

#[test]
fn a_new_dev_dependency_of_a_crate_of_the_chain_is_copied() {
    a_new_dependency_is_copied("dev-dependencies");
}

#[test]
fn a_new_build_dependency_of_a_crate_of_the_chain_is_copied() {
    a_new_dependency_is_copied("build-dependencies");
}

#[test]
fn a_new_target_dev_dependency_of_a_crate_of_the_chain_is_copied() {
    a_new_dependency_is_copied("target.'cfg(unix)'.dev-dependencies");
}

#[test]
fn cargo_loads_this_repository_from_the_snapshot_alone() {
    let scratch = scratch_folder();
    let context: PathBuf = scratch.path().join("context");
    copy_source_snapshot_from(&repository_root(), &context).expect("the gate's snapshot copies");
    let manifest: PathBuf = context.join("package/git-policy/cli/Cargo.toml");
    let output = Command::new(env!("CARGO"))
        .args(["metadata", "--offline", "--locked", "--format-version", "1"])
        .arg("--manifest-path")
        .arg(&manifest)
        .current_dir(&context)
        .output()
        .expect("cargo starts");
    assert!(
        output.status.success(),
        "cargo metadata failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    // The gate's next step reads each crate as the root of its own workspace,
    // where Cargo loads that crate's path dependencies, the ones for tests included.
    for crate_folder in wrapper_crates_of(&repository_root().join("package")) {
        let crate_manifest: PathBuf = context
            .join("package")
            .join(&crate_folder)
            .join("Cargo.toml");
        let described = Command::new(env!("CARGO"))
            .args([
                "metadata",
                "--no-deps",
                "--offline",
                "--locked",
                "--format-version",
                "1",
            ])
            .arg("--manifest-path")
            .arg(&crate_manifest)
            .current_dir(&context)
            .output()
            .expect("cargo starts");
        assert!(
            described.status.success(),
            "cargo metadata failed for {crate_folder}:\n{}",
            String::from_utf8_lossy(&described.stderr)
        );
    }
}

/// What:
///  A repository holding only a wrapper with these tables.
/// Why:
///  The controls below change one thing each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function madeUpWrapper(tables: string): { packageRoot: string; context: string }
/// ```
fn made_up_wrapper(tables: &str) -> (tempfile::TempDir, PathBuf, PathBuf) {
    let scratch = scratch_folder();
    let package_root: PathBuf = scratch.path().join("package");
    let context: PathBuf = scratch.path().join("context");
    write_crate(&package_root, "git-policy/cli", tables);
    return (scratch, package_root, context);
}

#[test]
fn a_dependency_taken_from_the_workspace_table_is_copied() {
    let (_scratch, package_root, context) = made_up_wrapper(
        "[dependencies]\nadded = { workspace = true }\n[workspace.dependencies]\nadded = { path = \"../../added/core\" }\n",
    );
    write_crate(&package_root, "added/core", "");
    let destinations: Vec<PathBuf> = wrapper_snapshot_entries(&package_root, &context)
        .into_iter()
        .map(|entry| return entry.to)
        .collect();
    assert!(destinations.contains(&context.join("package/added/core/Cargo.toml")));
}

#[test]
fn a_crate_brings_what_its_build_reads_and_leaves_the_rest() {
    let (_scratch, package_root, context) =
        made_up_wrapper("[dependencies]\nfirst = { path = \"../../chain/first\" }\n");
    write_crate(&package_root, "chain/first", "");
    for name in ["build.rs", "data", "fixtures", "tests", "target", "doc"] {
        fs::create_dir_all(package_root.join("chain/first").join(name)).expect("the entry is made");
    }
    let destinations: Vec<PathBuf> = wrapper_snapshot_entries(&package_root, &context)
        .into_iter()
        .map(|entry| return entry.to)
        .collect();
    let copied: PathBuf = context.join("package/chain/first");
    for name in ["build.rs", "data", "fixtures"] {
        assert!(
            destinations.contains(&copied.join(name)),
            "{name} is left out"
        );
    }
    for name in ["tests", "target", "doc"] {
        assert!(
            !destinations.contains(&copied.join(name)),
            "{name} is copied"
        );
    }
}

#[test]
fn a_dependency_outside_the_package_folder_is_not_copied() {
    let (_scratch, package_root, context) =
        made_up_wrapper("[dependencies]\nfar = { path = \"../../../elsewhere\" }\n");
    for entry in wrapper_snapshot_entries(&package_root, &context) {
        assert!(
            entry.from.starts_with(package_root.join("git-policy/cli")),
            "{} is not the wrapper's",
            entry.from.display()
        );
    }
}

#[test]
fn a_crate_whose_manifest_is_broken_is_still_copied_for_cargo_to_report() {
    let (_scratch, package_root, context) =
        made_up_wrapper("[dependencies]\nbroken = { path = \"../../chain/broken\" }\n");
    write_crate(&package_root, "chain/broken", "not a manifest\n");
    let destinations: Vec<PathBuf> = wrapper_snapshot_entries(&package_root, &context)
        .into_iter()
        .map(|entry| return entry.to)
        .collect();
    assert!(destinations.contains(&context.join("package/chain/broken/Cargo.toml")));
}
