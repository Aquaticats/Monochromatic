//! What:
//!  The controls of the origin step:
//!  its own tests live with the cleanup folder's attempt,
//!  and this sidecar holds the rules the step adds.
//! Why:
//!  The record's moment before the first destroy and the attempt's seven steps are the
//!  cleanup folder's own,
//!  so this file names only what the removal adds to them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(theRecordStands()).toBe(true);
//! ```

use super::{
    a_refused_record,
    a_refused_record_after_the_destroy,
};
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::{
    ClearingDevice,
    EpochProbe,
    LivePool,
    ORIGIN_OWN_NAME,
    ScriptedHead,
    ScriptedHolders,
    ScriptedSettle,
    TheCompletion,
    a_clear_scan,
    a_fixture,
    complete_with_the_moment,
    the_budget,
    the_checks_pool,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::RemovalFixture;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::fixtures::Pool;
use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

/// What:
///  A removal whose record its own reader refuses stops with a sentence that names
///  the record's path and the field the reader refused.
/// Why:
///  The stop promised a path and carried the refused field's name where a path belongs,
///  so a person read "the origin cleanup record at startedAt could not be written",
///  which names neither the file a person has to look at nor the field inside it.
///  The moment is the producer's own millisecond spelling,
///  the form the command path read before the fix beside this control,
///  and the record's reader refuses it here.
#[test]
fn the_stop_names_the_records_path_and_the_field_its_reader_refused() {
    let fixture: RemovalFixture = a_fixture("the-stops-sentence");
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let check: Pool = the_checks_pool();
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let refused: String = now_iso();
    let stop: RemovalStop = complete_with_the_moment(
        &TheCompletion {
            fixture: &fixture,
            pool: &pool,
            check: &probe,
            probe: &probe,
            device: &device,
            head: &head,
            holders: &holders,
            settle: &settle,
            cancelling: None,
            budget: the_budget(),
        },
        refused.as_str(),
    )
    .expect_err("a moment the record's reader refuses stops the removal");
    let (path, said): (PathBuf, String) = match &stop {
        RemovalStop::TheOriginCleanupCouldNotBeRecorded {
            path,
            said,
        } => (path.clone(), said.clone()),
        other => panic!("the record's write is what refused, not {other:?}"),
    };
    assert_eq!(
        path.file_name().and_then(|name| return name.to_str()),
        Some(ORIGIN_OWN_NAME),
        "the stop names the record's own file: {}",
        path.display()
    );
    assert!(
        said.contains("`startedAt`"),
        "the stop's words name the field the reader refused: {said}"
    );
    let sentence: String = stop.message();
    let shown: String = path.display().to_string();
    assert!(
        sentence.contains(shown.as_str()),
        "the sentence a person reads names the record's path: {sentence}"
    );
    assert!(
        sentence.contains("startedAt"),
        "the sentence a person reads names the field: {sentence}"
    );
    assert!(
        !sentence.contains("record at startedAt"),
        "the sentence never promises a path and prints a field's name there: {sentence}"
    );
}

/// What:
///  A record write that refuses says what this run destroyed before it,
///  and the two constructors of that stop say different things:
///  the one before the first destroy promises nothing was destroyed,
///  and the one the removal's own attempt uses says the clone was already gone.
/// Why:
///  The same stop was built by order step 11,
///  which stands before the first destroy,
///  and by the attempt that runs straight after the head goes,
///  so a person whose record write failed there read that this removal refused
///  before its first destroy and destroyed nothing while the clone,
///  its snapshots and possibly the origin snapshot were gone
///  (the alpha.55 read's L1).
///  No host control can reach the attempt's own refusals without a seam:
///  the record's reader refuses a folder whose mode is wrong before the attempt
///  writes anything,
///  so the sentence is held here and the attempt's three sites are held by the
///  control below.
#[test]
fn a_refused_attempt_after_the_head_went_says_the_clone_was_destroyed() {
    let before: String = a_refused_record(
        PathBuf::from("/records/one"),
        String::from("the folder refused the write"),
    )
    .message();
    assert!(
        before.contains("Nothing was destroyed"),
        "the write before the first destroy still promises it destroyed nothing: {before}"
    );
    let after: String = a_refused_record_after_the_destroy(
        PathBuf::from("/records/one"),
        String::from("the folder refused the write"),
    )
    .message();
    assert!(
        !after.contains("Nothing was destroyed"),
        "the attempt's own sentence never claims nothing was destroyed: {after}"
    );
    assert!(
        after.contains("already destroyed"),
        "it says the clone was destroyed before that write: {after}"
    );
    assert!(
        after.contains("could not be written"),
        "and says which write it was: {after}"
    );
    assert!(
        after.contains("/records/one"),
        "and names the record's file: {after}"
    );
}

/// What:
///  Every refusal the removal's own origin attempt builds is the stop that says
///  the clone was already destroyed,
///  and the writes before the first destroy keep the other one.
/// Why:
///  The difference between the two stops is one word where each is built,
///  so a site that went back to the first constructor would leave a person
///  reading "nothing was destroyed" after the clone went,
///  and no seam a host control has reaches a write the attempt makes
///  (the record's reader refuses a folder whose mode is wrong first).
///  The reading is a pin over this file's own text,
///  which is what a review that reads source rather than prose needs.
#[test]
fn every_refusal_the_attempt_builds_is_the_stop_that_says_the_clone_went() {
    let source: &str = include_str!("removal_origin_step.rs");
    let attempt: &str = source
        .split_once("pub(crate) fn attempt_the_origin_cleanup")
        .expect("the attempt's own function stands in this file")
        .1;
    assert_eq!(
        attempt
            .matches("a_refused_record_after_the_destroy(")
            .count(),
        3,
        "every refusal the attempt builds is the after-the-destroy stop: {attempt}"
    );
    assert!(
        !attempt.contains("a_refused_record("),
        "and none of them is the stop the write before the first destroy builds"
    );
}
