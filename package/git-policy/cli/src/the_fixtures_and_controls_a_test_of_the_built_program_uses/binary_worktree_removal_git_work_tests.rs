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
//!  a guard asked only of the first would leave the second deleting a commit only the worktree's `HEAD` names.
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
// What:     `spawn_owned_quiet` starts a helper in a process group of its own, with its streams on the null device,
//           and hands that group to the test thread's fixtures.
// Why:      the helper this control stands in the worktree must be ended however the control ends,
//           and it must hold none of this run's output open.
//
// In TS you'd write (pseudocode):
// ```ts
// import { spawnOwnedQuiet } from './disposable_test_folders';
// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::spawn_owned_quiet;
// What:     `wait_within` waits for a child with a ceiling of its own.
// Why:      a helper this control killed is reaped under a bound, never left to a wait with no end.
//
// In TS you'd write (pseudocode):
// ```ts
// import { waitWithin } from './child_waited_for_within_a_ceiling';
// ```
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use std::path::{
    Path,
    PathBuf,
};
// What:     `Child` is a running process, and `Command` is the line that starts one.
// Why:      the helper standing in the worktree is a `sleep` this control starts and then ends by its own handle.
//
// In TS you'd write (pseudocode):
// ```ts
// import { type ChildProcess, spawn } from 'node:child_process';
// ```
use std::process::{
    Child,
    Command,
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
///  the command reached Git with the word in it and Git answered `unknown option 'no-worktree-copy'` with status 129,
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

/// What:
///  A repository and one clean linked worktree of it,
///  with a process this control starts standing inside that worktree.
/// Why:
///  The working process is a question the planned route asks before anything is handed to Git,
///  and real Git's own unforced removal would take the folder out from under it;
///  the fixture lets both spellings be asked that question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = aWorktreeWithAProcessWorkingInIt('binary-removal-process');
/// ```
struct AWorktreeWithAProcessWorkingInIt {
    /// The fixture folder that holds the repository.
    fixture: Fixture,
    /// The repository the command is run in.
    repo: PathBuf,
    /// The worktree the command names.
    outer: PathBuf,
}

/// What:
///  The fixture the process question runs on.
/// Why:
///  The worktree holds only its tracked file,
///  so no other refusal of the planned route can be the reason its removal is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = aWorktreeWithAProcessWorkingInIt('binary-removal-process');
/// ```
fn a_worktree_with_a_process_working_in_it(name: &str) -> AWorktreeWithAProcessWorkingInIt {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = repository(&fixture, std::ffi::OsStr::new("repo"));
    std::fs::write(repo.join("tracked.txt"), b"one\n").expect("a tracked file");
    git(&fixture, repo.as_path(), &["add", "--", "tracked.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=tracked"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "--detach", "../outer"],
    );
    let outer: PathBuf = fixture.root.join("outer");
    return AWorktreeWithAProcessWorkingInIt {
        fixture,
        repo,
        outer,
    };
}

/// What:
///  The two unforced spellings of a removal refuse the same working process with the same words,
///  and both leave the worktree standing.
/// Why:
///  `--no-force` is Git's reset of the force count to zero,
///  so it is the same unforced removal as the plain spelling
///  and must reach every question the plain spelling reaches;
///  a spelling handled by another route asked only two of them and let real Git remove a worktree
///  whose folder a process was working in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plain = runWrapped(fixture, repo, ['worktree', 'remove', '../outer']);
/// const noForce = runWrapped(fixture, repo, ['worktree', 'remove', '--no-force', '../outer']);
/// expect(noForce).toEqual(plain); expect(exists(`${outer}/tracked.txt`)).toBe(true);
/// ```
#[test]
fn a_no_force_removal_asks_every_question_a_plain_removal_asks() {
    let made: AWorktreeWithAProcessWorkingInIt =
        a_worktree_with_a_process_working_in_it("binary-removal-process-no-force");
    // What: the helper process, standing inside the worktree the commands name.
    // Why:  a readable working folder there is the answer the process walk reports as working inside.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const helper = spawn('sleep', ['60'], { cwd: outer });
    // ```
    let mut helper: Command = Command::new("sleep");
    helper.arg("60").current_dir(made.outer.as_path());
    // What: the running helper, owned by this test thread through `spawn_owned_quiet`.
    // Why:  the control ends it by this handle and the test thread's fixtures end it if a later assertion panics.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = await spawnOwnedQuiet(helper);
    // ```
    let mut child: Child =
        spawn_owned_quiet(&mut helper).expect("a helper standing in the worktree");
    let plain: Observed = run_wrapped(
        &made.fixture,
        made.repo.as_path(),
        &["worktree", "remove", "../outer"],
    );
    let plain_said: String = stderr_of(&plain);
    assert_eq!(
        plain.code,
        Some(1),
        "the plain spelling refuses a process working in the worktree: {plain_said}"
    );
    assert!(
        plain_said.contains(format!("process {} is working in it", child.id()).as_str()),
        "the refusal names the process working in the worktree: {plain_said}"
    );
    assert!(
        made.outer.join("tracked.txt").is_file(),
        "the plain spelling leaves the worktree standing"
    );
    let no_force: Observed = run_wrapped(
        &made.fixture,
        made.repo.as_path(),
        &["worktree", "remove", "--no-force", "../outer"],
    );
    let no_force_said: String = stderr_of(&no_force);
    assert_eq!(
        no_force.code,
        Some(1),
        "the --no-force spelling refuses the same working process: {no_force_said}"
    );
    assert_eq!(
        no_force_said, plain_said,
        "the two spellings print the same refusal for the same question"
    );
    assert!(
        made.outer.join("tracked.txt").is_file(),
        "the --no-force spelling leaves the worktree standing"
    );
    // What: the helper this control started, ended by its own handle.
    // Why:  no child outlives the control that started it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child.kill(); await waitWithin(child, REAPING);
    // ```
    let _ended = child.kill();
    let _reaped = wait_within(child, crate::support_observation_bound::REAPING)
        .expect("the killed helper is reaped");
    remove(&made.fixture);
}

/// What:
///  How many programs stand in the worktree of the control below:
///  one more than a refusal's sentence names.
/// Why:
///  The bound is private to the library (`SHARED_PROGRAMS_NAMED`,
///  which this test target cannot read),
///  and one program over it is the fewest for which a command of the named ones alone leaves one out.
///  The control asserts "and 1 more",
///  so a changed bound fails it rather than emptying it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROGRAMS_IN_THE_WORKTREE = 6;
/// ```
const PROGRAMS_IN_THE_WORKTREE: usize = 6;

/// What:
///  A removal refused for one program more than a message names puts the number of every one of them
///  in the `ps` command it prints.
/// Why:
///  A person has to end all of them or leave the worktree,
///  and the typed removal writes their complete list nowhere else,
///  so a number the command leaves out is a program the person cannot find.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const helpers = range(PROGRAMS_IN_THE_WORKTREE).map(() => spawn('sleep', ['60'], { cwd: outer }));
/// const run = runWrapped(fixture, repo, ['worktree', 'remove', '../outer']);
/// expect(numbersInThePsCommand(run.stderr)).toEqual(helpers.map((helper) => helper.pid));
/// ```
#[test]
fn a_refused_removal_puts_every_working_process_in_its_ps_command() {
    let made: AWorktreeWithAProcessWorkingInIt =
        a_worktree_with_a_process_working_in_it("binary-removal-process-more-than-named");
    // What: one more helper than a message names, each standing inside the worktree.
    // Why:  that is the fewest programs for which a command of the named ones alone leaves one out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const children = range(PROGRAMS_IN_THE_WORKTREE).map(() => spawn('sleep', ['60'], { cwd: outer }));
    // ```
    let mut children: Vec<Child> = Vec::new();
    for _number in 0..PROGRAMS_IN_THE_WORKTREE {
        let mut helper: Command = Command::new("sleep");
        helper.arg("60").current_dir(made.outer.as_path());
        children.push(spawn_owned_quiet(&mut helper).expect("a helper standing in the worktree"));
    }
    let refused: Observed = run_wrapped(
        &made.fixture,
        made.repo.as_path(),
        &["worktree", "remove", "../outer"],
    );
    let said: String = stderr_of(&refused);
    assert_eq!(refused.code, Some(1), "the removal is refused: {said}");
    // What: the numbers between `ps --pid ` and the next space, sorted.
    // Why:  the order is the process table's and is no part of what is asked here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const printed = said.split('`ps --pid ')[1].split(' ')[0].split(',').map(Number).sort();
    // ```
    let (_before, command) = said
        .split_once("`ps --pid ")
        .expect("the refusal prints a ps command");
    let (numbers, _after) = command.split_once(' ').expect("the numbers end");
    let mut printed: Vec<u32> = numbers
        .split(',')
        .map(|number| return number.parse::<u32>().expect("a process number"))
        .collect();
    printed.sort_unstable();
    let mut started: Vec<u32> = children.iter().map(Child::id).collect();
    started.sort_unstable();
    assert_eq!(
        printed, started,
        "every working process is in the command: {said}"
    );
    assert!(
        said.contains(", and 1 more are working in it"),
        "the sentence names the bound and counts the rest: {said}"
    );
    assert!(
        made.outer.join("tracked.txt").is_file(),
        "the refused removal leaves the worktree standing"
    );
    for mut child in children {
        let _ended = child.kill();
        let _reaped = wait_within(child, crate::support_observation_bound::REAPING)
            .expect("the killed helper is reaped");
    }
    remove(&made.fixture);
}

/// What:
///  A worktree this repository registers inside the one removed keeps the outer one in both spellings,
///  and the two spellings print the same refusal.
/// Why:
///  The control the brief names:
///  the same outer worktree with a registered worktree inside it is removed once with `--no-force`
///  and once without it,
///  and both removals are refused with both worktrees and the nested tracked edit kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const words of [[], ['--no-force']]) {
///   const run = runWrapped(fixture, repo, ['worktree', 'remove', ...words, '../outer']);
///   expect(run.code).toBe(1); expect(exists(`${nested}/tracked.txt`)).toBe(true);
/// }
/// ```
#[test]
fn a_worktree_inside_keeps_the_outer_one_with_and_without_the_word() {
    let made: AnOuterWorktreeHoldingARegisteredOne =
        an_outer_worktree_holding_a_registered_one("binary-removal-inside-both-spellings");
    let plain: Observed = run_wrapped(
        &made.fixture,
        made.repo.as_path(),
        &["worktree", "remove", "../outer"],
    );
    let plain_said: String = stderr_of(&plain);
    assert_eq!(
        plain.code,
        Some(1),
        "the plain spelling is refused for the worktree inside: {plain_said}"
    );
    assert!(
        made.outer.join("tracked.txt").is_file() && made.nested.join("tracked.txt").is_file(),
        "both worktrees stand after the plain spelling"
    );
    let no_force: Observed = run_wrapped(
        &made.fixture,
        made.repo.as_path(),
        &["worktree", "remove", "--no-force", "../outer"],
    );
    let no_force_said: String = stderr_of(&no_force);
    assert_eq!(
        no_force.code,
        Some(1),
        "the --no-force spelling is refused for the worktree inside: {no_force_said}"
    );
    assert_eq!(
        no_force_said, plain_said,
        "the two spellings print the same refusal for the worktree inside"
    );
    let listed: String =
        String::from_utf8(git(&made.fixture, made.repo.as_path(), &["worktree", "list"]).stdout)
            .expect("the listing Git prints");
    assert!(
        listed.contains(made.outer.to_str().expect("utf8")),
        "the worktree the commands name is still listed: {listed}"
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
///  A later `--force` after `--no-force` counts as one force and takes the outer worktree,
///  while a `--no-force` after `--force` resets the count to none and keeps it.
/// Why:
///  Git's parser adds one for each `--force` and resets the count to zero for `--no-force`,
///  so a reader that ignored the order would treat both lines as the same removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runWrapped(..., ['--no-force', '--force', '../outer']).code).toBe(0);
/// expect(runWrapped(..., ['--force', '--no-force', '../outer']).code).toBe(1);
/// ```
#[test]
fn a_later_force_means_one_force_and_a_later_no_force_resets_it() {
    let taken: AnOuterWorktreeHoldingARegisteredOne =
        an_outer_worktree_holding_a_registered_one("binary-removal-inside-later-force");
    let observed: Observed = run_wrapped(
        &taken.fixture,
        taken.repo.as_path(),
        &["worktree", "remove", "--no-force", "--force", "../outer"],
    );
    assert_eq!(
        observed.code,
        Some(0),
        "a later --force after --no-force is one force and real Git's forced removal ends well: {}",
        stderr_of(&observed)
    );
    assert!(
        !taken.outer.exists(),
        "the later --force takes the worktree, as real Git does"
    );
    remove(&taken.fixture);
    let kept: AnOuterWorktreeHoldingARegisteredOne =
        an_outer_worktree_holding_a_registered_one("binary-removal-inside-later-no-force");
    let reset: Observed = run_wrapped(
        &kept.fixture,
        kept.repo.as_path(),
        &["worktree", "remove", "--force", "--no-force", "../outer"],
    );
    let said: String = stderr_of(&reset);
    assert_eq!(
        reset.code,
        Some(1),
        "a later --no-force resets the count to none and the worktree inside keeps the outer one: {said}"
    );
    assert!(
        said.contains("another worktree this repository registers is inside it"),
        "the refusal names the worktree inside: {said}"
    );
    assert!(
        kept.outer.join("tracked.txt").is_file() && kept.nested.join("tracked.txt").is_file(),
        "both worktrees stand after the reset"
    );
    remove(&kept.fixture);
}

/// What:
///  A locked worktree goes with two forces and not with one,
///  in every two-force spelling Git accepts.
/// Why:
///  Git refuses a locked worktree at one force and removes it at two (`if (force < 2)` in `builtin/worktree.c`),
///  so a plan that swallowed the second force as one would change what the command means.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const words of [['-f', '-f'], ['--force', '--force'], ['-ff']]) {
///   expect(runWrapped(fixture, repo, ['worktree', 'remove', ...words, '../topic']).code).toBe(0);
/// }
/// ```
#[test]
fn a_locked_worktree_needs_both_forces() {
    let one: Fixture = fixture("binary-locked-one-force");
    let one_repo: PathBuf = repository(&one, std::ffi::OsStr::new("repo"));
    std::fs::write(one_repo.join("tracked.txt"), b"one\n").expect("a tracked file");
    git(&one, one_repo.as_path(), &["add", "--", "tracked.txt"]);
    git(
        &one,
        one_repo.as_path(),
        &["commit", "--quiet", "--message=tracked"],
    );
    git(
        &one,
        one_repo.as_path(),
        &["worktree", "add", "--quiet", "--detach", "../topic"],
    );
    git(&one, one_repo.as_path(), &["worktree", "lock", "../topic"]);
    let one_topic: PathBuf = one.root.join("topic");
    let refused: Observed = run_wrapped(
        &one,
        one_repo.as_path(),
        &["worktree", "remove", "--force", "../topic"],
    );
    assert_ne!(
        refused.code,
        Some(0),
        "one force leaves a locked worktree alone: {}",
        stderr_of(&refused)
    );
    assert!(
        one_topic.join("tracked.txt").is_file(),
        "the locked worktree stands after one force"
    );
    remove(&one);
    for (index, words) in [vec!["-f", "-f"], vec!["--force", "--force"], vec!["-ff"]]
        .into_iter()
        .enumerate()
    {
        let name: String = format!("binary-locked-two-forces-{index}");
        let fixture: Fixture = fixture(name.as_str());
        let repo: PathBuf = repository(&fixture, std::ffi::OsStr::new("repo"));
        std::fs::write(repo.join("tracked.txt"), b"one\n").expect("a tracked file");
        git(&fixture, repo.as_path(), &["add", "--", "tracked.txt"]);
        git(
            &fixture,
            repo.as_path(),
            &["commit", "--quiet", "--message=tracked"],
        );
        git(
            &fixture,
            repo.as_path(),
            &["worktree", "add", "--quiet", "--detach", "../topic"],
        );
        git(&fixture, repo.as_path(), &["worktree", "lock", "../topic"]);
        let topic: PathBuf = fixture.root.join("topic");
        let mut arguments: Vec<&str> = vec!["worktree", "remove"];
        arguments.extend(words.iter().copied());
        arguments.push("../topic");
        let removed: Observed = run_wrapped(&fixture, repo.as_path(), arguments.as_slice());
        assert_eq!(
            removed.code,
            Some(0),
            "{words:?} are two forces and take the locked worktree: {}",
            stderr_of(&removed)
        );
        assert!(
            !topic.exists(),
            "{words:?} took the locked worktree, as real Git does"
        );
        remove(&fixture);
    }
}

/// What:
///  A repository with one committed file and a linked worktree Git registered without a checkout,
///  so its folder holds only its own `.git` file and its registration holds no index.
/// Why:
///  Issue 7002 met this state in a repository whose branch holds a committed file,
///  and real Git compares the missing index with that tree and refuses it as if every file were deleted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = aCutOffAddOfARepoWithACommittedFile('cut-off');
/// ```
struct ACutOffAddOfARepoWithACommittedFile {
    /// The fixture folder that holds the repository and the worktree.
    fixture: Fixture,
    /// The repository the command is run in.
    repo: PathBuf,
    /// The linked worktree Git registered without a checkout.
    slot: PathBuf,
    /// The repository's common Git directory.
    common: PathBuf,
    /// The worktree's own Git directory.
    admin: PathBuf,
}

/// What:
///  The fixture every cut-off control here works on.
/// Why:
///  The repository holds a committed file so real Git's own removal would report the missing index,
///  and the worktree's add never checked out or wrote an index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aCutOffAddOfARepoWithACommittedFile(name: string): ACutOffAddOfARepoWithACommittedFile;
/// ```
fn a_cut_off_add_of_a_repo_with_a_committed_file(
    name: &str
) -> ACutOffAddOfARepoWithACommittedFile {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = repository(&fixture, std::ffi::OsStr::new("repo"));
    std::fs::write(repo.join("tracked.txt"), b"tracked\n").expect("a tracked file");
    git(&fixture, repo.as_path(), &["add", "--", "tracked.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=tracked",
            "--",
            "tracked.txt",
        ],
    );
    git(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--no-checkout",
            "-b",
            "side",
            "../slot",
        ],
    );
    let slot: PathBuf = fixture.root.join("slot");
    let common: PathBuf =
        std::fs::canonicalize(repo.join(".git")).expect("the common Git directory");
    let admin: PathBuf = common.join("worktrees").join("slot");
    return ACutOffAddOfARepoWithACommittedFile {
        fixture,
        repo,
        slot,
        common,
        admin,
    };
}

/// What:
///  A registered worktree whose add was cut off before its index was written,
///  and whose folder holds nothing but its own `.git` file,
///  is removed by an unforced typed `git worktree remove`,
///  and its branch stays.
/// Why:
///  This is issue 7002:
///  the index was never written,
///  the folder held only `.git`,
///  and the wrapper refused the plain removal until somebody used force.
#[test]
fn a_cut_off_adds_worktree_holding_only_its_git_file_is_removed_and_its_branch_stays() {
    let made: ACutOffAddOfARepoWithACommittedFile =
        a_cut_off_add_of_a_repo_with_a_committed_file("binary-removal-of-cut-off-add");
    assert!(
        made.slot.join(".git").is_file(),
        "Git wrote the worktree's pointer"
    );
    assert!(
        !made.admin.join("index").exists(),
        "the checkout that writes the index never ran"
    );
    let removed: Observed = run_wrapped(
        &made.fixture,
        made.repo.as_path(),
        &["worktree", "remove", "../slot"],
    );
    assert_eq!(
        removed.code,
        Some(0),
        "a folder holding only its own .git file is removed: {}",
        stderr_of(&removed)
    );
    assert!(
        !made.slot.exists(),
        "the worktree folder is gone after the removal"
    );
    assert!(!made.admin.exists(), "its registration is gone too");
    let branches: Vec<u8> = git(
        &made.fixture,
        made.repo.as_path(),
        &["branch", "--list", "side"],
    )
    .stdout;
    assert!(
        String::from_utf8_lossy(branches.as_slice()).contains("side"),
        "the branch stays after the removal: {}",
        String::from_utf8_lossy(branches.as_slice())
    );
    remove(&made.fixture);
}

/// What:
///  One file of any kind beside the `.git` file keeps the worktree,
///  and the refusal names that file.
/// Why:
///  A folder that holds a person's file is not the underlay an interrupted add leaves,
///  so the removal still refuses and tells the person which file stands in the way.
#[test]
fn a_file_beside_a_cut_off_adds_git_file_keeps_the_worktree_and_is_named() {
    let made: ACutOffAddOfARepoWithACommittedFile =
        a_cut_off_add_of_a_repo_with_a_committed_file("binary-removal-of-file-beside-cut-off-add");
    std::fs::write(made.slot.join("notes.txt").as_path(), b"a person's note\n")
        .expect("a file beside the pointer");
    let refused: Observed = run_wrapped(
        &made.fixture,
        made.repo.as_path(),
        &["worktree", "remove", "../slot"],
    );
    let said: String = stderr_of(&refused);
    assert_eq!(
        refused.code,
        Some(1),
        "a file beside the pointer keeps the worktree: {said}"
    );
    assert!(
        said.contains("notes.txt"),
        "the refusal names the file in the folder: {said}"
    );
    assert!(
        made.slot.join("notes.txt").is_file(),
        "the person's file is still there"
    );
    assert!(
        made.admin.exists(),
        "the registration still stands after the refusal"
    );
    remove(&made.fixture);
}

/// The nonce the managed lock and binding of these controls share.
const MANAGED_LOCK_NONCE: &str = "9f2c41d7b0a34e6c8f5d1a2b3c4d5e6f";

/// What:
///  Plant the wrapper's binding record and its managed Git lock on a cut-off add's registration.
/// Why:
///  The managed add writes both before the fork is killed (issue 7002),
///  and a removal must serve that registration although the wrapper's own lock stands on it.
fn plant_a_managed_lock_and_binding(
    made: &ACutOffAddOfARepoWithACommittedFile,
    phase: git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::Phase,
) {
    use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::{
        DatasetGuid,
        RequestNonce,
    };
    use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::{
        BindingRecord,
        FolderIdentity,
        Request,
        lock_file_bytes,
        open_or_create_home,
        write_binding,
    };
    use std::os::unix::ffi::OsStrExt as _;
    fn path_bytes(path: &Path) -> Vec<u8> {
        return path.as_os_str().as_bytes().to_vec();
    }
    let nonce: RequestNonce =
        RequestNonce::parse(MANAGED_LOCK_NONCE).expect("the fixture nonce reads");
    let guid: DatasetGuid = DatasetGuid::parse("1").expect("a canonical GUID");
    let cloned: bool = phase
        == git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::Phase::Cloned;
    let record: BindingRecord = BindingRecord {
        claim: 1,
        nonce: nonce.clone(),
        request: Request::detached(),
        phase,
        settle_reason: None,
        checkout_dataset: String::from("pool/checkout"),
        checkout_dataset_guid: guid,
        repository: path_bytes(made.common.as_path()),
        repository_identity: FolderIdentity::of_folder(made.common.as_path())
            .expect("the common directory's identity reads"),
        slot: path_bytes(made.slot.as_path()),
        slot_identity: Some(
            FolderIdentity::of_folder(made.slot.as_path()).expect("the slot's identity reads"),
        ),
        registration: Some(path_bytes(made.admin.as_path())),
        registration_identity: Some(
            FolderIdentity::of_folder(made.admin.as_path())
                .expect("the registration's identity reads"),
        ),
        pool: String::from("pool"),
        pool_guid: guid,
        origin_snapshot: String::from("pool/checkout@origin"),
        origin_snapshot_guid: cloned.then_some(guid),
        origin_snapshot_createtxg: cloned.then_some(1),
        origin_dataset: cloned.then(|| return String::from("pool/checkout")),
        origin_dataset_guid: cloned.then_some(guid),
        clone_dataset: String::from("pool/clones/slot"),
        clone_guid: cloned.then_some(guid),
        clone_createtxg: cloned.then_some(1),
        pointer: Some(std::fs::read(made.slot.join(".git")).expect("the pointer reads")),
    };
    let home: std::fs::File =
        open_or_create_home(made.common.as_path()).expect("the record home opens");
    write_binding(&home, "slot", &record).expect("the binding is written");
    std::fs::write(made.admin.join("locked").as_path(), lock_file_bytes(&nonce))
        .expect("the managed lock is written");
}

/// What:
///  A cut-off add whose registration holds the wrapper's managed lock is removed before the clone is made,
///  and its branch stays.
/// Why:
///  The fork killed after Git registered the worktree leaves the wrapper's lock on the registration,
///  and linear Git refuses it as locked;
///  the removal serves the exact cut-off shape without force.
#[test]
fn a_cut_off_add_with_the_wrappers_managed_lock_is_removed_before_the_clone() {
    let made: ACutOffAddOfARepoWithACommittedFile = a_cut_off_add_of_a_repo_with_a_committed_file(
        "binary-removal-of-locked-cut-off-before-clone",
    );
    plant_a_managed_lock_and_binding(
        &made,
        git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::Phase::Registered,
    );
    let removed: Observed = run_wrapped(
        &made.fixture,
        made.repo.as_path(),
        &["worktree", "remove", "../slot"],
    );
    assert_eq!(
        removed.code,
        Some(0),
        "the locked cut-off add is removed: {}",
        stderr_of(&removed)
    );
    assert!(!made.slot.exists(), "the worktree folder is gone");
    assert!(!made.admin.exists(), "its registration is gone too");
    let branches: Vec<u8> = git(
        &made.fixture,
        made.repo.as_path(),
        &["branch", "--list", "side"],
    )
    .stdout;
    assert!(
        String::from_utf8_lossy(branches.as_slice()).contains("side"),
        "the branch stays after the removal: {}",
        String::from_utf8_lossy(branches.as_slice())
    );
    remove(&made.fixture);
}

/// What:
///  A cut-off add whose clone was made is kept by a removal without a force,
///  with its registration and its branch.
/// Why:
///  The clone is unmounted,
///  so nothing reads whether it holds files the removal would destroy,
///  and such a removal is refused until one force is given
///  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
///  "An unforced removal of an unmounted clone refuses").
///  Removing the folder alone would leave the clone in the pool with no worktree that names it.
#[test]
fn a_cut_off_add_after_the_clone_is_kept_without_a_force() {
    let made: ACutOffAddOfARepoWithACommittedFile = a_cut_off_add_of_a_repo_with_a_committed_file(
        "binary-removal-of-locked-cut-off-after-clone",
    );
    plant_a_managed_lock_and_binding(
        &made,
        git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::Phase::Cloned,
    );
    let refused: Observed = run_wrapped(
        &made.fixture,
        made.repo.as_path(),
        &["worktree", "remove", "../slot"],
    );
    let said: String = stderr_of(&refused);
    assert_eq!(
        refused.code,
        Some(1),
        "the unmounted clone is kept without a force: {said}"
    );
    assert!(
        said.contains("is unmounted from its slot"),
        "the refusal says why nothing could be read: {said}"
    );
    assert!(
        said.contains("git worktree remove --force -- slot"),
        "the refusal names the command that discards the clone: {said}"
    );
    assert!(made.slot.exists(), "the worktree folder stays");
    assert!(made.admin.exists(), "its registration stays too");
    let branches: Vec<u8> = git(
        &made.fixture,
        made.repo.as_path(),
        &["branch", "--list", "side"],
    )
    .stdout;
    assert!(
        String::from_utf8_lossy(branches.as_slice()).contains("side"),
        "the branch stays: {}",
        String::from_utf8_lossy(branches.as_slice())
    );
    remove(&made.fixture);
}

/// What:
///  A file beside the pointer of a locked cut-off add keeps the worktree,
///  and the refusal names that file.
/// Why:
///  The wrapper's own lock on a cut-off registration is no licence to delete a person's file,
///  and the refusal names what stands in the folder.
#[test]
fn a_file_beside_a_locked_cut_off_adds_git_file_keeps_the_worktree_and_is_named() {
    let made: ACutOffAddOfARepoWithACommittedFile = a_cut_off_add_of_a_repo_with_a_committed_file(
        "binary-removal-of-file-beside-locked-cut-off",
    );
    plant_a_managed_lock_and_binding(
        &made,
        git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::Phase::Registered,
    );
    std::fs::write(made.slot.join("notes.txt").as_path(), b"a person's note\n")
        .expect("a file beside the pointer");
    let refused: Observed = run_wrapped(
        &made.fixture,
        made.repo.as_path(),
        &["worktree", "remove", "../slot"],
    );
    let said: String = stderr_of(&refused);
    assert_eq!(
        refused.code,
        Some(1),
        "a file beside the pointer keeps the worktree: {said}"
    );
    assert!(
        said.contains("notes.txt"),
        "the refusal names the file in the folder: {said}"
    );
    assert!(
        made.slot.join("notes.txt").is_file(),
        "the person's file is still there"
    );
    assert!(made.admin.exists(), "the registration is kept");
    remove(&made.fixture);
}

/// What:
///  A live ZFS slot claim keeps a locked cut-off add's worktree untouched,
///  and the removal serves it once the claim is released.
/// Why:
///  A managed lock stands on the registration while the add works on the slot,
///  so the liveness question is what tells a live add from one that was cut off.
#[test]
fn a_live_zfs_slot_claim_keeps_a_locked_cut_off_adds_worktree_untouched() {
    let made: ACutOffAddOfARepoWithACommittedFile =
        a_cut_off_add_of_a_repo_with_a_committed_file("binary-removal-of-live-locked-cut-off");
    plant_a_managed_lock_and_binding(
        &made,
        git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::Phase::Registered,
    );
    let home: PathBuf = git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder(
        made.common.as_path(),
    );
    let __home: std::fs::File = git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::open_or_create_home(
        made.common.as_path(),
    )
    .expect("the record home opens");
    let mut claim = match git_policy_cli::converting_the_main_checkout::single_owner_claim::take_claim(
        home.as_path(),
        git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::claim_prefix(
            "slot",
        )
        .as_os_str(),
    )
    .expect("the control takes the slot's claim")
    {
        git_policy_cli::converting_the_main_checkout::single_owner_claim::ClaimOutcome::Held(held) => held,
        git_policy_cli::converting_the_main_checkout::single_owner_claim::ClaimOutcome::Busy(owner) => {
            panic!("the fixture's slot is already claimed by process {}", owner.pid)
        }
    };
    let refused: Observed = run_wrapped(
        &made.fixture,
        made.repo.as_path(),
        &["worktree", "remove", "../slot"],
    );
    let said: String = stderr_of(&refused);
    assert_eq!(
        refused.code,
        Some(1),
        "a live slot claim keeps the locked worktree untouched: {said}"
    );
    assert!(
        said.contains("still at work"),
        "the refusal says the add is still at work: {said}"
    );
    assert!(
        made.slot.join(".git").is_file(),
        "the live add's folder is untouched"
    );
    assert!(
        made.admin.exists(),
        "the live add's registration is untouched"
    );
    claim
        .release()
        .expect("the control releases the slot's claim");
    let removed: Observed = run_wrapped(
        &made.fixture,
        made.repo.as_path(),
        &["worktree", "remove", "../slot"],
    );
    assert_eq!(
        removed.code,
        Some(0),
        "a released claim proves the add was cut off and the folder may go: {}",
        stderr_of(&removed)
    );
    assert!(!made.slot.exists(), "the worktree folder is gone");
    remove(&made.fixture);
}

/// What:
///  A worktree whose ZFS clone slot still has a live add claim is not touched,
///  and the same worktree goes once the claim is released.
/// Why:
///  The wrapper tells an add that is still at work from one that was cut off by the claim's owner:
///  the live claim keeps the worktree and its folder,
///  and the released claim proves the add was cut off,
///  so the folder may go.
#[test]
fn a_live_zfs_slot_claim_keeps_a_cut_off_adds_worktree_untouched() {
    let made: ACutOffAddOfARepoWithACommittedFile =
        a_cut_off_add_of_a_repo_with_a_committed_file("binary-removal-of-live-zfs-slot-claim");
    let home: PathBuf = git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder(
        made.common.as_path(),
    );
    let _home: std::fs::File = git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::open_or_create_home(
        made.common.as_path(),
    )
    .expect("the record home opens");
    let mut claim = match git_policy_cli::converting_the_main_checkout::single_owner_claim::take_claim(
        home.as_path(),
        git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::claim_prefix(
            "slot",
        )
        .as_os_str(),
    )
    .expect("the control takes the slot's claim")
    {
        git_policy_cli::converting_the_main_checkout::single_owner_claim::ClaimOutcome::Held(held) => held,
        git_policy_cli::converting_the_main_checkout::single_owner_claim::ClaimOutcome::Busy(owner) => {
            panic!("the fixture's slot is already claimed by process {}", owner.pid)
        }
    };
    let refused: Observed = run_wrapped(
        &made.fixture,
        made.repo.as_path(),
        &["worktree", "remove", "../slot"],
    );
    let said: String = stderr_of(&refused);
    assert_eq!(
        refused.code,
        Some(1),
        "a live slot claim keeps the worktree untouched: {said}"
    );
    assert!(
        said.contains("still at work"),
        "the refusal says the add is still at work: {said}"
    );
    assert!(
        made.slot.join(".git").is_file(),
        "the live add's folder is untouched"
    );
    claim
        .release()
        .expect("the control releases the slot's claim");
    let removed: Observed = run_wrapped(
        &made.fixture,
        made.repo.as_path(),
        &["worktree", "remove", "../slot"],
    );
    assert_eq!(
        removed.code,
        Some(0),
        "a released claim proves the add was cut off and the folder may go: {}",
        stderr_of(&removed)
    );
    assert!(!made.slot.exists(), "the worktree folder is gone");
    remove(&made.fixture);
}

/// What:
///  A worktree whose ordinary add still holds a live stage claim is not touched,
///  and its folder and registration stay exactly as they stand.
/// Why:
///  An ordinary add records its destination in a stage claim before Git starts,
///  and a live owner there may still be writing the checkout,
///  so the same rule keeps this worktree as keeps the ZFS clone slot's live claim.
#[test]
fn a_live_ordinary_add_claim_keeps_a_cut_off_adds_worktree_untouched() {
    let made: ACutOffAddOfARepoWithACommittedFile =
        a_cut_off_add_of_a_repo_with_a_committed_file("binary-removal-of-live-ordinary-claim");
    let claim = git_policy_cli::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim::claim_stage_for_add(
        made.common.as_path(),
        made.slot.as_path(),
    )
    .expect("the control takes an ordinary add's claim");
    let refused: Observed = run_wrapped(
        &made.fixture,
        made.repo.as_path(),
        &["worktree", "remove", "../slot"],
    );
    let said: String = stderr_of(&refused);
    assert_eq!(
        refused.code,
        Some(1),
        "a live ordinary add claim keeps the worktree untouched: {said}"
    );
    assert!(
        said.contains("still at work"),
        "the refusal says the add is still at work: {said}"
    );
    assert!(
        made.slot.join(".git").is_file(),
        "the live add's folder is untouched"
    );
    assert!(
        made.admin.exists(),
        "the live add's registration is untouched"
    );
    claim
        .release()
        .expect("the control releases the ordinary add's claim");
    remove(&made.fixture);
}

/// What:
///  A merge recorded in the registration of a worktree whose add was cut off keeps the worktree,
///  and the refusal names the marker.
/// Why:
///  A recorded merge means work is unfinished there,
///  and an unforced removal keeps the folder until that operation ends.
#[test]
fn a_merge_recorded_in_a_cut_off_adds_registration_keeps_the_worktree() {
    let made: ACutOffAddOfARepoWithACommittedFile =
        a_cut_off_add_of_a_repo_with_a_committed_file("binary-removal-of-cut-off-add-merge-marker");
    let commit: Vec<u8> = git(&made.fixture, made.repo.as_path(), &["rev-parse", "HEAD"]).stdout;
    std::fs::write(made.admin.join("MERGE_HEAD"), commit.as_slice()).expect("a merge record");
    let refused: Observed = run_wrapped(
        &made.fixture,
        made.repo.as_path(),
        &["worktree", "remove", "../slot"],
    );
    let said: String = stderr_of(&refused);
    assert_eq!(
        refused.code,
        Some(1),
        "a merge record keeps the worktree: {said}"
    );
    assert!(
        said.contains("MERGE_HEAD"),
        "the refusal names the merge marker: {said}"
    );
    assert!(
        made.slot.join(".git").is_file(),
        "the worktree folder is kept"
    );
    assert!(
        made.admin.join("MERGE_HEAD").is_file(),
        "the merge marker is kept"
    );
    remove(&made.fixture);
}

/// What:
///  A rebase recorded in the registration of a worktree whose add was cut off keeps the worktree,
///  and the refusal names the marker.
/// Why:
///  A recorded rebase means work is unfinished there,
///  and an unforced removal keeps the folder until that operation ends.
#[test]
fn a_rebase_recorded_in_a_cut_off_adds_registration_keeps_the_worktree() {
    let made: ACutOffAddOfARepoWithACommittedFile = a_cut_off_add_of_a_repo_with_a_committed_file(
        "binary-removal-of-cut-off-add-rebase-marker",
    );
    std::fs::create_dir(made.admin.join("rebase-merge")).expect("a rebase record");
    let refused: Observed = run_wrapped(
        &made.fixture,
        made.repo.as_path(),
        &["worktree", "remove", "../slot"],
    );
    let said: String = stderr_of(&refused);
    assert_eq!(
        refused.code,
        Some(1),
        "a rebase record keeps the worktree: {said}"
    );
    assert!(
        said.contains("rebase-merge"),
        "the refusal names the rebase marker: {said}"
    );
    assert!(
        made.slot.join(".git").is_file(),
        "the worktree folder is kept"
    );
    assert!(
        made.admin.join("rebase-merge").is_dir(),
        "the rebase marker is kept"
    );
    remove(&made.fixture);
}

/// What:
///  An indexless worktree whose checked-out files equal `HEAD` is removed by an unforced typed removal,
///  and a modified or untracked file still keeps it and is named.
/// Why:
///  A managed clone's add cut off before its index was published leaves the checked-out files and no index (issue 7002);
///  the earlier cut-off handling refused that shape because the folder held more than its `.git` file.
#[test]
fn an_indexless_worktree_whose_files_match_head_is_removed_and_a_change_keeps_it() {
    let made: ACutOffAddOfARepoWithACommittedFile =
        a_cut_off_add_of_a_repo_with_a_committed_file("binary-removal-of-indexless-checkout");
    std::fs::write(made.slot.join("tracked.txt").as_path(), b"tracked\n")
        .expect("the committed file is checked out");
    let removed: Observed = run_wrapped(
        &made.fixture,
        made.repo.as_path(),
        &["worktree", "remove", "../slot"],
    );
    assert_eq!(
        removed.code,
        Some(0),
        "an indexless worktree whose files match HEAD is removed: {}",
        stderr_of(&removed)
    );
    assert!(!made.slot.exists(), "the worktree folder is gone");
    assert!(!made.admin.exists(), "its registration is gone too");
    remove(&made.fixture);

    let changed: ACutOffAddOfARepoWithACommittedFile =
        a_cut_off_add_of_a_repo_with_a_committed_file("binary-removal-of-indexless-changed");
    std::fs::write(changed.slot.join("tracked.txt").as_path(), b"changed\n")
        .expect("the tracked file is checked out and edited");
    let refused: Observed = run_wrapped(
        &changed.fixture,
        changed.repo.as_path(),
        &["worktree", "remove", "../slot"],
    );
    let said: String = stderr_of(&refused);
    assert_eq!(
        refused.code,
        Some(1),
        "a modified file without an index keeps the worktree: {said}"
    );
    assert!(said.contains("tracked.txt"), "{said}");
    assert!(
        changed.slot.join("tracked.txt").is_file(),
        "the edited file is kept"
    );
    assert!(
        changed.admin.exists(),
        "the registration still stands after the refusal"
    );
    remove(&changed.fixture);

    let extra: ACutOffAddOfARepoWithACommittedFile =
        a_cut_off_add_of_a_repo_with_a_committed_file("binary-removal-of-indexless-untracked");
    std::fs::write(extra.slot.join("tracked.txt").as_path(), b"tracked\n")
        .expect("the committed file is checked out");
    std::fs::write(extra.slot.join("notes.txt").as_path(), b"a note\n")
        .expect("an untracked file stands beside it");
    let refused_extra: Observed = run_wrapped(
        &extra.fixture,
        extra.repo.as_path(),
        &["worktree", "remove", "../slot"],
    );
    let said_extra: String = stderr_of(&refused_extra);
    assert_eq!(
        refused_extra.code,
        Some(1),
        "an untracked file without an index keeps the worktree: {said_extra}"
    );
    assert!(said_extra.contains("notes.txt"), "{said_extra}");
    assert!(
        extra.slot.join("notes.txt").is_file(),
        "the untracked file is kept"
    );
    remove(&extra.fixture);
}

/// What:
///  A commit that only this cut-off worktree's records name keeps the worktree,
///  and the refusal names that commit.
/// Why:
///  Git work is a commit no name that outlives the worktree reaches,
///  and an unforced removal may never destroy such a commit even when the folder holds only its `.git` pointer.
#[test]
fn a_commit_only_a_cut_off_adds_records_name_keeps_the_worktree() {
    let made: ACutOffAddOfARepoWithACommittedFile = a_cut_off_add_of_a_repo_with_a_committed_file(
        "binary-removal-of-cut-off-add-stranded-commit",
    );
    let tree: Vec<u8> = git(
        &made.fixture,
        made.repo.as_path(),
        &["rev-parse", "HEAD^{tree}"],
    )
    .stdout;
    let parent: Vec<u8> = git(&made.fixture, made.repo.as_path(), &["rev-parse", "HEAD"]).stdout;
    let tree_text: String = String::from_utf8(tree)
        .expect("a tree name")
        .trim()
        .to_owned();
    let parent_text: String = String::from_utf8(parent)
        .expect("a commit name")
        .trim()
        .to_owned();
    let stranded: Vec<u8> = git(
        &made.fixture,
        made.repo.as_path(),
        &[
            "commit-tree",
            tree_text.as_str(),
            "-p",
            parent_text.as_str(),
            "-m",
            "a commit only this worktree names",
        ],
    )
    .stdout;
    let commit: String = String::from_utf8(stranded)
        .expect("a commit name")
        .trim()
        .to_owned();
    std::fs::write(made.admin.join("HEAD"), format!("{commit}\n"))
        .expect("a detached head naming only this worktree's commit");
    let refused: Observed = run_wrapped(
        &made.fixture,
        made.repo.as_path(),
        &["worktree", "remove", "../slot"],
    );
    let said: String = stderr_of(&refused);
    assert_eq!(
        refused.code,
        Some(1),
        "a commit only this worktree names keeps the worktree: {said}"
    );
    assert!(
        said.contains(&commit[..12]),
        "the refusal names the stranded commit: {said}"
    );
    assert!(
        made.slot.join(".git").is_file(),
        "the worktree folder is kept"
    );
    remove(&made.fixture);
}
