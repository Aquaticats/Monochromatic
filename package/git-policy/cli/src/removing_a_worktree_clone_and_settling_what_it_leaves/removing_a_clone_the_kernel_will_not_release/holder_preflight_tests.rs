//! Controls for the preflight:
//!  a clean read set leaves a route,
//!  the protected set refuses before anything else,
//!  a blind read refuses,
//!  a locked namespace whose tasks this act may end is routed rather than refused,
//!  the same one whose tasks it may not end refuses before any signal,
//!  a structural refusal names its namespace and reason,
//!  the route falls to way 7 where way 8 does not fit,
//!  the plan carries the holders the endability read proved,
//!  each with the kind it was named by and the start time its record proved,
//!  and the protected set is a refusal for the command's own read and a route for the detached
//!  child's,
//!  except for the halves no force count ends,
//!  which both reads refuse,
//!  while every other refusal stays a refusal in both.

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::a_locked_holders_own_unit::ALockedHoldersUnit;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::RefusalWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_endings::HolderKind;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_preflight::*;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::receiver_closure::{
    MountRow,
    NamespaceTable,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_never_end_set::SparedBy;

/// The dataset the clone's own mount carries.
const DATASET: &str = "tank/one";

/// One mount row with the tags the closure reads.
fn row(
    mount_id: u32,
    parent_id: u32,
    mount_point: &str,
    shared: &[u32],
    master: Option<u32>,
) -> MountRow {
    return MountRow {
        mount_id,
        parent_id,
        mount_point: String::from(mount_point),
        root: String::from("/"),
        filesystem: String::from("ext4"),
        source: String::from("/dev/vda1"),
        shared: shared.to_vec(),
        master,
    };
}

/// The clone's own mount at the slot.
fn the_copy(
    mount_id: u32,
    parent_id: u32,
) -> MountRow {
    return MountRow {
        mount_id,
        parent_id,
        mount_point: String::from("/checkout/one"),
        root: String::from("/"),
        filesystem: String::from("zfs"),
        source: String::from(DATASET),
        shared: Vec::new(),
        master: None,
    };
}

/// What:
///  One holder namespace whose parent shares with a group of its own,
///  which is the shape way 8 fits,
///  with every refusal's own input empty.
/// Why:
///  Each control changes one read and nothing else,
///  so the refusal it shows is the read it changed.
struct Fixture {
    /// The holder namespace's table.
    table: NamespaceTable,
    /// The copy the act is about.
    copy: MountRow,
    /// The namespaces the act handles.
    handled: Vec<String>,
}

impl Fixture {
    /// A clean fixture of one holder namespace.
    fn new() -> Fixture {
        return Fixture {
            table: NamespaceTable {
                namespace: String::from("mnt:u"),
                rows: vec![row(10, 1, "/checkout", &[7], None), the_copy(11, 10)],
                at_the_slot: Some(the_copy(11, 10)),
            },
            copy: the_copy(11, 10),
            handled: vec![String::from("mnt:u")],
        };
    }

    /// The reads a clean fixture answers.
    fn reads(&self) -> PreflightReads<'_> {
        return PreflightReads {
            dataset: DATASET,
            tables: std::slice::from_ref(&self.table),
            acting: "mnt:u",
            copy: &self.copy,
            handled: self.handled.as_slice(),
            protected: None,
            detached: false,
            blind: &[],
            unenterable: &[],
            locked: &[],
            locked_units: &[],
            parents_not_the_checkout: &[],
            structural: &[],
            unendable: &[],
            proved_endable: &[],
            no_destination: &[],
            handle_proved: true,
        };
    }
}

/// A clean read set whose parent shares with its own group and whose handle is recorded takes way 8.
#[test]
fn a_clean_set_takes_way_eight() {
    let fixture: Fixture = Fixture::new();
    let plan: ForcedPlan =
        plan_the_forced_removal(&fixture.reads()).expect("the read set is clean");
    assert_eq!(plan.route, Route::InPlaceByTheHandle);
    assert_eq!(plan.route.word(), "in-place-by-the-handle");
    assert_eq!(plan.receivers.receivers.len(), 1);
}

