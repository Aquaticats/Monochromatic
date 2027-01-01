//! What:
//!  The compiled root-part command on changes to a manifest of a package root's code uses.
//! Why:
//!  Only the version requirement of an outside library is left out of the comparison,
//!  so the command must answer zero for that change and keep counting every other manifest change.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node bin/report-root-part-changed.ts 0.1.0 0.2.0
//! ```

use monochromatic_empty_home as _;

mod root_part_changed_cli_support;

use root_part_changed_cli_support::{
    LIB_ROOT,
    PARENT_MODULE,
    ROOT_MODULE,
    SHARED_SOURCE,
    UNUSED_SOURCE,
    fixture_environment,
    run_git,
    run_report,
    scratch_folder,
    write_fixture_file,
};
/// Import the path types used by fixture folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The manifest path of the package root's code uses.
const USED_MANIFEST_PATH: &str = "package/used/core-rust/Cargo.toml";
/// The manifest of the command's own fixture crate,
/// which names the package root's code uses by path.
const CLI_MANIFEST_USING_USED: &str = "[lib]\nname = \"git_policy_cli\"\npath = \"src/lib.rs\"\n\n[dependencies]\nmonochromatic-used-by-root = { path = \"../../used/core-rust\", version = \"=0.1.0\" }\n";

