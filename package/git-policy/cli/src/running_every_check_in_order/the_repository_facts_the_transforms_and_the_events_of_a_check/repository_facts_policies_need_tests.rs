//! What:
//!  The real-Git facts provider (`repository_facts_git_provider.rs`) against disposable repositories,
//!  with its query count.
//! Why:
//!  Every rule that needs a repository fact trusts these answers,
//!  and the count is the evidence that one invocation asks Git once for the location and never for a fact
//!      no rule requested.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const facts = gitFacts(git, ['-C', nested], []); expect((await facts.location()).prefix).toEqual(Buffer.from('nested/'));
//! ```
#![cfg(unix)]

use super::head_file_exists;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_test_support::{
    git,
    git_status,
    repository_with_tracked_file,
    start_conflicted_merge,
};
use crate::rules_about_what_a_command_may_do::rules_that_add_flags_to_a_command::rule_add_names_explicitly::StagedSelection;
use crate::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::is_the_index_the_same_as_head::IndexVsHead;
use crate::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::is_a_merge_or_rebase_in_progress::SequencerState;
/// The provider under test,
///  the fact types and the real-Git fixture helpers.
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::{
    GitFacts,
    git_facts,
};
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
use std::ffi::{
    OsStr,
    OsString,
};
use std::path::{
    Path,
    PathBuf,
};

/// A provider for real Git after `-C <directory>` for each given directory.
fn facts_in(directories: &[&Path]) -> GitFacts {
    let mut prefix: Vec<OsString> = Vec::<OsString>::new();
    for directory in directories {
        prefix.push(OsString::from("-C"));
        prefix.push(directory.as_os_str().to_os_string());
    }
    // The hermetic overlay removes the system file, which the readers would otherwise have to learn from Git first.
    return git_facts(
        Path::new(REAL_GIT),
        prefix.as_slice(),
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_environment_naming_a_cache_place::isolated_overlay().as_slice(),
    );
}

/// The location real Git reports after `-C <directory>` for each given directory.
fn located(directories: &[&Path]) -> RepositoryLocation {
    return facts_in(directories).location().expect("location query");
}

/// Real Git reports the prefix for the top level,
///  a nested directory,
///  a chained `-C`,
///  a link and a linked worktree.
#[test]
fn location_is_what_real_git_reports() {
    let root: PathBuf = fixture("facts-location");
    let main: PathBuf = repository(root.as_path(), "main");
    let nested: PathBuf = main.join("nested/deep \u{e9}");
    std::fs::create_dir_all(&nested).expect("nested directory");
    let identity: WorktreeIdentity = WorktreeIdentity::MainWorktree {
        common_dir: main.join(".git"),
        git_dir: main.join(".git"),
        worktree_root: main.clone(),
    };
    assert_eq!(
        located(&[main.as_path()]),
        RepositoryLocation {
            identity: identity.clone(),
            prefix: Vec::<u8>::new(),
            common_directory_outside_a_worktree: None,
        }
    );
    assert_eq!(
        located(&[nested.as_path()]),
        RepositoryLocation {
            identity: identity.clone(),
            prefix: "nested/deep \u{e9}/".as_bytes().to_vec(),
            common_directory_outside_a_worktree: None,
        }
    );
    // Git chains `-C` itself: down into a directory and back up to the top level.
    assert_eq!(
        located(&[main.as_path(), Path::new("nested"), Path::new("..")]).prefix,
        Vec::<u8>::new()
    );
    assert_eq!(
        located(&[main.as_path(), Path::new("nested")]).prefix,
        b"nested/".to_vec()
    );
    // Through a symbolic link Git still reports the path below the real top level.
    std::os::unix::fs::symlink(main.join("nested"), root.join("link")).expect("link");
    assert_eq!(
        located(&[root.join("link").as_path()]),
        RepositoryLocation {
            identity,
            prefix: b"nested/".to_vec(),
            common_directory_outside_a_worktree: None,
        }
    );
    let linked: PathBuf = root.join("linked");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "topic",
            linked.to_str().expect("fixture path is UTF-8"),
        ],
    );
    std::fs::create_dir(linked.join("inner")).expect("inner directory");
    assert_eq!(
        located(&[linked.join("inner").as_path()]),
        RepositoryLocation {
            identity: WorktreeIdentity::LinkedWorktree {
                common_dir: main.join(".git"),
                git_dir: main.join(".git/worktrees/linked"),
                worktree_root: linked,
            },
            prefix: b"inner/".to_vec(),
            common_directory_outside_a_worktree: None,
        }
    );
    remove(root.as_path());
}

