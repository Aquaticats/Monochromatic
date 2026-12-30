//! What:
//!  Controls of the short report over made-up facts:
//!  healthy clones,
//!  one clone or slot of each kind
//!  that needs a person,
//!  and records of each kind that needs nobody.
//! Why:
//!  A line that needs a person and is counted instead would be hidden,
//!  so both forms are named line by line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('the short report prints what needs a person and counts the rest');
//! ```

/// The function under control and the long form beside it.
use super::the_short_route_section;
use crate::extra_working_folders_for_one_project::printing_the_zfs_route_section_from_one_gather_of_facts::the_machines_route_facts::MachineRouteFacts;
use crate::extra_working_folders_for_one_project::printing_the_zfs_route_section_from_one_gather_of_facts::the_route_section::the_route_section;
/// The words a scan file that is not there is refused with,
/// as the gather writes them.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_words_of_a_scan_file_refusal::the_words_of_a_scan_file_refusal;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_scan_file::ScanFileRefusal;
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::{
    CloneSlotRefusal,
    WalkRefusal,
    WalkRefusalReason,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::holder_checks::NamespaceHold;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::identity_checks::{
    RecordsLeft,
    SlotIdentityFacts,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts::healthy_route_facts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_clone::{
    CLONE_SLOT,
    clone_slot_path,
    healthy_clone,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_names::CLONE_DATASET;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::store_listing::{
    RecordFacts,
    SlotRecordFacts,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_dataset_roles::DatasetRole;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_reading::Reading;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_facts::PropertyValue;
use crate::extra_working_folders_for_one_project::printing_the_zfs_route_section_from_one_gather_of_facts::the_managed_worktrees_read::NeedingNobody;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_state_readings::IntentFacts;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// A healthy clone whose holders nobody ever asked to scan.
fn an_unscanned_clone() -> CloneFacts {
    let mut clone: CloneFacts = healthy_clone();
    clone.holders.incomplete = vec![format!(
        "the holders of `{CLONE_DATASET}` are unknown because {}",
        the_words_of_a_scan_file_refusal(&ScanFileRefusal::Absent {
            path: PathBuf::from("/run/results/7.holder-scan"),
        })
    )];
    return clone;
}

/// A slot whose recorded folder is missing.
fn gone(name: &str) -> SlotIdentityFacts {
    return SlotIdentityFacts {
        slot: String::from(name),
        refusal: Some(CloneSlotRefusal::Walk(WalkRefusal {
            component: format!(".claude/worktrees/{name}"),
            reason: WalkRefusalReason::Missing,
            detail: String::new(),
        })),
    };
}

/// Two healthy mounted clones,
/// one held clone,
/// one slot hidden by its own clone,
/// two vanished folders,
/// three folders records account for,
/// and listing notes of each kind.
fn made_up_facts() -> MachineRouteFacts {
    let mut route = healthy_route_facts();
    // The clone slot is hidden by its own mounted clone.
    let clone_object = route
        .datasets
        .iter_mut()
        .find(|dataset| return matches!(dataset.role, DatasetRole::Clone))
        .expect("the container lists a clone");
    let Reading::Read(object) = &mut clone_object.reading else {
        panic!("the mounted clone is readable");
    };
    object.encryption = PropertyValue::Absent;
    let mut mount = route
        .mounts
        .rows
        .iter()
        .find(|row| return row.mount_point == route.mounts.checkout_path)
        .expect("the checkout mount")
        .clone();
    mount.parent_id = mount.mount_id;
    mount.mount_id += 100;
    mount.mount_point = clone_slot_path();
    mount.source = String::from(CLONE_DATASET);
    route.mounts.rows.push(mount);
    let mut hidden: SlotIdentityFacts = gone(CLONE_SLOT);
    let Some(CloneSlotRefusal::Walk(walk)) = &mut hidden.refusal else {
        panic!("the fixture is a walk refusal");
    };
    walk.reason = WalkRefusalReason::BoundaryCrossed;
    route.slots = vec![hidden];
    for name in [
        "removed-a",
        "vanished-a",
        "removed-b",
        "cut-off",
        "vanished-b",
    ] {
        route.slots.push(gone(name));
        route.store.slots.push(SlotRecordFacts {
            name: String::from(name),
            facts: RecordFacts::Read {
                recorded: String::from(name),
            },
        });
    }
    let mut held: CloneFacts = healthy_clone();
    held.holders.holders = vec![NamespaceHold {
        namespace: String::from("mnt:[1]"),
        representative_pid: 1,
        source: String::from(CLONE_DATASET),
        mount_point: clone_slot_path(),
        process_words: String::from("process 1 (editor)"),
    }];
    route.clones = vec![an_unscanned_clone(), an_unscanned_clone(), held];
    let listing: Vec<String> = [
        "clone records in \"/home\": claims=2, records=3",
        "ordinary Git worktree `a` has no clone",
        "ordinary Git worktree `b` has no clone",
        "registration without a binding established for `c`",
        "clone records: unknown: unrecognized entry \"d\"",
    ]
    .map(String::from)
    .to_vec();
    let need_nobody: BTreeMap<String, &'static str> = BTreeMap::from([
        (listing[0].clone(), "tallies of the clone record folder"),
        (listing[1].clone(), "ordinary Git worktrees with no clone"),
        (listing[2].clone(), "ordinary Git worktrees with no clone"),
    ]);
    let mut records_left: RecordsLeft = RecordsLeft::default();
    records_left
        .finished_removals
        .insert(String::from("removed-a"));
    records_left
        .finished_removals
        .insert(String::from("removed-b"));
    records_left.cut_off_adds.insert(String::from("cut-off"));
    return MachineRouteFacts {
        route,
        unread: Vec::new(),
        empty_inventory: false,
        sweep_progress: vec![String::from("    a sweep record")],
        clone_listing: listing,
        needing_nobody: NeedingNobody {
            listing: need_nobody,
            records_left,
        },
    };
}

/// A line up to its check,
/// kind and failing field:
/// what names it.
fn name_of(line: &str) -> String {
    if !line.starts_with("zfs: ") {
        return String::from(line);
    }
    let parts: Vec<&str> = line.splitn(5, ": ").collect();
    let kept: usize = if parts[2] == "finding" { 4 } else { 3 };
    return parts[..kept].join(": ");
}

/// Every line of the short form:
/// what needs a person,
/// then the counts.
#[test]
fn the_short_report_prints_what_needs_a_person_and_counts_the_rest() {
    let facts: MachineRouteFacts = made_up_facts();
    let mut counted: Vec<String> = Vec::new();
    let said: String = the_short_route_section(&facts, &mut counted);
    let named: Vec<String> = said.lines().map(name_of).collect();
    let expected: [&str; 7] = [
        "git monochromatic-git-policy-cli doctor: zfs route: what needs a person, from one gather of this machine's facts",
        "zfs: slot-identity: finding: .claude/worktrees/vanished-a",
        "zfs: slot-identity: finding: .claude/worktrees/vanished-b",
        "zfs: holders: finding: holder",
        "zfs: backup-coverage: unknown",
        "git monochromatic-git-policy-cli doctor: zfs route: registration without a binding established for `c`",
        "git monochromatic-git-policy-cli doctor: zfs route: clone records: unknown: unrecognized entry \"d\"",
    ];
    assert_eq!(named, expected, "{said}");
    // The first vanished folder carries the full instructions, and the held clone what to do.
    assert!(said.contains("deleted the folder by hand"), "{said}");
    assert!(said.contains(super::WHAT_TO_DO_ABOUT_HOLDERS), "{said}");
    let counts: [&str; 6] = [
        "zfs: passed: device 1, abi 1, pool 1, checkout-dataset 1, checkout-snapdir 1, container-dataset 1, container-snapdir 1, key 1, clone-properties 1, checkout-mount 1, checkout-propagation 1, nested-reachability 1, parent-identity 1, store-entries 1, staging-forms 1, unknown-dot-entry 1, delegation 1, handler-installation 1, root-modes 1, handler-configuration 1, handler-folders 1, zed-wiring 1, readiness 1, unresolved-requests 1, origin-snapshot-mount 1, staging-folder 1, staging-bind-propagation 1, staging-claims 1, clone-state 3, registration 3, managed-lock 3, binding-record 3, removal-plan 3, clone-snapshots 3, clone-origin 3, clone-retention 3, blocked-removal 3, settling-clones 1, cancel-command 1, boot-protection 1, service-unit 1, checkout-record 1, sanoid 1",
        "zfs: slot-identity: not judged for 1, each hidden by its own mounted clone",
        "zfs: holders: not judged for 2, because no unmount was asked for them and only that scans for holders",
        "zfs: slot-identity: folders missing after a removal that finished: 2",
        "zfs: slot-identity: folders missing after an add that was cut off: 1",
        "zfs: clone records: tallies of the clone record folder 1, ordinary Git worktrees with no clone 2",
    ];
    assert_eq!(counted, counts);
}

/// Every line of the long form,
/// as `--every-line` prints it.
#[test]
fn every_line_names_each_answer_of_the_same_facts() {
    let facts: MachineRouteFacts = made_up_facts();
    let said: String = the_route_section(&facts);
    let named: Vec<String> = said.lines().map(name_of).collect();
    let expected: [&str; 78] = [
        "git monochromatic-git-policy-cli doctor: zfs route: the checks below were answered from one gather of this machine's facts",
        "zfs: device: pass",
        "zfs: abi: pass",
        "zfs: pool: pass",
        "zfs: checkout-dataset: pass",
        "zfs: checkout-snapdir: pass",
        "zfs: container-dataset: pass",
        "zfs: container-snapdir: pass",
        "zfs: key: pass",
        "zfs: clone-properties: pass",
        "zfs: checkout-mount: pass",
        "zfs: checkout-propagation: pass",
        "zfs: nested-reachability: pass",
        "zfs: parent-identity: pass",
        "zfs: slot-identity: unknown",
        "zfs: slot-identity: finding: .claude/worktrees/removed-a",
        "zfs: slot-identity: finding: .claude/worktrees/vanished-a",
        "zfs: slot-identity: finding: .claude/worktrees/removed-b",
        "zfs: slot-identity: finding: .claude/worktrees/cut-off",
        "zfs: slot-identity: finding: .claude/worktrees/vanished-b",
        "zfs: store-entries: pass",
        "zfs: staging-forms: pass",
        "zfs: unknown-dot-entry: pass",
        "zfs: delegation: pass",
        "zfs: handler-installation: pass",
        "zfs: root-modes: pass",
        "zfs: handler-configuration: pass",
        "zfs: handler-folders: pass",
        "zfs: zed-wiring: pass",
        "zfs: readiness: pass",
        "    a sweep record",
        "zfs: unresolved-requests: pass",
        "zfs: origin-snapshot-mount: pass",
        "zfs: staging-folder: pass",
        "zfs: staging-bind-propagation: pass",
        "zfs: staging-claims: pass",
        "zfs: clone-state: pass",
        "zfs: registration: pass",
        "zfs: managed-lock: pass",
        "zfs: binding-record: pass",
        "zfs: removal-plan: pass",
        "zfs: clone-snapshots: pass",
        "zfs: clone-origin: pass",
        "zfs: clone-retention: pass",
        "zfs: blocked-removal: pass",
        "zfs: holders: unknown",
        "zfs: clone-state: pass",
        "zfs: registration: pass",
        "zfs: managed-lock: pass",
        "zfs: binding-record: pass",
        "zfs: removal-plan: pass",
        "zfs: clone-snapshots: pass",
        "zfs: clone-origin: pass",
        "zfs: clone-retention: pass",
        "zfs: blocked-removal: pass",
        "zfs: holders: unknown",
        "zfs: clone-state: pass",
        "zfs: registration: pass",
        "zfs: managed-lock: pass",
        "zfs: binding-record: pass",
        "zfs: removal-plan: pass",
        "zfs: clone-snapshots: pass",
        "zfs: clone-origin: pass",
        "zfs: clone-retention: pass",
        "zfs: blocked-removal: pass",
        "zfs: holders: finding: holder",
        "zfs: settling-clones: pass",
        "zfs: cancel-command: pass",
        "zfs: boot-protection: pass",
        "zfs: service-unit: pass",
        "zfs: checkout-record: pass",
        "zfs: backup-coverage: unknown",
        "zfs: sanoid: pass",
        "git monochromatic-git-policy-cli doctor: zfs route: clone records in \"/home\": claims=2, records=3",
        "git monochromatic-git-policy-cli doctor: zfs route: ordinary Git worktree `a` has no clone",
        "git monochromatic-git-policy-cli doctor: zfs route: ordinary Git worktree `b` has no clone",
        "git monochromatic-git-policy-cli doctor: zfs route: registration without a binding established for `c`",
        "git monochromatic-git-policy-cli doctor: zfs route: clone records: unknown: unrecognized entry \"d\"",
    ];
    assert_eq!(named, expected, "{said}");
}

/// What:
///  A recorded folder missing with nothing of it left is counted under its own words,
///  and `--every-line` still prints its line.
/// Why:
///  Such a folder asks nothing of a person,
///  so the short report must keep it off the findings list without hiding it from the long one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(counted).toContain('zfs: slot-identity: folders missing with nothing left: 1');
/// expect(everyLine).toContain('finding: .claude/worktrees/nothing-left');
/// ```
#[test]
fn a_missing_folder_with_nothing_left_is_counted_and_still_printed_for_every_line() {
    let mut facts: MachineRouteFacts = made_up_facts();
    facts.route.slots.push(gone("nothing-left"));
    facts.route.store.slots.push(SlotRecordFacts {
        name: String::from("nothing-left"),
        facts: RecordFacts::Read {
            recorded: String::from("nothing-left"),
        },
    });
    facts
        .needing_nobody
        .records_left
        .nothing_left
        .insert(String::from("nothing-left"));
    let mut counted: Vec<String> = Vec::new();
    let said: String = the_short_route_section(&facts, &mut counted);
    assert!(!said.contains(".claude/worktrees/nothing-left"), "{said}");
    assert!(
        counted.contains(&String::from(
            "zfs: slot-identity: folders missing with nothing left: 1"
        )),
        "{counted:?}"
    );
    let every_line: String = the_route_section(&facts);
    assert!(
        every_line.contains(
            "zfs: slot-identity: finding: .claude/worktrees/nothing-left: The recorded folder is missing, and no clone, no snapshot, no registration and no mount is left"
        ),
        "{every_line}"
    );
}

/// An unknown holders answer is counted only where it is the one every unasked clone gives.
#[test]
fn a_holder_scan_that_was_asked_for_or_failed_twice_is_printed() {
    let mut facts: MachineRouteFacts = made_up_facts();
    let mut asked: CloneFacts = an_unscanned_clone();
    asked.state.readings.intent = IntentFacts::Unmounting {
        nonce: String::from("9f2c41d7b0a34e6c8f5d1a2b3c4d5e6f"),
    };
    let mut twice: CloneFacts = an_unscanned_clone();
    twice.holders.incomplete.push(String::from("another read"));
    for clone in [asked, twice] {
        facts.route.clones = vec![clone];
        let mut counted: Vec<String> = Vec::new();
        let said: String = the_short_route_section(&facts, &mut counted);
        assert!(said.contains("zfs: holders: unknown:"), "{said}");
    }
}
