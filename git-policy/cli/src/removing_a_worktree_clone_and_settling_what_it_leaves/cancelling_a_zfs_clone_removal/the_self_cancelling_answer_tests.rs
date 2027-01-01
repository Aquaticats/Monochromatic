//! What:
//!  The controls of the account's answer to a removal that a holder stopped:
//!  a binding that cannot be read answers a sentence and writes nothing,
//!  and each design stop point is named by the cancellation's own words.
//! Why:
//!  The answer takes every write the reversal makes,
//!  so the one path a host control may reach is its refusal:
//!  a reversal needs a mount request and a receipt,
//!  which no control on a person's machine may make.
//!  The point mapping is asserted here because a stop point read as another
//!  would print a report about the wrong state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(theAnswer().cancelTheRemoval(stopped).sentence).toContain('could not be read');
//! ```

use super::{
    TheSelfCancellingAnswer,
    another_clone_has_the_name,
    where_it_stopped,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_cancelled_removal::WhereItStopped;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_self_cancelling_seam::{
    TheRemovalCancelling,
    TheStopPoint,
    TheStoppedRemoval,
};
use std::path::PathBuf;

/// The slot the control asks about,
/// which has no binding record in its own repository.
const NO_SUCH_SLOT: &str = "a-slot-nothing-recorded";

#[test]
fn a_slot_with_no_binding_answers_its_own_sentence_and_writes_nothing() {
    let common: PathBuf = fixture("a_slot_with_no_binding_answers_its_own_sentence");
    let answer: TheSelfCancellingAnswer = TheSelfCancellingAnswer;
    let asked: TheStoppedRemoval<'_> = TheStoppedRemoval {
        common_dir: common.as_path(),
        slot: NO_SUCH_SLOT,
        plan: None,
        destroyed: &[],
        holders: &[],
        stop: TheStopPoint::ByAScanBeforeADelete,
    };
    let refused = answer
        .cancel_the_removal(&asked)
        .expect_err("a slot with no binding cannot be reversed");
    assert!(
        refused.sentence.contains(NO_SUCH_SLOT),
        "the sentence names the slot whose record could not be read: {}",
        refused.sentence
    );
    assert!(
        !crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder(common.as_path())
            .exists(),
        "a refusal writes no plan folder"
    );
}

/// Only another GUID under the clone's name says that nobody can bring the recorded clone back.
/// A pool that could not be read says nothing about the clone,
/// so the way back must still be asked for.
#[test]
fn only_another_clone_under_the_name_stops_the_way_back() {
    let name: &str = "pool/clones/a-slot";
    let recorded: &str = "11";
    let another: &str = "12";
    let stopped: String = another_clone_has_the_name(name, recorded, &Ok(String::from(another)))
        .expect("another clone has the name");
    for word in [name, recorded, another] {
        assert!(stopped.contains(word), "{stopped}");
    }
    assert_eq!(
        another_clone_has_the_name(name, recorded, &Ok(String::from(recorded))),
        None
    );
    assert_eq!(
        another_clone_has_the_name(
            name,
            recorded,
            &Err(String::from("the pool could not be read"))
        ),
        None
    );
}

#[test]
fn each_design_stop_point_is_named_by_the_cancellations_own_word() {
    let named = [
        (TheStopPoint::InStaging, WhereItStopped::InStaging),
        (TheStopPoint::AtTheRootScan, WhereItStopped::AtTheRootScan),
        (
            TheStopPoint::ByAScanBeforeADelete,
            WhereItStopped::ByAScanBeforeADelete,
        ),
        (
            TheStopPoint::AtTheHeadDestroy,
            WhereItStopped::AtTheHeadDestroy,
        ),
    ];
    for (seam, own) in named {
        assert_eq!(
            where_it_stopped(seam),
            own,
            "{seam:?} is the cancellation's {own:?}"
        );
        assert_eq!(
            seam.clause(),
            own.clause(),
            "a report and a removal's sentence say the same thing about {seam:?}"
        );
    }
}
