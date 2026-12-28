//! What:
//!  The built program looking again at a worktree whose branch landed on `main`,
//!  from the main checkout and from another linked worktree.
//! Why:
//!  A worktree with ignored files goes only when another checkout holds the same bytes,
//!  and issue 7273 is that checkout being whichever one the looking command ran in.
//!  It is the checkout that has the branch the work landed on,
//!  here the main checkout.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const scene = keptOnMain('label'); copyIgnored(scene.repo); wrapped(scene.feature, ['merge', 'main']); expect(existsSync(scene.topic)).toBe(false);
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

/// The branch whose worktree stands for another session's work.
const FEATURE: &str = "feature";

/// The branch that lands on `main`,
/// made from the feature branch.
const TOPIC: &str = "topic";

/// A branch made from the feature branch whose landing on `main` makes a later sweep.
const SIDE: &str = "side";

/// The ignored file the landed worktree holds.
const DRAFT: &str = "draft.secret";

/// What:
///  A repository on `main` with a linked worktree for each branch.
/// Why:
///  Every control of this file looks again at the topic's worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Scene = { fixture: Fixture; repo: string; feature: string; topic: string };
/// ```
struct Scene {
    /// The throwaway folder and its service.
    fixture: Fixture,
    /// The main checkout,
    /// which holds `main`.
    repo: PathBuf,
    /// The linked worktree of the feature branch.
    feature: PathBuf,
    /// The linked worktree of the branch that lands.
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

/// Add a linked worktree on a new branch made from `from`,
/// noted as made by this program.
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
    return path;
}

