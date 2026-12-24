//! Controls for proving an unmounted clone's tree without a pool:
//!  an unmounted clone mounts first and then runs the mounted proof,
//!  a failed mount or a refused proof keeps the tree,
//!  and a slot folder holding anything the add did not leave receives no mount request.

use super::{
    UnmountedCloneMountSteps,
    UnmountedCloneSteps,
    mount_the_clone_unless_the_slot_holds_other_entries,
    prove_an_unmounted_clone,
    refuse_a_slot_that_holds_other_entries,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::record_naming;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use std::path::{
    Path,
    PathBuf,
};

/// One scripted answer of an unmounted clone proof.
#[derive(Default)]
struct ScriptedSteps {
    calls: Vec<&'static str>,
    mount: Option<Result<(), String>>,
    prove: Option<Result<(), String>>,
}

impl UnmountedCloneSteps for ScriptedSteps {
    fn mount_the_clone_at_its_slot(&mut self) -> Result<(), String> {
        self.calls.push("mount");
        return self.mount.take().unwrap_or(Ok(()));
    }

    fn prove_the_mounted_clone(&mut self) -> Result<(), String> {
        self.calls.push("prove");
        return self.prove.take().unwrap_or(Ok(()));
    }
}

/// An unmounted clone mounts first,
/// then runs the mounted proof.
#[test]
fn an_unmounted_clone_mounts_before_the_mounted_proof() {
    let mut steps = ScriptedSteps::default();
    prove_an_unmounted_clone(&mut steps).expect("the mounted proof accepts");
    assert_eq!(steps.calls, vec!["mount", "prove"]);
}

/// A clone that cannot be mounted keeps the tree and runs no mounted proof.
#[test]
fn a_failed_mount_keeps_the_tree_without_a_proof() {
    let mut steps = ScriptedSteps {
        mount: Some(Err(String::from("mount refused"))),
        ..ScriptedSteps::default()
    };
    let refused = prove_an_unmounted_clone(&mut steps).expect_err("a failed mount keeps the tree");
    assert!(refused.contains("mount refused"), "{refused}");
    assert_eq!(steps.calls, vec!["mount"]);
}

/// A mounted proof that refuses keeps the tree after the mount.
#[test]
fn a_refused_mounted_proof_keeps_the_tree() {
    let mut steps = ScriptedSteps {
        prove: Some(Err(String::from("a draft differs"))),
        ..ScriptedSteps::default()
    };
    let refused =
        prove_an_unmounted_clone(&mut steps).expect_err("the refused proof keeps the tree");
    assert!(refused.contains("draft differs"), "{refused}");
    assert_eq!(steps.calls, vec!["mount", "prove"]);
}

/// One fixture slot folder and its binding record.
struct SlotFixture {
    /// The fixture root.
    root: PathBuf,
    /// The slot folder the mount would cover.
    slot: PathBuf,
    /// The add's binding record naming this slot.
    record: BindingRecord,
    /// A file outside the slot the link inside the slot points at.
    outside: PathBuf,
}

/// Make one empty fixture slot folder and the record of its unmounted clone.
fn slot_fixture(name: &str) -> SlotFixture {
    let root: PathBuf = fixture(name);
    let worktrees: PathBuf = root.join("worktrees");
    let slot: PathBuf = worktrees.join("topic");
    std::fs::create_dir_all(slot.as_path()).expect("the slot folder");
    let outside: PathBuf = root.join("outside.txt");
    std::fs::write(outside.as_path(), b"outside\n").expect("the outside file");
    let registration: PathBuf = root.join(".git").join("worktrees").join("topic");
    let pointer: Vec<u8> = format!("gitdir: {}\n", registration.display()).into_bytes();
    let record: BindingRecord = record_naming(
        Phase::Cloned,
        slot.as_path(),
        registration.as_path(),
        Some(pointer),
    );
    return SlotFixture {
        root,
        slot,
        record,
        outside,
    };
}

/// One scripted answer of mounting an unmounted clone at its slot,
/// whose slot check is the real check against the real fixture folder.
struct ScriptedMountSteps<'a> {
    /// The calls the mount path made,
    /// in order.
    calls: Vec<&'static str>,
    /// The folder the real slot check reads.
    slot_path: &'a Path,
    /// The record the real slot check compares the pointer with.
    record: &'a BindingRecord,
}

impl ScriptedMountSteps<'_> {
    /// A fresh call list over one fixture's folder and record.
    fn new<'a>(
        slot_path: &'a Path,
        record: &'a BindingRecord,
    ) -> ScriptedMountSteps<'a> {
        return ScriptedMountSteps {
            calls: Vec::new(),
            slot_path,
            record,
        };
    }
}

