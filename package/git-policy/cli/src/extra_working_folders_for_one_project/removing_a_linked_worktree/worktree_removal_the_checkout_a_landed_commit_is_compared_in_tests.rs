//! What:
//!  Controls of which checkout a landed worktree is compared with.
//! Why:
//!  The answer decides what a removal may take,
//!  and it is asked of Git only where the branch landed on has no checkout.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(comparedCheckout(context, common, { branch: 'feature', tip }, worktree).folder).toBe(repo);
//! ```

/// What:
///  `Compared`,
///  `Landed` and `compared_checkout` are under test,
///  from the module this file belongs to.
/// Why:
///  The controls call them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { comparedCheckout, type Compared, type Landed } from './worktree_removal_the_checkout_a_landed_commit_is_compared_in';
/// ```
use super::{
    Compared,
    Landed,
    compared_checkout,
};
/// What:
///  `recording_context` is a Git that writes down each start,
///  and `recorded_starts` reads the lines.
/// Why:
///  The controls count the questions asked about references.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recordingContext, recordedStarts } from './recording_git';
/// ```
use crate::the_real_git_and_the_stand_ins_a_control_starts::recording_git::{
    recorded_starts,
    recording_context,
};
/// What:
///  `fixture` makes a throwaway folder,
///  `repository` a repository in it,
///  and `git` runs real Git there.
/// Why:
///  Each control arranges its own checkouts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture, repository, git } from './git_fixtures';
/// ```
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    fixture,
    fixture_git_commands::with_no_account_setting::git,
    fixture_repository_makers::repository,
};
/// What:
///  `remove` deletes a throwaway folder.
/// Why:
///  A control leaves nothing behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remove } from './disposable_test_folders';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
/// What:
///  `Path` is a borrowed filesystem path and `PathBuf` the owned one.
/// Why:
///  The controls keep the folders they made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  A repository whose branch `topic` landed on `feature`,
///  and `feature` on `main`,
///  with no checkout of `topic` or `feature`.
/// Why:
///  It is the state seen on 2026-12-24.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Scene = { root: string; repo: string; base: string; tip: string };
/// ```
struct Scene {
    /// The throwaway folder.
    root: PathBuf,
    /// The main checkout,
    /// with links resolved as Git prints it.
    repo: PathBuf,
    /// The commit every branch began from,
    /// which lacks the topic's work.
    base: String,
    /// The topic's landed commit.
    tip: String,
}

/// What:
///  The commit `revision` names in `directory`,
///  read from a branch file the control wrote itself.
/// Why:
///  The controls hand object names to the rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const head = (repo, branch) => readFile(`.git/refs/heads/${branch}`).trim();
/// ```
fn head(
    repo: &Path,
    branch: &str,
) -> String {
    // What: `join` appends the parts; `trim` cuts the newline and `to_owned` makes an owned text.
    // Why:  the file holds one object name.
    return std::fs::read_to_string(repo.join(".git/refs/heads").join(branch))
        .expect("a loose branch")
        .trim()
        .to_owned();
}

/// Commit one new file in `directory`.
fn commit(
    directory: &Path,
    name: &str,
) {
    std::fs::write(directory.join(name), name).expect("a file");
    git(directory, &["add", "--", name]);
    git(directory, &["commit", "--quiet", "--message", name]);
}

/// Add a linked worktree `name` on a new branch of that name at `from`.
fn add(
    scene: &Scene,
    name: &str,
    from: &str,
) -> PathBuf {
    let path: PathBuf = scene.root.join(name);
    let text: &str = path.to_str().expect("a fixture path is text");
    git(
        scene.repo.as_path(),
        &["worktree", "add", "--quiet", "-b", name, text, from],
    );
    return std::fs::canonicalize(path.as_path()).expect("canonical");
}

/// Arrange the state the type `Scene` describes.
fn scene(label: &str) -> Scene {
    let root: PathBuf = fixture(label);
    let made: PathBuf = repository(root.as_path(), "repo");
    let repo: PathBuf = std::fs::canonicalize(made.as_path()).expect("canonical");
    commit(repo.as_path(), "first");
    git(repo.as_path(), &["branch", "-M", "main"]);
    let base: String = head(repo.as_path(), "main");
    git(repo.as_path(), &["switch", "--quiet", "--create", "topic"]);
    commit(repo.as_path(), "topic-work");
    let tip: String = head(repo.as_path(), "topic");
    git(
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    commit(repo.as_path(), "feature-work");
    git(repo.as_path(), &["switch", "--quiet", "main"]);
    git(
        repo.as_path(),
        &["merge", "--quiet", "--no-ff", "--no-edit", "feature"],
    );
    return Scene {
        root,
        repo,
        base,
        tip,
    };
}

/// What:
///  Ask the rule about the topic landed on `feature`,
///  and count the starts that ask about references.
/// Why:
///  Each control reads the answer and its cost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ask(scene: Scene): [Compared, number]
/// ```
fn ask(scene: &Scene) -> (Compared, usize) {
    // What: `let (a, b) = ..` takes the pair apart.
    // Why:  the context starts Git and the log records each start.
    let (context, log) = recording_context(scene.root.as_path());
    let landed: Landed<'_> = Landed {
        branch: "feature",
        tip: scene.tip.as_str(),
    };
    let found: Compared = compared_checkout(
        &context,
        scene.repo.join(".git").as_path(),
        landed,
        scene.root.join("topic-worktree").as_path(),
    )
    .expect("Git answers");
    // What: `filter` keeps the lines the closure `|line| ..` accepts and `count` counts them.
    // Why:  these are the reads that walk history.
    let reads: usize = recorded_starts(log.as_path())
        .iter()
        .filter(|line| {
            return line.contains("for-each-ref");
        })
        .count();
    return (found, reads);
}

