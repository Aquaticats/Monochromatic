//! What:
//!  Controls of the refusal an unproved clone identity earns in the owed destroyer:
//!  a pool this process cannot see at all earns a still-busy standstill,
//!  and a pool that answers its parent keeps its refusal with the proof's words beside it.
//! Why:
//!  A command in a namespace the pool was not imported into reads `ENOENT` for the clone,
//!  its parent and the first listing step alike,
//!  so its proof stops at the listing however the clone stands,
//!  and printing that as an identity refusal on every command hides the one refusal a person must act on;
//!  the commit service reads the pool from the namespace that imported it and owns that destroy.
//!  No control opens `/dev/zfs`:
//!  each pool is scripted through the proof's own reader seam.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = refusalForAnUnprovedIdentity(probe, plan, absence);
//! ```

use super::refusal_for_an_unproved_identity;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::{
    DatasetReader,
    ListedChild,
    ReadFailure,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::pass_fixtures::a_plan_for;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_owed_clone_destroyer::OwedDestruction;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::{
    CLONE,
    CLONE_GUID,
    RemovalFixture,
    the_stats,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_clones_absence::the_clone_absence;
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    DatasetIdentity,
    NvList,
};

/// The GUID a reused name answers in these controls.
const ANOTHER_GUID: u64 = 42;

/// The parent every control's clone hangs under.
const PARENT: &str = "tank/wt";

/// One dataset's identity reply carrying `guid`.
fn an_identity(guid: u64) -> DatasetIdentity {
    return DatasetIdentity {
        stats: the_stats(guid, false, 1, 0, ""),
        properties: NvList::new(),
    };
}

/// The clone GUID the plan records,
/// as the type the proof takes.
fn the_clone_guid() -> DatasetGuid {
    return DatasetGuid::parse(CLONE_GUID.to_string().as_str())
        .expect("the fixture's GUID is canonical");
}

/// A plan whose clone the controls' pools answer about.
fn the_owed_plan(name: &str) -> DestructionPlan {
    let fixture: RemovalFixture = RemovalFixture::healthy(name);
    return a_plan_for(&fixture, HeadWord::Owed);
}

/// What:
///  A pool no answer of which reaches this process:
///  every identity reads `ENOENT`,
///  and the first listing step refuses the same way.
/// Why:
///  That is the shape a pool imported into another namespace takes in a confined command,
///  measured live on 2026-12-19:
///  `DATASET_LIST_NEXT` on the existing clone parent failed with
///  `No such file or directory (os error 2) (no such pool or dataset)`.
fn the_invisible_pool() -> InvisiblePool {
    return InvisiblePool;
}

struct InvisiblePool;

impl DatasetReader for InvisiblePool {
    fn identity(
        &self,
        _dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        return Err(ReadFailure {
            said: String::from("no such pool or dataset"),
            errno: Some(libc::ENOENT),
        });
    }

    fn next_child(
        &self,
        _parent: &str,
        _cursor: u64,
    ) -> Result<Option<ListedChild>, String> {
        return Err(String::from(
            "DATASET_LIST_NEXT failed: No such file or directory (os error 2) (no such pool or dataset)",
        ));
    }
}

/// What:
///  A pool that answers the parent's identity but refuses the listing step.
/// Why:
///  A refusal past a readable parent is a real one a person must read with the proof's own words,
///  which the invisible pool's standstill must not swallow.
struct ListingRefusedPool;

impl DatasetReader for ListingRefusedPool {
    fn identity(
        &self,
        dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        return match dataset == PARENT {
            true => Ok(an_identity(CLONE_GUID)),
            false => Err(ReadFailure {
                said: String::from("no such dataset"),
                errno: Some(libc::ENOENT),
            }),
        };
    }

    fn next_child(
        &self,
        _parent: &str,
        _cursor: u64,
    ) -> Result<Option<ListedChild>, String> {
        return Err(String::from("the pool answered EIO"));
    }
}

/// What:
///  A pool whose recorded clone name now holds another clone.
/// Why:
///  A reused name is the one identity refusal a person must act on,
///  and its line names both GUIDs so the reuse can be told from a failed read.
struct ReusedNamePool;

impl DatasetReader for ReusedNamePool {
    fn identity(
        &self,
        dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        return match dataset {
            CLONE => Ok(an_identity(ANOTHER_GUID)),
            PARENT => Ok(an_identity(CLONE_GUID)),
            _ => Err(ReadFailure {
                said: String::from("no such dataset"),
                errno: Some(libc::ENOENT),
            }),
        };
    }

    fn next_child(
        &self,
        _parent: &str,
        _cursor: u64,
    ) -> Result<Option<ListedChild>, String> {
        return Ok(None);
    }
}

#[test]
fn a_pool_this_process_cannot_see_leaves_the_owed_clone_still_busy() {
    let plan: DestructionPlan = the_owed_plan("owed-pool-invisible");
    let pool: InvisiblePool = the_invisible_pool();
    let absence = the_clone_absence(&pool, CLONE, the_clone_guid());
    let answer: OwedDestruction = refusal_for_an_unproved_identity(&pool, &plan, absence);
    assert!(
        matches!(answer, OwedDestruction::StillBusy),
        "a pool that answers ENOENT for the clone and its parent earns no refusal line",
    );
}

#[test]
fn a_listing_refusal_from_a_visible_pool_is_named_with_the_proofs_words() {
    let plan: DestructionPlan = the_owed_plan("owed-listing-refused");
    let pool: ListingRefusedPool = ListingRefusedPool;
    let absence = the_clone_absence(&pool, CLONE, the_clone_guid());
    let answer: OwedDestruction = refusal_for_an_unproved_identity(&pool, &plan, absence);
    match answer {
        OwedDestruction::Refused {
            said,
        } => {
            assert!(
                said.contains("the pool answered EIO"),
                "the refusal carries the listing step's own words: {said}",
            );
            assert!(
                said.contains(PARENT),
                "the refusal names the parent it could not list: {said}",
            );
        }
        OwedDestruction::StillBusy
        | OwedDestruction::Destroyed {
            ..
        } => {
            panic!("a visible pool's listing refusal is a named refusal")
        }
    }
}

#[test]
fn a_reused_name_is_named_with_both_guids() {
    let plan: DestructionPlan = the_owed_plan("owed-name-reused");
    let pool: ReusedNamePool = ReusedNamePool;
    let absence = the_clone_absence(&pool, CLONE, the_clone_guid());
    let answer: OwedDestruction = refusal_for_an_unproved_identity(&pool, &plan, absence);
    match answer {
        OwedDestruction::Refused {
            said,
        } => {
            assert!(
                said.contains(&ANOTHER_GUID.to_string()),
                "the refusal names the GUID the name now answers: {said}",
            );
            assert!(
                said.contains(&CLONE_GUID.to_string()),
                "the refusal names the recorded GUID: {said}",
            );
        }
        OwedDestruction::StillBusy
        | OwedDestruction::Destroyed {
            ..
        } => {
            panic!("a reused name is a named refusal")
        }
    }
}
