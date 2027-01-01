//! What:
//!  The compiled root-part command run against a disposable Git repository.
//! Why:
//!  The command's version tags,
//!  Git tree read and exit statuses are exercised together only by running it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node bin/report-root-part-changed.ts v1 v2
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
use std::path::PathBuf;

/// The fixture crate manifest with the library root.
const FIXTURE_MANIFEST: &str = "[lib]\nname = \"git_policy_cli\"\npath = \"src/lib.rs\"\n";

/// The command answers a reached change with status one and an unreached change with status zero.
#[test]
fn root_part_changed_command_reads_version_tags_and_reports_reached_changes() {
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
        FIXTURE_MANIFEST,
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
        "use crate::shared::called;\n",
    );
    write_fixture_file(
        repository.as_path(),
        SHARED_SOURCE,
        "pub fn called() { 1; }\n",
    );
    write_fixture_file(repository.as_path(), UNUSED_SOURCE, "pub fn other() {}\n");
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
    write_fixture_file(
        repository.as_path(),
        SHARED_SOURCE,
        "pub fn called() { 2; }\n",
    );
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
    write_fixture_file(
        repository.as_path(),
        UNUSED_SOURCE,
        "pub fn other() {}\npub fn more() {}\n",
    );
    run_git(
        repository.as_path(),
        environment.as_slice(),
        &["commit", "--quiet", "--all", "--message=third"],
    );
    run_git(
        repository.as_path(),
        environment.as_slice(),
        &["tag", "monochromatic-git-policy-cli-v0.3.0"],
    );
    let changed = run_report(
        repository.as_path(),
        environment.as_slice(),
        "0.1.0",
        "0.2.0",
    );
    assert_eq!(changed.status.code(), Some(1));
    let changed_text: String = String::from_utf8_lossy(changed.stdout.as_slice()).into_owned();
    assert!(changed_text.contains(SHARED_SOURCE), "{changed_text}");
    assert!(
        changed_text.contains("not checked: Cargo.lock"),
        "{changed_text}"
    );
    assert!(
        changed_text.contains("not checked: compiler or toolchain version"),
        "{changed_text}"
    );
    let unchanged = run_report(
        repository.as_path(),
        environment.as_slice(),
        "0.2.0",
        "0.3.0",
    );
    assert_eq!(unchanged.status.code(), Some(0));
    let unchanged_text: String = String::from_utf8_lossy(unchanged.stdout.as_slice()).into_owned();
    assert!(
        unchanged_text.contains("no file root's code can reach changed"),
        "{unchanged_text}"
    );
    assert!(!unchanged_text.contains(UNUSED_SOURCE), "{unchanged_text}");
}
