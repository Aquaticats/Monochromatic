//! Controls for the three steps of a work item that waits for its producer's approval,
//! and for the verdict a producer's refusal is kept as.
//! Why:
//!   The held record is the only statement that a commit may not be published,
//! so a refusal whose verdict cannot be written must leave that record where it is:
//! a record forgotten beside a verdict that was never written leaves nothing at all,
//! and the next hold then publishes the commit the gate refused.

use super::*;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::BLOCKED;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::BlockedVerdict;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::promote;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PENDING;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_support_shared_by_both_test_targets::restore_owner_access;
use std::path::PathBuf;

/// The commit the gate of these controls refused.
const OID: &str = "0123456789abcdef0123456789abcdef01234567";

/// The words the gate of these controls said.
const REASON: &str = "final-newline: the file does not end with a newline";

/// What:
///  The push record of one landed commit of a worktree,
/// as the hand-over writes it.
/// Why:
///   A push is the item whose hold keeps a gate-refused commit local,
/// and its id carries the branch,
/// so the record a control reads is the one the product writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const item = { kind: 'push', repository: root, gitDir: root, branchRef: 'refs/heads/main', oid: OID, parent: '', created: '', tries: 0 };
/// ```
fn push_item(root: &Path) -> WorkItem {
    return WorkItem {
        kind: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::Push,
        repository: root.to_path_buf(),
        git_dir: root.to_path_buf(),
        branch_ref: String::from("refs/heads/main"),
        oid: String::from(OID),
        parent: String::new(),
        created: String::new(),
        tries: 0,
        transport: false,
    };
}

/// What:
///  The `blocked` directory of a work tree,
/// made to refuse every new name.
/// Why:
///   A verdict record is published by a create-only rename of a staging file made inside that directory,
/// so a directory this user may not write is the storage failure the control needs,
/// and it needs no hook in the product.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const closed = mkdir(join(work, 'blocked')); chmod(closed, 0o500);
/// ```
#[cfg(unix)]
fn a_blocked_directory_that_refuses_every_name(work: &Path) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let blocked: PathBuf = state_directory(work, BLOCKED);
    create_private_directory_all(blocked.as_path()).expect("the blocked directory");
    std::fs::set_permissions(blocked.as_path(), std::fs::Permissions::from_mode(0o500))
        .expect("a directory no name can be made in");
    return blocked;
}

/// What a refusal that cannot be written does:
/// keeps the held record,
/// so the commit stays local,
/// and answers that the verdict is not durable.
/// Why:
///   A record forgotten beside a verdict that was never written leaves neither,
/// and `is_blocked` then reads false,
/// so a later hold and push publish the commit the gate refused.
#[test]
#[cfg(unix)]
fn a_refusal_that_cannot_be_written_keeps_the_held_record() {
    let root: PathBuf = fixture("work-item-holding-refusal-not-written");
    let work: PathBuf = root.join("work");
    let item: WorkItem = push_item(root.as_path());
    assert_eq!(
        hold(work.as_path(), &item, "4321"),
        Ok(()),
        "the push is held while the gate decides"
    );
    let blocked: PathBuf = a_blocked_directory_that_refuses_every_name(work.as_path());
    assert!(
        !block(work.as_path(), &item, REASON),
        "the verdict could not be written, so the answer says it is not durable"
    );
    assert!(
        state_directory(work.as_path(), HELD)
            .join(item.id())
            .exists(),
        "the held record is the only statement that this commit may not be published, so it stays"
    );
    assert!(
        blocked_verdicts(work.as_path()).is_empty(),
        "no verdict was written, so none is read"
    );
    // The next hold of the same commit asks nothing of a blocked id, and this one is not blocked: the hold stands again, which is
    //  what keeps the push local.
    assert_eq!(
        hold(work.as_path(), &item, "4321"),
        Ok(()),
        "the hold is written again"
    );
    restore_owner_access(blocked.as_path());
    remove(root.as_path());
}