/// Outside a repository,
///  in a bare repository and inside `.git` there is no worktree and an empty prefix.
#[test]
fn location_without_a_worktree_has_an_empty_prefix() {
    let root: PathBuf = fixture("facts-absent");
    let plain: PathBuf = root.join("plain");
    std::fs::create_dir(&plain).expect("plain directory");
    assert_eq!(
        located(&[plain.as_path()]),
        RepositoryLocation {
            identity: WorktreeIdentity::OutsideWorktree,
            prefix: Vec::<u8>::new(),
            common_directory_outside_a_worktree: None,
        }
    );
    git(root.as_path(), &["init", "--quiet", "--bare", "bare.git"]);
    let bare: PathBuf = root.join("bare.git");
    assert_eq!(
        located(&[bare.as_path()]),
        RepositoryLocation {
            identity: WorktreeIdentity::BareRepository {
                common_dir: bare.clone(),
                git_dir: bare,
            },
            prefix: Vec::<u8>::new(),
            common_directory_outside_a_worktree: None,
        }
    );
    let main: PathBuf = repository(root.as_path(), "main");
    // A command started inside the repository's Git directory stands in no worktree, and Git still names the repository
    // it belongs to: that answer is what the slot refusals read (`git -C <repository>/.git worktree remove <slot>`).
    assert_eq!(
        located(&[main.join(".git").as_path()]),
        RepositoryLocation {
            identity: WorktreeIdentity::OutsideWorktree,
            prefix: Vec::<u8>::new(),
            common_directory_outside_a_worktree: Some(main.join(".git")),
        }
    );
    remove(root.as_path());
}

/// A provider starts no process until asked,
///  reads a plain location and the sequencer state from the file system without one,
///  and counts every other query.
#[test]
fn queries_are_lazy_and_the_location_is_asked_once() {
    let (directory, root): (PathBuf, PathBuf) = repository_with_tracked_file("facts-count");
    let mut facts: GitFacts = facts_in(&[root.as_path()]);
    assert_eq!(facts.queries, 0);
    let first: RepositoryLocation = facts.location().expect("first answer");
    assert_eq!(
        facts.queries, 0,
        "a plain location is read from the file system"
    );
    assert_eq!(facts.location().expect("remembered answer"), first);
    assert_eq!(facts.index_vs_head(), Ok(IndexVsHead::Matches));
    assert_eq!(facts.queries, 1);
    assert_eq!(facts.sequencer_state(), Ok(SequencerState::NotInProgress));
    assert_eq!(
        facts.queries, 1,
        "the head files are looked up in the file system"
    );
    assert_eq!(
        facts.remote_guess_creates_branch(OsStr::new("topic")),
        Ok(false)
    );
    assert_eq!(facts.queries, 2);
    assert_eq!(facts.location().expect("still remembered"), first);
    assert_eq!(facts.queries, 2);
    // A location the reader declines (a global option it does not read) is asked of Git once,
    //  and a failed answer is remembered too: the provider does not ask again.
    let declined_prefix: Vec<OsString> =
        vec![OsString::from("-c"), OsString::from("core.pager=cat")];
    let mut missing: GitFacts = git_facts(
        directory.join("no-git").as_path(),
        declined_prefix.as_slice(),
        &[],
    );
    let failure: String = missing.location().expect_err("missing executable");
    assert_eq!(missing.location(), Err(failure));
    assert_eq!(missing.queries, 1);
    remove(directory.as_path());
}

