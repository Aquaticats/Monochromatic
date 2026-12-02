//! What:
//!  What a typed `git worktree remove` through the built executable does with Git work a destroy would leave
//!  named by nothing:
//!  the unforced removal refuses and keeps the worktree,
//!  the removal the copy skip reaches refuses too,
//!  and real Git's own forced command goes through and deletes it.
//! Why:
//!  The decision holds for the person's own command as it does for the two landed routes
//!  (`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md`,
//!  "Same rule for both"),
//!  and the two ways a typed removal reaches real Git are the copy run and the plain forward the
//!  `--no-worktree-copy` skip leaves: a guard asked only of the first would leave the second deleting a commit only
//!  the worktree's `HEAD` names.
//!  Every arm reads the worktree after the command, so a step that removed it fails here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const refused = runWrapped(fixture, repo, ['worktree', 'remove', '../topic']);
//! expect(refused.code).toBe(1); expect(exists(`${root}/topic/tracked.txt`)).toBe(true);
//! ```

/// Import the shared fixtures and bounded process helpers.
use super::support::{
    Fixture,
    Observed,
    fixture,
    git,
    repository,
    remove,
    run_wrapped,
    stderr_of,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  A repository and one linked worktree of it,
///  and a commit only that worktree's own state names.
/// Why:
///  The state every arm is about is one commit the worktree's detached `HEAD` and its reflog alone reach,
///  so the fixture makes it and answers its object name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { repo, worktree, commit } = aWorktreeWhoseHeadIsTheOnlyNameOfACommit('typed-git-work');
/// ```
struct FixtureWithStrandedCommit {
    /// The fixture folder that holds the repository.
    fixture: Fixture,
    /// The repository the command is run in.
    repo: PathBuf,
    /// The linked worktree the command removes.
    worktree: PathBuf,
    /// The commit nothing but the worktree names.
    commit: String,
}

/// What:
///  The fixture every arm here works on.
/// Why:
///  The repository is made with one tracked file and the worktree is detached onto a commit of its own,
///  which is the shape a person reaches by `git switch --detach` and a commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = aWorktreeWhoseHeadIsTheOnlyNameOfACommit('typed-git-work');
/// ```
fn a_worktree_whose_head_is_the_only_name_of_a_commit(name: &str) -> FixtureWithStrandedCommit {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = repository(&fixture, std::ffi::OsStr::new("repo"));
    std::fs::write(repo.join("tracked.txt"), b"tracked\n").expect("a tracked file");
    git(&fixture, repo.as_path(), &["add", "--", "tracked.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=tracked"],
    );
    // The worktree stands beside the repository, which is where a linked worktree of it belongs, and the command runs
    // in the repository with `../topic` as its operand.
    let worktree: PathBuf = fixture.root.join("topic");
    git(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            "../topic",
        ],
    );
    std::fs::write(worktree.join("tracked.txt"), b"a commit of this worktree's own\n")
        .expect("an edit to a tracked file");
    git(&fixture, worktree.as_path(), &["add", "--", "tracked.txt"]);
    git(
        &fixture,
        worktree.as_path(),
        &["commit", "--quiet", "--message=its own commit"],
    );
    let shown: Vec<u8> = git(&fixture, worktree.as_path(), &["rev-parse", "HEAD"]).stdout;
    let commit: String = String::from_utf8(shown)
        .expect("a printed object name")
        .trim()
        .to_owned();
    return FixtureWithStrandedCommit {
        fixture,
        repo,
        worktree,
        commit,
    };
}

/// What:
///  An unforced typed removal of a worktree whose own `HEAD` is the only name of a commit is refused,
///  the words name that commit and real Git's own forced command,
///  and the worktree with its commit is still there.
/// Why:
///  This is the route the decision calls the person's own,
///  and real Git answers it with 0 and deletes the commit.
#[test]
fn a_typed_unforced_removal_through_the_executable_keeps_git_work() {
    let made: FixtureWithStrandedCommit =
        a_worktree_whose_head_is_the_only_name_of_a_commit("binary-typed-git-work-refused");
    let observed: Observed = run_wrapped(
        &made.fixture,
        made.repo.as_path(),
        &["worktree", "remove", "../topic"],
    );
    let said: String = stderr_of(&observed);
    assert_eq!(
        observed.code,
        Some(1),
        "a refused removal ends in the refusal's own status: {said}"
    );
    assert!(
        said.contains(&made.commit[..12]),
        "the refusal names the commit: {said}"
    );
    assert!(
        said.contains("--force"),
        "the refusal names real Git's own forced command: {said}"
    );
    assert!(
        made.worktree.join("tracked.txt").is_file(),
        "the worktree and its commit are still there"
    );
    remove(&made.fixture);
}

/// What:
///  A removal that carries the copy skip keeps the Git work and says why,
///  and no removal of that spelling runs at all.
/// Why:
///  `--no-worktree-copy` is a control of this program and not of Git,
///  and a removal carrying it is one the copy run does not carry out.
///  Two measurements settle what happens there:
///  without the ask this route now makes, the command reached Git with the word in it and Git answered
///  `unknown option 'no-worktree-copy'` with status 129, so no removal ran;
///  with it, this program's own refusal answers first, in the words every removal of Git work prints.
///  Either way no commit is destroyed, which is what this control holds.
#[test]
fn a_removal_that_carries_the_copy_skip_keeps_git_work_and_names_it() {
    let made: FixtureWithStrandedCommit =
        a_worktree_whose_head_is_the_only_name_of_a_commit("binary-typed-git-work-skipped-copy");
    let observed: Observed = run_wrapped(
        &made.fixture,
        made.repo.as_path(),
        &["worktree", "remove", "--no-worktree-copy", "../topic"],
    );
    let said: String = stderr_of(&observed);
    assert_eq!(
        observed.code,
        Some(1),
        "the removal that carries the copy skip is refused: {said}"
    );
    assert!(
        said.contains(&made.commit[..12]),
        "the refusal names the commit: {said}"
    );
    assert!(
        made.worktree.join("tracked.txt").is_file(),
        "the worktree and its commit are still there"
    );
    remove(&made.fixture);
}

/// What:
///  Real Git's own forced removal, typed through the executable, goes through and takes the worktree.
/// Why:
///  `--force` is the instruction Git itself answers by deleting what it would keep,
///  so a wrapper that refused it would do more than real Git does,
///  and the person who means it would have no way at all.
#[test]
fn a_typed_forced_removal_through_the_executable_is_real_gits() {
    let made: FixtureWithStrandedCommit =
        a_worktree_whose_head_is_the_only_name_of_a_commit("binary-typed-git-work-forced");
    let worktree: &Path = made.worktree.as_path();
    let observed: Observed = run_wrapped(
        &made.fixture,
        made.repo.as_path(),
        &["worktree", "remove", "--force", "../topic"],
    );
    assert_eq!(
        observed.code,
        Some(0),
        "real Git's own forced removal ends well: {}",
        stderr_of(&observed)
    );
    assert!(
        !worktree.exists(),
        "the forced removal took the worktree, as real Git does"
    );
    remove(&made.fixture);
}
