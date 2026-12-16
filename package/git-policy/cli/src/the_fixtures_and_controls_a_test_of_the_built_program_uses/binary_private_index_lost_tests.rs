//! What:
//!  A commit whose private index went while the command that prepared it was still staged:
//!  the index file removed,
//!  the commit's scratch tree emptied,
//!  the scratch tree replaced by another directory,
//!  the same loss under `--amend`,
//!  and each of those again in the window between the preparation's presence question and the tree read,
//!  in the amend's tree read,
//!  and before real `git commit` starts on that copy in the shadow,
//!  on a detached head,
//!  and,
//!  for the last one,
//!  on a checked-out branch whose configuration hands the commit to real Git,
//! Why:
//!  The private index is the wrapper's own copy of what the person staged,
//!  and a commit's content is read from it after the staging is over.
//!  `git write-tree` answers with the empty tree for an index that is gone,
//!  and a listing that compares the base against a gone index names every path of the base as deleted,
//!  so a commit that reads either one while the copy is gone lands a tree that holds nothing,
//!  and it exits `0`:
//!  the person's whole checkout is deleted from the branch by a command that reported success.
//!  The wrapper is paused at a marker of the test-only phase signal (`CLI_GIT_TEST_ONLY_PHASE_SIGNAL`):
//!  after its staging,
//!  for the three states a review reproduced,
//!  or before a read that builds what the commit lands,
//!  for the window this round closes.
//!  The loss is made while it waits,
//!  and it is released;
//!  nothing here is a stand-in.
//!  The control that changes nothing at that same marker shows the machinery of the others is sound:
//!  a commit staged and left alone lands the edit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! pauseAt('service-staged'); await removeFile(privateIndex); release(); expect(await commit()).toRefuse();
//! ```

use super::commit::{
    git_text,
    remove_settled,
    wrapped_commit,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::{
    Fixture,
    FixtureService,
};
use crate::support_fixture_service_start::start_fixture_service;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_running_a_command_and_reading_the_answer::git;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::REPOSITORY_SCRATCH;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::PHASE_SIGNAL_VARIABLE;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
use std::time::{
    Duration,
    Instant,
};

/// The longest a control waits for the paused wrapper or for its own answerer,
/// far beyond a healthy run.
pub(super) const PATIENCE: Duration = Duration::from_secs(120);

/// The name of the private index inside the commit's scratch tree.
/// Why:
///   It is `commit_index.rs`'s `COMMIT_INDEX_NAME`,
///  which a target outside the library reaches only as a name of its own,
///  and a control that removed another file there would prove nothing.
pub(super) const PRIVATE_INDEX: &str = "commit.index";

/// The phase marker a commit reaches once it has staged its private index,
/// which is before the preparation asks whether that copy is still there.
pub(super) const STAGED: &str = "service-staged";

/// The phase marker a commit reaches between the preparation's presence question and the change list,
///  which the service builds the commit from,
/// and which is one window the round closes.
pub(super) const CHANGED_PATHS_READ: &str = "service-changed-paths-read";

/// The phase marker a commit reaches between the preparation's presence question and the tree an amendment records,
///  which that amendment writes from the private index,
/// and which is the other window the round closes.
pub(super) const TREE_READ: &str = "service-tree-read";

/// The phase marker a commit reaches once the shadow stands and before real `git commit` starts in it,
///  which reads the private index itself,
/// and which is the window this round closes.
pub(super) const BUILD_START: &str = "service-build-start";

/// The commit most controls of this file run:
/// one named path,
/// which the wrapper stages in its own private index before anything reads it.
const THE_COMMIT: &[&str] = &["commit", "--quiet", "--message=more", "--", "a.txt"];

/// The amend a control of the amend's tree runs:
/// the same named path,
/// whose tree an amendment takes from the private index whole.
const THE_AMEND: &[&str] = &[
    "commit",
    "--quiet",
    "--amend",
    "--message=amended",
    "--",
    "a.txt",
];

/// What a control does to the commit's scratch tree while the wrapper waits at the marker.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Loss {
    /// Nothing:
    /// the commit must land the edit,
    /// which is what proves the other controls' machinery sound.
    Nothing,
    /// The private index file alone goes,
    /// and the tree around it stays.
    TheIndex,
    /// The tree stays and everything in it goes.
    Emptied,
    /// The tree goes and another directory stands under its name.
    Replaced,
}

