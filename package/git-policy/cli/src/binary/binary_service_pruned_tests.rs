//! What:
//!  A commit whose prepared content was removed from the repository before it landed (for example by
//!  `git gc --prune=now` running in the same repository),
//! through the real wrapper and the real service.
//! Why:
//!  `git gc --prune=now` deletes every unreferenced object at once,
//! and the objects a commit prepares are unreferenced until
//!  the branch moves (`service_pruned.rs` quotes the Git manual).
//! The person must never meet a machine event or an internal failure for it:
//! the commit is not prepared again,
//! because the bytes the command captured are what is gone,
//! and reading the worktree again would commit whatever it holds by then;
//! it fails plainly with nothing changed.
//! The wrapper is paused at a named phase marker (`CLI_GIT_TEST_ONLY_PHASE_SIGNAL`),
//! the content is removed
//!  while it waits,
//! and it is released;
//! nothing is a stand-in.
//! What a control reads of its repository,
//! the two ways it can take the content away,
//! and the assertion of the plain failure stand in
//!  `binary_service_pruned_fixture_and_assertions_tests.rs` beside this file,
//! so one file of both stays inside the code-line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! pauseAt('service-prepared'); await pruneEverythingNoReferenceNames(); release(); expect(await commit()).toFailPlainly();
//! ```

/// What:
///  The fixture a control reads of its repository,
///  the two ways it can take the prepared content away,
///  and the assertion of the plain failure,
///  shared by the six controls of this file.
/// Why:
///  A loss staged one way in one control and another way in the next would make the six prove different states,
///  and one file of the six controls and their fixture passed the code-line budget.
#[path = "binary_service_pruned_fixture_and_assertions_tests.rs"]
mod fixture_and_assertions;

