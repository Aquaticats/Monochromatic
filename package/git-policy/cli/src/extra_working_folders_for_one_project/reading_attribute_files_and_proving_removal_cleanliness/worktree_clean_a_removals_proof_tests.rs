//! Controls for the cleanliness proof a removal makes:
//! one repository per state the owner's answer of 2026-11-29 lets a removal pass,
//! built by real Git,
//! each proven clean where its files are clean and refused where a person's change stands,
//! with stock Git's own removal of a plain worktree of the same repository in the
//! same state beside it for the answer the two are compared against.
//! Why one control per state and a second one each:
//!  The proof is what refuses a removal whose files Git would keep,
//!  so a control that only proved a clean state would pass on a proof that refused nothing,
//! and one that only refused would pass on a proof that took a person's file.
//!  Issue 6689 measured the nine states where this crate's proof was the stricter of Git's own,
//!  and the four here are the ones the owner answered for,
//! because their files are clean and only Git's own state is unusual.

use super::*;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    age,
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::{
    git,
    git_output,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_text,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_context,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::CleanRefusalKind;
use crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::a_worktrees_cleanliness_sentence::a_worktrees_cleanliness_sentence;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  One repository six commits deep with a linked worktree of it at `slot`,
///  a second worktree of the same repository at `plain`,
///  and the registration Git made for the slot.
/// Why the plain one:
///  Stock Git's own removal runs only on a worktree it serves,
///  and the answer this proof has to give is the one that removal gives,
///  so each state is built twice and one of the two is Git's.
/// Why six:
///  A bisect over a shorter history ends the moment it starts,
///  and a state whose bisect had ended would prove nothing about one in progress.
struct Twins {
    /// The folder this control removes however it ends.
    root: PathBuf,
    /// The repository both worktrees belong to.
    repository: PathBuf,
    /// The repository's common Git directory.
    common_dir: PathBuf,
    /// The worktree whose cleanliness this proof is asked about.
    slot: PathBuf,
    /// The directory Git keeps for the slot.
    registration: PathBuf,
    /// The worktree stock Git's own removal is run on.
    plain: PathBuf,
}

/// What:
///  Six commits that each rewrite one tracked file,
///  so a bisect has a range to run in and every commit's tree differs from the last.
/// Why:
///  A bisect needs a commit that is bad and one that is good,
///  and a rebase stopped on its third step needs three commits above the one it stopped at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const line of [1,2,3,4,5,6]) { write('a.txt', `line ${line}\n`); git('add','a.txt'); git('commit','--message', `line ${line}`); }
/// ```
fn six_commits(repository: &Path) {
    for line in 1..=6 {
        std::fs::write(repository.join("a.txt"), format!("line {line}\n"))
            .expect("the file writes");
        git(repository, &["add", "a.txt"]);
        git(
            repository,
            &[
                "commit",
                "--quiet",
                "--message",
                format!("line {line}").as_str(),
            ],
        );
    }
}

/// What:
///  One repository six commits deep and two worktrees of it,
///  each in the state `add` asks Git for and then in the state `make` builds.
/// Why:
///  The state is built by the same closure at both worktrees,
///  so the two differ in nothing but which of them Git's own removal is run on,
///  and the two names `add` states are the only thing a state needs that the two worktrees cannot share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const twins = theTwins('a-state', ['-b', 'one'], (worktree) => git(worktree, ['bisect','start']));
/// ```
fn the_twins(
    name: &str,
    add: &[&str],
    make: impl Fn(&Path),
) -> Twins {
    let root: PathBuf = fixture(name);
    let repository: PathBuf = root.join("repo");
    std::fs::create_dir_all(repository.as_path()).expect("the repository folder");
    git(
        repository.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    six_commits(repository.as_path());
    let slot: PathBuf = root.join("slot");
    let plain: PathBuf = root.join("plain");
    for (worktree, branch) in [(&slot, "one"), (&plain, "two")] {
        let mut words: Vec<&str> = vec!["worktree", "add", "--quiet"];
        words.extend_from_slice(add);
        words.extend_from_slice(&[
            "-b",
            branch,
            worktree.to_str().expect("the fixture path is text"),
        ]);
        git(repository.as_path(), words.as_slice());
    }
    for worktree in [&slot, &plain] {
        make(worktree.as_path());
    }
    return Twins {
        common_dir: repository.join(".git"),
        registration: repository.join(".git/worktrees/slot"),
        root,
        repository,
        slot,
        plain,
    };
}

/// What:
///  What Git's own removal of the plain twin answered.
/// Why:
///  This is the answer the state is allowed to have:
///  the owner's answer follows Git,
///  so a state Git refuses is one this proof must refuse too,
///  and a state Git deletes without a force is one this proof may prove clean.
fn stock_gits_removal_of_the_plain_twin(twins: &Twins) -> std::process::Output {
    return git_output(
        twins.repository.as_path(),
        &[
            "worktree",
            "remove",
            twins.plain.to_str().expect("the fixture path is text"),
        ],
    );
}

/// What:
///  The proof's answer for the slot,
///  on the face a bound slot's removal asks and on the face the copied removal asks first.
/// Why:
///  The two faces judge the same state by two settles,
///  and a state the cheap face refuses on its stat data is the one the content face settles,
///  so a control reads both and says which refused.
fn the_proof_of(twins: &Twins) -> (Result<(), CleanRefusal>, Result<u64, CleanRefusal>) {
    let places: TheWorktreeToProve<'_> = TheWorktreeToProve {
        root: twins.slot.as_path(),
        git_dir: twins.registration.as_path(),
        common_dir: twins.common_dir.as_path(),
    };
    return (
        check_clean_for_a_removal(&git_context(), &places),
        check_clean_for_a_removal_by_content_counting(&git_context(), &places, None),
    );
}

/// What:
///  The sentence a bound slot's removal prints for this state.
/// Why:
///  The route answers before Git runs and prints this sentence,
///  so a control that reads only the refusal would not say what a person meets.
fn the_sentence_of(refusal: &CleanRefusal) -> String {
    return a_worktrees_cleanliness_sentence("one", refusal);
}

/// What:
///  A worktree in the middle of a bisect holds nothing a person changed:
///  Git deletes it without a force,
///  and this proof proves it clean where its files are clean.
/// Why:
///  `git bisect start` writes `BISECT_START` and `BISECT_LOG` into the worktree's own
///  Git directory and touches no file,
///  so the marks are Git's state and no work of a person's.
#[test]
fn a_bisecting_worktree_whose_files_are_clean_is_proven_clean() {
    let twins: Twins = the_twins("removals-proof-bisect", &[], |worktree: &Path| {
        git(worktree, &["bisect", "start"]);
        git(worktree, &["bisect", "bad", "HEAD"]);
        git(worktree, &["bisect", "good", "HEAD~5"]);
    });
    assert!(
        twins.registration.join("BISECT_START").is_file(),
        "the bisect wrote its own mark into the worktree's Git directory"
    );
    assert_eq!(
        git_text(
            twins.slot.as_path(),
            &["status", "--porcelain", "--ignore-submodules=none"]
        ),
        "",
        "the worktree the bisect runs in holds no change of its own"
    );
    let stock: std::process::Output = stock_gits_removal_of_the_plain_twin(&twins);
    assert_eq!(
        stock.status.code(),
        Some(0),
        "stock Git removes a clean bisecting worktree without a force: {}",
        String::from_utf8_lossy(stock.stderr.as_slice())
    );
    let (by_stat, by_content) = the_proof_of(&twins);
    assert!(
        by_content.is_ok(),
        "a clean bisecting worktree is proven clean by its files: {by_content:?}"
    );
    // The cheap face reads the same state and may refuse it on stat data alone, which is the state the content face
    // settles; what it may never do is refuse the bisect's own marks.
    if let Err(refusal) = by_stat {
        assert_ne!(
            refusal.kind,
            CleanRefusalKind::OperationInProgress("BISECT_START"),
            "the bisect's mark is no state a removal's proof stops at: {refusal}"
        );
    }
    remove(twins.root.as_path());
}

/// What:
///  A bisecting worktree holding an edit is still refused,
///  with the kind a person's change has.
/// Why:
///  The owner's answer covers the four states whose files are clean and no others,
///  and this is the same state with a file a removal would destroy.
#[test]
fn a_bisecting_worktree_holding_an_edit_is_refused() {
    let twins: Twins = the_twins("removals-proof-bisect-changed", &[], |worktree: &Path| {
        git(worktree, &["bisect", "start"]);
        git(worktree, &["bisect", "bad", "HEAD"]);
        git(worktree, &["bisect", "good", "HEAD~5"]);
        std::fs::write(worktree.join("a.txt"), b"nobody committed this\n")
            .expect("the edit writes");
    });
    let stock: std::process::Output = stock_gits_removal_of_the_plain_twin(&twins);
    assert_eq!(
        stock.status.code(),
        Some(128),
        "stock Git refuses a bisecting worktree holding an edit: {}",
        String::from_utf8_lossy(stock.stderr.as_slice())
    );
    let (_, by_content) = the_proof_of(&twins);
    let refusal: CleanRefusal = by_content.expect_err("an edit is not clean");
    assert_eq!(refusal.kind, CleanRefusalKind::FileChanged, "{refusal}");
    assert!(refusal.reason.contains("a.txt"), "{refusal}");
    let sentence: String = the_sentence_of(&refusal);
    assert!(
        sentence.contains("modified or untracked files"),
        "a worktree that holds an edit is called what Git calls it: {sentence}"
    );
    assert!(
        sentence.contains("git worktree remove --force -- one"),
        "the sentence names the one force that passes it: {sentence}"
    );
    remove(twins.root.as_path());
}

/// What:
///  A worktree whose rebase stopped on a clean tree holds nothing a person changed:
///  Git deletes it without a force,
///  and this proof proves it clean.
/// Why:
///  A rebase stopped at an `exec` step keeps its own `rebase-merge` directory and
///  leaves the index equal to the commit it stopped on,
///  so the tree a removal would destroy is clean.
#[test]
fn a_rebase_stopped_on_a_clean_tree_is_proven_clean() {
    let twins: Twins = the_twins("removals-proof-rebase", &[], |worktree: &Path| {
        let stopped: std::process::Output = git_output(
            worktree,
            &[
                "-c",
                "sequence.editor=true",
                "rebase",
                "--interactive",
                "--exec",
                "false",
                "HEAD~3",
            ],
        );
        assert!(
            !stopped.status.success(),
            "the rebase stops at the step that fails"
        );
    });
    assert!(
        twins.registration.join("rebase-merge").is_dir(),
        "the rebase keeps its own directory in the worktree's Git directory"
    );
    assert_eq!(
        git_text(
            twins.slot.as_path(),
            &["status", "--porcelain", "--ignore-submodules=none"]
        ),
        "",
        "the worktree the rebase stopped in holds no change of its own"
    );
    let stock: std::process::Output = stock_gits_removal_of_the_plain_twin(&twins);
    assert_eq!(
        stock.status.code(),
        Some(0),
        "stock Git removes a worktree whose rebase stopped on a clean tree: {}",
        String::from_utf8_lossy(stock.stderr.as_slice())
    );
    let (_, by_content) = the_proof_of(&twins);
    assert!(
        by_content.is_ok(),
        "a worktree whose rebase stopped on a clean tree is proven clean: {by_content:?}"
    );
    remove(twins.root.as_path());
}

/// What:
///  A worktree whose rebase stopped on a clean tree and that holds an untracked file is refused.
/// Why:
///  The files of that worktree are not clean,
///  and an untracked file no ignore rule covers is one a removal would destroy.
#[test]
fn a_stopped_rebase_with_an_untracked_file_is_refused() {
    let twins: Twins = the_twins("removals-proof-rebase-untracked", &[], |worktree: &Path| {
        let stopped: std::process::Output = git_output(
            worktree,
            &[
                "-c",
                "sequence.editor=true",
                "rebase",
                "--interactive",
                "--exec",
                "false",
                "HEAD~3",
            ],
        );
        assert!(
            !stopped.status.success(),
            "the rebase stops at the step that fails"
        );
        std::fs::write(worktree.join("new.txt"), b"nobody added me\n").expect("the file writes");
    });
    let stock: std::process::Output = stock_gits_removal_of_the_plain_twin(&twins);
    assert_eq!(
        stock.status.code(),
        Some(128),
        "stock Git refuses a worktree holding an untracked file: {}",
        String::from_utf8_lossy(stock.stderr.as_slice())
    );
    let (_, by_content) = the_proof_of(&twins);
    let refusal: CleanRefusal = by_content.expect_err("an untracked file is not clean");
    assert_eq!(refusal.kind, CleanRefusalKind::Untracked, "{refusal}");
    assert!(refusal.reason.contains("new.txt"), "{refusal}");
    remove(twins.root.as_path());
}

/// What:
///  A worktree whose `HEAD` is unborn and that holds no file is proven clean:
///  Git deletes it without a force.
/// Why:
///  An unborn `HEAD` has no commit to compare the index with,
///  so "clean" is what Git's own proof makes it:
///  no staged entry and no untracked file.
///  Git writes an index for a worktree it adds `--orphan`
///  (`checkout_worktree` runs `git reset --hard`) and that index holds no entry,
///  and a worktree whose index file is gone is the same state read by the operating system's own answer.
#[test]
fn an_unborn_worktree_holding_no_file_is_proven_clean() {
    let twins: Twins = the_twins(
        "removals-proof-unborn",
        &["--orphan"],
        |_worktree: &Path| {},
    );
    for worktree in [&twins.slot, &twins.plain] {
        assert_eq!(
            git_text(worktree.as_path(), &["ls-files", "--stage"]),
            "",
            "the index of an unborn worktree holds no entry"
        );
    }
    let stock: std::process::Output = stock_gits_removal_of_the_plain_twin(&twins);
    assert_eq!(
        stock.status.code(),
        Some(0),
        "stock Git removes an unborn worktree that holds no file: {}",
        String::from_utf8_lossy(stock.stderr.as_slice())
    );
    let (_, by_content) = the_proof_of(&twins);
    assert!(
        by_content.is_ok(),
        "an unborn worktree that holds no file is proven clean: {by_content:?}"
    );
    // A person, or a Git that was killed, can leave the worktree with no index at all, and Git's own removal reads that
    // state as an unborn worktree holding nothing tracked. The absence is the operating system's answer here, and the
    // proof must answer the same way.
    std::fs::remove_file(twins.registration.join("index").as_path()).expect("the index goes");
    let (_, without_one) = the_proof_of(&twins);
    assert!(
        without_one.is_ok(),
        "an unborn worktree with no index file at all is proven clean: {without_one:?}"
    );
    remove(twins.root.as_path());
}

/// What:
///  An unborn worktree holding an untracked file is refused,
///  and so is one holding a staged entry.
/// Why:
///  The owner's answer covers a state whose files are clean,
///  and every file of an unborn worktree is either an entry of its index or an untracked file,
///  so both are refused before a removal may destroy the worktree.
#[test]
fn an_unborn_worktree_holding_a_file_is_refused() {
    for case in ["untracked", "staged"] {
        let twins: Twins = the_twins(
            format!("removals-proof-unborn-{case}").as_str(),
            &["--orphan"],
            |worktree: &Path| {
                std::fs::write(worktree.join("new.txt"), b"nobody committed this\n")
                    .expect("the file writes");
                if case == "staged" {
                    git(worktree, &["add", "new.txt"]);
                }
            },
        );
        let expected: CleanRefusalKind = match case {
            "staged" => CleanRefusalKind::StagedChange,
            _ => CleanRefusalKind::Untracked,
        };
        let stock: std::process::Output = stock_gits_removal_of_the_plain_twin(&twins);
        assert_eq!(
            stock.status.code(),
            Some(128),
            "stock Git refuses an unborn worktree holding a {case}: {}",
            String::from_utf8_lossy(stock.stderr.as_slice())
        );
        let (_, by_content) = the_proof_of(&twins);
        let refusal: CleanRefusal = by_content.expect_err("a file the worktree holds is not clean");
        assert_eq!(refusal.kind, expected, "{case}: {refusal}");
        assert!(refusal.reason.contains("new.txt"), "{case}: {refusal}");
        remove(twins.root.as_path());
    }
}

/// What:
///  A worktree whose repository keeps its references in reftable tables and whose files are clean is proven clean:
///  Git deletes it without a force.
/// Why:
///  The commit of `HEAD` is in tables this crate's readers do not parse,
///  so the tree it names is read by the object reader's own proof that the store is one of those,
///  and the index is compared with that tree by Git while every tracked file is judged here.
#[test]
fn a_worktree_of_a_reftable_repository_is_proven_clean() {
    let twins: Twins = the_twins_of_a_reftable_repository("removals-proof-reftable");
    assert!(
        twins.common_dir.join("reftable").is_dir(),
        "the repository keeps its references in tables"
    );
    assert_eq!(
        git_text(
            twins.slot.as_path(),
            &["status", "--porcelain", "--ignore-submodules=none"]
        ),
        "",
        "the worktree holds no change of its own"
    );
    assert_eq!(
        std::fs::read_to_string(twins.registration.join("HEAD")).expect("the HEAD file"),
        "ref: refs/heads/.invalid\n",
        "a reftable store keeps a placeholder in the plain HEAD file"
    );
    let stock: std::process::Output = stock_gits_removal_of_the_plain_twin(&twins);
    assert_eq!(
        stock.status.code(),
        Some(0),
        "stock Git removes a clean worktree of a reftable repository: {}",
        String::from_utf8_lossy(stock.stderr.as_slice())
    );
    let (_, by_content) = the_proof_of(&twins);
    assert!(
        by_content.is_ok(),
        "a clean worktree of a reftable repository is proven clean: {by_content:?}"
    );
    remove(twins.root.as_path());
}

/// What:
///  The same repository with two worktrees,
///  both in the reftable backend's store.
/// Why:
///  The reference format belongs to the repository,
///  so both worktrees of it are asked and only one of them is Git's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// git(repo, ['init','--quiet','--initial-branch=main','--ref-format=reftable']);
/// ```
fn the_twins_of_a_reftable_repository(name: &str) -> Twins {
    let root: PathBuf = fixture(name);
    let repository: PathBuf = root.join("repo");
    std::fs::create_dir_all(repository.as_path()).expect("the repository folder");
    git(
        repository.as_path(),
        &[
            "init",
            "--quiet",
            "--initial-branch=main",
            "--ref-format=reftable",
        ],
    );
    six_commits(repository.as_path());
    let slot: PathBuf = root.join("slot");
    let plain: PathBuf = root.join("plain");
    for (worktree, branch) in [(&slot, "reftabled-one"), (&plain, "reftabled-two")] {
        git(
            repository.as_path(),
            &[
                "worktree",
                "add",
                "--quiet",
                "-b",
                branch,
                worktree.to_str().expect("the fixture path is text"),
            ],
        );
    }
    for worktree in [&slot, &plain] {
        age(worktree.join("a.txt").as_path());
        git(worktree.as_path(), &["update-index", "--refresh"]);
    }
    return Twins {
        common_dir: repository.join(".git"),
        registration: repository.join(".git/worktrees/slot"),
        root,
        repository,
        slot,
        plain,
    };
}

/// What:
///  A worktree of a reftable repository holding an edit the index marks assume-unchanged is refused.
/// Why:
///  This is the state the owner's answer may not cover:
///  `git status` lists no change to a path the index marks assume-unchanged,
///  so a proof that asked Git alone would prove a worktree clean while a person's edit stands in it,
///  and the removal would destroy that edit.
///  The flag is read in process here and refused before Git is asked anything.
#[test]
fn a_reftable_worktree_whose_edit_the_index_hides_is_refused() {
    let twins: Twins = the_twins_of_a_reftable_repository("removals-proof-reftable-hidden");
    git(
        twins.slot.as_path(),
        &["update-index", "--assume-unchanged", "a.txt"],
    );
    std::fs::write(twins.slot.join("a.txt"), b"an edit no status lists\n")
        .expect("the edit writes");
    assert_eq!(
        git_text(
            twins.slot.as_path(),
            &["status", "--porcelain", "--ignore-submodules=none"]
        ),
        "",
        "the configured status lists nothing, which is why Git's own answer is not enough here"
    );
    let stock: std::process::Output = git_output(
        twins.repository.as_path(),
        &[
            "worktree",
            "remove",
            twins.plain.to_str().expect("a text path"),
        ],
    );
    assert_eq!(
        stock.status.code(),
        Some(0),
        "stock Git deletes a worktree whose only change the flag hides: {}",
        String::from_utf8_lossy(stock.stderr.as_slice())
    );
    let (_, by_content) = the_proof_of(&twins);
    let refusal: CleanRefusal = by_content.expect_err("an edit the flag hides is not clean");
    assert_eq!(refusal.kind, CleanRefusalKind::AssumeUnchanged, "{refusal}");
    assert!(refusal.reason.contains("a.txt"), "{refusal}");
    remove(twins.root.as_path());
}

/// What:
///  A worktree of a reftable repository holding a staged change or an untracked file is refused.
/// Why:
///  The index is compared with the commit by Git there,
///  and this is the answer that comparison exists for:
///  a staged change is refused as a staged change and an untracked file as an untracked file,
///  each by the kind a person ends it in its own way.
#[test]
fn a_reftable_worktree_holding_a_change_is_refused() {
    for case in ["staged", "untracked", "hidden-untracked"] {
        let twins: Twins =
            the_twins_of_a_reftable_repository(format!("removals-proof-reftable-{case}").as_str());
        let expected: CleanRefusalKind = match case {
            "staged" => {
                std::fs::write(twins.slot.join("a.txt"), b"staged\n").expect("the edit writes");
                git(twins.slot.as_path(), &["add", "a.txt"]);
                CleanRefusalKind::StagedChange
            }
            "hidden-untracked" => {
                git(
                    twins.repository.as_path(),
                    &["config", "status.showUntrackedFiles", "no"],
                );
                std::fs::write(twins.slot.join("new.txt"), b"nobody added me\n")
                    .expect("the file writes");
                CleanRefusalKind::Untracked
            }
            _ => {
                std::fs::write(twins.slot.join("new.txt"), b"nobody added me\n")
                    .expect("the file writes");
                CleanRefusalKind::Untracked
            }
        };
        let (_, by_content) = the_proof_of(&twins);
        let refusal: CleanRefusal = by_content.expect_err("a change is not clean");
        assert_eq!(refusal.kind, expected, "{case}: {refusal}");
        assert!(
            refusal.reason.contains("new.txt") || refusal.reason.contains("a.txt"),
            "{case}: {refusal}"
        );
        remove(twins.root.as_path());
    }
}

/// What:
///  A merge in progress,
///  a cherry-pick,
///  a revert,
///  and a held index lock are still refused by this proof.
/// Why:
///  The owner's answer names four states and covers no other,
///  so every mark outside those four still stops a removal,
///  and a proof that read through them would destroy a tree whose index is not the commit's state.
///  A revert is planted here for the reason every other mark is:
///  it is one of the marks the proof refuses,
///  which `worktree_clean_state::IN_PROGRESS` lists,
///  and the one the proof's own doc names that no control made,
///  so a proof that read a revert through would keep every other control green.
#[test]
fn the_marks_outside_the_four_still_stop_the_proof() {
    for (mark, expected) in [
        (
            "MERGE_HEAD",
            CleanRefusalKind::OperationInProgress("MERGE_HEAD"),
        ),
        (
            "CHERRY_PICK_HEAD",
            CleanRefusalKind::OperationInProgress("CHERRY_PICK_HEAD"),
        ),
        (
            "REVERT_HEAD",
            CleanRefusalKind::OperationInProgress("REVERT_HEAD"),
        ),
        (
            "index.lock",
            CleanRefusalKind::OperationInProgress("index.lock"),
        ),
        (
            "sequencer",
            CleanRefusalKind::OperationInProgress("sequencer"),
        ),
    ] {
        let twins: Twins = the_twins(
            format!("removals-proof-mark-{}", mark.to_lowercase()).as_str(),
            &[],
            |_worktree: &Path| {},
        );
        let where_it_stands: PathBuf = twins.registration.join(mark);
        if mark == "sequencer" {
            std::fs::create_dir_all(where_it_stands.as_path()).expect("the mark's folder");
        } else {
            std::fs::write(where_it_stands.as_path(), b"").expect("the mark");
        }
        let (by_stat, by_content) = the_proof_of(&twins);
        for refusal in [
            by_stat.expect_err("a mark stops the proof"),
            by_content.expect_err("a mark stops the proof"),
        ] {
            assert_eq!(refusal.kind, expected, "{mark}: {refusal}");
        }
        remove(twins.root.as_path());
    }
}

/// What:
///  A worktree whose registration keeps a submodule's own repository is refused,
///  even where its index names no submodule and its files are clean.
/// Why:
///  Git refuses such a worktree before it reads any gitlink
///  (`validate_no_submodules` in `check_clean_worktree`,
///  `builtin/worktree.c` at Git `v2.56.1`),
///  and this proof judged the index and the files only,
///  so a removal without a force destroyed a worktree holding the only copy of a commit a person made in a submodule.
///  The state is the one a person reaches by initialising a submodule in a worktree
///  and then checking out a commit that does not name it:
///  `git status` lists nothing,
///  the index holds no gitlink,
///  and `<the registration>/modules/<name>` holds a repository whose remote never saw the commit.
#[test]
fn a_worktree_whose_registration_holds_a_submodule_repository_is_refused() {
    let twins: Twins = the_twins(
        "removals-proof-submodule-repository",
        &[],
        populate_a_submodule_and_go_back,
    );
    let modules: PathBuf = twins.registration.join("modules/lib");
    assert!(
        modules.join("HEAD").is_file(),
        "the submodule's own repository stands below the registration: {}",
        modules.display()
    );
    assert_eq!(
        git_text(
            twins.slot.as_path(),
            &["status", "--porcelain", "--ignore-submodules=none"]
        ),
        "",
        "the worktree holds no change of its own"
    );
    assert!(
        !git_text(twins.slot.as_path(), &["ls-files", "--stage"])
            .lines()
            .any(|line: &str| return line.starts_with("160000")),
        "the index names no submodule"
    );
    let stock: std::process::Output = stock_gits_removal_of_the_plain_twin(&twins);
    assert_eq!(
        stock.status.code(),
        Some(128),
        "stock Git refuses a worktree holding a submodule's repository: {}",
        String::from_utf8_lossy(stock.stderr.as_slice())
    );
    assert!(
        String::from_utf8_lossy(stock.stderr.as_slice()).contains("submodules"),
        "Git names the submodules it refuses: {}",
        String::from_utf8_lossy(stock.stderr.as_slice())
    );
    let (by_stat, by_content) = the_proof_of(&twins);
    let refusals: [CleanRefusal; 2] = [
        by_stat.expect_err("a submodule's own repository stops the cheap face"),
        by_content.expect_err("a submodule's own repository stops the content face"),
    ];
    for refusal in &refusals {
        assert_eq!(
            refusal.kind,
            CleanRefusalKind::SubmoduleRepository,
            "{refusal}"
        );
        assert!(
            refusal.reason.contains("modules"),
            "the refusal names the folder: {refusal}"
        );
    }
    let sentence: String = the_sentence_of(&refusals[1]);
    assert!(
        sentence.contains("modules"),
        "the sentence names the folder a person copies out: {sentence}"
    );
    assert!(
        sentence.contains("git worktree remove --force -- one"),
        "the sentence names the one force that passes it: {sentence}"
    );
    // The proof is about the folder Git asks about and not about a name: once the repository is copied out and the folder
    // goes, the same worktree is clean.
    std::fs::remove_dir_all(twins.registration.join("modules").as_path())
        .expect("the slot's modules folder goes");
    let (_, without): (Result<(), CleanRefusal>, Result<u64, CleanRefusal>) = the_proof_of(&twins);
    assert!(
        without.is_ok(),
        "the same worktree without that folder is proven clean: {without:?}"
    );
    remove(twins.root.as_path());
}

/// What:
///  Populate one worktree's submodule,
///  commit in it,
///  and then go back to the commit
///  before the submodule.
/// Why:
///  This is the state a proof that reads the index alone cannot see:
///  the commit before the submodule names no submodule at all,
///  `git status` lists nothing once the cloned folder is gone,
///  and `<the registration>/modules/lib` holds a repository with a commit the library's own remote never saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// populateAndGoBack(worktree); // submodule add, commit, commit in the submodule, reset --hard HEAD~1, remove lib/
/// ```
fn populate_a_submodule_and_go_back(worktree: &Path) {
    let root: PathBuf = worktree
        .parent()
        .expect("the fixture's own root")
        .to_path_buf();
    let library: PathBuf = root.join("library");
    if !library.exists() {
        a_library_repository(library.as_path());
    }
    git(
        worktree,
        &[
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "add",
            "--quiet",
            library.to_str().expect("a text path"),
            "lib",
        ],
    );
    git(worktree, &["commit", "--quiet", "--message=the submodule"]);
    std::fs::write(worktree.join("lib/unpushed.txt"), b"the only copy\n").expect("the file writes");
    git(worktree.join("lib").as_path(), &["add", "unpushed.txt"]);
    git(
        worktree.join("lib").as_path(),
        &["commit", "--quiet", "--message=unpushed work"],
    );
    git(worktree, &["reset", "--quiet", "--hard", "HEAD~1"]);
    if worktree.join("lib").exists() {
        std::fs::remove_dir_all(worktree.join("lib").as_path()).expect("the leftover folder goes");
    }
}

/// A repository with one commit,
/// which a fixture adds as a submodule.
fn a_library_repository(directory: &Path) -> PathBuf {
    std::fs::create_dir_all(directory).expect("the library folder");
    git(directory, &["init", "--quiet", "--initial-branch=main"]);
    std::fs::write(directory.join("library.txt"), b"a library\n").expect("a tracked file");
    git(directory, &["add", "library.txt"]);
    git(directory, &["commit", "--quiet", "--message=library"]);
    return directory.to_path_buf();
}

/// What:
///  In a shallow repository the removal's sentence names the file that cuts the history and the way back.
/// Why:
///  "a layout the reader does not know" sent three sessions looking for five minutes (issue 7298).
#[test]
fn a_shallow_repository_is_named_by_the_removals_sentence() {
    let twins: Twins = the_twins("removals-proof-shallow", &[], |_worktree: &Path| {});
    let head: String = git_text(twins.repository.as_path(), &["rev-parse", "HEAD"]);
    std::fs::write(
        twins.common_dir.join("shallow"),
        format!("{}\n", head.trim()),
    )
    .expect("a shallow boundary");
    let (stat, content) = the_proof_of(&twins);
    let refusals: [CleanRefusal; 2] = [
        stat.expect_err("a shallow history is not proven"),
        content.expect_err("a shallow history is not proven"),
    ];
    for refusal in refusals {
        let sentence: String = the_sentence_of(&refusal);
        assert!(sentence.contains(".git/shallow"), "{sentence}");
        assert!(sentence.contains("git fetch --unshallow"), "{sentence}");
        assert!(
            !sentence.contains("layout the reader does not know"),
            "{sentence}"
        );
    }
    remove(twins.root.as_path());
}
