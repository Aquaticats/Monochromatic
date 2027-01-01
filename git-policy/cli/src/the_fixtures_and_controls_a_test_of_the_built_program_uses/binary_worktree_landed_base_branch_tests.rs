//! What:
//!  The built program merging between a branch and the branch it was made from,
//!  and what the commit service then does to the two worktrees.
//! Why:
//!  A merge brings commits in both directions:
//!  a finished branch into its base,
//!  and a base into a branch that is brought up to date.
//!  Only the first ends the use of a worktree,
//!  and issue 7271 is the second one removing the base's worktree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const scene = baseAndTopic('label'); wrapped(scene.topic, ['merge', 'integration']); expect(existsSync(scene.integration)).toBe(true);
//! ```

/// What:
///  `wrapped_commit` builds the built program's command line under the bound a commit has.
///  It comes from the commit controls of this test binary.
/// Why:
///  A merge is a commit of the service's,
///  so it needs that longer bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wrappedCommit } from './binary_commit_tests';
/// ```
use super::commit::wrapped_commit;
/// What:
///  `fixture` makes one throwaway folder holding the built program,
///  and `remove` deletes it.
/// Why:
///  Each control gets a repository nobody else touches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture, remove } from './binary_support_fixture_directories';
/// ```
use crate::support_fixture_directories::{
    fixture,
    remove,
    wait_for_chromapm_forget_calls,
};
/// What:
///  `Fixture` is the record of that folder and the service started for it.
/// Why:
///  The scene below keeps it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Fixture } from './binary_support_fixture_service';
/// ```
use crate::support_fixture_service::Fixture;
/// What:
///  `observe` runs a command to its end after the service's work settled,
///  and `Observed` is its exit code and output.
/// Why:
///  The merge's own words are judged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { observe, type Observed } from './binary_support_observation';
/// ```
use crate::support_observation::{
    Observed,
    observe,
};
/// What:
///  `settle_service_work` waits until the commit service has no queued work left.
/// Why:
///  The removal happens in the service after the merge returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { settleServiceWork } from './binary_support_observation_waiting_for_the_after_commit_work';
/// ```
use crate::support_observation_waiting_for_the_after_commit_work::settle_service_work;
/// What:
///  `git` runs real Git and fails the test when Git fails,
///  `run_wrapped` runs the built program,
///  and `stderr_of` reads what it said.
/// Why:
///  The arrangement is made with real Git and the merge with the built program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { git, runWrapped, stderrOf } from './binary_support_running_a_command_and_reading_the_answer';
/// ```
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    run_wrapped,
    stderr_of,
};
/// What:
///  `record` writes the note that this program made a worktree.
/// Why:
///  The sweep removes only worktrees that carry it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { record } from '../worktree_added_by_the_wrapper';
/// ```
use git_policy_cli::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::record;
/// What:
///  `Path` is a borrowed filesystem path and `PathBuf` the owned one.
/// Why:
///  The scene owns its three folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The branch the other one is made from.
const BASE: &str = "integration";

/// The branch made from the base.
const TOPIC: &str = "topic";

/// What:
///  A repository on `main` with a linked worktree for the base and one for the branch made from it.
/// Why:
///  Every control of this file merges between the same two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Scene = { fixture: Fixture; repo: string; base: string; topic: string };
/// ```
struct Scene {
    /// The throwaway folder and its service.
    fixture: Fixture,
    /// The main checkout,
    /// which holds `main`.
    repo: PathBuf,
    /// The base's linked worktree.
    base: PathBuf,
    /// The linked worktree of the branch made from the base.
    topic: PathBuf,
}

/// Commit one new file in `directory` with real Git.
fn commit_file(
    fixture: &Fixture,
    directory: &Path,
    name: &str,
) {
    // What: `.expect(..)` stops the test with these words when the write failed; `join` appends a name to a path.
    // Why:  the commit needs a change.
    std::fs::write(directory.join(name), name).expect("the file to commit");
    // What: `&[..]` lends a fixed list of arguments.
    // Why:  Git stages and commits the file.
    git(fixture, directory, &["add", "--", name]);
    git(
        fixture,
        directory,
        &["commit", "--quiet", "--message", name],
    );
}

/// What:
///  Add a linked worktree on a new branch made from `from`,
///  as a person's `git worktree add -b <branch> <path> <from>` does,
///  and note that this program made it.
/// Why:
///  Naming the start point is what makes Git write `branch: Created from <from>` in the new branch's reflog.
fn add_worktree(
    fixture: &Fixture,
    repo: &Path,
    branch: &str,
    from: &str,
) -> PathBuf {
    let path: PathBuf = fixture.root.join(branch);
    // What: `.to_str()` views the path as text, which fails only for a name that is not UTF-8.
    // Why:  the argument list below holds text.
    let text: &str = path.to_str().expect("a fixture path is text");
    git(
        fixture,
        repo,
        &["worktree", "add", "--quiet", "-b", branch, text, from],
    );
    record(repo.join(".git").as_path(), path.as_path()).expect("the note of the worktree");
    // What: `return` hands the folder to the caller.
    // Why:  the caller keeps it.
    return path;
}