impl UnmountedCloneMountSteps for ScriptedMountSteps<'_> {
    fn clone_is_already_mounted(&mut self) -> Result<bool, String> {
        self.calls.push("is-mounted");
        return Ok(false);
    }

    fn refuse_a_slot_that_holds_other_entries(&mut self) -> Result<(), String> {
        self.calls.push("check-slot");
        return refuse_a_slot_that_holds_other_entries(self.slot_path, self.record);
    }

    fn set_the_clone_slot_property(&mut self) -> Result<(), String> {
        self.calls.push("slot-property");
        return Ok(());
    }

    fn request_the_clone_mount(&mut self) -> Result<(), String> {
        self.calls.push("mount-request");
        return Ok(());
    }

    fn wait_for_the_clone_mount(&mut self) -> Result<(), String> {
        self.calls.push("wait");
        return Ok(());
    }
}

/// A file,
/// a link and an empty folder a person put in the slot get no mount request,
/// stay in place,
/// and the refusal names the folder and the way forward.
#[test]
fn a_slot_holding_a_file_a_link_and_an_empty_folder_gets_no_mount_request() {
    let fixture: SlotFixture = slot_fixture("mount-slot-holds-entries");
    let notes: PathBuf = fixture.slot.join("notes.txt");
    std::fs::write(notes.as_path(), b"my notes\n").expect("the person's file");
    let link: PathBuf = fixture.slot.join("draft-link");
    std::os::unix::fs::symlink(fixture.outside.as_path(), link.as_path())
        .expect("the person's link");
    let empty: PathBuf = fixture.slot.join("drafts");
    std::fs::create_dir(empty.as_path()).expect("the person's empty folder");
    let mut steps: ScriptedMountSteps =
        ScriptedMountSteps::new(fixture.slot.as_path(), &fixture.record);
    let refused: String = mount_the_clone_unless_the_slot_holds_other_entries(&mut steps)
        .expect_err("a slot holding a person's entries gets no mount request");
    let folder: String = fixture.slot.display().to_string();
    assert!(
        refused.contains(folder.as_str()),
        "the refusal names the folder: {refused}"
    );
    assert!(refused.contains("notes.txt"), "{refused}");
    assert!(refused.contains("draft-link"), "{refused}");
    assert!(refused.contains("drafts"), "{refused}");
    assert!(refused.contains("Ways forward"), "{refused}");
    assert_eq!(
        steps.calls,
        vec!["is-mounted", "check-slot"],
        "no slot property and no mount request were written"
    );
    assert_eq!(
        std::fs::read(notes.as_path()).expect("the file stays"),
        b"my notes\n"
    );
    let held = std::fs::symlink_metadata(link.as_path()).expect("the link stays");
    assert!(held.file_type().is_symlink(), "the link is still a link");
    assert_eq!(
        std::fs::read_link(link.as_path()).expect("the link target stays"),
        fixture.outside
    );
    assert_eq!(
        std::fs::read(fixture.outside.as_path()).expect("the link's target stays"),
        b"outside\n"
    );
    assert!(empty.is_dir(), "the empty folder stays a folder");
    assert_eq!(
        std::fs::read_dir(empty.as_path())
            .expect("the empty folder lists")
            .count(),
        0,
        "the empty folder stays empty"
    );
    remove(fixture.root.as_path());
}

/// An empty slot folder is mounted as before.
#[test]
fn an_empty_slot_is_mounted_as_before() {
    let fixture: SlotFixture = slot_fixture("mount-slot-empty");
    let mut steps: ScriptedMountSteps =
        ScriptedMountSteps::new(fixture.slot.as_path(), &fixture.record);
    mount_the_clone_unless_the_slot_holds_other_entries(&mut steps)
        .expect("an empty slot is mounted");
    assert_eq!(
        steps.calls,
        vec![
            "is-mounted",
            "check-slot",
            "slot-property",
            "mount-request",
            "wait"
        ]
    );
    remove(fixture.root.as_path());
}

