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
//!  `--no-worktree-copy` skip leaves:
//!  a guard asked only of the first would leave the second deleting a commit only
//!  the worktree's `HEAD` names.
//!  Every arm reads the worktree after the command,
//!  so a step that removed it fails here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const refused = runWrapped(fixture, repo, ['worktree', 'remove', '../topic']);
//! expect(refused.code).toBe(1); expect(exists(`${root}/topic/tracked.txt`)).toBe(true);
//! ```

use crate::support_fixture_directories::{
    fixture,
    remove,
};
/// Import the shared fixtures and bounded process helpers.
use crate::support_fixture_service::Fixture;
use crate::support_observation::Observed;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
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
        &["worktree", "add", "--quiet", "--detach", "../topic"],
    );
    std::fs::write(
        worktree.join("tracked.txt"),
        b"a commit of this worktree's own\n",
    )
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
    assert_eq!(
        said.matches("keeps Git work that a removal would destroy")
            .count(),
        1,
        "only the final answer tells the person whether forcing would discard work: {said}"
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
///  without the ask this route now makes,
///  the command reached Git with the word in it and Git answered
///  `unknown option 'no-worktree-copy'` with status 129,
///  so no removal ran;
///  with it,
///  this program's own refusal answers first,
///  in the words every removal of Git work prints.
///  Either way no commit is destroyed,
///  which is what this control holds.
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
    assert_eq!(
        said.matches("keeps Git work that a removal would destroy")
            .count(),
        1,
        "only the final answer tells the person whether forcing would discard work: {said}"
    );
    assert!(
        made.worktree.join("tracked.txt").is_file(),
        "the worktree and its commit are still there"
    );
    remove(&made.fixture);
}

/// What:
///  A repository and the two worktrees of it this state needs through the built executable:
///  an outer one,
///  and one this repository registers inside it,
///  whose only work is a plain edit of a tracked file.
/// Why:
///  The state a real run met on 2026-12-07 is this one,
///  and every arm below runs the command a person types,
///  so the words and the status they read are the program's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = { fixture, repo, outer, nested };
/// ```
struct AnOuterWorktreeHoldingARegisteredOne {
    /// The fixture folder that holds the repository.
    fixture: Fixture,
    /// The repository the command is run in,
    /// which is its main checkout.
    repo: PathBuf,
    /// The worktree the command names.
    outer: PathBuf,
    /// The worktree this repository registers inside `outer`.
    nested: PathBuf,
}

/// What:
///  The fixture the three arms below work on.
/// Why:
///  The nested folder is ignored by the repository,
///  which is how this repository ignores `.claude/`,
///  so real Git's own cleanliness proof reads the outer worktree as clean,
///  and its removal takes the nested one without a word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = anOuterWorktreeHoldingARegisteredOne('binary-removal-inside');
/// ```
fn an_outer_worktree_holding_a_registered_one(name: &str) -> AnOuterWorktreeHoldingARegisteredOne {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = repository(&fixture, std::ffi::OsStr::new("repo"));
    std::fs::write(repo.join("tracked.txt"), b"one\n").expect("a tracked file");
    std::fs::write(repo.join(".gitignore"), b"/.claude/\n").expect("the ignore rule of .claude");
    git(
        &fixture,
        repo.as_path(),
        &["add", "--", ".gitignore", "tracked.txt"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=tracked"],
    );
    let outer: PathBuf = fixture.root.join("outer");
    git(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "--detach", "../outer"],
    );
    std::fs::create_dir_all(outer.join(".claude/worktrees")).expect("the ignored folder");
    // The nested worktree stands inside the outer one, and it is named absolutely because the command runs in the
    // repository's own checkout.
    let nested: PathBuf = outer.join(".claude/worktrees/nested");
    git(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            nested.to_str().expect("utf8"),
        ],
    );
    std::fs::write(nested.join("tracked.txt"), b"one\na nested edit\n").expect("a tracked edit");
    return AnOuterWorktreeHoldingARegisteredOne {
        fixture,
        repo,
        outer,
        nested,
    };
}