/// What:
///  Build the scene:
///  the base holds a commit of its own,
///  and the topic branch is made from it and holds one too when `topic_commits` is true.
/// Why:
///  Without a commit of its own the topic branch takes the base's newer state by fast-forward,
///  which is what the reported case did.
fn scene(
    label: &str,
    topic_commits: bool,
) -> Scene {
    let fixture: Fixture = fixture(label);
    let repo: PathBuf = fixture.root.join("repo");
    std::fs::create_dir(repo.as_path()).expect("the repository directory");
    git(
        &fixture,
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    commit_file(&fixture, repo.as_path(), "first.txt");
    let base: PathBuf = add_worktree(&fixture, repo.as_path(), BASE, "main");
    commit_file(&fixture, base.as_path(), "base-work.txt");
    let topic: PathBuf = add_worktree(&fixture, repo.as_path(), TOPIC, BASE);
    if topic_commits {
        commit_file(&fixture, topic.as_path(), "topic-work.txt");
    }
    // What: `Scene { fixture, .. }` builds the record; a field named like a variable takes its value.
    // Why:  hand the four to the control.
    return Scene {
        fixture,
        repo,
        base,
        topic,
    };
}

/// What:
///  Merge `branch` into the branch of `directory` through the built program,
///  wait for the service,
///  and return the words of the merge and of the next command.
/// Why:
///  The merge hands the sweep to the service,
///  and what the service did is told on the next command.
fn merge_and_settle(
    scene: &Scene,
    directory: &Path,
    branch: &str,
) -> String {
    let merged: Observed = observe(
        &mut wrapped_commit(&scene.fixture, directory, &["merge", "--no-edit", branch]),
        b"",
    );
    // What: `assert_eq!` stops the test unless both are equal; `Some(0)` is the exit status zero, present.
    // Why:  a merge that failed sweeps nothing and would pass every keep below.
    assert_eq!(
        merged.code,
        Some(0),
        "the merge ran: {}",
        stderr_of(&merged)
    );
    settle_service_work(scene.repo.as_path());
    let later: Observed = run_wrapped(&scene.fixture, scene.repo.as_path(), &["status", "--short"]);
    // What: `format!` builds one owned text from the two.
    // Why:  a line may come from either command.
    return format!("{}\n{}", stderr_of(&merged), stderr_of(&later));
}

/// What:
///  Bring the topic branch up to date from its base and require the base's worktree to stay,
///  with no record a later sweep would act on.
/// Why:
///  The two controls below differ only in whether Git makes a merge commit or fast-forwards.
fn bring_up_to_date_keeps_the_base(
    label: &str,
    topic_commits: bool,
) {
    let scene: Scene = scene(label, topic_commits);
    commit_file(&scene.fixture, scene.base.as_path(), "base-more.txt");
    let said: String = merge_and_settle(&scene, scene.topic.as_path(), BASE);
    assert!(
        scene.base.join("base-more.txt").exists(),
        "the base's worktree stays: {said}"
    );
    assert!(
        !said.contains(scene.base.to_str().expect("a fixture path is text")),
        "nothing is said about the base's worktree: {said}"
    );
    // What: `for` over two folder names; `map_or` reads "no folder" as zero entries.
    // Why:  neither a sweep record nor a retry record may name the base.
    for folder in ["landed-sweeps", "kept-landed-worktrees"] {
        let records: PathBuf = scene
            .repo
            .join(".git/monochromatic-git-policy-cli")
            .join(folder);
        let held: usize = std::fs::read_dir(records.as_path()).map_or(0, Iterator::count);
        assert_eq!(held, 0, "no record stands in {folder}: {said}");
    }
    remove(&scene.fixture);
}

/// Issue 7271 with a merge commit.
#[test]
fn a_merge_that_brings_a_branch_up_to_date_keeps_the_worktree_of_its_base() {
    bring_up_to_date_keeps_the_base("binary-base-branch-merge-commit", true);
}

/// Issue 7271 with a fast-forward,
/// which is what the reported merge was.
#[test]
fn a_fast_forward_that_brings_a_branch_up_to_date_keeps_the_worktree_of_its_base() {
    bring_up_to_date_keeps_the_base("binary-base-branch-fast-forward", false);
}

/// What:
///  The other direction:
///  the topic branch's work lands on the base it was made from,
///  its worktree goes,
///  and the words name the base.
/// Why:
///  It is how an integration branch is used,
///  and it shows that the two controls above can see a removal.
#[test]
fn a_branch_merged_into_the_base_it_was_made_from_loses_its_worktree() {
    let scene: Scene = scene("binary-base-branch-topic-lands", true);
    let said: String = merge_and_settle(&scene, scene.base.as_path(), TOPIC);
    assert!(!scene.topic.exists(), "the topic's worktree goes: {said}");
    let calls: Vec<String> = wait_for_chromapm_forget_calls(&scene.fixture);
    assert_eq!(
        calls,
        vec![scene.topic.to_string_lossy().into_owned()],
        "the sweep's removal asks chromapm to forget the topic's folder"
    );
    assert!(
        !said.contains("is now on main"),
        "the work did not land on main: {said}"
    );
    remove(&scene.fixture);
}
