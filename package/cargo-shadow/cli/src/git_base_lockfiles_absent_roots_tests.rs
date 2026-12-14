//! The controls of one group read over crate roots the base commit does not hold.
//! What:
//! Every root of the group below was added after the base commit,
//! so each of them is an absence,
//! and one batch's one Git process has to prove them all.
//! Why:
//! A read that proves one absence with a `git show` and a `git ls-tree` of its own costs two child
//! starts per crate root,
//! all of them serial on the transaction's thread,
//! which is the per-root cost the batch reader was built to remove.

use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};
use std::time::Duration;

use super::{
    LockBaseRead,
    git_lockfiles_at,
};
use crate::constants::LOCKFILE_NAME;
use crate::test_scratch::probe_test_in_a_child::{
    is_the_child,
    the_same_test_in_a_child,
};
use crate::test_scratch::scratch;

/// The system git, not the `git` on PATH:
/// the wrapper on PATH refuses a bare `git commit` in a fixture.
/// This is the same choice, and the same reason, as `git_base_tests::SYSTEM_GIT`.
const SYSTEM_GIT: &str = "/usr/bin/git";

/// How many crate roots this control adds after the base commit.
/// Eight is more than a fallback per root can hide in the trace,
/// and small enough that the fixture is built in a moment.
const ROOTS: usize = 8;

/// The variable that carries the fixture's checkout to the child half.
const FIXTURE_FOLDER_VARIABLE: &str = "CARGO_SHADOW_ABSENT_ROOTS_FIXTURE";
/// The variable that carries the base commit to the child half.
const BASE_COMMIT_VARIABLE: &str = "CARGO_SHADOW_ABSENT_ROOTS_BASE";

/// Runs the system `git` in one folder and answers what it printed on standard output,
/// with the identity every fixture commit needs.
fn git(
    directory: &Path,
    arguments: &[&str],
) -> String {
    let output: Output = Command::new(SYSTEM_GIT)
        .args([
            "-c",
            "user.name=tester",
            "-c",
            "user.email=tester@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(arguments)
        .current_dir(directory)
        .output()
        .expect("start the system git");
    assert!(
        output.status.success(),
        "git {arguments:?} in {} ended with {:?}: {}",
        directory.display(),
        output.status.code(),
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    return String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
}

/// The crate dirs of this control,
/// in the order the group is asked for them.
fn roots() -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for index in 0..ROOTS {
        names.push(format!("r{index}"));
    }
    return names;
}

/// Builds a repository whose base commit holds one lockfile at its root,
/// then adds the crate roots of this control after that commit.
/// Answers the folder guard, the checkout path and the base commit.
fn repository_with_roots_added_after_the_base() -> (tempfile::TempDir, PathBuf, String) {
    let root: tempfile::TempDir = scratch();
    let work: PathBuf = root.path().join("checkout");
    std::fs::create_dir_all(&work).expect("make the checkout folder");
    git(&work, &["init", "--quiet"]);
    std::fs::write(work.join("Cargo.toml"), "[workspace]\n").expect("the base workspace manifest");
    std::fs::write(work.join(LOCKFILE_NAME), "# the base\nversion = 4\n")
        .expect("the base lockfile");
    git(&work, &["add", "--", "Cargo.toml", LOCKFILE_NAME]);
    git(&work, &["commit", "--quiet", "--message", "the base"]);
    let commit: String = git(&work, &["rev-parse", "HEAD"]).trim().to_string();
    for index in 0..ROOTS {
        let folder: PathBuf = work.join(format!("r{index}"));
        std::fs::create_dir_all(&folder).expect("make a crate root added since the base");
        std::fs::write(
            folder.join(LOCKFILE_NAME),
            format!("# crate {index}\nversion = 4\n"),
        )
        .expect("a lockfile added since the base");
        std::fs::write(
            folder.join("Cargo.toml"),
            format!("[package]\nname = \"r{index}\"\nversion = \"0.1.0\"\n"),
        )
        .expect("a manifest added since the base");
    }
    return (root, work, commit);
}

/// The child half:
/// reads the whole group at the base commit and requires every answer to be an absence.
fn read_the_group() {
    let work: PathBuf =
        PathBuf::from(std::env::var_os(FIXTURE_FOLDER_VARIABLE).expect("the fixture's folder"));
    let commit: String = std::env::var(BASE_COMMIT_VARIABLE).expect("the base commit");
    let names: Vec<String> = roots();
    let mut asked: Vec<&str> = Vec::new();
    for name in &names {
        asked.push(name.as_str());
    }
    let answers: Vec<LockBaseRead> = git_lockfiles_at(&work, &commit).read_lockfiles(&asked);
    let mut expected: Vec<LockBaseRead> = Vec::new();
    for _name in &names {
        expected.push(LockBaseRead::Absent);
    }
    assert_eq!(
        answers, expected,
        "a crate root the base commit does not hold was not read as an absent lockfile"
    );
}

/// A group of crate roots the base commit does not hold costs one Git process,
/// and no read per root:
/// the absences are proved inside the batch,
/// by the same run that carries every lockfile the base does hold.
/// Why:
/// This is the control of the cost:
/// before the batch proved a group absence itself,
/// eight absent roots cost one batch plus eight `git show` and eight `git ls-tree` calls,
/// which is what the counts below would show.
#[test]
fn a_group_of_roots_the_base_does_not_hold_costs_one_git_process() {
    if is_the_child() {
        read_the_group();
        return;
    }
    let (root, work, commit) = repository_with_roots_added_after_the_base();
    let trace: PathBuf = root.path().join("git-trace");
    let _heard: String = the_same_test_in_a_child(
        Duration::from_secs(180),
        &[
            (
                FIXTURE_FOLDER_VARIABLE,
                work.to_str().expect("the checkout path"),
            ),
            (BASE_COMMIT_VARIABLE, commit.as_str()),
            ("GIT_TRACE", trace.to_str().expect("the trace path")),
            ("PATH", "/usr/bin:/bin"),
        ],
    );
    let calls: String =
        std::fs::read_to_string(&trace).expect("the trace of the child's Git calls");
    assert_eq!(
        calls.matches("built-in: git cat-file ").count(),
        1,
        "a group of crate roots the base does not hold was not read by one cat-file: {calls}"
    );
    assert_eq!(
        calls.matches("built-in: git show ").count(),
        0,
        "the group started a git show per absent crate root instead of proving the absence in the batch: {calls}"
    );
    assert_eq!(
        calls.matches("built-in: git ls-tree ").count(),
        0,
        "the group started a git ls-tree per absent crate root instead of proving the absence in the batch: {calls}"
    );
}