/// The same set without the handle's proof takes way 7,
/// and way 7's own destination read then decides,
/// scoped to the namespace that takes it.
#[test]
fn no_handle_takes_way_seven_and_its_destination_read_decides() {
    let fixture: Fixture = Fixture::new();
    let mut reads: PreflightReads<'_> = fixture.reads();
    reads.handle_proved = false;
    let plan: ForcedPlan = plan_the_forced_removal(&reads).expect("way 7 fits");
    assert_eq!(plan.route, Route::SlaveMoveAndUnmount);
    let no_destination: [(String, &'static str); 2] = [
        (String::from("mnt:another"), "the parent is read-only"),
        (String::from("mnt:u"), "the parent is read-only"),
    ];
    reads.no_destination = &no_destination;
    let refused: ForcedRefusal =
        plan_the_forced_removal(&reads).expect_err("no destination refuses");
    assert_eq!(refused.word(), RefusalWord::HolderUnendable);
    assert!(matches!(refused, ForcedRefusal::NoDestination { .. }));
}

/// A holder in the protected set refuses with the design's word,
/// and it refuses before a blind read is looked at.
#[test]
fn the_protected_set_refuses_first() {
    let fixture: Fixture = Fixture::new();
    let mut reads: PreflightReads<'_> = fixture.reads();
    let blind: [String; 1] = [String::from("a namespace could not be read")];
    reads.blind = &blind;
    reads.protected = Some((4242, SparedBy::RequesterUnit));
    let refused: ForcedRefusal =
        plan_the_forced_removal(&reads).expect_err("a protected holder refuses");
    assert_eq!(refused.word(), RefusalWord::CallerProtectedHolds);
    assert_eq!(
        refused,
        ForcedRefusal::ProtectedHolds {
            holder: 4242,
            spared_by: SparedBy::RequesterUnit
        }
    );
}

/// What:
///  A holder the first process or a control group above the requester's own unit put in the way is
///  refused by the command's own read and by the detached child's read alike,
///  and the plan names it as nothing the act ends.
/// Why:
///  The detach is the way past the holder that is a task of the requester's own unit and no other state:
///  no force count ends the manager,
///  the first process or anything above the requester's own unit,
///  so a read that handed one of them to the act would end a process this project never ends.
#[test]
fn a_holder_no_count_ends_is_refused_by_the_child_too() {
    for spared_by in [SparedBy::TheFirstProcess, SparedBy::AboveTheRequesterUnit] {
        for detached in [false, true] {
            let fixture: Fixture = Fixture::new();
            let mut reads: PreflightReads<'_> = fixture.reads();
            reads.detached = detached;
            reads.protected = Some((4242, spared_by));
            let refused: ForcedRefusal = plan_the_forced_removal(&reads)
                .expect_err("a holder no force count ends refuses in this read too");
            assert_eq!(
                refused,
                ForcedRefusal::ProtectedHolds {
                    holder: 4242,
                    spared_by
                },
                "the read with detached = {detached} must refuse {spared_by:?}"
            );
            assert_eq!(refused.word(), RefusalWord::CallerProtectedHolds);
        }
    }
}

/// What:
///  A locked holder that is a service unit of this account's own user manager is
///  carried to the structural stage as the unit to stop,
///  and one that is no such unit is routed to the signal stage instead.
/// Why:
///  The owner's answers give the two kinds two endings:
///  the person's own manager stops its unit,
///  and every other locked namespace's tasks are ended because no unmount reaches its copy.
///  The control that would fail if the preflight refused the second kind again is this one:
///  it holds that the plan is made,
///  that it names the namespace whose copy those tasks free,
///  and that it carries the tasks themselves to the signal stage.
#[test]
fn a_locked_holder_of_our_own_unit_is_stopped_and_another_is_routed_to_the_act() {
    let fixture: Fixture = Fixture::new();
    let mut reads: PreflightReads<'_> = fixture.reads();
    let ours: [ALockedHoldersUnit; 1] = [ALockedHoldersUnit {
        namespace: String::from("mnt:u"),
        unit: String::from("watcher.service"),
        cgroup: String::from("/user.slice/user-0.slice/user@0.service/app.slice/watcher.service"),
        task: 4242,
    }];
    reads.locked_units = &ours;
    let plan: ForcedPlan = plan_the_forced_removal(&reads)
        .expect("a locked holder that is this account's own unit is stopped");
    assert_eq!(plan.units_to_stop, ours.to_vec());
    assert!(
        plan.locked_namespaces_the_act_ends.is_empty(),
        "a unit the manager stops is no namespace the act ends tasks in: {:?}",
        plan.locked_namespaces_the_act_ends
    );
    // The same set with a locked namespace that is no such unit is a route, and the tasks of it go to the signal stage.
    let others: [AHolderProvedEndable; 1] = [AHolderProvedEndable {
        kind: HolderKind::OtherAccountTask,
        pid: 4241,
        started: 90_001,
    }];
    let tasks: [AHolderProvedEndable; 2] = [
        AHolderProvedEndable {
            kind: HolderKind::LockedHolder,
            pid: 4243,
            started: 90_003,
        },
        AHolderProvedEndable {
            kind: HolderKind::LockedHolder,
            pid: 4244,
            started: 90_004,
        },
    ];
    let not_ours: [ALockedNamespaceTheActEnds; 1] = [ALockedNamespaceTheActEnds {
        namespace: String::from("mnt:other"),
        holder: String::from("a sandbox of its own"),
        tasks: tasks.to_vec(),
    }];
    reads.locked = &not_ours;
    reads.proved_endable = &others;
    let routed: ForcedPlan = plan_the_forced_removal(&reads)
        .expect("a locked holder that is no such unit is a route and not a refusal");
    assert_eq!(
        routed.locked_namespaces_the_act_ends,
        vec![String::from("mnt:other")],
        "the plan names the namespace whose copy the tasks free"
    );
    assert_eq!(
        routed.holders_the_act_ends,
        vec![others[0], tasks[0], tasks[1]],
        "the tasks the read proved and the locked namespace's own travel to the signal stage in one list"
    );
    assert_eq!(
        routed.route,
        Route::InPlaceByTheHandle,
        "the route is the mounts' answer and not the locked read's"
    );
}

/// A blind read refuses as `holder-blind`,
/// and a scan that could not read a namespace is one of those reads.
#[test]
fn a_blind_read_refuses() {
    let fixture: Fixture = Fixture::new();
    let mut reads: PreflightReads<'_> = fixture.reads();
    let blind: [String; 1] = [String::from(
        "a namespace with no live thread may hold the clone",
    )];
    reads.blind = &blind;
    let refused: ForcedRefusal = plan_the_forced_removal(&reads).expect_err("a blind read refuses");
    assert_eq!(refused.word(), RefusalWord::HolderBlind);
    let ForcedRefusal::Blind {
        reads: named,
    } = refused
    else {
        panic!("the refusal names the reads");
    };
    assert_eq!(named.len(), 1);
    assert!(named[0].contains("no live thread"), "{named:?}");
}

/// What:
///  A locked namespace whose tasks the endability read proved none of refuses with its own word before any signal,
///  and the report names the holder and the namespace.
/// Why:
///  No unmount reaches a copy the kernel locked,
///  so a namespace holding a task this act may not end has no way out,
///  and a plan for it would be a plan for an unmount the kernel refuses.
///  The control that would fail if the preflight routed this state is this one:
///  the read set carries the namespace and names no task of it.
#[test]
fn a_locked_holder_refuses_before_any_signal() {
    let fixture: Fixture = Fixture::new();
    let mut reads: PreflightReads<'_> = fixture.reads();
    let locked: [ALockedNamespaceTheActEnds; 1] = [ALockedNamespaceTheActEnds {
        namespace: String::from("mnt:u"),
        holder: String::from("task 4244 is in state `D`, which this act does not end"),
        tasks: Vec::new(),
    }];
    reads.locked = &locked;
    let refused: ForcedRefusal =
        plan_the_forced_removal(&reads).expect_err("a locked holder refuses");
    assert_eq!(refused.word(), RefusalWord::HolderLocked);
    assert_eq!(
        refused,
        ForcedRefusal::Locked {
            namespace: String::from("mnt:u"),
            holder: String::from("task 4244 is in state `D`, which this act does not end")
        }
    );
}

/// A structural refusal names its namespace and the design's own reason,
/// and a copy whose parent is not the checkout's refuses as its own cause.
#[test]
fn a_structural_refusal_names_its_namespace_and_reason() {
    let fixture: Fixture = Fixture::new();
    let mut reads: PreflightReads<'_> = fixture.reads();
    let structural: [(String, &'static str); 1] =
        [(String::from("mnt:u"), "a mount under the copy")];
    reads.structural = &structural;
    let refused: ForcedRefusal =
        plan_the_forced_removal(&reads).expect_err("a mount under the copy refuses");
    assert_eq!(
        refused,
        ForcedRefusal::Structure {
            namespace: String::from("mnt:u"),
            because: "a mount under the copy"
        }
    );
    let elsewhere: [String; 1] = [String::from("mnt:u")];
    reads.structural = &[];
    reads.parents_not_the_checkout = &elsewhere;
    let refused_2: ForcedRefusal = plan_the_forced_removal(&reads).expect_err("the parent refuses");
    assert!(matches!(
        refused_2,
        ForcedRefusal::ParentIsNotTheCheckout { .. }
    ));
    assert_eq!(refused_2.word(), RefusalWord::HolderUnendable);
}

/// A holder the endability read proved cannot be ended refuses as `holder-unendable`,
/// and a namespace the act cannot enter answers the same word.
#[test]
fn an_unendable_holder_or_unenterable_namespace_refuses() {
    let fixture: Fixture = Fixture::new();
    let mut reads: PreflightReads<'_> = fixture.reads();
    let unendable: [(i32, String); 1] = [(4242, String::from("a kernel thread"))];
    reads.unendable = &unendable;
    let refused: ForcedRefusal =
        plan_the_forced_removal(&reads).expect_err("an unendable holder refuses");
    assert_eq!(refused.word(), RefusalWord::HolderUnendable);
    let unenterable: [String; 1] = [String::from("mnt:gone")];
    reads.unendable = &[];
    reads.unenterable = &unenterable;
    let refused_2: ForcedRefusal =
        plan_the_forced_removal(&reads).expect_err("an unenterable namespace refuses");
    assert_eq!(refused_2.word(), RefusalWord::HolderUnendable);
    assert_eq!(
        refused_2,
        ForcedRefusal::Unenterable {
            namespace: String::from("mnt:gone")
        }
    );
}

/// What:
///  The plan carries the holders the endability read proved endable,
///  each with the kind it was named by and the start time the record proved,
///  and it carries none of a holder that read refused.
/// Why:
///  The act's request names a task by its number and its start time,
///  and a signal by number after a proof is a signal to a number,
///  so the pair this read proved is what travels to the signal
///  (`blocker_end.rs`,
///  `end_the_holders_the_request_names`).
///  A holder the read refused refuses the removal before any plan is made,
///  which is what keeps a number no record proved out of the request.
#[test]
fn the_plan_carries_the_holders_the_endability_read_proved() {
    let fixture: Fixture = Fixture::new();
    let mut reads: PreflightReads<'_> = fixture.reads();
    let proved: [AHolderProvedEndable; 2] = [
        AHolderProvedEndable {
            kind: HolderKind::OtherAccountTask,
            pid: 4242,
            started: 90_001,
        },
        AHolderProvedEndable {
            kind: HolderKind::UnitTask,
            pid: 4243,
            started: 90_002,
        },
    ];
    reads.proved_endable = &proved;
    let plan: ForcedPlan = plan_the_forced_removal(&reads).expect("the read set is clean");
    assert_eq!(plan.holders_the_act_ends, proved.to_vec());
    // The same set with a holder the read refused makes no plan, and the refusal names the task and the read's reason.
    let unendable: [(i32, String); 1] = [(
        4242,
        String::from("task 4242 is in state `D`, which this act does not end"),
    )];
    reads.unendable = &unendable;
    let refused: ForcedRefusal =
        plan_the_forced_removal(&reads).expect_err("a holder that cannot be ended refuses");
    assert_eq!(
        refused,
        ForcedRefusal::Unendable {
            holder: 4242,
            because: String::from("task 4242 is in state `D`, which this act does not end"),
        }
    );
    assert_eq!(refused.word(), RefusalWord::HolderUnendable);
}

/// What:
///  The detached child's own read hands the holder that is a task of the requester's own unit to the act,
///  and the route and every other read are what they were.
/// Why:
///  The fifth answer of 2026-11-28 gives this one state to the detach and no other,
///  so the child must be handed the holder it is there to end and must not take anything else with it.
#[test]
fn the_detached_child_hands_the_protected_holder_to_the_act() {
    let fixture: Fixture = Fixture::new();
    let mut reads: PreflightReads<'_> = fixture.reads();
    reads.detached = true;
    reads.protected = Some((4242, SparedBy::RequesterUnit));
    let plan: ForcedPlan = plan_the_forced_removal(&reads)
        .expect("the child's own read hands the protected holder to the act");
    assert_eq!(
        plan.protected_holder,
        Some((4242, SparedBy::RequesterUnit)),
        "the act is told which holder and which half of the set put it in the way"
    );
    assert_eq!(
        plan.route,
        Route::InPlaceByTheHandle,
        "the route the act takes is decided by the mounts and not by the protected set"
    );
    let mut clean: PreflightReads<'_> = fixture.reads();
    clean.detached = true;
    assert_eq!(
        plan_the_forced_removal(&clean)
            .expect("a clean read the child makes")
            .protected_holder,
        None,
        "a read that found no protected holder hands the act none"
    );
}

/// What:
///  Every other refusal of the preflight still refuses when the read is the detached child's own.
/// Why:
///  Detaching passes the protected set and nothing else,
///  so a read the act cannot make,
///  a locked namespace whose tasks it may not end,
///  a namespace it cannot enter,
///  a parent that is not the checkout's,
///  a structure it refuses and a holder it cannot end are all
///  still refusals,
///  and a change that let any of them through would be a state the answer never gave away.
#[test]
fn detaching_passes_no_other_refusal() {
    let blind: [String; 1] = [String::from("a namespace could not be read")];
    let unenterable: [String; 1] = [String::from("mnt:gone")];
    let locked: [ALockedNamespaceTheActEnds; 1] = [ALockedNamespaceTheActEnds {
        namespace: String::from("mnt:u"),
        holder: String::from("a sandbox of its own"),
        tasks: Vec::new(),
    }];
    let elsewhere: [String; 1] = [String::from("mnt:u")];
    let structural: [(String, &'static str); 1] =
        [(String::from("mnt:u"), "a mount under the copy")];
    let unendable: [(i32, String); 1] = [(4242, String::from("a kernel thread"))];
    let cases: [(
        &str,
        &[String],
        &[ALockedNamespaceTheActEnds],
        &[String],
        &[(String, &'static str)],
        &[(i32, String)],
        RefusalWord,
    ); 6] = [
        (
            "a blind read",
            &blind,
            &[],
            &[],
            &[],
            &[],
            RefusalWord::HolderBlind,
        ),
        (
            "a namespace the act cannot enter",
            &[],
            &[],
            &unenterable,
            &[],
            &[],
            RefusalWord::HolderUnendable,
        ),
        (
            "a locked namespace whose tasks the act may not end",
            &[],
            &locked,
            &[],
            &[],
            &[],
            RefusalWord::HolderLocked,
        ),
        (
            "a parent that is not the checkout's",
            &[],
            &[],
            &[],
            &[],
            &[],
            RefusalWord::HolderUnendable,
        ),
        (
            "a structure the design refuses",
            &[],
            &[],
            &[],
            &structural,
            &[],
            RefusalWord::HolderUnendable,
        ),
        (
            "a holder the endability read proved cannot be ended",
            &[],
            &[],
            &[],
            &[],
            &unendable,
            RefusalWord::HolderUnendable,
        ),
    ];
    for (what, a_blind_read, a_locked_holder, not_enterable, a_structure, unendable_here, word) in
        cases
    {
        let fixture: Fixture = Fixture::new();
        let mut reads: PreflightReads<'_> = fixture.reads();
        reads.detached = true;
        reads.blind = a_blind_read;
        reads.locked = a_locked_holder;
        reads.unenterable = not_enterable;
        reads.parents_not_the_checkout = if what == "a parent that is not the checkout's" {
            &elsewhere
        } else {
            &[]
        };
        reads.structural = a_structure;
        reads.unendable = unendable_here;
        let refused: ForcedRefusal = plan_the_forced_removal(&reads)
            .expect_err("the detached child's read refuses this state too");
        assert_eq!(
            refused.word(),
            word,
            "detaching must not pass {what}: {refused:?}"
        );
    }
}