/// What:
///  An unforced typed removal of an outer worktree holding a registered one is refused,
///  both worktrees are still listed,
///  and the nested worktree's tracked edit still holds its bytes.
/// Why:
///  This is the spelling a real run met on 2026-12-07:
///  `git worktree remove --no-force <outer>` answered 0 and took the nested worktree,
///  whose tracked edit and registration then went with nothing to find them by.
#[test]
fn a_no_force_removal_of_an_outer_worktree_holding_a_registered_one_is_refused() {
    let made: AnOuterWorktreeHoldingARegisteredOne =
        an_outer_worktree_holding_a_registered_one("binary-removal-inside-no-force");
    let observed: Observed = run_wrapped(
        &made.fixture,
        made.repo.as_path(),
        &["worktree", "remove", "--no-force", "../outer"],
    );
    let said: String = stderr_of(&observed);
    assert_eq!(
        observed.code,
        Some(1),
        "the unforced removal is refused: {said}"
    );
    assert!(
        said.contains("another worktree this repository registers is inside it"),
        "the refusal names the worktree inside: {said}"
    );
    let listed: String =
        String::from_utf8(git(&made.fixture, made.repo.as_path(), &["worktree", "list"]).stdout)
            .expect("the listing Git prints");
    assert!(
        listed.contains(made.outer.to_str().expect("utf8")),
        "the worktree the command names is still listed: {listed}"
    );
    assert!(
        listed.contains(made.nested.to_str().expect("utf8")),
        "the worktree inside it is still listed: {listed}"
    );
    assert_eq!(
        String::from_utf8(
            std::fs::read(made.nested.join("tracked.txt")).expect("the tracked edit")
        )
        .expect("the bytes of the tracked edit"),
        "one\na nested edit\n",
        "the nested worktree's tracked edit still holds its bytes"
    );
    remove(&made.fixture);
}

/// What:
///  A removal that carries the copy skip in global position keeps the outer worktree,
///  and says in the planned route's words why.
/// Why:
///  The skip is read where Git reads a global option,
///  so the copy run never carries the command,
///  and the planner handed it to real Git as it stood:
///  measured on the release of 2026-12-07 (0.6.1-alpha.67),
///  `git --no-worktree-copy worktree remove --no-force <outer>` answered 0,
///  and it took the nested worktree with the outer one,
///  leaving its registration `prunable`
///  (`20-probe-the-copy-skip-typed-in-global-position.log`).
#[test]
fn a_removal_with_the_copy_skip_in_global_position_keeps_a_registered_worktree_inside() {
    let made: AnOuterWorktreeHoldingARegisteredOne =
        an_outer_worktree_holding_a_registered_one("binary-removal-inside-global-skip");
    let observed: Observed = run_wrapped(
        &made.fixture,
        made.repo.as_path(),
        &[
            "--no-worktree-copy",
            "worktree",
            "remove",
            "--no-force",
            "../outer",
        ],
    );
    let said: String = stderr_of(&observed);
    assert_eq!(
        observed.code,
        Some(1),
        "the removal that carries the skip is refused: {said}"
    );
    assert!(
        said.contains("another worktree this repository registers is inside it"),
        "the refusal names the worktree inside: {said}"
    );
    assert!(
        made.outer.join("tracked.txt").is_file() && made.nested.join("tracked.txt").is_file(),
        "both worktrees are still there"
    );
    remove(&made.fixture);
}