/// The index state follows `git diff-index --quiet --cached HEAD`:
///  equal,
///  different,
///  or unanswerable.
#[test]
fn index_state_is_what_real_git_reports() {
    let (directory, root): (PathBuf, PathBuf) = repository_with_tracked_file("facts-index");
    assert_eq!(
        facts_in(&[root.as_path()]).index_vs_head(),
        Ok(IndexVsHead::Matches)
    );
    std::fs::write(root.join("tracked.txt"), b"two\n").expect("edit");
    // A worktree edit that is not staged leaves the index equal to `HEAD`.
    assert_eq!(
        facts_in(&[root.as_path()]).index_vs_head(),
        Ok(IndexVsHead::Matches)
    );
    git(root.as_path(), &["add", "--", "tracked.txt"]);
    assert_eq!(
        facts_in(&[root.as_path()]).index_vs_head(),
        Ok(IndexVsHead::Differs)
    );
    let unborn: PathBuf = directory.join("unborn");
    std::fs::create_dir(&unborn).expect("unborn directory");
    git(unborn.as_path(), &["init", "--quiet"]);
    assert_eq!(
        facts_in(&[unborn.as_path()]).index_vs_head(),
        Ok(IndexVsHead::Unknown)
    );
    let plain: PathBuf = directory.join("plain");
    std::fs::create_dir(&plain).expect("plain directory");
    assert_eq!(
        facts_in(&[plain.as_path()]).index_vs_head(),
        Ok(IndexVsHead::Unknown)
    );
    remove(directory.as_path());
}

/// A conflicted merge,
///  a stopped cherry-pick and a stopped revert each await their commit;
///  a clean repository does not.
#[test]
fn sequencer_state_is_what_the_head_files_say() {
    let (directory, root): (PathBuf, PathBuf) = repository_with_tracked_file("facts-sequencer");
    assert_eq!(
        facts_in(&[root.as_path()]).sequencer_state(),
        Ok(SequencerState::NotInProgress)
    );
    start_conflicted_merge(root.as_path());
    assert!(root.join(".git/MERGE_HEAD").exists());
    assert_eq!(
        facts_in(&[root.as_path()]).sequencer_state(),
        Ok(SequencerState::InProgress)
    );
    git(root.as_path(), &["merge", "--abort"]);
    assert_eq!(
        facts_in(&[root.as_path()]).sequencer_state(),
        Ok(SequencerState::NotInProgress)
    );
    // Each head file alone counts, whatever it holds.
    for name in ["CHERRY_PICK_HEAD", "REVERT_HEAD"] {
        let head: PathBuf = root.join(".git").join(name);
        std::fs::write(&head, b"").expect("head file");
        assert_eq!(
            facts_in(&[root.as_path()]).sequencer_state(),
            Ok(SequencerState::InProgress),
            "{name}"
        );
        std::fs::remove_file(&head).expect("remove head file");
    }
    assert_eq!(
        facts_in(&[root.as_path()]).sequencer_state(),
        Ok(SequencerState::NotInProgress)
    );
    // Git prints the target of a linked head file, not the name asked for, so the answer
    // is refused instead of being read as "nothing in progress".
    let linked_head: PathBuf = root.join(".git/CHERRY_PICK_HEAD");
    std::os::unix::fs::symlink("nowhere", &linked_head).expect("linked head file");
    assert_eq!(
        facts_in(&[root.as_path()]).sequencer_state(),
        Err(String::from(
            "git rev-parse --git-path did not print the three sequencer head paths of one Git directory"
        ))
    );
    std::fs::remove_file(&linked_head).expect("remove linked head file");
    // Outside a repository the path query fails and normal enforcement applies.
    let plain: PathBuf = directory.join("plain");
    std::fs::create_dir(&plain).expect("plain directory");
    assert_eq!(
        facts_in(&[plain.as_path()]).sequencer_state(),
        Ok(SequencerState::NotInProgress)
    );
    remove(directory.as_path());
}

