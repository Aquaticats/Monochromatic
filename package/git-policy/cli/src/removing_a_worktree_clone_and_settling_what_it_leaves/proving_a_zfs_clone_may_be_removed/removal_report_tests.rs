//! What:
//!  The controls of the finished removal's report:
//!  the names it destroyed,
//!  the names it did not,
//!  the origin cleanup's own line,
//!  and the slot it freed.
//! Why:
//!  The printed report is the only trace of a destruction that outlives the removal beyond its records,
//!  so the lines must say what is gone for good and what a person still has to do.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(done.text()).toContain('is destroyed');
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_words::BlockReason;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_records_end::RecordsGone;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::{
    OriginCleanupDone,
    TheRemovalDone,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_settle::SettleAnswer;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_slot_claim::ClaimEnd;
use std::path::PathBuf;

/// One finished removal,
/// with the lines a healthy run prints.
fn a_finished_removal() -> TheRemovalDone {
    return TheRemovalDone {
        slot: String::from("fix-flaky-test"),
        dataset: String::from("tank/wt/fix-flaky-test"),
        destroyed: vec![
            String::from("tank/wt/fix-flaky-test@worktree-own"),
            String::from("tank/wt/fix-flaky-test@sanoid-hourly"),
        ],
        bookmarks: vec![String::from("tank/wt/fix-flaky-test#from-gone")],
        remaining: Vec::new(),
        head: HeadWord::Gone,
        holder_reads_unfinished: 1,
        origin: OriginCleanupDone::Finished {
            snapshot: Some(String::from(
                "tank/mono-checkout@git-worktree-clone-origin-00",
            )),
            line: Some(String::from(
                "the origin cleanup destroyed the snapshot `tank/mono-checkout@git-worktree-clone-origin-00`",
            )),
            record_failure: None,
        },
        settle: SettleAnswer {
            wrote_the_lost_lock: false,
            released_the_lock: true,
            removed_the_registration: true,
            removed_the_underlay: true,
            lines: Vec::new(),
        },
        records: RecordsGone {
            files: Vec::new(),
            plan_removed: true,
            folder_removed: true,
        },
        claim: ClaimEnd::Released,
        // The report of a removal no force touched prints no act of one.
        forced:
            crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_forced_acts::ForcedActs::nothing(),
        plan_path: PathBuf::from(
            "/repo/.git/monochromatic-git-policy-cli/clone-destruction-plans/7828944690444299989",
        ),
        requests: Vec::new(),
    };
}

/// A removal with every read complete must omit the warning about missed mounts.
#[test]
fn complete_caller_scans_omit_the_unfinished_read_warning() {
    let done = TheRemovalDone {
        holder_reads_unfinished: 0,
        ..a_finished_removal()
    };
    assert!(!done.text().contains("incomplete namespace reads"));
    assert!(
        !done
            .text()
            .contains("The root service checked for mounts separately before unmounting.")
    );
}

#[test]
fn a_healthy_removal_names_what_is_gone_the_bookmarks_and_the_slot_it_freed() {
    let done: TheRemovalDone = a_finished_removal();
    let text: String = done.text();
    assert!(text.contains("is destroyed, with 2 of the snapshot(s) this removal recorded"));
    assert!(text.contains("destroyed snapshot tank/wt/fix-flaky-test@worktree-own"));
    assert!(text.contains("1 bookmark(s) went with the clone's head and cannot be restored"));
    assert!(text.contains("the clone's head destroy answered and its absence is proved"));
    let worst = done.holder_reads_unfinished;
    assert!(text.contains(&format!(
        "The highest number of incomplete namespace reads in a single scan by the Git command was {worst}"
    )));
    assert!(text.contains("The root service checked for mounts separately before unmounting."));
    assert!(text.contains("An incomplete read alone does not stop removal"));
    assert!(text.contains("a scan can miss a mount"));
    assert!(text.contains("the origin cleanup destroyed the snapshot"));
    assert!(text.contains("The worktree name can be used again for a ZFS clone"));
    assert!(text.contains("A record whose folder is gone without such an unmount"));
    assert!(text.contains("a new name for a ZFS clone"));
    assert!(done.is_finished());
}

#[test]
fn a_blocked_origin_names_its_reason_and_where_the_record_stands() {
    let mut done: TheRemovalDone = a_finished_removal();
    done.origin = OriginCleanupDone::Blocked {
        snapshot: String::from("tank/mono-checkout@git-worktree-clone-origin-00"),
        reason: BlockReason::Dependency,
        detail: String::from("1 clone(s) and 0 hold(s) pin the snapshot"),
        line: Some(String::from(
            "the origin cleanup of the snapshot `tank/mono-checkout@git-worktree-clone-origin-00` is not finished: it is still pinned",
        )),
        record_failure: None,
    };
    let text: String = done.text();
    assert!(text.contains("it is still pinned"));
}

#[test]
fn a_name_the_plan_did_not_settle_is_printed_as_not_destroyed() {
    let mut done: TheRemovalDone = a_finished_removal();
    done.remaining = vec![String::from("tank/wt/fix-flaky-test@sanoid-hourly")];
    done.head = HeadWord::Refused;
    let text: String = done.text();
    assert!(text.contains("NOT destroyed snapshot tank/wt/fix-flaky-test@sanoid-hourly"));
    assert!(text.contains("the clone's head destroy was refused"));
    assert!(!done.is_finished());
}

#[test]
fn the_released_claim_prints_that_the_next_command_starts_at_once() {
    let done: TheRemovalDone = a_finished_removal();
    let text: String = done.text();
    assert!(text.contains("the slot's per-slot claim is released, so nothing of this removal keeps another command off `fix-flaky-test`"), "{text}");
}

#[test]
fn a_claim_that_could_not_be_released_prints_why_and_what_waits() {
    let mut done: TheRemovalDone = a_finished_removal();
    done.claim = ClaimEnd::RefusedToRelease {
        said: String::from(
            "the claim on the slot fix-flaky-test could not be released (permission denied)",
        ),
    };
    let text: String = done.text();
    assert!(
        text.contains(
            "the claim on the slot fix-flaky-test could not be released (permission denied)"
        ),
        "{text}"
    );
    assert!(text.contains("another command on `fix-flaky-test` is refused until this process ends, when the claim stops counting as alive"), "{text}");
}

#[test]
fn a_claim_the_order_still_holds_prints_that_the_slot_is_not_free_yet() {
    let mut done: TheRemovalDone = a_finished_removal();
    done.claim = ClaimEnd::Held;
    let text: String = done.text();
    assert!(text.contains("the removal still holds the slot's per-slot claim: `fix-flaky-test` is not free until its last step runs"), "{text}");
}

/// What:
///  The judgement a handed-on removal's record carries:
///  which of a finished report's own fields are something a person still has to act on,
///  and which are a loss the report says and no task.
/// Why:
///  A removal that finishes in a new program prints no report,
///  so this answer is the whole of what the three commands that name its slot can say
///  (`the_record_of_a_handed_on_removal.rs`).
///  Each field below is one the report prints a line for,
///  and the two that do not count are the two this control states.
#[test]
fn a_healthy_removal_names_nothing_a_person_has_to_do() {
    let mut done: TheRemovalDone = a_finished_removal();
    assert!(
        !done.names_something_a_person_has_to_do(),
        "a removal whose every field is clean, whose bookmark loss and unfinished scan the report states, asks nothing"
    );
    // What: the two fields that do not count,
    // each named alone.
    // Why: a bookmark went with the clone's head and cannot be restored,
    // and the owner's answer of 2026-12-01 accepts the destroy-anyway residual of an unfinished scan;
    // neither is a task.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(done.bookmarks.length).toBeGreaterThan(0); expect(done.holder_reads_unfinished).toBeGreaterThan(0);
    // ```
    assert!(!done.bookmarks.is_empty() && done.holder_reads_unfinished > 0);
    done.remaining = vec![String::from("tank/wt/fix-flaky-test@sanoid-hourly")];
    assert!(
        done.names_something_a_person_has_to_do(),
        "a snapshot the plan recorded and this run did not destroy is something a person acts on"
    );
}

#[test]
fn each_line_the_report_owes_a_person_counts() {
    assert!(
        a_finished_removal_with(&|done| {
            done.origin = OriginCleanupDone::Blocked {
                snapshot: String::from("tank/mono-checkout@git-worktree-clone-origin-00"),
                reason: BlockReason::Dependency,
                detail: String::from("1 clone(s) and 0 hold(s) pin the snapshot"),
                line: None,
                record_failure: None,
            };
        })
        .names_something_a_person_has_to_do(),
        "a blocked origin cleanup is something a person acts on"
    );
    assert!(
        a_finished_removal_with(&|done| {
            done.claim = ClaimEnd::RefusedToRelease {
                said: String::from("the claim's file could not be removed"),
            };
        })
        .names_something_a_person_has_to_do(),
        "a slot's claim that was not released is something a person acts on"
    );
    assert!(
        a_finished_removal_with(&|done| {
            done.head = HeadWord::Refused;
        })
        .names_something_a_person_has_to_do(),
        "a clone's head destroy that was refused is something a person acts on"
    );
    assert!(
        a_finished_removal_with(&|done| {
            done.records.plan_removed = false;
        })
        .names_something_a_person_has_to_do(),
        "a plan that still stands is something a person acts on"
    );
    assert!(
        a_finished_removal_with(&|done| {
            done.settle.removed_the_registration = false;
        })
        .names_something_a_person_has_to_do(),
        "a registration Git still holds is something a person acts on"
    );
    assert!(
        a_finished_removal_with(&|done| {
            done.settle.released_the_lock = false;
        })
        .names_something_a_person_has_to_do(),
        "a managed lock that was not released is something a person acts on"
    );
    assert!(
        a_finished_removal_with(&|done| {
            done.origin = OriginCleanupDone::Unreadable {
                path: PathBuf::from("/repo/.git/mono/origin-cleanup"),
                said: String::from("the record could not be read (Permission denied)"),
            };
        })
        .names_something_a_person_has_to_do(),
        "an origin record that stands and could not be read is something a person acts on"
    );
    assert!(
        a_finished_removal_with(&|done| {
            done.origin = OriginCleanupDone::Finished {
                snapshot: Some(String::from(
                    "tank/mono-checkout@git-worktree-clone-origin-00",
                )),
                line: Some(String::from(
                    "the origin cleanup destroyed the snapshot `tank/mono-checkout@git-worktree-clone-origin-00`",
                )),
                record_failure: Some(Box::new((
                    PathBuf::from("/repo/.git/mono/origin-cleanup"),
                    String::from("not-this-accounts on `file`: mode 0664"),
                ))),
            };
        })
        .names_something_a_person_has_to_do(),
        "a finished origin cleanup whose record remains is something a person acts on"
    );
    assert!(
        a_finished_removal_with(&|done| {
            done.origin = OriginCleanupDone::UnprovedClonesOrigin {
                snapshot: String::from("tank/mono-checkout@git-worktree-clone-origin-00"),
                stood: Some(BlockReason::Unproved),
                line: String::from("the snapshot the clone's origin property named still stands"),
            };
        })
        .names_something_a_person_has_to_do(),
        "a snapshot a clone the pool did not prove left behind is something a person acts on"
    );
    assert!(
        !a_finished_removal_with(&|done| {
            done.origin = OriginCleanupDone::UnprovedClonesOrigin {
                snapshot: String::from("tank/mono-checkout@git-worktree-clone-origin-00"),
                stood: None,
                line: String::from("the snapshot the clone's origin property named was destroyed"),
            };
        })
        .names_something_a_person_has_to_do(),
        "a snapshot that clone's origin named and this run destroyed asks nothing"
    );
    assert!(
        !a_finished_removal_with(&|done| {
            done.origin = OriginCleanupDone::NoRecord {
                said: String::from("the record was gone before this run reached it"),
            };
        })
        .names_something_a_person_has_to_do(),
        "no origin cleanup record at all asks nothing"
    );
}

/// What:
///  One finished removal with the one change a control states.
/// Why:
///  Each assertion below is about one field,
///  and a value per field keeps the control from restating the whole report,
///  and from shadowing one binding with the next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = aFinishedRemovalWith((d) => { d.head = 'refused'; });
/// ```
fn a_finished_removal_with(change: &dyn Fn(&mut TheRemovalDone)) -> TheRemovalDone {
    let mut done: TheRemovalDone = a_finished_removal();
    change(&mut done);
    return done;
}