/// A slot folder holding only the add's own `.git` pointer is mounted as before.
#[test]
fn a_slot_holding_only_the_adds_pointer_is_mounted_as_before() {
    let fixture: SlotFixture = slot_fixture("mount-slot-holds-pointer");
    let pointer: &[u8] = fixture
        .record
        .pointer
        .as_deref()
        .expect("the fixture record holds a pointer");
    std::fs::write(fixture.slot.join(".git"), pointer).expect("the add's pointer");
    let mut steps: ScriptedMountSteps =
        ScriptedMountSteps::new(fixture.slot.as_path(), &fixture.record);
    mount_the_clone_unless_the_slot_holds_other_entries(&mut steps)
        .expect("the add's own pointer does not stop the mount");
    assert_eq!(
        steps.calls,
        vec![
            "is-mounted",
            "check-slot",
            "slot-property",
            "mount-request",
            "wait"
        ]
    );
    remove(fixture.root.as_path());
}

/// A slot folder holding a `.git` pointer that differs from the add's gets no mount request.
#[test]
fn a_git_pointer_that_is_not_the_adds_gets_no_mount_request() {
    let fixture: SlotFixture = slot_fixture("mount-slot-other-pointer");
    std::fs::write(
        fixture.slot.join(".git"),
        b"gitdir: /another/.git/worktrees/topic\n",
    )
    .expect("another pointer");
    let mut steps: ScriptedMountSteps =
        ScriptedMountSteps::new(fixture.slot.as_path(), &fixture.record);
    let refused: String = mount_the_clone_unless_the_slot_holds_other_entries(&mut steps)
        .expect_err("another pointer gets no mount request");
    assert!(
        refused.contains(fixture.slot.display().to_string().as_str()),
        "{refused}"
    );
    assert_eq!(steps.calls, vec!["is-mounted", "check-slot"]);
    assert_eq!(
        std::fs::read(fixture.slot.join(".git")).expect("the other pointer stays"),
        b"gitdir: /another/.git/worktrees/topic\n"
    );
    remove(fixture.root.as_path());
}

/// A link named `.git` gets no mount request even when its target holds the add's pointer bytes.
#[test]
fn a_link_named_git_gets_no_mount_request() {
    let fixture: SlotFixture = slot_fixture("mount-slot-git-link");
    let pointer: &[u8] = fixture
        .record
        .pointer
        .as_deref()
        .expect("the fixture record holds a pointer");
    let real: PathBuf = fixture.root.join("real-pointer");
    std::fs::write(real.as_path(), pointer).expect("the pointer bytes");
    std::os::unix::fs::symlink(real.as_path(), fixture.slot.join(".git").as_path())
        .expect("the link named .git");
    let mut steps: ScriptedMountSteps =
        ScriptedMountSteps::new(fixture.slot.as_path(), &fixture.record);
    mount_the_clone_unless_the_slot_holds_other_entries(&mut steps)
        .expect_err("a link named .git gets no mount request");
    assert_eq!(steps.calls, vec!["is-mounted", "check-slot"]);
    assert!(
        std::fs::symlink_metadata(fixture.slot.join(".git"))
            .expect("the link stays")
            .file_type()
            .is_symlink()
    );
    remove(fixture.root.as_path());
}

/// The add's pointer beside another entry gets no mount request.
#[test]
fn the_adds_pointer_beside_another_entry_gets_no_mount_request() {
    let fixture: SlotFixture = slot_fixture("mount-slot-pointer-and-entry");
    let pointer: &[u8] = fixture
        .record
        .pointer
        .as_deref()
        .expect("the fixture record holds a pointer");
    std::fs::write(fixture.slot.join(".git"), pointer).expect("the add's pointer");
    std::fs::write(fixture.slot.join("notes.txt"), b"my notes\n").expect("the person's file");
    let mut steps: ScriptedMountSteps =
        ScriptedMountSteps::new(fixture.slot.as_path(), &fixture.record);
    mount_the_clone_unless_the_slot_holds_other_entries(&mut steps)
        .expect_err("another entry beside the pointer gets no mount request");
    assert_eq!(steps.calls, vec!["is-mounted", "check-slot"]);
    assert_eq!(
        std::fs::read(fixture.slot.join("notes.txt")).expect("the file stays"),
        b"my notes\n"
    );
    remove(fixture.root.as_path());
}

