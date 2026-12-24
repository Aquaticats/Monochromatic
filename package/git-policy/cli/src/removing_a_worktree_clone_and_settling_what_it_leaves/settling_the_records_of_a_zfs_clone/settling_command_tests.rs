//! Controls for the whole command:
//!  a proved absence removes every record and the registration,
//!  an unprovable absence does the same with its refusal printed,
//!  a clone that stands and a plan whose head is gone refuse and change nothing,
//!  a checkout leaves the registration and the slot,
//!  a plan's lost names are printed before it goes,
//!  a live claim refuses naming its process,
//!  and a missing clone GUID names the add again.

use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_table::ScriptedMountTable;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_command::{
    SettlingDone,
    SettlingReads,
    settle_the_records_of_a_slot,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_fixtures::{
    CLONE_GUID,
    ScriptedOrigin,
    ScriptedProbe,
    TheFixture,
    a_guid,
    an_identity,
    binding_path,
    publish_the_record,
    the_fixture,
    write_the_pointer,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_refusal::SettlingStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_request::SettlingRequest;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_steps::SettlingStep;
use monochromatic_zfs_request_to_openzfs_kernel_device::NvList;
use std::path::PathBuf;

/// The clone's dataset name the fixture record carries.
const CLONE: &str = "tank/monochromatic-git-worktree-clone-datasets/topic";

/// The design's own line,
/// as the person types it.
fn ask() -> SettlingRequest {
    return SettlingRequest {
        slot: String::from("topic"),
        confirmed_slot: String::from("topic"),
        digits: String::from("3102"),
    };
}

/// The two live reads one run takes.
struct TheReads {
    /// The scripted pool.
    probe: ScriptedProbe,
    /// The scripted mount table.
    table: ScriptedMountTable,
    /// The scripted snapshot destroy.
    origin: ScriptedOrigin,
}

impl TheReads {
    /// The two sources one run is handed.
    fn borrowed(&self) -> SettlingReads<'_> {
        return SettlingReads {
            probe: &self.probe,
            mounts: &self.table,
            origin: &self.origin,
        };
    }
}

/// A record published with this add's pointer,
/// and the two reads a control scripts.
fn ready(name: &str) -> (TheFixture, TheReads) {
    let made: TheFixture = the_fixture(name);
    publish_the_record(&made, Phase::Filled);
    write_the_pointer(&made);
    let reads: TheReads = TheReads {
        probe: ScriptedProbe::empty(),
        table: ScriptedMountTable::holding(&[]),
        origin: ScriptedOrigin::default(),
    };
    return (made, reads);
}

/// The plan's own facts for one fixture's record,
/// with one snapshot recorded as destroyed.
fn publish_the_plan(
    made: &TheFixture,
    head: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord,
) -> String {
    use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_record::read_the_record;
    use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fixtures::{
        guid,
        nonce,
    };
    use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_publication::PlanFolder;
    use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::{
        DestructionPlan,
        PlanFacts,
        PlanSnapshot,
    };
    use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::SnapshotOutcome;
    let record = read_the_record(made.common.as_path(), "topic").expect("the record reads");
    let facts: PlanFacts = PlanFacts {
        run: nonce("00112233445566778899aabbccddeeff"),
        owner: String::from("48213:linux:9481733"),
        started: String::from("2026-11-25T09:12:44-05:00"),
        clone_dataset: record.recorded.clone_dataset.clone(),
        clone_guid: record.recorded.clone_guid,
        clone_createtxg: record.recorded.clone_createtxg,
        origin_dataset: record.recorded.origin_dataset.clone(),
        origin_dataset_guid: record.recorded.origin_dataset_guid,
        origin_snapshot: record.recorded.origin_snapshot.clone(),
        origin_snapshot_guid: record.recorded.origin_snapshot_guid,
        origin_snapshot_createtxg: record.recorded.origin_snapshot_createtxg,
        registration_id: record.recorded.registration_id.clone(),
        admin: String::from("2049:131081:1763750412:987654321"),
        target: record.recorded.slot_path.clone(),
        unmount_nonce: nonce("0a1b2c3d4e5f60718293a4b5c6d7e8f9"),
        unmount_mount_id: None,
    };
    let lost: &str = "tank/monochromatic-git-worktree-clone-datasets/topic@worktree-own";
    let mut plan: DestructionPlan = DestructionPlan::first_write(
        facts,
        &[PlanSnapshot {
            name: String::from(lost),
            guid: guid(17_157_080_670_377_245_572),
            createtxg: 18,
        }],
    );
    plan.attempts[0].outcome = SnapshotOutcome::Destroyed;
    plan.head = head;
    let folder: PlanFolder =
        PlanFolder::open_or_create(made.common.as_path()).expect("the plan folder");
    folder.publish(&plan).expect("the plan writes");
    return String::from(lost);
}

/// A proved absence removes the registration,
/// its lock and the three records,
/// and the claim is released.
#[test]
fn a_proved_absence_settles_the_slot() {
    let (made, reads) = ready("settling-command-proved");
    let done: SettlingDone =
        settle_the_records_of_a_slot(made.common.as_path(), &ask(), &reads.borrowed())
            .expect("the slot settles");
    assert_eq!(
        done.steps,
        vec![
            SettlingStep::TheLostLock,
            SettlingStep::TheRegistrationRecipe,
            SettlingStep::TheOriginInventory,
            SettlingStep::TheCloneInventory,
            SettlingStep::TheBinding,
            SettlingStep::TheClaim
        ]
    );
    assert!(
        done.lock_written,
        "the fixture registration had no lock, so the sentence was written again"
    );
    assert!(!done.checkout_begun);
    assert!(!binding_path(&made).exists(), "the binding went last");
    assert!(!made.registration.exists(), "the registration went");
    assert!(!made.slot_path.join(".git").exists(), "the pointer went");
    let last: &String = done.lines.last().expect("a last line");
    assert!(last.contains("can no longer prove which clone"), "{last}");
    assert!(
        done.lines
            .iter()
            .any(|line| return line.contains("the clone's absence is proved")),
        "{:?}",
        done.lines
    );
    let claims: Vec<String> = std::fs::read_dir(
        made.common
            .join("monochromatic-git-policy-cli")
            .join("worktree-clones")
            .join("v1"),
    )
    .expect("the home lists")
    .map(|entry| {
        return entry
            .expect("an entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
    })
    .collect();
    assert!(
        claims
            .iter()
            .any(|name| return name.starts_with("topic.claim.")),
        "the released claim stands: {claims:?}"
    );
}

/// A refused listing is the state the command exists for:
/// the records go and the refusal is printed as evidence.
#[test]
fn an_unprovable_absence_settles_and_prints_the_refusal() {
    let (made, _unused) = ready("settling-command-unprovable");
    let reads: TheReads = TheReads {
        probe: ScriptedProbe::empty().refusing_the_listing("the pool answered EIO"),
        table: ScriptedMountTable::holding(&[]),
        origin: ScriptedOrigin::default(),
    };
    let done: SettlingDone =
        settle_the_records_of_a_slot(made.common.as_path(), &ask(), &reads.borrowed())
            .expect("the slot settles");
    assert!(!binding_path(&made).exists());
    assert!(
        done.lines.iter().any(|line| return line
            .contains("could not prove the recorded clone's absence")
            && line.contains("the pool answered EIO")),
        "{:?}",
        done.lines
    );
}

/// A clone that stands refuses,
/// and every record and the registration stay.
#[test]
fn a_clone_that_stands_changes_nothing() {
    let (made, _unused) = ready("settling-command-stands");
    let probe: ScriptedProbe =
        ScriptedProbe::answering(vec![(CLONE, an_identity(CLONE_GUID, 121_294))]);
    let reads: TheReads = TheReads {
        probe,
        table: ScriptedMountTable::holding(&[]),
        origin: ScriptedOrigin::default(),
    };
    let refused = settle_the_records_of_a_slot(made.common.as_path(), &ask(), &reads.borrowed())
        .expect_err("a standing clone refuses");
    assert!(
        matches!(refused, SettlingStop::TheCloneStillStands { .. }),
        "{refused:?}"
    );
    assert!(binding_path(&made).exists(), "the binding stays");
    assert!(made.registration.exists(), "the registration stays");
    assert!(made.slot_path.join(".git").exists(), "the pointer stays");
}

/// A checkout begun leaves the registration and the pointer,
/// and removes only the records.
#[test]
fn a_checkout_leaves_the_registration_and_the_slot() {
    let (made, reads) = ready("settling-command-checkout");
    std::fs::write(made.slot_path.join("README.md"), b"# the person's file\n")
        .expect("the file writes");
    let done: SettlingDone =
        settle_the_records_of_a_slot(made.common.as_path(), &ask(), &reads.borrowed())
            .expect("the slot settles");
    assert!(done.checkout_begun);
    assert_eq!(
        done.steps,
        vec![
            SettlingStep::TheOriginInventory,
            SettlingStep::TheCloneInventory,
            SettlingStep::TheBinding,
            SettlingStep::TheClaim
        ]
    );
    assert!(!binding_path(&made).exists(), "the records go");
    assert!(made.registration.exists(), "the registration stays");
    assert!(made.slot_path.join(".git").exists(), "the pointer stays");
    assert!(
        done.lines
            .iter()
            .any(|line| return line.contains("git worktree remove topic")),
        "{:?}",
        done.lines
    );
}

/// A standing plan's lost names are printed and the plan goes with the records.
#[test]
fn a_standing_plans_lost_names_are_printed_before_it_goes() {
    use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
    let (made, reads) = ready("settling-command-plan");
    let lost: String = publish_the_plan(&made, HeadWord::Present);
    let done: SettlingDone =
        settle_the_records_of_a_slot(made.common.as_path(), &ask(), &reads.borrowed())
            .expect("the slot settles");
    assert_eq!(
        done.files.first().map(String::as_str),
        Some(a_guid(CLONE_GUID).file_name().as_str()),
        "the plan goes first: {:?}",
        done.files
    );
    assert!(
        done.lines
            .iter()
            .any(|line| return line.contains(lost.as_str())),
        "{:?}",
        done.lines
    );
    assert!(
        !crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder(
            made.common.as_path()
        )
        .exists(),
        "the plan folder goes with its last plan"
    );
}

/// A plan whose head is gone refuses,
/// and nothing of the slot is changed.
#[test]
fn a_plan_whose_head_is_gone_changes_nothing() {
    use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
    let (made, reads) = ready("settling-command-plan-gone");
    publish_the_plan(&made, HeadWord::Gone);
    let refused = settle_the_records_of_a_slot(made.common.as_path(), &ask(), &reads.borrowed())
        .expect_err("a gone head refuses");
    assert!(
        matches!(refused, SettlingStop::ThePlanIsTheFinishPasss { .. }),
        "{refused:?}"
    );
    assert!(binding_path(&made).exists());
    assert!(made.registration.exists());
}

/// A claim another live command holds refuses,
/// naming its process.
#[test]
fn a_live_claim_refuses_naming_its_process() {
    let (made, reads) = ready("settling-command-claim");
    let home: std::path::PathBuf =
        crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder(made.common.as_path());
    let _held = crate::converting_the_main_checkout::single_owner_claim::take_claim(
        home.as_path(),
        crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::claim_prefix("topic").as_os_str(),
    )
    .expect("the claim is taken");
    let refused = settle_the_records_of_a_slot(made.common.as_path(), &ask(), &reads.borrowed())
        .expect_err("a live claim refuses");
    let SettlingStop::TheClaimIsHeld {
        slot,
        pid,
    } = &refused
    else {
        panic!("the live claim is its own arm, and this answered {refused:?}")
    };
    assert_eq!(slot, "topic");
    assert_eq!(
        *pid,
        i64::from(std::process::id()),
        "the claim names this process"
    );
    assert!(binding_path(&made).exists(), "nothing was removed");
}

/// A pointer naming another registration refuses,
/// and every record stays.
#[test]
fn a_pointer_naming_another_registration_changes_nothing() {
    let (made, reads) = ready("settling-command-foreign-pointer");
    std::fs::write(
        made.slot_path.join(".git"),
        b"gitdir: /elsewhere/.git/worktrees/other\n",
    )
    .expect("the pointer writes");
    let refused = settle_the_records_of_a_slot(made.common.as_path(), &ask(), &reads.borrowed())
        .expect_err("a foreign pointer refuses");
    assert!(
        matches!(refused, SettlingStop::ThePointerNamesAnother { .. }),
        "{refused:?}"
    );
    assert!(binding_path(&made).exists(), "nothing was removed");
    assert!(made.registration.exists(), "the registration stands");
}

/// A registration of another identity refuses,
/// and every record stays.
#[test]
fn a_registration_of_another_identity_changes_nothing() {
    let made: TheFixture = the_fixture("settling-command-foreign-registration");
    let mut record =
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_fixtures::the_record(&made, Phase::Filled);
    record.registration_identity = Some(
        crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::FolderIdentity::decode(
            "131074:1763750400:123456789",
        )
        .expect("a decodable identity"),
    );
    let home: std::fs::File =
        crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::open_or_create_home(
            made.common.as_path(),
        )
        .expect("the home opens");
    crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::write_binding(
        &home, "topic", &record,
    )
    .expect("the record writes");
    write_the_pointer(&made);
    let reads: TheReads = TheReads {
        probe: ScriptedProbe::empty(),
        table: ScriptedMountTable::holding(&[]),
        origin: ScriptedOrigin::default(),
    };
    let refused = settle_the_records_of_a_slot(made.common.as_path(), &ask(), &reads.borrowed())
        .expect_err("another identity refuses");
    assert!(
        matches!(refused, SettlingStop::TheRegistrationIsAnother { .. }),
        "{refused:?}"
    );
    assert!(binding_path(&made).exists(), "nothing was removed");
    assert!(made.registration.exists(), "the registration stands");
}

/// A record that holds no clone GUID names the add again and removes nothing.
#[test]
fn a_record_without_a_clone_names_the_add_again() {
    let made: TheFixture = the_fixture("settling-command-no-clone");
    let mut record = crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_fixtures::the_record(
        &made,
        Phase::Snapshotted,
    );
    record.clone_guid = None;
    record.clone_createtxg = None;
    let home: std::fs::File =
        crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::open_or_create_home(
            made.common.as_path(),
        )
        .expect("the home opens");
    crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::write_binding(
        &home, "topic", &record,
    )
    .expect("the record writes");
    let reads: TheReads = TheReads {
        probe: ScriptedProbe::empty(),
        table: ScriptedMountTable::holding(&[]),
        origin: ScriptedOrigin::default(),
    };
    let refused = settle_the_records_of_a_slot(made.common.as_path(), &ask(), &reads.borrowed())
        .expect_err("no clone refuses");
    assert!(
        matches!(refused, SettlingStop::NoCloneRecorded { .. }),
        "{refused:?}"
    );
    assert!(binding_path(&made).exists());
}

/// The pool is asked about the clone and the parent only through the scripted probe,
/// so no control opens this machine's device.
#[test]
fn the_pool_is_asked_about_the_clone_and_the_parent() {
    let (made, _unused) = ready("settling-command-pool-reads");
    let probe: ScriptedProbe = ScriptedProbe::empty().listing_children(&[]);
    let reads: TheReads = TheReads {
        probe,
        table: ScriptedMountTable::holding(&[]),
        origin: ScriptedOrigin::default(),
    };
    settle_the_records_of_a_slot(made.common.as_path(), &ask(), &reads.borrowed())
        .expect("the slot settles");
    let asked: Vec<String> = reads.probe.reads.borrow().clone();
    assert_eq!(asked.first().map(String::as_str), Some(CLONE));
    let _ = NvList::new();
}

/// What:
///  The plan a control plants through the removal's own writer
///  and then makes unreadable,
///  by taking out the one header line its reader needs.
/// Why:
///  A control whose subject is a plan nobody can read must plant a plan somebody could,
///  or it would test the reader's first line rather than the state
///  (`doc/how-to-write-this-packages-code-and-tests.md`,
///  "A plan a control plants comes from the removal's writer").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = publishAPlanNobodyCanRead(fixture);
/// ```
fn publish_a_plan_nobody_can_read(made: &TheFixture) -> PathBuf {
    use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder;
    use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
    // The destruction plan a removal's first write leaves, published by the writer that reads it back.
    let _lost: String = publish_the_plan(made, HeadWord::Present);
    // The file the writer filed it under, which is its clone's GUID.
    let path: PathBuf = plans_folder(made.common.as_path()).join(a_guid(CLONE_GUID).file_name());
    // The plan's own bytes, as the writer left them.
    let whole: String = std::fs::read_to_string(path.as_path()).expect("the plan's bytes read");
    // The same bytes without the header line that records the head destroy's state.
    let kept: String = whole
        .lines()
        .filter(|line| return !line.starts_with("head="))
        .map(|line| return format!("{line}\n"))
        .collect();
    std::fs::write(path.as_path(), kept.as_bytes()).expect("the plan writes without its head word");
    return path;
}

/// What:
///  The state a refusal about a destruction plan sends a person into:
///  the clone answers the pool and the plan cannot be read.
/// Why:
///  That refusal names this command as the way on,
///  so this command's answer must name the plan's file and the one command
///  that goes past it,
///  beside what it says of the clone
///  (issue 6675,
///  arm `4a` of the forced removal's guest arms).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(refused.sentence()).toContain(planPath);
/// expect(refused.sentence()).toContain('git worktree remove --force topic');
/// ```
#[test]
fn a_clone_that_stands_beside_a_plan_nobody_can_read_names_the_plan() {
    let (made, _unused) = ready("settling-command-stands-beside-a-plan");
    // The plan whose file cannot be read and standing beside the clone.
    let plan: PathBuf = publish_a_plan_nobody_can_read(&made);
    let reads: TheReads = TheReads {
        probe: ScriptedProbe::answering(vec![(CLONE, an_identity(CLONE_GUID, 121_294))]),
        table: ScriptedMountTable::holding(&[]),
        origin: ScriptedOrigin::default(),
    };
    // The stop a standing clone is.
    let refused = settle_the_records_of_a_slot(made.common.as_path(), &ask(), &reads.borrowed())
        .expect_err("a standing clone refuses");
    assert!(
        matches!(refused, SettlingStop::TheCloneStillStands { .. }),
        "{refused:?}"
    );
    // The sentence a person reads, which is the whole answer.
    let sentence: String = refused.sentence();
    assert!(
        sentence.contains(&format!("the destruction plan at {}", plan.display())),
        "the answer names the plan's file: {sentence}"
    );
    assert!(
        sentence.contains("cannot be read"),
        "the answer says the plan cannot be read: {sentence}"
    );
    assert!(
        sentence.contains("nothing was settled"),
        "the answer says nothing was settled: {sentence}"
    );
    assert!(
        sentence.contains("`git worktree remove --force topic`"),
        "the answer names the one command that goes past the plan: {sentence}"
    );
    assert!(
        sentence.contains("so its absence is not proved and nothing was settled"),
        "the answer still says what it read of the clone: {sentence}"
    );
    assert!(binding_path(&made).exists(), "nothing was removed");
    assert!(made.slot_path.join(".git").exists(), "the pointer stands");
}

/// What:
///  The state arm `4d` holds:
///  the plan cannot be read and the clone the record names is gone.
/// Why:
///  One force and two forces refuse that plan as well,
///  so the sentence must say plainly that this release has no route through the state and what a person does then,
///  instead of sending them to a command that refuses
///  (issue 6675,
///  arm `4d` of the forced removal's guest arms).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(refused.sentence()).toContain('no route through this state');
/// ```
#[test]
fn a_plan_nobody_can_read_with_the_clone_gone_says_the_release_has_no_route() {
    let (made, reads) = ready("settling-command-plan-nobody-can-read");
    // The plan whose file cannot be read, with the pool answering for no clone.
    let plan: PathBuf = publish_a_plan_nobody_can_read(&made);
    // The stop this command prints at its sixth read.
    let refused = settle_the_records_of_a_slot(made.common.as_path(), &ask(), &reads.borrowed())
        .expect_err("a plan nobody can read refuses");
    assert!(
        matches!(refused, SettlingStop::ThePlanCouldNotBeRead { .. }),
        "{refused:?}"
    );
    // The sentence a person reads, which is the whole answer.
    let sentence: String = refused.sentence();
    assert!(
        sentence.contains(&format!("the destruction plan at {}", plan.display())),
        "the answer names the plan's file: {sentence}"
    );
    assert!(
        sentence.contains("cannot be read"),
        "the answer says why it read no plan: {sentence}"
    );
    assert!(
        sentence.contains("nothing was settled"),
        "the answer says nothing was settled: {sentence}"
    );
    assert!(
        sentence.contains("no route through this state"),
        "the answer says plainly that this release has no route: {sentence}"
    );
    assert!(
        sentence.contains("keep the plan's file"),
        "the answer says what a person does then: {sentence}"
    );
    assert!(plan.exists(), "nothing removed a plan it cannot read");
    assert!(binding_path(&made).exists(), "the binding stands");
}

/// The state the guest run of 2026-12-24 found:
/// the slot's folder,
/// the registration and Git's whole `worktrees` folder are gone,
/// and so is the clone.
fn a_gone_worktree(name: &str) -> (TheFixture, TheReads) {
    let (made, reads) = ready(name);
    std::fs::remove_dir_all(made.slot_path.as_path()).expect("the slot goes");
    std::fs::remove_dir_all(made.common.join("worktrees")).expect("the registrations go");
    return (made, reads);
}

fn settled(
    made: &TheFixture,
    reads: &TheReads,
) -> SettlingDone {
    return settle_the_records_of_a_slot(made.common.as_path(), &ask(), &reads.borrowed())
        .expect("the slot settles");
}

#[test]
fn a_gone_worktree_of_a_gone_clone_is_settled_and_its_origin_snapshot_goes() {
    let (made, reads) = a_gone_worktree("settling-command-gone-worktree");
    let done: SettlingDone = settled(&made, &reads);
    assert_eq!(
        done.steps,
        vec![
            SettlingStep::TheOriginSnapshot,
            SettlingStep::TheOriginInventory,
            SettlingStep::TheCloneInventory,
            SettlingStep::TheBinding,
            SettlingStep::TheClaim
        ]
    );
    assert_eq!(reads.origin.asked.borrow().len(), 1);
    assert!(!binding_path(&made).exists(), "the binding went");
}

/// A kill after the recipe removed the registration leaves the empty folder and the records.
#[test]
fn a_registration_already_gone_beside_an_empty_folder_is_settled_and_the_snapshot_is_named() {
    let (made, reads) = ready("settling-command-registration-gone");
    std::fs::remove_file(made.slot_path.join(".git")).expect("the pointer goes");
    std::fs::remove_dir_all(made.common.join("worktrees")).expect("the registrations go");
    let done: SettlingDone = settled(&made, &reads);
    assert!(!binding_path(&made).exists(), "the binding went");
    assert!(made.slot_path.exists(), "the folder stays for a person");
    assert!(
        reads.origin.asked.borrow().is_empty(),
        "a folder still stands, so the worktree is not gone"
    );
    assert!(
        done.lines
            .iter()
            .any(|line| return line.contains("zfs destroy -- ")),
        "{:?}",
        done.lines
    );
}

#[test]
fn a_pointer_left_to_a_gone_registration_goes() {
    let (made, reads) = ready("settling-command-pointer-left");
    std::fs::remove_dir_all(made.common.join("worktrees")).expect("the registrations go");
    let done: SettlingDone = settled(&made, &reads);
    assert_eq!(done.steps.first(), Some(&SettlingStep::TheSlotPointer));
    assert!(!made.slot_path.join(".git").exists(), "the pointer went");
    assert!(!binding_path(&made).exists(), "the binding went");
}

/// A refused destroy keeps every record,
/// so the next run finishes from where this one stopped.
#[test]
fn a_refused_origin_snapshot_keeps_the_records_and_the_next_run_finishes() {
    let (made, reads) = a_gone_worktree("settling-command-origin-refused");
    reads
        .origin
        .refusing
        .replace(Some(String::from("it holds a tag")));
    let stop: SettlingStop =
        settle_the_records_of_a_slot(made.common.as_path(), &ask(), &reads.borrowed())
            .expect_err("a refused destroy stops");
    assert!(
        matches!(stop, SettlingStop::TheOriginSnapshotStays { .. }),
        "{stop:?}"
    );
    assert!(stop.sentence().contains("zfs holds"), "{}", stop.sentence());
    assert!(binding_path(&made).exists(), "the binding stays");
    reads.origin.refusing.replace(None);
    let _done: SettlingDone = settled(&made, &reads);
    assert!(!binding_path(&made).exists(), "the binding went");
}

#[test]
fn an_unproved_absence_keeps_the_origin_snapshot_and_names_it() {
    let (made, _unused) = a_gone_worktree("settling-command-gone-unproved");
    let reads: TheReads = TheReads {
        probe: ScriptedProbe::empty().refusing_the_listing("the pool answered EIO"),
        table: ScriptedMountTable::holding(&[]),
        origin: ScriptedOrigin::default(),
    };
    let done: SettlingDone = settled(&made, &reads);
    assert!(reads.origin.asked.borrow().is_empty());
    assert!(
        done.lines
            .iter()
            .any(|line| return line.contains("zfs destroy -- ")),
        "{:?}",
        done.lines
    );
}

#[test]
fn a_standing_clone_of_a_gone_worktree_names_what_stands_and_the_first_step() {
    let (made, _unused) = a_gone_worktree("settling-command-gone-stands");
    let reads: TheReads = TheReads {
        probe: ScriptedProbe::answering(vec![(CLONE, an_identity(CLONE_GUID, 17))]),
        table: ScriptedMountTable::holding(&[]),
        origin: ScriptedOrigin::default(),
    };
    let stop: SettlingStop =
        settle_the_records_of_a_slot(made.common.as_path(), &ask(), &reads.borrowed())
            .expect_err("a standing clone refuses");
    let said: String = stop.sentence();
    assert!(said.contains("zfs destroy -r -- "), "{said}");
    assert!(said.contains("look at what the clone holds"), "{said}");
    assert!(
        !said.contains("remove the clone with `git worktree remove`"),
        "{said}"
    );
    assert!(!said.contains("run the add again"), "{said}");
    assert!(
        reads.origin.asked.borrow().is_empty(),
        "nothing is destroyed"
    );
    assert!(binding_path(&made).exists(), "the records stay");
}

/// A slot folder removed by hand while its registration stands:
/// the recipe ends the registration,
/// so the worktree is gone when the snapshot's turn comes.
#[test]
fn a_removed_folder_beside_a_standing_registration_ends_the_origin_snapshot_too() {
    let (made, reads) = ready("settling-command-folder-removed");
    std::fs::remove_dir_all(made.slot_path.as_path()).expect("the slot goes");
    let done: SettlingDone = settled(&made, &reads);
    assert_eq!(reads.origin.asked.borrow().len(), 1, "{:?}", done.lines);
    assert_eq!(
        done.steps
            .iter()
            .position(|step| return *step == SettlingStep::TheOriginSnapshot),
        Some(2),
        "after the lock and the recipe: {:?}",
        done.steps
    );
    assert!(
        !done
            .lines
            .iter()
            .any(|line| return line.contains("zfs destroy -- ")),
        "{:?}",
        done.lines
    );
}

/// A standing origin cleanup record carries the snapshot,
/// so this command leaves it to that record.
#[test]
fn a_standing_cleanup_record_keeps_the_origin_snapshot() {
    use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_publication::CleanupFolder;
    use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_record::OriginCleanupRecord;
    use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_record::read_the_record;
    let (made, reads) = a_gone_worktree("settling-command-cleanup-stands");
    let recorded = read_the_record(made.common.as_path(), "topic")
        .expect("the record reads")
        .recorded;
    let own_name: &str = recorded
        .origin_snapshot
        .rsplit('@')
        .next()
        .expect("an own name");
    let owed: OriginCleanupRecord = OriginCleanupRecord::owed(
        recorded.origin_dataset.as_str(),
        recorded.origin_dataset_guid,
        own_name,
        recorded.origin_snapshot_guid,
        recorded.origin_snapshot_createtxg,
        recorded.clone_dataset.as_str(),
        recorded.clone_guid,
        recorded.slot_path.as_path(),
        "2026-12-24T09:12:44-05:00",
    );
    let folder: CleanupFolder =
        CleanupFolder::open_or_create(made.common.as_path()).expect("the cleanup folder");
    assert!(
        folder
            .publish_when_absent(&owed)
            .expect("the record publishes")
    );
    let done: SettlingDone = settled(&made, &reads);
    assert!(reads.origin.asked.borrow().is_empty(), "{:?}", done.lines);
    assert!(!done.steps.contains(&SettlingStep::TheOriginSnapshot));
}

/// A checkout with no registration:
/// the folder,
/// its files and its pointer all stay.
#[test]
fn a_checkout_without_its_registration_keeps_its_files_and_pointer() {
    let (made, reads) = ready("settling-command-checkout-unlisted");
    std::fs::write(made.slot_path.join("kept.txt"), b"a person's").expect("the file");
    std::fs::remove_dir_all(made.common.join("worktrees")).expect("the registrations go");
    let done: SettlingDone = settled(&made, &reads);
    assert!(made.slot_path.join("kept.txt").exists());
    assert!(
        made.slot_path.join(".git").exists(),
        "the pointer stays with the files"
    );
    assert!(reads.origin.asked.borrow().is_empty());
    assert!(
        done.lines
            .iter()
            .any(|line| return line.contains("Git lists no worktree there")),
        "{:?}",
        done.lines
    );
}

/// The stop for a standing clone names a folder still at the slot and a plan nobody can read.
#[test]
fn a_standing_clone_beside_a_folder_and_an_unreadable_plan_names_both() {
    let (made, _unused) = ready("settling-command-gone-stands-plan");
    std::fs::remove_dir_all(made.common.join("worktrees")).expect("the registrations go");
    let folder: PathBuf = crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder(made.common.as_path());
    std::fs::create_dir_all(folder.as_path()).expect("the plan folder");
    std::fs::write(folder.join(CLONE_GUID.to_string()), b"not a plan\n").expect("the plan");
    let reads: TheReads = TheReads {
        probe: ScriptedProbe::answering(vec![(CLONE, an_identity(CLONE_GUID, 17))]),
        table: ScriptedMountTable::holding(&[]),
        origin: ScriptedOrigin::default(),
    };
    let said: String =
        settle_the_records_of_a_slot(made.common.as_path(), &ask(), &reads.borrowed())
            .expect_err("a standing clone refuses")
            .sentence();
    assert!(said.contains("rmdir -- "), "{said}");
    assert!(said.contains("cannot be read"), "{said}");
    assert!(said.contains("move it out of that folder"), "{said}");
}