/// What:
///  A commit no branch,
///  tag or remote-tracking branch reaches answers true,
///  while a commit one of them reaches and a revision Git cannot resolve answer false.
/// Why:
///  The branch-worktree rule lets a plain `git branch <name> <start-point>` through only when the start
///  point is stranded,
///  and an unresolvable name or a refused query must keep the branch creation refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(facts.noBranchOrTagReachesCommit(stranded)).toBe(true);
/// expect(facts.noBranchOrTagReachesCommit('main')).toBe(false);
/// expect(facts.noBranchOrTagReachesCommit('no-such-revision')).toBe(false);
/// ```
#[test]
fn no_branch_or_tag_reaches_a_commit_only_when_it_is_stranded() {
    let directory: PathBuf = fixture("facts-stranded-commit");
    let root: PathBuf = repository(directory.as_path(), "repository");
    git(root.as_path(), &["checkout", "--quiet", "--detach"]);
    git(
        root.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=stranded"],
    );
    let stranded: String = String::from_utf8(git(root.as_path(), &["rev-parse", "HEAD"]).stdout)
        .expect("a printed object name")
        .trim()
        .to_owned();
    git(root.as_path(), &["checkout", "--quiet", "main"]);
    let mut facts: GitFacts = facts_in(&[root.as_path()]);
    assert_eq!(
        facts.no_branch_or_tag_reaches_commit(OsStr::new(stranded.as_str())),
        Ok(true),
        "no branch, tag or remote-tracking branch reaches the stranded commit"
    );
    assert_eq!(
        facts.no_branch_or_tag_reaches_commit(OsStr::new("main")),
        Ok(false),
        "the main branch reaches the commit main names"
    );
    assert_eq!(
        facts.no_branch_or_tag_reaches_commit(OsStr::new("no-such-revision")),
        Ok(false),
        "a revision Git cannot resolve answers false, so the branch is refused"
    );
    let tag: String = format!("refs/tags/kept-{}", &stranded[..12]);
    git(
        root.as_path(),
        &["update-ref", tag.as_str(), stranded.as_str()],
    );
    assert_eq!(
        facts.no_branch_or_tag_reaches_commit(OsStr::new(stranded.as_str())),
        Ok(false),
        "a tag reaching the commit makes it no longer stranded"
    );
    git(root.as_path(), &["update-ref", "-d", tag.as_str()]);
    let remote_tracking: String = format!("refs/remotes/origin/kept-{}", &stranded[..12]);
    git(
        root.as_path(),
        &["update-ref", remote_tracking.as_str(), stranded.as_str()],
    );
    assert_eq!(
        facts.no_branch_or_tag_reaches_commit(OsStr::new(stranded.as_str())),
        Ok(false),
        "a remote-tracking branch reaching the commit makes it no longer stranded"
    );
    remove(directory.as_path());
}

/// The remote guess is answered from one listing of the selected repository.
#[test]
fn remote_guess_is_what_the_refs_say() {
    let directory: PathBuf = fixture("facts-guess");
    let root: PathBuf = repository(directory.as_path(), "repository");
    git(
        root.as_path(),
        &["remote", "add", "origin", "/nonexistent/origin"],
    );
    for reference in [
        "refs/remotes/origin/topic",
        "refs/remotes/origin/local",
        "refs/heads/local",
    ] {
        git(root.as_path(), &["update-ref", reference, "HEAD"]);
    }
    let mut facts: GitFacts = facts_in(&[root.as_path()]);
    assert_eq!(
        facts.remote_guess_creates_branch(OsStr::new("topic")),
        Ok(true)
    );
    assert_eq!(
        facts.remote_guess_creates_branch(OsStr::new("local")),
        Ok(false)
    );
    assert_eq!(
        facts.remote_guess_creates_branch(OsStr::new("absent")),
        Ok(false)
    );
    assert_eq!(facts.queries, 3);
    // Outside a repository the listing fails: nothing can be created.
    let plain: PathBuf = directory.join("plain");
    std::fs::create_dir(&plain).expect("plain directory");
    assert_eq!(
        facts_in(&[plain.as_path()]).remote_guess_creates_branch(OsStr::new("topic")),
        Ok(false)
    );
    // Asking changed nothing: the guessed branch still does not exist.
    assert!(
        !git_status(
            root.as_path(),
            &["show-ref", "--verify", "--quiet", "refs/heads/topic"]
        )
        .status
        .success()
    );
    remove(directory.as_path());
}