/// What:
///  A push record the queue has already settled is not held again,
///  so no command names a commit as held once the push that carried it was made.
/// Why:
///   A batch is replayed after a restart,
///  and a recovery that re-holds the push of a commit whose record already reached `done` writes a second record nothing can
///  promote:
/// the command that would have promoted it answered long before,
///  so the line stays on every command in the worktree while the commit is on the remote
///  (`held_push_line` in `service_handoff.rs`).
/// The queue's own states are the proof that the work was done,
/// so the hold answers that nothing is owed.
#[test]
fn a_settled_push_is_not_held_again() {
    let root: PathBuf = fixture("work-item-holding-settled-push");
    let work: PathBuf = root.join("work");
    let item: WorkItem = push_item(root.as_path());
    let done: PathBuf = state_directory(work.as_path(), DONE);
    create_private_directory_all(done.as_path()).expect("the done directory");
    std::fs::write(done.join(item.id()), item.encode()).expect("the settled record");
    assert_eq!(
        hold(work.as_path(), &item, "4321"),
        Ok(()),
        "the hold answers that nothing is owed"
    );
    assert!(
        !state_directory(work.as_path(), HELD)
            .join(item.id())
            .exists(),
        "a push that was made is not held again: a hold here would name a published commit on every command"
    );
    assert!(
        done.join(item.id()).exists(),
        "the settled record is left where it is"
    );
    remove(root.as_path());
}

/// What:
///  The work tree itself,
///  made to refuse every new name.
/// Why:
///   A promotion needs one rename inside `held` and `pending`,
/// which both exist;
///  what it must not need is a directory made under the work tree,
/// and a work tree this user may not make a name in is that requirement made visible.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const closed = chmod(work, 0o500);
/// ```
#[cfg(unix)]
fn a_work_directory_that_takes_no_new_name(work: &Path) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(work, std::fs::Permissions::from_mode(0o500))
        .expect("a work tree no name can be made in");
    return work.to_path_buf();
}

/// What a promotion does:
///  it moves the held record with its one rename and makes none of the queue's directories.
/// Why:
///  The service made the record,
/// so its directories are there;
/// making seven of them on every commit cost a dozen metadata calls on a machine where one of those can take a second
/// (`doc/planning/cli-git-commit-latency-alpha-11-against-alpha-10.md`).
/// The work tree here refuses every new name,
/// so a promotion that creates anything answers that it moved nothing.
#[test]
#[cfg(unix)]
fn a_promotion_moves_the_record_without_making_a_directory() {
    let root: PathBuf = fixture("work-item-holding-promotion-makes-nothing");
    let work: PathBuf = root.join("work");
    let item: WorkItem = push_item(root.as_path());
    assert_eq!(
        hold(work.as_path(), &item, "4321"),
        Ok(()),
        "the push is held while the gate decides"
    );
    // The queue the service runs has a pending directory already: it moves records through it as pushes are claimed.
    create_private_directory_all(state_directory(work.as_path(), PENDING).as_path())
        .expect("the pending directory the queue keeps");
    let closed: PathBuf = a_work_directory_that_takes_no_new_name(work.as_path());
    assert!(
        promote(work.as_path(), item.id().as_str()),
        "the one rename the promotion needs is a rename"
    );
    assert!(
        state_directory(work.as_path(), PENDING)
            .join(item.id())
            .exists(),
        "the record is where a round finds it"
    );
    restore_owner_access(closed.as_path());
    remove(root.as_path());
}

/// What a promotion into a work tree that has no states does:
///  it makes them and moves the record.
/// Why:
///  A work tree whose queue was swept,
/// or one this release has never used,
/// still has a held record to release:
/// the cheap path must not be the only path.
#[test]
fn a_promotion_into_a_work_tree_without_states_makes_them() {
    let root: PathBuf = fixture("work-item-holding-promotion-makes-states");
    let work: PathBuf = root.join("work");
    let item: WorkItem = push_item(root.as_path());
    assert_eq!(
        hold(work.as_path(), &item, "4321"),
        Ok(()),
        "the push is held while the gate decides"
    );
    assert!(
        !state_directory(work.as_path(), PENDING).exists(),
        "a hold makes the held directory alone, so the queue has no states yet"
    );
    assert!(
        promote(work.as_path(), item.id().as_str()),
        "the record is moved once there is somewhere to move it to"
    );
    assert!(
        state_directory(work.as_path(), PENDING)
            .join(item.id())
            .exists(),
        "the record is where a round finds it"
    );
    remove(root.as_path());
}

