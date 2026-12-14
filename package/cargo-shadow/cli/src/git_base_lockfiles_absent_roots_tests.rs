//! The controls of one group read over crate roots the base commit does not hold.
//! What:
//! Every root of the group below was added after the base commit,
//! so each of them is an absence,
//! and the whole group costs the batch's one process and one question about every path it could not settle.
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

/// The system git,
/// not the `git` on PATH:
/// the wrapper on PATH refuses a bare `git commit` in a fixture.
/// This is the same choice,
/// and the same reason,
/// as `git_base_tests::SYSTEM_GIT`.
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
/// Answers the folder guard,
/// the checkout path and the base commit.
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

/// A group of crate roots the base commit does not hold costs one question beyond the batch,
/// and no read per root:
/// every absence is settled by one `git ls-tree` over the paths the batch answered `missing` for.
/// Why:
/// This is the control of the cost:
/// before that one question carried a whole group,
/// eight absent roots cost one batch plus eight `git show` and eight `git ls-tree` calls,
/// which is what the counts below would show.
#[test]
fn a_group_of_roots_the_base_does_not_hold_costs_one_extra_git_process() {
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
        calls.matches("built-in: git ls-tree ").count(),
        1,
        "the absences of the group were not settled by one git ls-tree over every path the batch answered missing for: {calls}"
    );
    assert_eq!(
        calls.matches("built-in: git show ").count(),
        0,
        "the group started a git show per absent crate root instead of settling every absence with one ls-tree: {calls}"
    );
}

/// What:
/// A stand-in for a `git` that answers every `cat-file` request with `missing`,
/// and answers no `ls-tree` and no
/// `show` at all:
/// each request line is echoed back with the missing marker,
/// and the two other subcommands end at once with status 128.
/// It is not a capture of any program,
/// and it stands for a Git whose object store cannot be read at all.
/// Why:
/// A batch that answers `missing` for every root,
/// behind a question about the base that cannot be answered,
/// must leave every root unreadable rather than turn it into an absence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_STAND_IN_GIT_WHOSE_ABSENCE_QUESTION_CANNOT_ANSWER =
///   '#!/bin/sh\nif [ "$1" = cat-file ]; then\n  tr "\\0" "\\n" | while IFS= read -r name; do printf "%s missing\\000" "$name"; done\n  exit 0\nfi\nprintf "fatal: unable to read the object store of the stand-in\\n" >&2\nexit 128\n';
/// ```
const A_STAND_IN_GIT_WHOSE_ABSENCE_QUESTION_CANNOT_ANSWER: &str = "#!/bin/sh\nif [ \"$1\" = cat-file ]; then\n  tr '\\0' '\\n' | while IFS= read -r name; do printf '%s missing\\000' \"$name\"; done\n  exit 0\nfi\nprintf 'fatal: unable to read the object store of the stand-in\\n' >&2\nexit 128\n";

/// The folder the stand-in of the control below is written in.
const STAND_IN_FOLDER_VARIABLE: &str = "CARGO_SHADOW_ABSENT_ROOTS_STAND_IN";

/// A group the batch answered `missing` for,
/// behind an `ls-tree` that did not answer,
/// keeps the individual
/// reader's answer at every root:
/// a read that did not answer is never an absence.
/// Why:
/// The batch's `missing` reply means "the commit holds no such path" and "the object could not be read" alike,
/// and reading either as an absence puts every version of that lockfile under the release-age and trust check.
#[test]
fn a_group_whose_absence_question_does_not_answer_is_unreadable_at_every_root() {
    let roots = ["one", "two", "three"];
    if is_the_child() {
        let folder: PathBuf = PathBuf::from(
            std::env::var_os(STAND_IN_FOLDER_VARIABLE).expect("the stand-in's folder"),
        );
        let answers: Vec<LockBaseRead> =
            git_lockfiles_at(&folder, "the-base").read_lockfiles(&roots);
        let mut expected: Vec<LockBaseRead> = Vec::new();
        for _root in &roots {
            expected.push(LockBaseRead::Unreadable);
        }
        assert_eq!(
            answers, expected,
            "a root the batch answered missing for, behind a question that did not answer, was read as an absent lockfile"
        );
        return;
    }
    let root: tempfile::TempDir = scratch();
    let program: PathBuf = root.path().join("git");
    std::fs::write(
        &program,
        A_STAND_IN_GIT_WHOSE_ABSENCE_QUESTION_CANNOT_ANSWER,
    )
    .expect("write the stand-in");
    std::fs::set_permissions(
        &program,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("make the stand-in executable");
    // What:     `path` is the search path the child gets: the stand-in's folder first, then this process's own.
    // Why:      The reader starts `git` by name, so the first match is the stand-in and every other program the
    //           read starts is still found.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = `${folder}:${process.env.PATH}`;
    // ```
    let path: String = format!(
        "{}:{}",
        root.path().display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let heard: String = the_same_test_in_a_child(
        Duration::from_secs(180),
        &[
            ("PATH", path.as_str()),
            (
                STAND_IN_FOLDER_VARIABLE,
                root.path().to_str().expect("the stand-in's folder"),
            ),
        ],
    );
    assert!(
        heard.contains("the lockfile of the verification base could not be read for"),
        "the run does not say that the base's lockfile could not be read: {heard}"
    );
    assert!(
        heard.contains("not treated as absent"),
        "the run does not say that the lockfile is not an absent one: {heard}"
    );
}