/// Every query is one process:
///  the caller's global options first,
///  the overlay in its environment.
#[test]
fn each_fact_is_one_process_with_the_global_prefix_and_overlay() {
    let root: PathBuf = fixture("facts-probe");
    let probe: PathBuf = root.join("probe");
    let log: PathBuf = root.join("log");
    executable(
        probe.as_path(),
        format!(
            "#!/bin/sh\nprintf '%s|%s\\n' \"$MARKER\" \"$*\" >> '{}'\nexit 1\n",
            log.display()
        )
        .as_bytes(),
    );
    let mut facts: GitFacts = git_facts(
        probe.as_path(),
        &[OsString::from("-C"), OsString::from("somewhere")],
        &[(OsString::from("MARKER"), OsString::from("overlay"))],
    );
    // The probe exits 1 with no output: outside a worktree, a dirty index, no operation, no guess.
    assert_eq!(
        facts.location(),
        Ok(RepositoryLocation {
            identity: WorktreeIdentity::OutsideWorktree,
            prefix: Vec::<u8>::new(),
            common_directory_outside_a_worktree: None,
        })
    );
    assert_eq!(facts.index_vs_head(), Ok(IndexVsHead::Differs));
    assert_eq!(facts.sequencer_state(), Ok(SequencerState::NotInProgress));
    assert_eq!(
        facts.remote_guess_creates_branch(OsStr::new("topic")),
        Ok(false)
    );
    assert_eq!(facts.queries, 4);
    assert_eq!(
        std::fs::read_to_string(&log).expect("probe log"),
        "overlay|-C somewhere rev-parse --path-format=absolute --is-bare-repository --git-dir --git-common-dir --show-toplevel --show-prefix\n\
         overlay|-C somewhere diff-index --quiet --cached HEAD --\n\
         overlay|-C somewhere rev-parse --path-format=absolute --git-path MERGE_HEAD --git-path CHERRY_PICK_HEAD --git-path REVERT_HEAD\n\
         overlay|-C somewhere for-each-ref --format=%(refname) refs/heads/topic refs/remotes/*/topic\n"
    );
    remove(root.as_path());
}