/// What:
///  A removal that carries `--force` still goes through the executable and takes the worktree.
/// Why:
///  `--force` is the instruction real Git itself answers by deleting what it would keep,
///  and the owner's amendment of 2026-12-07 says a nested worktree is that person's to delete.
#[test]
fn a_typed_forced_removal_of_an_outer_worktree_holding_a_registered_one_is_real_gits() {
    let made: AnOuterWorktreeHoldingARegisteredOne =
        an_outer_worktree_holding_a_registered_one("binary-removal-inside-forced");
    let observed: Observed = run_wrapped(
        &made.fixture,
        made.repo.as_path(),
        &["worktree", "remove", "--force", "../outer"],
    );
    assert_eq!(
        observed.code,
        Some(0),
        "real Git's own forced removal ends well: {}",
        stderr_of(&observed)
    );
    assert!(
        !made.outer.exists(),
        "the forced removal took the worktree, as real Git does"
    );
    remove(&made.fixture);
}

/// What:
///  The ordinary spelling `git worktree remove <outer>` answers as it did before this round:
///  it is refused in the words the planned route prints,
///  and both worktrees stay.
/// Why:
///  The planned route already asked the question,
///  so this arm pins that the words and the status a person reads there did not move.
#[test]
fn the_ordinary_spelling_of_a_removal_of_an_outer_worktree_holding_a_registered_one_is_refused() {
    let made: AnOuterWorktreeHoldingARegisteredOne =
        an_outer_worktree_holding_a_registered_one("binary-removal-inside-ordinary");
    let observed: Observed = run_wrapped(
        &made.fixture,
        made.repo.as_path(),
        &["worktree", "remove", "../outer"],
    );
    let said: String = stderr_of(&observed);
    assert_eq!(
        observed.code,
        Some(1),
        "the ordinary removal is refused: {said}"
    );
    assert!(
        said.contains("another worktree this repository registers is inside it"),
        "the refusal names the worktree inside: {said}"
    );
    assert!(
        made.outer.join("tracked.txt").is_file() && made.nested.join("tracked.txt").is_file(),
        "both worktrees are still there"
    );
    remove(&made.fixture);
}

/// What:
///  Real Git's own forced removal,
///  typed through the executable,
///  goes through and takes the worktree.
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

/// What:
///  A registration keeping a submodule repository stops the command and gives the person one refusal.
/// Why:
///  A check that prints the refusal itself reports it twice and can give advice even after a concurrent removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const modules = putSubmoduleRepositoryBesideRegistration();
/// expect(removeWorktree().stderr.matchAll(reason)).toHaveLength(1);
/// expect(exists(modules)).toBe(true);
/// ```
#[test]
fn a_submodule_repository_in_the_registration_is_reported_once_and_kept() {
    let fixture: Fixture = fixture("binary-typed-registered-submodule");
    let repo: PathBuf = repository(&fixture, std::ffi::OsStr::new("repo"));
    std::fs::write(repo.join("tracked.txt"), b"one\n").expect("a tracked file");
    git(&fixture, &repo, &["add", "--", "tracked.txt"]);
    git(&fixture, &repo, &["commit", "--quiet", "--message=tracked"]);
    git(
        &fixture,
        &repo,
        &["worktree", "add", "--quiet", "--detach", "../topic"],
    );
    let topic: PathBuf = fixture.root.join("topic");
    let registration: String =
        String::from_utf8(git(&fixture, &topic, &["rev-parse", "--absolute-git-dir"]).stdout)
            .expect("the fixture's Git directory");
    let modules: PathBuf = Path::new(registration.trim_end()).join("modules");
    let submodule: PathBuf = modules.join("library");
    std::fs::create_dir_all(&submodule).expect("registration holds a submodule");
    git(&fixture, &submodule, &["init", "--quiet", "--bare"]);
    let observed: Observed = run_wrapped(&fixture, &repo, &["worktree", "remove", "../topic"]);
    let said: String = stderr_of(&observed);
    // Git owns an ordinary directory. A subvolume reaches the wrapper's separate check before a destroy.
    assert_eq!(observed.code, Some(128), "{said}");
    assert_eq!(
        said.matches("working trees containing submodules cannot be moved or removed")
            .count(),
        1,
        "Git reports the refusal once: {said}",
    );
    assert!(topic.join("tracked.txt").is_file());
    assert!(submodule.join("HEAD").is_file());
    remove(&fixture);
}