/// An absent slot folder holds nothing and is mounted as before,
/// while a slot path that is not a folder is refused with its name.
#[test]
fn an_absent_slot_folder_mounts_and_a_file_at_the_slot_is_refused() {
    let fixture: SlotFixture = slot_fixture("mount-slot-absent-and-file");
    std::fs::remove_dir(fixture.slot.as_path()).expect("the slot folder goes");
    let mut steps: ScriptedMountSteps =
        ScriptedMountSteps::new(fixture.slot.as_path(), &fixture.record);
    mount_the_clone_unless_the_slot_holds_other_entries(&mut steps)
        .expect("an absent slot folder has nothing to cover");
    assert_eq!(
        steps.calls,
        vec![
            "is-mounted",
            "check-slot",
            "slot-property",
            "mount-request",
            "wait"
        ]
    );
    std::fs::write(fixture.slot.as_path(), b"not a folder\n").expect("a file at the slot path");
    let mut refused_steps: ScriptedMountSteps =
        ScriptedMountSteps::new(fixture.slot.as_path(), &fixture.record);
    let refused: String = mount_the_clone_unless_the_slot_holds_other_entries(&mut refused_steps)
        .expect_err("a file at the slot path gets no mount request");
    assert!(
        refused.contains(fixture.slot.display().to_string().as_str()),
        "{refused}"
    );
    assert_eq!(refused_steps.calls, vec!["is-mounted", "check-slot"]);
    assert_eq!(
        std::fs::read(fixture.slot.as_path()).expect("the file stays"),
        b"not a folder\n"
    );
    remove(fixture.root.as_path());
}

/// The release mount entry itself refuses a slot holding a person's entries
/// before it touches the pool device.
#[test]
fn the_live_mount_refuses_a_slot_holding_entries_before_any_pool_request() {
    let fixture: SlotFixture = slot_fixture("mount-slot-live-refuses");
    std::fs::write(fixture.slot.join("notes.txt"), b"my notes\n").expect("the person's file");
    let device_file: PathBuf = fixture.root.join("a-file-opened-as-the-device");
    std::fs::write(
        device_file.as_path(),
        b"every request through this file refuses",
    )
    .expect("the device file");
    let device: OpenedDevice = OpenedDevice {
        device: monochromatic_zfs_request_to_openzfs_kernel_device::ZfsDevice::open_at(
            device_file.as_path(),
        )
        .expect("the device file opens"),
    };
    let refused: String = super::mount_the_clone_at_its_slot(
        &device,
        &fixture.record,
        "topic",
        fixture.slot.as_path(),
    )
    .expect_err("the release mount entry refuses a slot holding the person's file");
    assert!(
        refused.contains(fixture.slot.display().to_string().as_str()),
        "{refused}"
    );
    assert!(refused.contains("not mounted over them"), "{refused}");
    assert_eq!(
        std::fs::read(fixture.slot.join("notes.txt")).expect("the file stays"),
        b"my notes\n"
    );
    remove(fixture.root.as_path());
}

/// A slot holding the relative pointer Git writes under `--relative-paths` is mounted as before.
#[test]
fn a_slot_holding_the_relative_pointer_git_writes_is_mounted_as_before() {
    let fixture: SlotFixture = slot_fixture("mount-slot-relative-pointer");
    std::fs::write(
        fixture.slot.join(".git"),
        b"gitdir: ../../.git/worktrees/topic\n",
    )
    .expect("the relative pointer");
    let mut steps: ScriptedMountSteps =
        ScriptedMountSteps::new(fixture.slot.as_path(), &fixture.record);
    mount_the_clone_unless_the_slot_holds_other_entries(&mut steps)
        .expect("the relative pointer names the add's registration");
    assert_eq!(
        steps.calls,
        vec![
            "is-mounted",
            "check-slot",
            "slot-property",
            "mount-request",
            "wait"
        ]
    );
    remove(fixture.root.as_path());
}

/// A person's entry named with a line end and an escape sequence is named in an escaped report,
/// and no raw line end or escape reaches it.
#[test]
fn a_slot_holding_an_escaped_name_is_refused_with_the_name_encoded() {
    let fixture: SlotFixture = slot_fixture("mount-slot-escaped-name");
    std::fs::write(fixture.slot.join("line\n\u{1b}[31mred"), b"my notes\n")
        .expect("the escaped name");
    let mut steps: ScriptedMountSteps =
        ScriptedMountSteps::new(fixture.slot.as_path(), &fixture.record);
    let refused: String = mount_the_clone_unless_the_slot_holds_other_entries(&mut steps)
        .expect_err("a slot holding the escaped name gets no mount request");
    assert!(refused.contains("line\\n\\033[31mred"), "{refused}");
    assert!(
        !refused.contains('\n'),
        "the refusal holds no raw line end: {refused:?}"
    );
    assert!(
        !refused.contains('\u{1b}'),
        "the refusal holds no raw escape: {refused:?}"
    );
    assert_eq!(
        steps.calls,
        vec!["is-mounted", "check-slot"],
        "no slot property and no mount request were written"
    );
    remove(fixture.root.as_path());
}