/// What one `git add` selects is counted against the whole worktree and against the directory the command runs in,
/// so a spelling that reaches everything from below the top is refused there too.
#[test]
fn a_selection_is_counted_against_the_repository_and_the_callers_directory() {
    let root: PathBuf = fixture("facts-selection");
    let main: PathBuf = repository(root.as_path(), "main");
    std::fs::write(main.join("a.txt"), b"a\n").expect("a.txt");
    std::fs::write(main.join("b.md"), b"b\n").expect("b.md");
    std::fs::create_dir(main.join("sub")).expect("sub directory");
    std::fs::write(main.join("sub/c.txt"), b"c\n").expect("c.txt");
    git(main.as_path(), &["add", "--", "a.txt", "b.md", "sub/c.txt"]);
    git(main.as_path(), &["commit", "--quiet", "--message=tree"]);
    let spellings = |values: &[&str]| -> Vec<OsString> {
        let mut words: Vec<OsString> = Vec::<OsString>::new();
        for value in values {
            words.push(OsString::from(value));
        }
        return words;
    };
    // From the top level the whole worktree and the caller's own directory are the same three paths.
    let mut at_top: GitFacts = facts_in(&[main.as_path()]);
    assert_eq!(
        at_top.staged_selection(spellings(&[":/"])),
        Ok(StagedSelection {
            selected: 3,
            repository: 3,
            directory: 3,
        })
    );
    assert_eq!(
        at_top.queries, 2,
        "one listing of the spellings and one of the worktree"
    );
    // From `sub` the top of the worktree is three paths and the caller's directory is one, so only the
    //  top-level spelling reaches everything.
    let below: PathBuf = main.join("sub");
    let mut at_top_of_below: GitFacts = facts_in(&[below.as_path()]);
    assert_eq!(
        at_top_of_below.staged_selection(spellings(&[":/"])),
        Ok(StagedSelection {
            selected: 3,
            repository: 3,
            directory: 1,
        })
    );
    let mut at_below: GitFacts = facts_in(&[below.as_path()]);
    assert_eq!(
        at_below.staged_selection(spellings(&["."])),
        Ok(StagedSelection {
            selected: 1,
            repository: 3,
            directory: 1,
        })
    );
    // A spelling that selects one path of the three is no sweep, and both sets are still counted.
    let mut named: GitFacts = facts_in(&[main.as_path()]);
    assert_eq!(
        named.staged_selection(spellings(&["*.md"])),
        Ok(StagedSelection {
            selected: 1,
            repository: 3,
            directory: 3,
        })
    );
    assert_eq!(named.queries, 2);
    // A spelling nothing matches asks nothing further either.
    let mut nothing: GitFacts = facts_in(&[main.as_path()]);
    assert_eq!(
        nothing.staged_selection(spellings(&["nothing-here"])),
        Ok(StagedSelection {
            selected: 0,
            repository: 0,
            directory: 0,
        })
    );
    assert_eq!(nothing.queries, 1);
    remove(root.as_path());
}

/// A path in conflict is one path at two or three stages,
///  and the counts name paths,
///  so a command that sweeps it up still equals the reference and its number is the number of paths.
#[test]
fn an_unmerged_path_is_counted_once() {
    let (directory, root): (PathBuf, PathBuf) = repository_with_tracked_file("facts-unmerged");
    start_conflicted_merge(root.as_path());
    let mut facts: GitFacts = facts_in(&[root.as_path()]);
    assert_eq!(
        facts.staged_selection(vec![OsString::from(".")]),
        Ok(StagedSelection {
            selected: 1,
            repository: 1,
            directory: 1,
        }),
        "the conflicted path is one path, listed at three stages"
    );
    remove(directory.as_path());
}

/// A selection that cannot be listed is a failure naming the fact,
///  never an empty answer that would prove a command stages nothing.
#[test]
fn an_unlistable_selection_fails_the_fact() {
    let root: PathBuf = fixture("facts-selection-missing");
    let missing: PathBuf = root.join("no-git");
    let mut facts: GitFacts = git_facts(missing.as_path(), &[], &[]);
    let failure: String = facts
        .staged_selection(vec![OsString::from(".")])
        .expect_err("no Git to ask");
    assert!(
        failure.starts_with(
            format!(
                "monochromatic-git-policy-cli could not start {} to read the paths a git add selects: ",
                missing.display()
            )
            .as_str()
        ),
        "{failure}"
    );
    remove(root.as_path());
}

/// A Git that cannot be started is a failure naming the executable and the fact,
///  for every fact.
#[test]
fn an_unstartable_git_fails_every_fact() {
    let root: PathBuf = fixture("facts-missing");
    let missing: PathBuf = root.join("no-git");
    let mut facts: GitFacts = git_facts(missing.as_path(), &[], &[]);
    let prefix: String = format!(
        "monochromatic-git-policy-cli could not start {} to read ",
        missing.display()
    );
    // `.err()` keeps only the failure text of each answer.
    let failures: [(Option<String>, &str); 4] = [
        (facts.location().err(), "the repository location"),
        (facts.index_vs_head().err(), "the index state"),
        (facts.sequencer_state().err(), "the Git directory"),
        (
            facts.remote_guess_creates_branch(OsStr::new("topic")).err(),
            "branch names",
        ),
    ];
    for (failure, fact) in failures {
        let message: String = failure.expect(fact);
        assert!(
            message.starts_with(format!("{prefix}{fact}: ").as_str()),
            "{message}"
        );
    }
    assert_eq!(facts.queries, 4);
    remove(root.as_path());
}