/// What a refusal that is written does:
/// keeps the verdict with the gate's words,
/// gives the held record up,
/// and answers that the verdict is durable.
/// Why:
///   This is the answer the control above departs from:
/// the verdict is the refusal,
/// so the hold that waited for it has nothing left to say.
#[test]
fn a_refusal_that_is_written_gives_the_held_record_up() {
    let root: PathBuf = fixture("work-item-holding-refusal-written");
    let work: PathBuf = root.join("work");
    let item: WorkItem = push_item(root.as_path());
    assert_eq!(
        hold(work.as_path(), &item, "4321"),
        Ok(()),
        "the push is held while the gate decides"
    );
    assert!(
        block(work.as_path(), &item, REASON),
        "the verdict is durable"
    );
    assert!(
        !state_directory(work.as_path(), HELD)
            .join(item.id())
            .exists(),
        "the verdict replaces the hold"
    );
    assert_eq!(
        blocked_verdicts(work.as_path()),
        vec![BlockedVerdict {
            branch_ref: String::from("refs/heads/main"),
            commit: String::from(OID),
            reason: String::from(REASON)
        }],
        "the verdict names the branch, the commit and the gate's words"
    );
    remove(root.as_path());
}

/// What a second refusal of the same commit does:
/// keeps the verdict that is already there,
/// and still gives the held record up.
/// Why:
///   A verdict is never replaced,
/// so the write of a second refusal answers that it already exists,
/// and a hold that waited for a refusal has one either way.
#[test]
fn a_refusal_whose_verdict_is_already_there_gives_the_held_record_up() {
    let root: PathBuf = fixture("work-item-holding-refusal-already-there");
    let work: PathBuf = root.join("work");
    let item: WorkItem = push_item(root.as_path());
    assert!(
        block(work.as_path(), &item, REASON),
        "the first verdict is durable"
    );
    assert_eq!(
        hold(work.as_path(), &item, "4321"),
        Ok(()),
        "a hold an earlier release wrote is written again"
    );
    assert!(
        block(work.as_path(), &item, REASON),
        "a verdict that is already there is a refusal that stands"
    );
    assert!(
        !state_directory(work.as_path(), HELD)
            .join(item.id())
            .exists(),
        "the verdict replaces the hold"
    );
    assert_eq!(
        blocked_verdicts(work.as_path()).len(),
        1,
        "one verdict for one commit"
    );
    remove(root.as_path());
}

/// A held record that is a named pipe holds nothing back and states no refusal,
/// at the bound:
/// opening a named pipe for reading waits for a writer that may never come,
/// and this reading runs on every command of the worktree (issue 6415).
#[test]
fn a_held_record_that_is_a_named_pipe_is_answered_at_once() {
    let root: PathBuf = fixture("held-named-pipe");
    let work: PathBuf = crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(root.as_path());
    let held: PathBuf = state_directory(work.as_path(), HELD);
    create_private_directory_all(held.as_path()).expect("held");
    let record: PathBuf = held.join(format!(
        "{}-{OID}",
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::Push.name()
    ));
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::make_fifo(
        record.as_path(),
        0o600,
    )
    .expect("a named pipe where a held record goes");
    let inside: PathBuf = work.clone();
    let answered =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::finished_within(move || {
            return (
                blocked_verdicts(inside.as_path()),
                undecided_commits(inside.as_path(), "refs/heads/main"),
            );
        });
    let Some((verdicts, undecided)) = answered else {
        panic!("a held record that is a named pipe held the reading")
    };
    assert!(verdicts.is_empty(), "a pipe states no refusal");
    assert!(undecided.is_empty(), "and holds no commit back");
    remove(root.as_path());
}