/// One fixture repository whose two tags differ only in the used package's manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixtureBetween = (fromManifest: string, toManifest: string) => { ... };
/// ```
fn fixture_between_manifests(
    from_manifest: &str,
    to_manifest: &str,
) -> (tempfile::TempDir, PathBuf, Vec<(String, String)>) {
    let scratch: tempfile::TempDir = scratch_folder();
    let repository: PathBuf = scratch.path().join("repo");
    let home: PathBuf = scratch.path().join("home");
    let config: PathBuf = scratch.path().join("gitconfig");
    std::fs::create_dir_all(repository.as_path()).expect("the fixture repo folder exists");
    std::fs::create_dir_all(home.as_path()).expect("the fixture home exists");
    std::fs::write(config.as_path(), "").expect("the fixture git config is written");
    let environment: Vec<(String, String)> = fixture_environment(home.as_path(), config.as_path());
    run_git(
        repository.as_path(),
        environment.as_slice(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    write_fixture_file(
        repository.as_path(),
        "package/git-policy/cli/Cargo.toml",
        CLI_MANIFEST_USING_USED,
    );
    write_fixture_file(
        repository.as_path(),
        LIB_ROOT,
        "pub mod removing_a_worktree_clone_and_settling_what_it_leaves;\npub mod shared;\npub mod unused;\n",
    );
    write_fixture_file(
        repository.as_path(),
        PARENT_MODULE,
        "pub mod running_the_root_handler_and_the_sweep_it_begins;\n",
    );
    write_fixture_file(
        repository.as_path(),
        ROOT_MODULE,
        "use monochromatic_used_by_root::called;\n",
    );
    write_fixture_file(
        repository.as_path(),
        SHARED_SOURCE,
        "pub fn called() { 1; }\n",
    );
    write_fixture_file(repository.as_path(), UNUSED_SOURCE, "pub fn other() {}\n");
    write_fixture_file(repository.as_path(), USED_MANIFEST_PATH, from_manifest);
    run_git(repository.as_path(), environment.as_slice(), &["add", "-A"]);
    run_git(
        repository.as_path(),
        environment.as_slice(),
        &["commit", "--quiet", "--message=first"],
    );
    run_git(
        repository.as_path(),
        environment.as_slice(),
        &["tag", "monochromatic-git-policy-cli-v0.1.0"],
    );
    write_fixture_file(repository.as_path(), USED_MANIFEST_PATH, to_manifest);
    run_git(
        repository.as_path(),
        environment.as_slice(),
        &["commit", "--quiet", "--all", "--message=second"],
    );
    run_git(
        repository.as_path(),
        environment.as_slice(),
        &["tag", "monochromatic-git-policy-cli-v0.2.0"],
    );
    return (scratch, repository, environment);
}

/// The printed text and status of the report between the fixture's two tags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reportBetweenTags = (fixture) => { ... };
/// ```
fn report_between_tags(
    repository: &Path,
    environment: &[(String, String)],
) -> (Option<i32>, String) {
    let output = run_report(repository, environment, "0.1.0", "0.2.0");
    let text: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    return (output.status.code(), text);
}

/// Only the version requirement of an outside library moved,
/// so the answer is zero and names what was left out.
#[test]
fn only_an_outside_library_version_requirement_moved_answers_zero() {
    let from_manifest: &str = "[package]\nname = \"monochromatic-used-by-root\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nserde = \">=1.0.157\"\n\n[workspace.dependencies]\ntokio = \">=1.55.0\"\n";
    let to_manifest: &str = "[package]\nname = \"monochromatic-used-by-root\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nserde = \">=1.0.158\"\n\n[workspace.dependencies]\ntokio = \">=1.55.1\"\n";
    let (_scratch, repository, environment) = fixture_between_manifests(from_manifest, to_manifest);
    let (status, text) = report_between_tags(repository.as_path(), environment.as_slice());
    assert_eq!(status, Some(0), "{text}");
    assert!(
        text.contains("no file root's code can reach changed"),
        "{text}"
    );
    assert!(!text.contains("files that changed"), "{text}");
    assert!(text.contains(USED_MANIFEST_PATH), "{text}");
    assert!(text.contains("tokio"), "{text}");
    assert!(text.contains("serde"), "{text}");
    assert!(
        text.contains("not checked: version requirements of outside libraries"),
        "{text}"
    );
}

/// A feature added to a dependency still counts as a change.
#[test]
fn a_feature_added_still_counts() {
    let from_manifest: &str = "[package]\nname = \"monochromatic-used-by-root\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ntokio = { version = \">=1.55.0\", features = [\"rt\"] }\n";
    let to_manifest: &str = "[package]\nname = \"monochromatic-used-by-root\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ntokio = { version = \">=1.55.0\", features = [\"rt\", \"sync\"] }\n";
    let (_scratch, repository, environment) = fixture_between_manifests(from_manifest, to_manifest);
    let (status, text) = report_between_tags(repository.as_path(), environment.as_slice());
    assert_eq!(status, Some(1), "{text}");
    assert!(
        !text.contains("no file root's code can reach changed"),
        "{text}"
    );
    assert!(text.contains(USED_MANIFEST_PATH), "{text}");
    assert!(
        text.contains("not checked: version requirements of outside libraries"),
        "{text}"
    );
}

/// A dependency added still counts as a change.
#[test]
fn a_dependency_added_still_counts() {
    let from_manifest: &str = "[package]\nname = \"monochromatic-used-by-root\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ntokio = \">=1.55.0\"\n";
    let to_manifest: &str = "[package]\nname = \"monochromatic-used-by-root\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ntokio = \">=1.55.0\"\nserde = \">=1.0.230\"\n";
    let (_scratch, repository, environment) = fixture_between_manifests(from_manifest, to_manifest);
    let (status, text) = report_between_tags(repository.as_path(), environment.as_slice());
    assert_eq!(status, Some(1), "{text}");
    assert!(
        !text.contains("no file root's code can reach changed"),
        "{text}"
    );
    assert!(text.contains(USED_MANIFEST_PATH), "{text}");
    assert!(
        text.contains("not checked: version requirements of outside libraries"),
        "{text}"
    );
}

/// Replacing an outside library with a path dependency still counts as a change.
#[test]
fn an_outside_library_replaced_by_a_path_still_counts() {
    let from_manifest: &str = "[package]\nname = \"monochromatic-used-by-root\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ntokio = \">=1.55.0\"\n";
    let to_manifest: &str = "[package]\nname = \"monochromatic-used-by-root\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ntokio = { path = \"../../other/core-rust\", version = \">=1.55.0\" }\n";
    let (_scratch, repository, environment) = fixture_between_manifests(from_manifest, to_manifest);
    let (status, text) = report_between_tags(repository.as_path(), environment.as_slice());
    assert_eq!(status, Some(1), "{text}");
    assert!(
        !text.contains("no file root's code can reach changed"),
        "{text}"
    );
    assert!(text.contains(USED_MANIFEST_PATH), "{text}");
}

/// A manifest that cannot be parsed still names the file and keeps the answer careful.
#[test]
fn a_manifest_that_cannot_be_parsed_names_the_file() {
    let from_manifest: &str = "[package]\nname = \"monochromatic-used-by-root\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ntokio = \">=1.55.0\"\n";
    let to_manifest: &str = "[package]\nname = \"monochromatic-used-by-root\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies\ntokio = \">=1.55.1\"\n";
    let (_scratch, repository, environment) = fixture_between_manifests(from_manifest, to_manifest);
    let (status, text) = report_between_tags(repository.as_path(), environment.as_slice());
    assert_eq!(status, Some(1), "{text}");
    assert!(
        !text.contains("no file root's code can reach changed"),
        "{text}"
    );
    assert!(text.contains(USED_MANIFEST_PATH), "{text}");
    assert!(
        text.contains("not checked: version requirements of outside libraries"),
        "{text}"
    );
}
