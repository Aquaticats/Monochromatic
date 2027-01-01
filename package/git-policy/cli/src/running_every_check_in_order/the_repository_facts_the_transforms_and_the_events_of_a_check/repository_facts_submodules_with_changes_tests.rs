//! What:
//!  The submodules-with-changes fact read against repositories real Git holds:
//!  a submodule whose own worktree holds a tracked edit,
//!  a repository that hides it with `submodule.<name>.ignore=all`,
//!  the untracked and ignored files a recursive form leaves alone,
//!  a submodule that is recorded but never checked out,
//!  and the configuration that turns the recursion on.
//! Why:
//!  The outer status is the whole question the policy used to ask,
//!  and this repository setting makes that status say nothing,
//!  so these arms are the evidence the refusal rests on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(submodulesHoldingChanges(git)).toEqual([{ path: 'sub', changes: ['s.txt'] }]);
//! ```

/// The reading under test,
///  and the configuration question beside it.
use super::{
    submodule_recursion_is_on,
    submodules_holding_changes,
};
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_test_support::{
    fixture,
    git,
};
/// The provider,
/// built on a fixture repository.
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::{
    GitFacts,
    git_facts,
};
/// The answer's shape.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::SubmoduleWork;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
/// A disposable repository,
/// its real Git and its removal.
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// The provider whose one global option names `repo`,
///  so Git answers for that repository and not for this process's directory.
fn facts_for(repo: &Path) -> GitFacts {
    let global: Vec<OsString> = vec![OsString::from("-C"), repo.as_os_str().to_os_string()];
    return git_facts(Path::new(REAL_GIT), global.as_slice(), &[]);
}

/// What:
///  A repository that records one submodule at `sub`,
///  whose own worktree holds a tracked edit,
///  an untracked file and an ignored file.
///  The fixture directory comes back beside it,
///  because the control removes the whole fixture.
/// Why:
///   This is the state a recursive form replaces:
///  the submodule's own tracked edit,
///  with the two kinds of file the form leaves where they are,
///  and `submodule.sub.ignore=all` is the setting that keeps the outer status quiet about all of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [root, repo] = aRepositoryWithADirtySubmodule('submodule-work');
/// ```
fn a_repository_with_a_dirty_submodule(name: &str) -> (PathBuf, PathBuf) {
    let root: PathBuf = fixture(name);
    let library: PathBuf = repository(root.as_path(), "library");
    std::fs::write(library.join("s.txt"), b"one\n").expect("the library's file");
    git(library.as_path(), &["add", "--", "s.txt"]);
    git(library.as_path(), &["commit", "--quiet", "--message=one"]);
    std::fs::write(library.join("s.txt"), b"two\n").expect("the library's second file");
    git(
        library.as_path(),
        &["commit", "--quiet", "--all", "--message=two"],
    );
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("outer.txt"), b"outer\n").expect("the outer file");
    git(repo.as_path(), &["add", "--", "outer.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=outer"]);
    git(
        repo.as_path(),
        &[
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "add",
            "--quiet",
            library.to_str().expect("a text path"),
            "sub",
        ],
    );
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message=submodule"],
    );
    git(repo.as_path(), &["config", "submodule.sub.ignore", "all"]);
    std::fs::write(repo.join("sub/s.txt"), b"the person's edit\n").expect("the edit");
    std::fs::write(repo.join("sub/untracked.txt"), b"untracked\n").expect("the untracked file");
    let excluded: PathBuf = git_exclude_file(repo.join("sub").as_path());
    std::fs::create_dir_all(excluded.parent().expect("a folder")).expect("the info folder");
    std::fs::write(excluded.as_path(), b"ignored.txt\n").expect("the exclude rule");
    std::fs::write(repo.join("sub/ignored.txt"), b"ignored\n").expect("the ignored file");
    return (root, repo);
}

/// The file the submodule's own repository reads its exclude rules from.
///  `&Path` is a directory of that submodule,
///  and the question is one bounded run of the fixture's own Git.
fn git_exclude_file(inside: &Path) -> PathBuf {
    let answer: std::process::Output = git(inside, &["rev-parse", "--absolute-git-dir"]);
    let directory: String = String::from_utf8_lossy(answer.stdout.as_slice())
        .trim()
        .to_string();
    return PathBuf::from(directory).join("info").join("exclude");
}