use self::fixture_and_assertions::{
    A_COMMIT_GIT_BUILDS,
    AN_AMEND,
    Case,
    PATIENCE,
    THE_PLAIN_COMMIT,
    answer_phase,
    assert_plain_failure,
    case,
    case_in,
    commit_paused,
    commit_paused_into_a_pruning_cleanup,
    content_is_stored,
};
use super::commit::{
    EDITOR_WRITES_A_MESSAGE,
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
use git_policy_cli::landing::service_messages::render;
use git_policy_cli::landing::service_messages_the_failures_a_person_can_meet::ClientFailure;
use git_policy_cli::transaction::transaction_phase::PHASE_SIGNAL_VARIABLE;
use std::path::PathBuf;
use std::process::Command;
use std::time::{
    Duration,
    Instant,
};

/// Content removed after it was staged and before the policies read it:
/// the bytes the command captured are gone,
/// and the worktree is not read again to replace them,
/// so the commit fails plainly with nothing changed.
#[test]
fn content_removed_while_staged_fails_plainly_without_reading_the_worktree_again() {
    let case: Case = case("pruned-staged");
    let (seen, removed) = commit_paused_into_a_pruning_cleanup(&case, "service-staged");
    assert_eq!(removed, vec![true], "the commit was not prepared again");
    assert!(
        !content_is_stored(&case, case.blob.as_str()),
        "the content the commit prepared, {}, is still in the repository, so this control staged no loss",
        case.blob
    );
    assert_plain_failure(&case, &seen);
    remove_settled(&case.fixture);
}

/// Content removed after the commit was prepared and before the service landed it:
/// the same plain failure,
/// not a failure of the service,
/// and nothing is prepared again.
#[test]
fn content_removed_before_landing_fails_plainly_without_reading_the_worktree_again() {
    let case: Case = case("pruned-landing");
    let (seen, removed) = commit_paused_into_a_pruning_cleanup(&case, "service-prepared");
    assert_eq!(removed, vec![true], "the commit was not prepared again");
    assert!(
        !content_is_stored(&case, case.blob.as_str()),
        "the content the commit prepared, {}, is still in the repository, so this control staged no loss",
        case.blob
    );
    assert_plain_failure(&case, &seen);
    remove_settled(&case.fixture);
}

/// What:
///  Content removed before a reftable repository's commit landed fails plainly,
///  and no crash report is left.
/// Why:
///  A reftable reflog makes the landing's in-process object reader decline the database,
///  and taking that decline as "nothing is gone" ran `fast-import` over the missing blob:
///  the person met the service's general words and the repository kept `fast_import_crash_<pid>`.
/// Git answers the question the reader declined.
#[test]
fn content_removed_before_landing_fails_plainly_in_a_reftable_repository() {
    let case: Case = case_in("pruned-landing-reftable", &["--ref-format=reftable"], false);
    let answer = answer_phase(
        &case,
        "service-prepared",
        2,
        |_| {
            return true;
        },
        |whole| {
            return whole.blob.clone();
        },
    );
    let (seen, removed) = commit_paused(&case, "service-prepared", THE_PLAIN_COMMIT, answer);
    assert_eq!(removed, vec![true], "the commit was not prepared again");
    assert_plain_failure(&case, &seen);
    remove_settled(&case.fixture);
}

/// What:
///  The same plain failure and the same clean repository beside a replace ref,
///  the other store the reader declines.
/// Why:
///  A files repository that holds a replace ref declined the database on `main` too,
///  and its landing gave the general failure and left the crash report there as well;
///  the control keeps that arm honest now that every caller asks Git.
#[test]
fn content_removed_before_landing_fails_plainly_beside_a_replace_ref() {
    let case: Case = case_in("pruned-landing-replace-ref", &[], true);
    let (seen, removed) = commit_paused_into_a_pruning_cleanup(&case, "service-prepared");
    assert_eq!(removed, vec![true], "the commit was not prepared again");
    assert!(
        !content_is_stored(&case, case.blob.as_str()),
        "the content the commit prepared, {}, is still in the repository, so this control staged no loss",
        case.blob
    );
    assert_plain_failure(&case, &seen);
    remove_settled(&case.fixture);
}

/// What:
///  A blob a pruning cleanup removed from below an amended tree fails plainly where the reader declines,
///  and no crash report is left.
/// Why:
///  An amendment embeds a whole tree and no list of blobs,
///  so a blob that the amendment did not change is named only by the tree's own question.
///  Taking the reader's decline as "nothing is gone" imported over the loss and moved the branch to a commit whose
///  tree names an object no store holds.
#[test]
fn a_blob_removed_below_an_amended_tree_fails_plainly_where_the_reader_declines() {
    let case: Case = case_in(
        "pruned-amend-tree-reftable",
        &["--ref-format=reftable"],
        false,
    );
    let answer = answer_phase(
        &case,
        "service-prepared",
        2,
        |_| {
            return true;
        },
        |whole| {
            return whole.under_the_tree.clone();
        },
    );
    let (seen, removed) = commit_paused(&case, "service-prepared", AN_AMEND, answer);
    assert_eq!(removed, vec![true], "the amend was not prepared again");
    assert_plain_failure(&case, &seen);
    remove_settled(&case.fixture);
}

/// What:
///  A commit Git built whose object a pruning cleanup removed fails plainly where the reader declines,
///  and no crash report is left.
/// Why:
///  A request for a commit Git built names that commit and nothing else,
///  so its presence is the only question the landing can ask about the content it captured.
///  A decline taken as "not gone" moved the branch to a commit no object holds.
#[test]
fn a_commit_git_builds_that_a_prune_removed_fails_plainly_where_the_reader_declines() {
    let case: Case = case_in("pruned-built-commit-replace-ref", &[], true);
    git(
        &case.fixture,
        &case.repo,
        &["config", "core.editor", EDITOR_WRITES_A_MESSAGE],
    );
    let mut command: Command = wrapped_commit(&case.fixture, &case.repo, A_COMMIT_GIT_BUILDS);
    command.env("XDG_RUNTIME_DIR", &case.service.runtime);
    command.env(
        PHASE_SIGNAL_VARIABLE,
        format!("service-prepared:pause:{}", case.markers.display()),
    );
    let (seen, pruned) = std::thread::scope(|scope| {
        let answering = scope.spawn(|| {
            let reached: PathBuf = case.markers.join("service-prepared-1.reached");
            let began: Instant = Instant::now();
            while !reached.exists() {
                if began.elapsed() > PATIENCE || case.markers.join("finished").exists() {
                    return false;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            // The cleanup that removes the commit Git built: no reference names it yet.
            git(&case.fixture, &case.repo, &["gc", "--prune=now"]);
            std::fs::write(case.markers.join("service-prepared-1.release"), "").expect("release");
            return true;
        });
        let seen: Observed = observe(&mut command, b"");
        std::fs::write(case.markers.join("finished"), "").expect("finished");
        let pruned: bool = answering.join().expect("the answering thread");
        return (seen, pruned);
    });
    assert!(pruned, "the wrapper reached the phase before its landing");
    assert_plain_failure(&case, &seen);
    remove_settled(&case.fixture);
}