/// What:
///  Build the scene:
///  the topic branch holds one commit and one ignored file,
///  and `main` holds a commit the topic branch does not,
///  so that the landing is a merge commit.
/// Why:
///  A fast-forward would leave `main` on the topic's own tip,
///  which the sweep reads as that branch being in use.
fn scene(label: &str) -> Scene {
    let fixture: Fixture = fixture(label);
    let repo: PathBuf = fixture.root.join("repo");
    std::fs::create_dir(repo.as_path()).expect("the repository directory");
    git(
        &fixture,
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(repo.join(".gitignore"), "*.secret\n").expect("the ignore rule");
    git(&fixture, repo.as_path(), &["add", "--", ".gitignore"]);
    commit_file(&fixture, repo.as_path(), "first.txt");
    let feature: PathBuf = add_worktree(&fixture, repo.as_path(), FEATURE, "main");
    let topic: PathBuf = add_worktree(&fixture, repo.as_path(), TOPIC, FEATURE);
    // The side branch has a worktree of its own to commit in; only its name is merged later.
    let side: PathBuf = add_worktree(&fixture, repo.as_path(), SIDE, FEATURE);
    commit_file(&fixture, topic.as_path(), "topic-work.txt");
    commit_file(&fixture, side.as_path(), "side-work.txt");
    commit_file(&fixture, repo.as_path(), "main-work.txt");
    std::fs::write(topic.join(DRAFT), "the draft\n").expect("the ignored file");
    // What: `Scene { fixture, .. }` builds the record; a field named like a variable takes its value.
    // Why:  hand them to the control.
    return Scene {
        fixture,
        repo,
        feature,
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
///  Land the topic branch on `main` in the main checkout while `main` lacks the ignored file,
///  so the sweep keeps the worktree and remembers it.
/// Why:
///  A later merge then looks at it again.
fn kept_on_main(label: &str) -> Scene {
    let scene: Scene = scene(label);
    let said: String = merge_and_settle(&scene, scene.repo.as_path(), TOPIC);
    assert!(scene.topic.exists(), "the topic's worktree stays: {said}");
    assert!(said.contains(DRAFT), "the reason names the file: {said}");
    return scene;
}

/// Write `bytes` as the ignored file of `directory`.
fn write_draft(
    directory: &Path,
    bytes: &str,
) {
    std::fs::write(directory.join(DRAFT), bytes).expect("the ignored file of a checkout");
}

/// What:
///  Land the side branch on `main` with real Git,
///  which starts no sweep.
/// Why:
///  The feature branch's later merge of `main` then brings in two branches made from it,
///  a set no sweep was queued for,
///  so the service looks again.
fn land_side_on_main(scene: &Scene) {
    git(
        &scene.fixture,
        scene.repo.as_path(),
        &["merge", "--quiet", "--no-edit", SIDE],
    );
}

/// What:
///  Move the checkout at `directory` to a new branch at a commit older than the topic's work.
/// Why:
///  Its old branch then has no checkout there.
fn leave_the_topic_behind(
    scene: &Scene,
    directory: &Path,
) {
    git(
        &scene.fixture,
        directory,
        &["switch", "--quiet", "--create", "elsewhere", "main^^"],
    );
}

/// What:
///  Make a branch from the side branch and merge it into the side branch in its worktree.
/// Why:
///  That starts a sweep,
///  which looks again at what it kept,
///  and leaves no checkout holding the topic's work that did not hold it before.
fn look_again_without_the_topic(scene: &Scene) -> String {
    let side: PathBuf = scene.fixture.root.join(SIDE);
    let child: PathBuf = add_worktree(&scene.fixture, scene.repo.as_path(), "side-child", SIDE);
    commit_file(&scene.fixture, child.as_path(), "side-child-work.txt");
    return merge_and_settle(scene, side.as_path(), "side-child");
}

/// What:
///  The shape seen on 2026-12-24:
///  the topic lands on the feature branch and its worktree is kept,
///  the feature branch then lands on `main`,
///  and the feature branch's worktree is removed.
/// Why:
///  No checkout has the branch the topic landed on,
///  while its work went on to `main`.
fn kept_on_a_branch_that_went_on(label: &str) -> Scene {
    let scene: Scene = scene(label);
    let said: String = merge_and_settle(&scene, scene.feature.as_path(), TOPIC);
    assert!(scene.topic.exists(), "the topic's worktree stays: {said}");
    git(
        &scene.fixture,
        scene.repo.as_path(),
        &["merge", "--quiet", "--no-edit", FEATURE],
    );
    // What: `to_str` views a path as text, and `expect` stops the test when it is not UTF-8.
    // Why:  Git takes the folder as an argument.
    let feature: &str = scene.feature.to_str().expect("a fixture path is text");
    git(
        &scene.fixture,
        scene.repo.as_path(),
        &["worktree", "remove", feature],
    );
    return scene;
}

/// The main checkout holds the file,
/// so the worktree goes although the branch it landed on has no checkout.
#[test]
fn a_look_after_the_destination_went_on_removes_what_main_holds() {
    let scene: Scene = kept_on_a_branch_that_went_on("binary-compared-went-on");
    write_draft(scene.repo.as_path(), "the draft\n");
    let said: String = merge_and_settle(&scene, scene.repo.as_path(), SIDE);
    assert!(!scene.topic.exists(), "the topic's worktree goes: {said}");
    remove(&scene.fixture);
}

/// The main checkout holds other bytes,
/// so the worktree stays and the reason says which checkout was compared and why that one.
#[test]
fn a_look_after_the_destination_went_on_names_main_and_why() {
    let scene: Scene = kept_on_a_branch_that_went_on("binary-compared-went-on-names");
    write_draft(scene.repo.as_path(), "another draft\n");
    let said: String = merge_and_settle(&scene, scene.repo.as_path(), SIDE);
    assert!(scene.topic.exists(), "the topic's worktree stays: {said}");
    let named: String = format!(
        "{}, the main checkout, taken because no checkout has {FEATURE}, the branch it landed on, and main holds that work too,",
        scene.repo.display()
    );
    assert!(
        said.contains(named.as_str()),
        "the reason names the place and why: {said}"
    );
    remove(&scene.fixture);
}

/// The main checkout left the work behind and a linked checkout's branch went on from the destination,
/// so that checkout is compared.
#[test]
fn a_look_compares_with_the_linked_checkout_the_work_went_on_to() {
    let scene: Scene = kept_on_a_branch_that_went_on("binary-compared-went-on-linked");
    let onward: PathBuf = add_worktree(&scene.fixture, scene.repo.as_path(), "onward", FEATURE);
    commit_file(&scene.fixture, onward.as_path(), "onward-work.txt");
    leave_the_topic_behind(&scene, scene.repo.as_path());
    write_draft(onward.as_path(), "the draft\n");
    let said: String = look_again_without_the_topic(&scene);
    assert!(!scene.topic.exists(), "the topic's worktree goes: {said}");
    remove(&scene.fixture);
}

/// Once `main` holds the file,
/// a look from the main checkout removes the worktree.
#[test]
fn a_look_from_the_main_checkout_removes_what_main_holds() {
    let scene: Scene = kept_on_main("binary-compared-from-main");
    write_draft(scene.repo.as_path(), "the draft\n");
    let said: String = merge_and_settle(&scene, scene.repo.as_path(), SIDE);
    assert!(!scene.topic.exists(), "the topic's worktree goes: {said}");
    remove(&scene.fixture);
}

/// The same state looked at from another linked worktree,
/// which lacks the file,
/// answers the same.
#[test]
fn a_look_from_a_linked_worktree_removes_what_main_holds() {
    let scene: Scene = kept_on_main("binary-compared-from-linked");
    land_side_on_main(&scene);
    write_draft(scene.repo.as_path(), "the draft\n");
    let said: String = merge_and_settle(&scene, scene.feature.as_path(), "main");
    assert!(!scene.topic.exists(), "the topic's worktree goes: {said}");
    remove(&scene.fixture);
}

/// What:
///  The linked worktree holds the same bytes and `main` holds others.
/// Why:
///  The worktree stays,
///  and the reason names the main checkout,
///  which is what was compared.
#[test]
fn a_look_from_a_linked_worktree_compares_with_the_main_checkout_and_names_it() {
    let scene: Scene = kept_on_main("binary-compared-names-main");
    land_side_on_main(&scene);
    write_draft(scene.repo.as_path(), "another draft\n");
    write_draft(scene.feature.as_path(), "the draft\n");
    let said: String = merge_and_settle(&scene, scene.feature.as_path(), "main");
    assert!(scene.topic.exists(), "the topic's worktree stays: {said}");
    // What: `.display()` views a path as printable text.
    // Why:  the reason prints the path this way.
    let named: String = format!("{}, the checkout of main,", scene.repo.display());
    // What: the doctor's report, not the words of the merge.
    // Why:  the first look gave this reason already, and a kept worktree is named once for one reason.
    let report: String = stderr_of(&run_wrapped(
        &scene.fixture,
        scene.repo.as_path(),
        &["monochromatic-git-policy-cli", "doctor", "--every-line"],
    ));
    assert!(
        report.contains(named.as_str()),
        "the reason names the place: {report}"
    );
    remove(&scene.fixture);
}

/// What:
///  The main checkout moved to another branch,
///  and no checkout has a branch that holds the topic's work.
/// Why:
///  The worktree stays and the reason names the branch and what was looked for,
///  although other checkouts hold the same bytes.
#[test]
fn a_worktree_stays_when_no_checkout_has_the_branch_it_landed_on() {
    let scene: Scene = kept_on_main("binary-compared-no-checkout");
    leave_the_topic_behind(&scene, scene.repo.as_path());
    write_draft(scene.repo.as_path(), "the draft\n");
    write_draft(scene.feature.as_path(), "the draft\n");
    let said: String = look_again_without_the_topic(&scene);
    assert!(scene.topic.exists(), "the topic's worktree stays: {said}");
    // What: `lines` cuts the words into lines and `any` asks whether one of them passes the closure `|line| ..`.
    // Why:  the first look's notice names the file too, so both are looked for in one line.
    assert!(
        said.lines().any(|line| {
            return line.contains("no checkout has main,")
                && line.contains("no other checkout's branch has gone on from its last commit")
                && line.contains(DRAFT);
        }),
        "one reason names the branch and the file: {said}"
    );
    remove(&scene.fixture);
}

/// What:
///  No checkout has `main` and the landed worktree holds no ignored file any more.
/// Why:
///  Nothing of it would be lost,
///  so it goes.
#[test]
fn a_worktree_with_no_ignored_file_goes_when_no_checkout_has_its_branch() {
    let scene: Scene = kept_on_main("binary-compared-nothing-to-lose");
    land_side_on_main(&scene);
    git(
        &scene.fixture,
        scene.repo.as_path(),
        &["switch", "--quiet", "--create", "elsewhere"],
    );
    std::fs::remove_file(scene.topic.join(DRAFT)).expect("the person takes the file away");
    let said: String = merge_and_settle(&scene, scene.feature.as_path(), "main");
    assert!(!scene.topic.exists(), "the topic's worktree goes: {said}");
    remove(&scene.fixture);
}

/// What:
///  The topic landed by real Git,
///  so no sweep remembered it,
///  and a linked worktree then merges `main`.
/// Why:
///  Its work is on `main`,
///  so the main checkout is compared and not the worktree that merged.
#[test]
fn a_branch_main_already_holds_is_compared_with_the_main_checkout() {
    let scene: Scene = scene("binary-compared-without-a-memory");
    git(
        &scene.fixture,
        scene.repo.as_path(),
        &["merge", "--quiet", "--no-edit", TOPIC],
    );
    write_draft(scene.repo.as_path(), "the draft\n");
    let said: String = merge_and_settle(&scene, scene.feature.as_path(), "main");
    assert!(!scene.topic.exists(), "the topic's worktree goes: {said}");
    remove(&scene.fixture);
}

/// What:
///  The lines of `said` that name `worktree` as a worktree the commit service kept.
/// Why:
///  The merge and the next command print other lines too,
///  and a control of the kept notice counts only this worktree's notice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keptLinesOf = (said, worktree) => said.split('\n').filter((l) => l.includes('the commit service left the worktree') && l.includes(worktree));
/// ```
fn kept_notice_lines_for(
    said: &str,
    worktree: &Path,
) -> Vec<String> {
    let named: String = worktree.display().to_string();
    return said
        .lines()
        .filter(|line| {
            return line.contains("the commit service left the worktree")
                && line.contains(named.as_str());
        })
        .map(str::to_owned)
        .collect();
}

/// What:
///  Two landings keep one worktree for the same reason,
///  and the second command prints no second notice.
/// Why:
///  Every landing retries the kept worktree,
///  so a repository with long-lived worktrees must not print the same kept line after every merge.
#[test]
fn a_kept_worktree_kept_again_for_the_same_reason_is_not_named_again() {
    let scene: Scene = scene("binary-kept-notice-same-reason");
    let first: String = merge_and_settle(&scene, scene.repo.as_path(), TOPIC);
    assert!(scene.topic.exists(), "the topic's worktree stays: {first}");
    let first_lines: Vec<String> = kept_notice_lines_for(first.as_str(), scene.topic.as_path());
    assert_eq!(
        first_lines.len(),
        1,
        "the first landing names it once: {first}"
    );
    let second: String = look_again_without_the_topic(&scene);
    let second_lines: Vec<String> = kept_notice_lines_for(second.as_str(), scene.topic.as_path());
    assert_eq!(
        (first_lines.len(), second_lines.len()),
        (1, 0),
        "the second landing for the same reason names it no more: first {first_lines:?}, second {second_lines:?}, all: {second}"
    );
    remove(&scene.fixture);
}

/// What:
///  A kept worktree whose reason changes is named again on the next command.
/// Why:
///  Only the same reason is quiet;
///  a lock that now keeps the worktree is news a person must read.
#[test]
fn a_kept_worktree_kept_for_another_reason_is_named_again() {
    let scene: Scene = scene("binary-kept-notice-other-reason");
    let first: String = merge_and_settle(&scene, scene.repo.as_path(), TOPIC);
    assert!(scene.topic.exists(), "the topic's worktree stays: {first}");
    let first_lines: Vec<String> = kept_notice_lines_for(first.as_str(), scene.topic.as_path());
    assert_eq!(
        first_lines.len(),
        1,
        "the first landing names it once: {first}"
    );
    let topic: &str = scene.topic.to_str().expect("a fixture path is text");
    git(
        &scene.fixture,
        scene.repo.as_path(),
        &[
            "worktree",
            "lock",
            "--reason",
            "the control locks it",
            topic,
        ],
    );
    let second: String = look_again_without_the_topic(&scene);
    let second_lines: Vec<String> = kept_notice_lines_for(second.as_str(), scene.topic.as_path());
    assert_eq!(
        second_lines.len(),
        1,
        "the changed reason names it again: {second_lines:?}, all: {second}"
    );
    assert!(
        second_lines[0].contains("it is locked, and a lock is a promise to keep it"),
        "the new line names the lock: {:?}",
        second_lines
    );
    remove(&scene.fixture);
}

/// What:
///  The doctor lists every kept worktree with its reason each time it is asked.
/// Why:
///  Quietness between landings must not hide a worktree from a person asking why it stays.
#[test]
fn doctor_lists_a_kept_worktree_with_its_reason_each_time() {
    let scene: Scene = scene("binary-kept-notice-doctor");
    let first: String = merge_and_settle(&scene, scene.repo.as_path(), TOPIC);
    assert!(scene.topic.exists(), "the topic's worktree stays: {first}");
    let named: String = scene.topic.display().to_string();
    for attempt in ["first", "second"] {
        let report: String = stderr_of(&run_wrapped(
            &scene.fixture,
            scene.repo.as_path(),
            &["monochromatic-git-policy-cli", "doctor", "--every-line"],
        ));
        assert!(
            report.contains("kept worktree:")
                && report.contains(named.as_str())
                && report.contains(DRAFT),
            "doctor lists the kept worktree on its {attempt} run: {report}"
        );
    }
    remove(&scene.fixture);
}