/// What:
///  The submodule's tracked edit is named even though the outer status lists nothing,
///  and its untracked and ignored files are not,
///  because a recursive form leaves those where they are.
/// Why:
///   `submodule.sub.ignore=all` is what a person sets to keep an outer status quiet,
///  and `git checkout -f --recurse-submodules other` then replaced a tracked edit
///  (measured with Git 2.56.1 on a throwaway repository of this shape).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(submodulesHoldingChanges(git)).toEqual([{ path: 'sub', changes: ['s.txt'] }]);
/// ```
#[test]
fn a_submodules_tracked_edit_is_named_and_its_untracked_files_are_not() {
    let (root, repo): (PathBuf, PathBuf) = a_repository_with_a_dirty_submodule("submodule-work");
    let status: std::process::Output = git(
        repo.as_path(),
        &["status", "--porcelain=v1", "--untracked-files=no"],
    );
    assert!(
        status.stdout.is_empty(),
        "the setting hides the submodule's work from the outer status: {}",
        String::from_utf8_lossy(status.stdout.as_slice())
    );
    let mut facts: GitFacts = facts_for(repo.as_path());
    assert_eq!(
        submodules_holding_changes(&mut facts, &[String::from("sub")])
            .expect("the submodules read"),
        vec![SubmoduleWork {
            path: String::from("sub"),
            changes: vec![String::from("s.txt")],
        }]
    );
    // A submodule whose worktree holds no tracked change is named by nothing.
    std::fs::write(repo.join("sub/s.txt"), b"two\n").expect("the recorded content");
    let mut settled: GitFacts = facts_for(repo.as_path());
    assert_eq!(
        submodules_holding_changes(&mut settled, &[String::from("sub")])
            .expect("the submodules read"),
        Vec::<SubmoduleWork>::new()
    );
    remove(root.as_path());
}

/// What:
///  A recorded submodule nobody checked out is asked nothing,
///  and a repository that records none answers at once.
/// Why:
///  A recursive form moves only a submodule that is checked out,
///  and a repository without submodules has nothing this question could find.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(submodulesHoldingChanges(git)).toEqual([]);
/// ```
#[test]
fn a_recorded_submodule_that_is_not_checked_out_is_asked_nothing() {
    let (root, repo): (PathBuf, PathBuf) = a_repository_with_a_dirty_submodule("submodule-gone");
    git(
        repo.as_path(),
        &["submodule", "deinit", "--quiet", "--force", "sub"],
    );
    let mut facts: GitFacts = facts_for(repo.as_path());
    assert_eq!(
        submodules_holding_changes(&mut facts, &[String::from("sub")])
            .expect("the submodules read"),
        Vec::<SubmoduleWork>::new()
    );
    let plain: PathBuf = repository(root.as_path(), "plain");
    let mut empty: GitFacts = facts_for(plain.as_path());
    assert_eq!(
        submodules_holding_changes(&mut empty, &[]).expect("the submodules read"),
        Vec::<SubmoduleWork>::new()
    );
    remove(root.as_path());
}

/// What:
///  The configuration question answers false when the key is absent,
///  true when the repository sets it,
///  false again when the repository turns it off,
///  and an answer outside any repository too,
///  because `git config --get` reads the global and system scopes there.
/// Why:
///  Git recurses when `submodule.recurse` is true and the region says nothing
///  (measured with Git 2.56.1:
///  `reset --hard other` then replaced a submodule's tracked edit),
///  so a silent region must never be read as "no" without this question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(submoduleRecursionIsOn(git)).toBe(false);
/// ```
#[test]
fn the_configuration_answers_whether_the_recursion_is_on() {
    let root: PathBuf = fixture("submodule-recursion");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let mut absent: GitFacts = facts_for(repo.as_path());
    assert!(!submodule_recursion_is_on(&mut absent).expect("the key reads"));
    git(repo.as_path(), &["config", "submodule.recurse", "true"]);
    let mut stated: GitFacts = facts_for(repo.as_path());
    assert!(submodule_recursion_is_on(&mut stated).expect("the key reads"));
    git(repo.as_path(), &["config", "submodule.recurse", "false"]);
    let mut refused: GitFacts = facts_for(repo.as_path());
    assert!(!submodule_recursion_is_on(&mut refused).expect("the key reads"));
    // `git config --get` reads the global and system scopes outside a repository and exits 1 for a key
    //  nothing sets, so a folder that is no repository is answered, never failed.
    let plain: PathBuf = root.join("plain-key");
    std::fs::create_dir(plain.as_path()).expect("a plain folder");
    let mut nowhere: GitFacts = facts_for(plain.as_path());
    assert!(
        submodule_recursion_is_on(&mut nowhere).is_ok(),
        "a folder that is no repository still has an answer from the global scopes"
    );
    remove(root.as_path());
}
