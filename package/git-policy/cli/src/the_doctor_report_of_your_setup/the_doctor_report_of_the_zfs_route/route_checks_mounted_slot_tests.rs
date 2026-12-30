//! What:
//!  The doctor report for a slot whose walk stops at a mount.
//! Why:
//!  In an encrypted guest the service had mounted the recorded clone at its own slot.
//!  The walk correctly stopped there,
//!  but doctor told the caller to move the clone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(slotOutcome(oneManagedMount)).toNameTheHiddenFolder();
//! expect(slotOutcome(twoMounts)).toBeAFinding();
//! ```

use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_dataset_roles::DatasetRole;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_reading::Reading;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_facts::PropertyValue;
use super::{
    RouteFacts,
    route_checks,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::{
    Check,
    CheckOutcome,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::identity_checks::{
    GONE_AFTER_A_FINISHED_REMOVAL,
    GONE_WITH_NOTHING_LEFT,
    RecordsLeft,
    SWEPT_CUT_OFF_ADD_SAYS,
    SlotIdentityFacts,
    check_slot_identity,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::store_listing::{
    RecordFacts,
    SlotRecordFacts,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts::healthy_route_facts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_clone::{
    CLONE_SLOT,
    clone_slot_path,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_names::CLONE_DATASET;
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::{
    CloneSlotRefusal,
    WalkRefusal,
    WalkRefusalReason,
};

/// Start with the route's bound and mounted clone.
/// Give the report the matching full mount row.
fn covered_slot() -> RouteFacts {
    let mut facts: RouteFacts = healthy_route_facts();
    // The live report reads the container's datasets and the mount table without a per-clone report.
    facts.clones.clear();
    let clone_object = facts
        .datasets
        .iter_mut()
        .find(|dataset| return matches!(dataset.role, DatasetRole::Clone))
        .expect("the container lists a clone");
    let Reading::Read(object) = &mut clone_object.reading else {
        panic!("the mounted clone is readable");
    };
    // The kernel supplies a numeric encryption property or none. The display-only fixture uses text.
    object.encryption = PropertyValue::Absent;
    let slot = clone_slot_path();
    let component = slot
        .strip_prefix(&facts.mounts.checkout_path)
        .expect("slot under the checkout");
    facts.slots.push(SlotIdentityFacts {
        slot: String::from(CLONE_SLOT),
        refusal: Some(CloneSlotRefusal::Walk(WalkRefusal {
            component: component.display().to_string(),
            reason: WalkRefusalReason::BoundaryCrossed,
            detail: String::from("mount boundary"),
        })),
    });
    let mut clone = facts
        .mounts
        .rows
        .iter()
        .find(|row| return row.mount_point == facts.mounts.checkout_path)
        .expect("the checkout mount")
        .clone();
    clone.parent_id = clone.mount_id;
    clone.mount_id = facts
        .mounts
        .rows
        .iter()
        .map(|row| return row.mount_id)
        .max()
        .expect("the checkout has a mount")
        + 1;
    clone.mount_point = slot;
    clone.source = String::from(CLONE_DATASET);
    facts.mounts.rows.push(clone);
    return facts;
}

/// Inspect the same report doctor prints,
/// so the mount and binding must reach the identity check.
fn slot_outcome(facts: &RouteFacts) -> CheckOutcome {
    return route_checks(facts)
        .into_iter()
        .find(|report| return report.check == Check::SlotIdentity)
        .expect("the slot has its identity line")
        .outcome;
}

/// The route with the recorded folder gone and no clone left.
fn missing_recorded_slot() -> RouteFacts {
    let mut facts = covered_slot();
    facts.mounts.rows.pop().expect("the clone was unmounted");
    facts
        .datasets
        .retain(|dataset| return dataset.name != CLONE_DATASET);
    let slot = facts.slots.last_mut().expect("the recorded slot");
    let Some(CloneSlotRefusal::Walk(walk)) = &mut slot.refusal else {
        panic!("the slot fixture reports a walk refusal");
    };
    walk.reason = WalkRefusalReason::Missing;
    return facts;
}

/// The same report with the clone record folder's receipts.
fn slot_outcome_with_records(
    facts: &RouteFacts,
    records_left: &RecordsLeft,
) -> CheckOutcome {
    return super::route_checks_with_inventory(facts, false, records_left)
        .into_iter()
        .find(|report| return report.check == Check::SlotIdentity)
        .expect("the slot has its identity line")
        .outcome;
}

/// An attached clone hides the underlying folder.
/// Neither its success nor its failure is proved.
#[test]
fn doctor_explains_the_slot_hidden_under_its_verified_clone() {
    let facts: RouteFacts = covered_slot();
    let outcome: CheckOutcome = slot_outcome(&facts);
    let CheckOutcome::Unknown {
        reason,
    } = outcome
    else {
        panic!("the mount hides the recorded folder: {outcome:?}");
    };
    assert!(reason.contains(CLONE_DATASET), "{reason}");
    assert!(reason.contains(CLONE_SLOT), "{reason}");
    assert!(reason.contains("underlying folder"), "{reason}");
    assert!(!reason.contains("attach the clone"), "{reason}");
}

/// The guest kept the protected record after a successful removal.
/// A new add with the same name then used an ordinary checkout.
/// Put an unrecorded folder first so that the ordinary walk refusal cannot use up the advice.
/// Each call must start a fresh report even when another one ran in this process.
#[test]
fn doctor_explains_missing_recorded_folders_once_per_report_and_keeps_each_finding() {
    let mut facts = covered_slot();
    facts.mounts.rows.pop().expect("the clone was unmounted");
    facts
        .datasets
        .retain(|dataset| return dataset.name != CLONE_DATASET);
    facts.store.slots.push(SlotRecordFacts {
        name: String::from("two"),
        facts: RecordFacts::Read {
            recorded: String::from("two"),
        },
    });
    facts.slots.clear();
    let names = ["unrecorded", CLONE_SLOT, "two"];
    for name in names {
        let path = clone_slot_path().with_file_name(name);
        let relative = path
            .strip_prefix(&facts.mounts.checkout_path)
            .expect("slot under checkout");
        facts.slots.push(SlotIdentityFacts {
            slot: String::from(name),
            refusal: Some(CloneSlotRefusal::Walk(WalkRefusal {
                component: relative.display().to_string(),
                reason: WalkRefusalReason::Missing,
                detail: String::new(),
            })),
        });
    }
    for _report in 0..2 {
        let lines = route_checks(&facts);
        let mut slots = lines
            .iter()
            .filter(|line| return line.check == Check::SlotIdentity);
        for name in names {
            let line = slots.next().expect("one finding per folder");
            let CheckOutcome::Finding {
                field,
                detail,
            } = &line.outcome
            else {
                panic!("all three folders are missing: {line:?}");
            };
            let expected = clone_slot_path().with_file_name(name);
            assert_eq!(facts.mounts.checkout_path.join(field), expected);
            if name == "unrecorded" {
                assert_eq!(line.outcome, check_slot_identity(&facts.slots[0]));
            }
            for words in ["new worktree name", "ordinary Git"] {
                assert_eq!(detail.contains(words), name == CLONE_SLOT, "{line:?}");
            }
        }
        assert!(slots.next().is_none());
    }
}

#[test]
fn a_missing_recorded_slot_names_the_new_clone_and_ordinary_checkout_choices() {
    let mut facts = covered_slot();
    facts.mounts.rows.pop().expect("the clone was unmounted");
    facts
        .datasets
        .retain(|dataset| return dataset.name != CLONE_DATASET);
    let slot = facts.slots.last_mut().expect("the recorded slot");
    let Some(CloneSlotRefusal::Walk(walk)) = &mut slot.refusal else {
        panic!("the slot fixture reports a walk refusal");
    };
    walk.reason = WalkRefusalReason::Missing;
    let component = walk.component.clone();
    let CheckOutcome::Finding {
        field,
        detail,
    } = slot_outcome(&facts)
    else {
        panic!("the recorded folder is missing");
    };
    assert_eq!(field, component);
    assert!(detail.contains(CLONE_SLOT), "{detail}");
    assert!(detail.contains("new worktree name"), "{detail}");
    assert!(detail.contains("ordinary Git"), "{detail}");
    assert!(!detail.contains("let the add create the slot"), "{detail}");

    // The same failure without a matching root record cannot establish the reason for a fallback.
    facts.store.slots.clear();
    let CheckOutcome::Finding {
        detail: unrecorded_detail,
        ..
    } = slot_outcome(&facts)
    else {
        panic!("the missing folder still needs a finding");
    };
    assert!(
        !unrecorded_detail.contains("new worktree name"),
        "{unrecorded_detail}"
    );
}

/// A different,
/// stacked,
/// unrecorded or partial mount never earns the managed-mount explanation.
/// A cut-off add the sweep proved left nothing is no finding,
/// and the answer says what the sweep proved.
#[test]
fn a_swept_cut_off_add_is_no_finding_and_says_nothing_was_left() {
    let facts: RouteFacts = missing_recorded_slot();
    let mut records_left: RecordsLeft = RecordsLeft::default();
    records_left
        .swept_cut_off_adds
        .insert(String::from(CLONE_SLOT));
    let outcome: CheckOutcome = slot_outcome_with_records(&facts, &records_left);
    let CheckOutcome::Pass {
        detail,
    } = outcome
    else {
        panic!("a swept cut-off add is not a finding: {outcome:?}");
    };
    assert!(detail.contains(SWEPT_CUT_OFF_ADD_SAYS), "{detail}");
    assert!(
        detail.contains(format!("`{CLONE_SLOT}.swept`").as_str()),
        "{detail}"
    );
    assert!(detail.contains("Nothing needs doing"), "{detail}");
    assert!(!detail.contains("deleted the folder by hand"), "{detail}");
    assert!(!detail.contains("work that was not committed"), "{detail}");
}

/// What:
///  A recorded slot missing with no clone,
///  snapshot,
///  registration,
///  mount or clone record left
///  is a finding whose own words name what is gone and say nothing needs doing.
/// Why:
///  The short report counts it by those words,
///  and a person reading the long report must still see the slot and why it asks nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(slotOutcomeWithRecords(facts, { nothingLeft: new Set([CLONE_SLOT]) }).detail)
///   .toStartWith(GONE_WITH_NOTHING_LEFT);
/// ```
#[test]
fn a_missing_recorded_slot_with_nothing_left_says_so_and_needs_nobody() {
    let facts: RouteFacts = missing_recorded_slot();
    let mut records_left: RecordsLeft = RecordsLeft::default();
    records_left.nothing_left.insert(String::from(CLONE_SLOT));
    let outcome: CheckOutcome = slot_outcome_with_records(&facts, &records_left);
    let CheckOutcome::Finding {
        detail,
        ..
    } = outcome
    else {
        panic!("a missing folder with nothing left stays a reported line: {outcome:?}");
    };
    assert!(detail.starts_with(GONE_WITH_NOTHING_LEFT), "{detail}");
    assert!(detail.contains("no clone"), "{detail}");
    assert!(detail.contains("no snapshot"), "{detail}");
    assert!(detail.contains("no registration"), "{detail}");
    assert!(detail.contains("no mount"), "{detail}");
    assert!(detail.contains("Nothing needs doing"), "{detail}");
}

/// A folder a person deleted by hand stays a finding about lost work.
#[test]
fn a_folder_deleted_by_hand_stays_a_finding() {
    let facts: RouteFacts = missing_recorded_slot();
    let records_left: RecordsLeft = RecordsLeft::default();
    let outcome: CheckOutcome = slot_outcome_with_records(&facts, &records_left);
    let CheckOutcome::Finding {
        detail,
        ..
    } = outcome
    else {
        panic!("a hand-deleted folder stays a finding: {outcome:?}");
    };
    assert!(
        detail.contains("If you or a program deleted the folder by hand, work that was not committed there is gone"),
        "{detail}"
    );
}

/// A finished removal keeps the explanation it already had.
#[test]
fn a_finished_removal_stays_a_finding() {
    let facts: RouteFacts = missing_recorded_slot();
    let mut records_left: RecordsLeft = RecordsLeft::default();
    records_left
        .finished_removals
        .insert(String::from(CLONE_SLOT));
    let outcome: CheckOutcome = slot_outcome_with_records(&facts, &records_left);
    let CheckOutcome::Finding {
        detail,
        ..
    } = outcome
    else {
        panic!("a finished removal stays a finding: {outcome:?}");
    };
    assert!(
        detail.starts_with(GONE_AFTER_A_FINISHED_REMOVAL),
        "{detail}"
    );
    assert!(
        detail.contains(format!("`{CLONE_SLOT}.retired` stands").as_str()),
        "{detail}"
    );
}

#[test]
fn doctor_keeps_the_boundary_finding_for_unproved_mounts() {
    let finding = |facts: &RouteFacts| {
        assert!(matches!(slot_outcome(facts), CheckOutcome::Finding { .. }));
    };
    let mut changed = covered_slot();
    changed
        .mounts
        .rows
        .last_mut()
        .expect("clone mount")
        .source
        .push_str("-other");
    finding(&changed);
    let mut stacked = covered_slot();
    let mut top = stacked.mounts.rows.last().expect("clone mount").clone();
    top.parent_id = top.mount_id;
    top.mount_id += 1;
    stacked.mounts.rows.push(top);
    finding(&stacked);
    let mut partial = covered_slot();
    partial
        .mounts
        .rows
        .last_mut()
        .expect("clone mount")
        .root
        .push("part");
    finding(&partial);
    let mut unrecorded = covered_slot();
    unrecorded.store.slots.clear();
    finding(&unrecorded);
    let mut unchecked = covered_slot();
    unchecked
        .datasets
        .retain(|dataset| return !matches!(dataset.role, DatasetRole::Clone));
    finding(&unchecked);
    let mut other_origin = covered_slot();
    let clone_object = other_origin
        .datasets
        .iter_mut()
        .find(|dataset| return matches!(dataset.role, DatasetRole::Clone))
        .expect("clone dataset");
    let Reading::Read(object) = &mut clone_object.reading else {
        panic!("the clone is readable");
    };
    object.origin.clear();
    finding(&other_origin);
    let mut parent = covered_slot();
    let Some(CloneSlotRefusal::Walk(walk)) = &mut parent.slots.last_mut().expect("slot").refusal
    else {
        panic!("fixture lost the boundary refusal");
    };
    walk.component = String::from(".claude/worktrees");
    finding(&parent);
}

/// A recorded slot folder holding a person's entries is a finding that names the folder,
/// the entries and the way forward,
/// so a person learns why their worktree is not there.
#[test]
fn doctor_names_the_entries_a_recorded_slot_holds() {
    let mut facts = covered_slot();
    facts.mounts.rows.pop().expect("the clone was unmounted");
    facts
        .datasets
        .retain(|dataset| return dataset.name != CLONE_DATASET);
    let component: String = format!(".claude/worktrees/{CLONE_SLOT}");
    facts.slots.clear();
    facts.slots.push(SlotIdentityFacts {
        slot: String::from(CLONE_SLOT),
        refusal: Some(CloneSlotRefusal::Walk(WalkRefusal {
            component: component.clone(),
            reason: WalkRefusalReason::SlotHoldsForeignEntries,
            detail: String::from("`notes.txt`, `drafts`"),
        })),
    });
    let outcome: CheckOutcome = slot_outcome(&facts);
    let CheckOutcome::Finding {
        field,
        detail,
    } = outcome
    else {
        panic!("a slot holding entries is a finding: {outcome:?}");
    };
    assert_eq!(field, component);
    assert!(detail.contains("notes.txt"), "{detail}");
    assert!(detail.contains("drafts"), "{detail}");
    assert!(detail.contains("not attached over"), "{detail}");
    assert!(detail.contains("Ways forward"), "{detail}");
}