/// A repository with two tracked files,
/// one of them edited,
/// and the service that lands the commit.
struct Case {
    fixture: Fixture,
    repo: PathBuf,
    service: FixtureService,
    /// Where the paused wrapper leaves its markers and waits for its release files.
    markers: PathBuf,
}

/// What:
///  The repository every control of this file commits in,
///  its service,
///  and its marker directory.
/// Why:
///   The commit that is replaced and the commit that replaces it both hold a file,
///  so an amendment that reads an empty tree is never mistaken for the empty amend Git refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const c = case('lost-index'); // seed.txt and a.txt tracked, a.txt edited, service started
/// ```
fn case(name: &str) -> Case {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = fixture.root.join("repo");
    std::fs::create_dir(repo.as_path()).expect("repository directory");
    git(
        &fixture,
        &repo,
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(repo.join("seed.txt"), "seed\n").expect("seed");
    git(&fixture, &repo, &["add", "--", "seed.txt"]);
    git(&fixture, &repo, &["commit", "--quiet", "--message=initial"]);
    std::fs::write(repo.join("a.txt"), "base\n").expect("a");
    git(&fixture, &repo, &["add", "--", "a.txt"]);
    git(&fixture, &repo, &["commit", "--quiet", "--message=base"]);
    git(
        &fixture,
        &repo,
        &["config", "maintenance.autoDetach", "false"],
    );
    std::fs::write(repo.join("a.txt"), "base\nmore\n").expect("edit");
    let markers: PathBuf = fixture.root.join("markers");
    std::fs::create_dir(&markers).expect("markers");
    let service: FixtureService = start_fixture_service(&fixture);
    service.serve(&fixture, repo.join(".git").as_path());
    return Case {
        fixture,
        repo,
        service,
        markers,
    };
}

/// What:
///  The directory that holds the private index the commit waiting at the marker built,
///  which is the one it reads its content from.
/// Why:
///   The commit makes one tree per attempt under a name of its own,
///  and the paused command has made exactly one,
///  so a control names it by asking the repository rather than by rebuilding the name.
///  A repository whose scratch folder cannot be proved private makes the tree in the Git directory itself,
///  which the second place below covers.
///  The matrix harness makes the same loss at the same instants,
///  so both files read the tree through this one answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tree = [join(gitDir, REPOSITORY_SCRATCH.current), gitDir].flatMap(readdirSync).find((dir) => existsSync(join(dir, 'commit.index')));
/// ```
pub(super) fn scratch_tree(repo: &Path) -> PathBuf {
    let git_dir: PathBuf = repo.join(".git");
    let places: [PathBuf; 2] = [git_dir.join(REPOSITORY_SCRATCH.current), git_dir.clone()];
    let trees: Vec<PathBuf> = places
        .iter()
        .flat_map(|place| {
            return std::fs::read_dir(place.as_path())
                .into_iter()
                .flatten()
                .flatten();
        })
        .map(|entry| {
            return entry.path();
        })
        .filter(|tree| {
            return tree.join(PRIVATE_INDEX).is_file();
        })
        .collect();
    assert_eq!(
        trees.len(),
        1,
        "the paused commit left one private index under {}: {trees:?}",
        git_dir.display()
    );
    return trees[0].clone();
}

/// The private index the paused commit reads its content from.
pub(super) fn private_index(repo: &Path) -> PathBuf {
    return scratch_tree(repo).join(PRIVATE_INDEX);
}

/// What:
///  Makes the loss a control names inside the paused commit's scratch tree.
/// Why:
///   These are the three states a review reproduced a landed empty tree from,
///  and each is made the way its own words say:
///  the one file gone,
///  the tree's entries gone,
///  or the tree itself gone and another one under its name.
///  The tree moved aside is named for this call,
///  so a matrix that replaces many trees never moves two of them under one name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// switch (loss) { case 'index': unlinkSync(index); break; case 'emptied': rmSync(tree, {recursive:true}); mkdirSync(tree); break; case 'replaced': renameSync(tree, aside); mkdirSync(tree); }
/// ```
pub(super) fn make_the_loss(
    repo: &Path,
    loss: Loss,
) {
    let tree: PathBuf = scratch_tree(repo);
    match loss {
        Loss::Nothing => {}
        Loss::TheIndex => {
            std::fs::remove_file(tree.join(PRIVATE_INDEX))
                .expect("the private index the control takes");
        }
        Loss::Emptied => {
            for entry in std::fs::read_dir(tree.as_path())
                .expect("the scratch tree")
                .flatten()
            {
                let path: PathBuf = entry.path();
                if path.is_dir() {
                    std::fs::remove_dir_all(path.as_path()).expect("an entry of the scratch tree");
                } else {
                    std::fs::remove_file(path.as_path()).expect("an entry of the scratch tree");
                }
            }
        }
        Loss::Replaced => {
            let aside: PathBuf = repo.join(".git").join(format!(
                "scratch-tree-of-the-control-{}",
                tree.file_name()
                    .map(|name| {
                        return name.to_string_lossy().into_owned();
                    })
                    .unwrap_or_default()
            ));
            std::fs::rename(tree.as_path(), aside.as_path()).expect("the scratch tree moved aside");
            std::fs::create_dir(tree.as_path()).expect("another directory under its name");
        }
    }
}

/// What:
///  Runs one commit with the wrapper paused after its staging,
///  makes `loss` while it waits,
///  and answers what its caller saw,
///  with the private index the command had built.
/// Why:
///   The marker is the instant between the command's own staging and every read of the private index
///  that builds what lands,
///  so a loss made here is the one a person meets when something removes the wrapper's scratch folder in that window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const seen = await runPaused(['commit','-m','more','--','a.txt'], { at: 'service-staged', doing: () => removeIndex() });
/// ```
fn commit_paused(
    case: &Case,
    arguments: &[&str],
    loss: Loss,
) -> (Observed, PathBuf) {
    return commit_paused_at(case, arguments, loss, STAGED);
}

/// What:
///  The same run,
///  paused at the phase its caller names:
///  the staging,
///  or a read that follows the preparation's presence question.
/// Why:
///   A marker stands where the product already reaches a phase,
///  and the phase each control needs is the one its loss is made in,
///  so the moment is a word of the control rather than a wait for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const seen = await runPaused(commit, { at: phase, doing: () => removeIndex() });
/// ```
fn commit_paused_at(
    case: &Case,
    arguments: &[&str],
    loss: Loss,
    phase: &str,
) -> (Observed, PathBuf) {
    let mut command: Command = wrapped_commit(&case.fixture, &case.repo, arguments);
    command.env("XDG_RUNTIME_DIR", &case.service.runtime);
    command.env(
        PHASE_SIGNAL_VARIABLE,
        format!("{phase}:pause:{}", case.markers.display()),
    );
    let markers: PathBuf = case.markers.clone();
    return std::thread::scope(|scope| {
        let answering = scope.spawn(|| {
            let reached: PathBuf = markers.join(format!("{phase}-1.reached"));
            let began: Instant = Instant::now();
            while !reached.exists() {
                assert!(
                    began.elapsed() < PATIENCE,
                    "never happened: the commit reached {phase} and is held there"
                );
                std::thread::sleep(Duration::from_millis(5));
            }
            let index: PathBuf = private_index(case.repo.as_path());
            make_the_loss(case.repo.as_path(), loss);
            std::fs::write(markers.join(format!("{phase}-1.release")), "").expect("release");
            return index;
        });
        let seen: Observed = observe(&mut command, b"");
        let index: PathBuf = answering.join().expect("the answering thread");
        return (seen, index);
    });
}

/// The text of what the commit wrote to standard error,
/// without the phase marker's own warning lines.
fn refusal_text(seen: &Observed) -> String {
    return String::from_utf8_lossy(seen.stderr.as_slice())
        .lines()
        .filter(|line| {
            return !line.starts_with("[warn] ");
        })
        .collect::<Vec<&str>>()
        .join("\n");
}

/// The branch tip before a commit runs,
/// which says afterwards whether that commit landed.
fn tip(case: &Case) -> String {
    return git_text(&case.fixture, &case.repo, &["rev-parse", "HEAD"]);
}

/// The paths the tip's tree holds,
/// one per line.
fn tip_paths(case: &Case) -> String {
    return git_text(
        &case.fixture,
        &case.repo,
        &["ls-tree", "--name-only", "-r", "HEAD"],
    );
}

/// What:
///  Asserts that a commit refused,
///  named the private index it could not read,
///  and left the branch and the person's staged state exactly as they were.
/// Why:
///   A refusal is the whole of what this window owes a person:
///  nothing landed,
///  the checkout still holds every file,
///  and the words say which file went missing and that the commit was not made.
///  The status is the one the replay's own presence check answers with,
///  `transaction-failed` and `2`,
///  because both are one failure of a private index that went.
///  The paths the branch holds are read before the first assertion and stand in each failure's words,
///  so a control that is red names the tree that landed instead of refusing rather than only its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const landed = tipPaths(case); expect(seen.code).toBe(2); expect(text).toContain(indexPath); expect(tipBefore).toBe(tipAfter); expect(edit).toBe('base\nmore\n');
/// ```
fn assert_refused_without_landing(
    case: &Case,
    seen: &Observed,
    index: &Path,
    tip_before: &str,
) {
    let text: String = refusal_text(seen);
    // What the branch's tree holds now: nothing at all when a gone index was read as a commit that deletes the checkout.
    let landed: String = tip_paths(case);
    assert_eq!(
        seen.code,
        Some(2),
        "{text}\nthe branch now holds: {landed:?}"
    );
    assert!(text.contains("\"code\":\"transaction-failed\""), "{text}");
    assert!(!text.contains("\"type\":\"core-finding\""), "{text}");
    assert!(
        text.contains(index.display().to_string().as_str()),
        "the words name the private index that went: {text}"
    );
    assert!(
        text.contains("was not made"),
        "the words say the commit was not made: {text}"
    );
    assert_eq!(
        git_text(&case.fixture, &case.repo, &["rev-parse", "HEAD"]),
        tip_before,
        "nothing landed: {text}"
    );
    assert_eq!(
        std::fs::read_to_string(case.repo.join("a.txt")).expect("a"),
        "base\nmore\n",
        "the person's edit is intact"
    );
}

/// What:
///  A commit staged and left alone at the marker lands the edit,
///  which is the ordinary case the loss controls are read against.
/// Why:
///  A control that removes nothing there proves the pause and the release do not themselves refuse or lose a commit,
///  so a refusal in the other controls is the loss's and never the machinery's.
#[test]
fn a_commit_left_alone_at_the_marker_lands_the_edit() {
    let case: Case = case("index-kept");
    let before: String = tip(&case);
    let (seen, _index): (Observed, PathBuf) = commit_paused(&case, THE_COMMIT, Loss::Nothing);
    let text: String = refusal_text(&seen);
    assert_eq!(seen.code, Some(0), "{text}");
    assert_ne!(tip(&case), before, "the commit landed: {text}");
    assert_eq!(tip_paths(&case), "a.txt\nseed.txt\n");
    assert_eq!(
        git_text(&case.fixture, &case.repo, &["show", "HEAD:a.txt"]),
        "base\nmore\n",
        "the commit carries the edit"
    );
    remove_settled(&case.fixture);
}

/// What:
///  A commit whose private index went after its staging refuses and lands nothing.
/// Why:
///  `git write-tree` answers with the empty tree for an index that is gone,
///  and a listing against a gone index names every path of the base as deleted,
///  so the commit that read it landed a tree that held nothing and exited `0`.
#[test]
fn a_commit_whose_private_index_went_refuses_and_lands_nothing() {
    let case: Case = case("index-gone");
    let before: String = tip(&case);
    let (seen, index): (Observed, PathBuf) = commit_paused(&case, THE_COMMIT, Loss::TheIndex);
    assert_refused_without_landing(&case, &seen, index.as_path(), before.as_str());
    remove_settled(&case.fixture);
}

/// What:
///  A commit whose scratch tree was emptied after its staging refuses and lands nothing.
/// Why:
///  The person's whole checkout was deleted from the branch by a command that reported success
///  when the tree around the index went.
#[test]
fn a_commit_whose_scratch_tree_was_emptied_refuses_and_lands_nothing() {
    let case: Case = case("index-emptied");
    let before: String = tip(&case);
    let (seen, index): (Observed, PathBuf) = commit_paused(&case, THE_COMMIT, Loss::Emptied);
    assert_refused_without_landing(&case, &seen, index.as_path(), before.as_str());
    remove_settled(&case.fixture);
}

/// What:
///  A commit whose scratch tree was replaced by another directory refuses and lands nothing.
/// Why:
///  A tree under the same name that holds no index is the state a sweep or another command leaves,
///  and the commit read it as an index with nothing staged.
#[test]
fn a_commit_whose_scratch_tree_was_replaced_refuses_and_lands_nothing() {
    let case: Case = case("index-replaced");
    let before: String = tip(&case);
    let (seen, index): (Observed, PathBuf) = commit_paused(&case, THE_COMMIT, Loss::Replaced);
    assert_refused_without_landing(&case, &seen, index.as_path(), before.as_str());
    remove_settled(&case.fixture);
}

/// What:
///  An amendment whose private index went after its staging refuses and lands nothing.
/// Why:
///  An amendment's tree is written from the private index whole and sent as the tree of the commit,
///  so a gone index made the amendment replace the commit with one that held nothing.
#[test]
fn an_amendment_whose_private_index_went_refuses_and_lands_nothing() {
    let case: Case = case("index-gone-amend");
    let before: String = tip(&case);
    let (seen, index): (Observed, PathBuf) = commit_paused(&case, THE_AMEND, Loss::TheIndex);
    assert_refused_without_landing(&case, &seen, index.as_path(), before.as_str());
    remove_settled(&case.fixture);
}

/// What:
///  A commit whose private index goes after the preparation's presence question
///  and before the change list it builds the commit from refuses and lands nothing.
/// Why:
///  The question stands at one instant and the change list is read later,
///  so a copy that goes between them is gone for the read that names what the commit changes,
///  and a listing against a gone index names every path of the base as deleted:
///  the person's whole checkout was deleted from the branch by a command that reported success.
///  The window is the one a scratch tree taken by a sweep or by an attempt that ended leaves,
///  and it had no marker of its own before this round's `service-changed-paths-read`.
#[test]
fn a_commit_whose_private_index_went_before_the_change_list_refuses_and_lands_nothing() {
    let case: Case = case("index-gone-at-change-list");
    let before: String = tip(&case);
    let (seen, index): (Observed, PathBuf) =
        commit_paused_at(&case, THE_COMMIT, Loss::TheIndex, CHANGED_PATHS_READ);
    assert_refused_without_landing(&case, &seen, index.as_path(), before.as_str());
    remove_settled(&case.fixture);
}

/// What:
///  An amendment whose private index goes after the preparation's presence question
///  and before the tree the amend records is written from that copy refuses and lands nothing.
/// Why:
///  An amendment takes its tree from the private index whole,
///  and nothing asked whether that copy was still there before this round,
///  so a loss in this window replaced the branch's commit with one that held nothing.
#[test]
fn an_amendment_whose_private_index_went_before_its_tree_refuses_and_lands_nothing() {
    let case: Case = case("index-gone-at-tree-read-amend");
    let before: String = tip(&case);
    let (seen, index): (Observed, PathBuf) =
        commit_paused_at(&case, THE_AMEND, Loss::TheIndex, TREE_READ);
    assert_refused_without_landing(&case, &seen, index.as_path(), before.as_str());
    remove_settled(&case.fixture);
}

/// What:
///  A commit whose private index goes after the shadow stands
///  and before real `git commit` starts on that copy refuses and lands nothing.
/// Why:
///  The last read of the private index that builds what a commit lands is the one Git does itself,
///  which opens the file `GIT_INDEX_FILE` names,
///  and nothing in the command asked whether that copy was still there before this round.
///  A copy that goes in this window reads as an index with nothing staged,
///  so the commit that landed held a tree without the paths the index held,
///  and it exited `0`.
///  The pause is the instant the shadow stands and the child has not started,
///  and the control removes the one file and releases it.
///  A detached `HEAD` is what makes the service defer to real `git commit`
///  (`config_needs_native` and `forced` in `service_prepare.rs`),
///  so without it the service builds the commit itself and this child never starts.
#[test]
fn a_commit_whose_private_index_went_before_git_starts_refuses_and_lands_nothing() {
    let case: Case = case("index-gone-at-build-start");
    git(
        &case.fixture,
        &case.repo,
        &["switch", "--detach", "--quiet"],
    );
    let before: String = tip(&case);
    let (seen, index): (Observed, PathBuf) =
        commit_paused_at(&case, THE_COMMIT, Loss::TheIndex, BUILD_START);
    assert_refused_without_landing(&case, &seen, index.as_path(), before.as_str());
    remove_settled(&case.fixture);
}

/// What:
///  The one setting that makes the service hand a commit to real Git,
///  written into the control's repository.
/// Why:
///  The road real `git commit` takes is chosen by the repository's configuration
///  (`config_needs_native` in `service_prepare_changes_config_and_pathspec_steps.rs`),
///  and a detached head is only one of the states that choose it.
///  `commit.verbose` changes no byte of a commit whose message came on the command line,
///  so a fixture takes that road through a key of the same list,
///  without a signing key,
///  as `binary_commit_shape_tree_tests.rs` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// git(fixture, repo, ['config', 'commit.verbose', 'true']);
/// ```
fn a_commit_git_builds(case: &Case) {
    git(
        &case.fixture,
        &case.repo,
        &["config", "commit.verbose", "true"],
    );
}

/// What:
///  A commit on a checked-out branch whose configuration makes the service hand it to real Git,
///  staged and left alone at the marker,
///  lands the edit.
/// Why:
///  A loss control on this road proves nothing unless the road itself is shown to reach real `git commit`
///  and to land an ordinary commit when nothing goes wrong.
///  The marker the Git-built build reaches is the proof that it did:
///  `service-build-start` stands only in the child's build,
///  and the control waits for it before it releases the commit untouched.
#[test]
fn a_commit_on_a_checked_out_branch_that_git_builds_left_alone_lands_the_edit() {
    let case: Case = case("index-kept-git-built-branch");
    a_commit_git_builds(&case);
    let before: String = tip(&case);
    let (seen, _index): (Observed, PathBuf) =
        commit_paused_at(&case, THE_COMMIT, Loss::Nothing, BUILD_START);
    let text: String = refusal_text(&seen);
    assert_eq!(seen.code, Some(0), "{text}");
    assert_ne!(tip(&case), before, "the commit landed: {text}");
    assert_eq!(tip_paths(&case), "a.txt\nseed.txt\n");
    assert_eq!(
        git_text(&case.fixture, &case.repo, &["show", "HEAD:a.txt"]),
        "base\nmore\n",
        "the commit carries the edit"
    );
    assert!(
        case.markers
            .join(format!("{BUILD_START}-1.reached"))
            .exists(),
        "the commit reached the phase where real Git builds it"
    );
    remove_settled(&case.fixture);
}

/// What:
///  A commit on a checked-out branch that real Git builds,
///  whose private index went before that child starts,
///  refuses and lands nothing.
/// Why:
///  The round's guard sits where real `git commit`'s own read of the private index starts,
///  and the earlier control proves it on a detached head,
///  which is not the state a person commits in.
///  A branch whose configuration signs is the state that road is taken in at a desk,
///  and this control takes the same road,
///  so a branch that skipped the guard would land a tree without the paths the index held here.
#[test]
fn a_commit_on_a_checked_out_branch_whose_private_index_went_before_git_starts_refuses_and_lands_nothing()
 {
    let case: Case = case("index-gone-at-build-start-branch");
    a_commit_git_builds(&case);
    let before: String = tip(&case);
    let (seen, index): (Observed, PathBuf) =
        commit_paused_at(&case, THE_COMMIT, Loss::TheIndex, BUILD_START);
    assert_refused_without_landing(&case, &seen, index.as_path(), before.as_str());
    remove_settled(&case.fixture);
}

/// What:
///  A commit on a checked-out branch that real Git builds,
///  whose scratch tree was emptied before that child starts,
///  refuses and lands nothing.
/// Why:
///  A sweep or an attempt that ended can take every entry of the tree around the private index,
///  and the child's own read of the index it was given is the last read that builds what lands.
#[test]
fn a_commit_on_a_checked_out_branch_whose_scratch_tree_was_emptied_before_git_starts_refuses_and_lands_nothing()
 {
    let case: Case = case("index-emptied-at-build-start-branch");
    a_commit_git_builds(&case);
    let before: String = tip(&case);
    let (seen, index): (Observed, PathBuf) =
        commit_paused_at(&case, THE_COMMIT, Loss::Emptied, BUILD_START);
    assert_refused_without_landing(&case, &seen, index.as_path(), before.as_str());
    remove_settled(&case.fixture);
}

/// What:
///  A commit on a checked-out branch that real Git builds,
///  whose scratch tree was replaced by another directory before that child starts,
///  refuses and lands nothing.
/// Why:
///  A tree under the same name that holds no index is what a sweep or another command leaves,
///  and the child read it as an index with nothing staged.
#[test]
fn a_commit_on_a_checked_out_branch_whose_scratch_tree_was_replaced_before_git_starts_refuses_and_lands_nothing()
 {
    let case: Case = case("index-replaced-at-build-start-branch");
    a_commit_git_builds(&case);
    let before: String = tip(&case);
    let (seen, index): (Observed, PathBuf) =
        commit_paused_at(&case, THE_COMMIT, Loss::Replaced, BUILD_START);
    assert_refused_without_landing(&case, &seen, index.as_path(), before.as_str());
    remove_settled(&case.fixture);
}