/// The branch landed on has a checkout,
/// so it answers and no reference is asked about.
#[test]
fn the_checkout_of_the_branch_landed_on_answers_without_reading_references() {
    let scene: Scene = scene("compared-own");
    let own: PathBuf = scene.root.join("feature-checkout");
    let text: &str = own.to_str().expect("a fixture path is text");
    git(
        scene.repo.as_path(),
        &["worktree", "add", "--quiet", text, "feature"],
    );
    let (found, reads) = ask(&scene);
    assert_eq!(
        found.folder,
        Some(std::fs::canonicalize(own).expect("canonical"))
    );
    assert_eq!(reads, 0);
    remove(scene.root.as_path());
}

/// The main checkout wins over a linked one that went on from the branch,
/// after one read.
#[test]
fn the_main_checkout_that_holds_the_work_answers_after_one_read() {
    let scene: Scene = scene("compared-main");
    let onward: PathBuf = add(&scene, "onward", "feature");
    commit(onward.as_path(), "onward-work");
    let (found, reads) = ask(&scene);
    assert_eq!(found.folder, Some(scene.repo.clone()), "{}", found.named);
    assert_eq!(reads, 1);
    remove(scene.root.as_path());
}

/// Without the main checkout,
/// the branch that holds the whole branch landed on wins over one that only holds the commit,
/// although Git lists that one first.
#[test]
fn a_checkout_the_work_went_on_to_wins_over_one_that_only_holds_it() {
    let scene: Scene = scene("compared-onward");
    let only: PathBuf = add(&scene, "a-holds-the-commit", scene.tip.as_str());
    commit(only.as_path(), "other-work");
    let onward: PathBuf = add(&scene, "b-went-on", "feature");
    commit(onward.as_path(), "onward-work");
    git(
        scene.repo.as_path(),
        &["switch", "--quiet", "--create", "old", scene.base.as_str()],
    );
    let (found, reads) = ask(&scene);
    assert_eq!(found.folder, Some(onward), "{}", found.named);
    assert!(
        found
            .named
            .contains("b-went-on holds feature and so that work"),
        "{}",
        found.named
    );
    assert_eq!(reads, 2);
    remove(scene.root.as_path());
}

/// With nobody holding the whole branch,
/// a checkout that holds the commit and went past it answers.
#[test]
fn a_checkout_that_holds_the_commit_answers_when_none_holds_the_branch() {
    let scene: Scene = scene("compared-holds");
    let only: PathBuf = add(&scene, "holds-the-commit", scene.tip.as_str());
    commit(only.as_path(), "other-work");
    git(
        scene.repo.as_path(),
        &["switch", "--quiet", "--create", "old", scene.base.as_str()],
    );
    let (found, _reads) = ask(&scene);
    assert_eq!(found.folder, Some(only), "{}", found.named);
    assert!(
        found.named.contains("holds-the-commit holds that work too"),
        "{}",
        found.named
    );
    remove(scene.root.as_path());
}

/// With no branch checked out anywhere,
/// nothing is asked about references,
/// which without a name would list every one.
#[test]
fn no_reference_is_asked_about_when_no_checkout_has_a_branch() {
    let scene: Scene = scene("compared-detached");
    git(scene.repo.as_path(), &["switch", "--quiet", "--detach"]);
    let (found, reads) = ask(&scene);
    assert_eq!(found.folder, None, "{}", found.named);
    assert_eq!(reads, 0);
    remove(scene.root.as_path());
}

/// A linked checkout whose branch is the landed commit itself,
/// and checkouts without the commit,
/// are no place to compare with.
#[test]
fn a_checkout_that_is_the_landed_commit_or_lacks_it_is_passed_over() {
    let scene: Scene = scene("compared-none");
    let _twin: PathBuf = add(&scene, "twin", scene.tip.as_str());
    let _behind: PathBuf = add(&scene, "behind", scene.base.as_str());
    git(
        scene.repo.as_path(),
        &["switch", "--quiet", "--create", "old", scene.base.as_str()],
    );
    let (found, reads) = ask(&scene);
    assert_eq!(found.folder, None, "{}", found.named);
    assert!(
        found.named.starts_with("no checkout has feature,"),
        "{}",
        found.named
    );
    assert_eq!(reads, 1);
    remove(scene.root.as_path());
}