/// Output the sequencer query never produces is a failure,
///  not a guess.
#[test]
fn uninterpretable_answers_are_failures() {
    let root: PathBuf = fixture("facts-garbled");
    let probe: PathBuf = root.join("probe");
    executable(
        probe.as_path(),
        b"#!/bin/sh\nprintf 'unexpected\\n'\nexit 0\n",
    );
    let mut facts: GitFacts = git_facts(probe.as_path(), &[], &[]);
    assert_eq!(
        facts.sequencer_state(),
        Err(String::from(
            "git rev-parse --git-path did not print the three sequencer head paths of one Git directory"
        ))
    );
    let location: String = facts.location().expect_err("garbled location");
    assert!(
        location.starts_with("monochromatic-git-policy-cli could not "),
        "{location}"
    );
    // An exit status of 0 from the index query means "equal", whatever was printed.
    assert_eq!(facts.index_vs_head(), Ok(IndexVsHead::Matches));
    assert_eq!(
        facts.remote_guess_creates_branch(OsStr::new("topic")),
        Ok(false)
    );
    remove(root.as_path());
}

/// A head file is present whatever it is,
///  even a link to nowhere;
///  a missing or empty path is absent.
#[test]
fn head_file_presence_does_not_follow_links() {
    let root: PathBuf = fixture("facts-head-file");
    let dangling: PathBuf = root.join("dangling");
    std::os::unix::fs::symlink("nowhere", &dangling).expect("dangling link");
    let regular: PathBuf = root.join("regular");
    std::fs::write(&regular, b"").expect("regular file");
    assert!(head_file_exists(dangling.as_os_str().as_encoded_bytes()));
    assert!(head_file_exists(regular.as_os_str().as_encoded_bytes()));
    assert!(!head_file_exists(
        root.join("missing").as_os_str().as_encoded_bytes()
    ));
    assert!(!head_file_exists(b""));
    remove(root.as_path());
}

/// Real Git names the main checkout from the main worktree and from a linked one,
///  wherever that linked worktree sits.
#[test]
fn the_main_worktree_is_what_real_git_lists_first() {
    let root: PathBuf = fixture("facts-main-worktree");
    let main: PathBuf = repository(root.as_path(), "main");
    assert_eq!(
        facts_in(&[main.as_path()]).main_worktree_root(),
        Ok(main.clone())
    );
    let inside: PathBuf = main.join("linked-inside");
    let outside: PathBuf = root.join("linked-outside");
    for place in [inside.as_path(), outside.as_path()] {
        git(
            main.as_path(),
            &[
                "worktree",
                "add",
                "--detach",
                place.to_str().expect("text path"),
                "HEAD",
            ],
        );
        assert_eq!(
            facts_in(&[place]).main_worktree_root(),
            Ok(main.clone()),
            "{}",
            place.display()
        );
    }
    // A place without a repository is a failure, never a guess.
    let plain: PathBuf = root.join("plain");
    std::fs::create_dir(&plain).expect("plain directory");
    assert!(facts_in(&[plain.as_path()]).main_worktree_root().is_err());
    remove(root.as_path());
}

/// A path that holds a line feed is still one value,
///  because the listing separates its lines with a NUL.
#[test]
fn a_main_worktree_path_that_holds_a_line_feed_is_read_whole() {
    let root: PathBuf = fixture("facts-main-worktree-newline");
    let main: PathBuf = root.join("main\nworktree");
    std::fs::create_dir_all(&main).expect("repository directory");
    git(
        main.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    git(
        main.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=initial"],
    );
    assert_eq!(
        facts_in(&[main.as_path()]).main_worktree_root(),
        Ok(main.clone())
    );
    remove(root.as_path());
}
