//! What:
//!  Controls for every identity comparison the unmount makes before a move.
//! Why:
//!  Each arm changes one expected field and asserts the refusal names it and
//!  that no bind or move ran;
//!  the passing arm reaches the pin,
//!  which is the next refusal this host can give without a mount.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = unmountTheClone({ ...request, expected: { ...expected, mountId: 42 } });
//! expect(outcome.step).toBe('mount-id'); expect(calls.ran('bind')).toBe(false);
//! ```

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::slot_walk_calls::{
    DatasetGuids,
    SlotWalk,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_identity::StagedFolderIdentity;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_call_words::{
    StagingCall,
    StagingCallRefusal,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_calls_control::RecordingCalls;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::staging_folder_name;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_checks::ExpectedMount;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn::unmount_the_clone;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_answers::UnmountOutcome;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_request::UnmountRequest;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_record::UserCachePin;
use std::path::{
    Path,
    PathBuf,
};

/// The GUID every arm uses.
fn guid() -> DatasetGuid {
    return DatasetGuid::parse("77").expect("the fixture GUID parses");
}

/// The walk a control drives:
/// one fixture folder in place of the slot's mount.
struct FakeWalk {
    slot: PathBuf,
    again: u64,
}

impl SlotWalk for FakeWalk {
    fn open_the_slot(
        &self,
        _checkout: &Path,
        _slot: &str,
    ) -> Result<std::fs::File, StagingCallRefusal> {
        return std::fs::File::open(self.slot.as_path()).map_err(|error| {
            return StagingCallRefusal {
                call: StagingCall::OpenSlot,
                errno: error.raw_os_error().unwrap_or(0),
                detail: error.to_string(),
            };
        });
    }

    fn open_the_slot_uncrossed(
        &self,
        _checkout: &Path,
        _slot: &str,
    ) -> Result<std::fs::File, StagingCallRefusal> {
        return self.open_the_slot(_checkout, _slot);
    }

    fn look_again(
        &self,
        _checkout: &Path,
        _slot: &str,
    ) -> Result<u64, StagingCallRefusal> {
        return Ok(self.again);
    }
}

/// The GUID read a control drives.
struct FakeGuids {
    guid: DatasetGuid,
}

impl DatasetGuids for FakeGuids {
    fn live_guid(
        &self,
        _dataset: &str,
    ) -> Result<DatasetGuid, String> {
        return Ok(self.guid);
    }
}

/// Every fixture one arm needs.
struct Fixture {
    checkout: PathBuf,
    cache_path: PathBuf,
    cache: std::fs::File,
    mount: u64,
    expected: ExpectedMount,
    slot_identity: StagedFolderIdentity,
    pin: UserCachePin,
    calls: RecordingCalls,
}

/// Make the checkout,
/// the slot,
/// the cache and its staging folder.
fn fixture(name: &str) -> Fixture {
    let checkout: PathBuf = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_root().join(name);
    let slot: PathBuf = checkout.join(".claude/worktrees/one");
    std::fs::create_dir_all(slot.as_path()).expect("the fixture slot is made");
    let cache_path: PathBuf = checkout.join("home/.cache");
    std::fs::create_dir_all(cache_path.as_path()).expect("the fixture cache is made");
    let component: String = staging_folder_name(guid());
    let staging: PathBuf = cache_path.join(component.as_str());
    std::fs::create_dir_all(staging.as_path()).expect("the fixture staging folder is made");
    std::fs::set_permissions(
        staging.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o700),
    )
    .expect("the fixture staging folder holds 0700");
    let cache: std::fs::File =
        std::fs::File::open(cache_path.as_path()).expect("the fixture cache opens");
    let facts: std::fs::Metadata =
        std::fs::metadata(slot.as_path()).expect("the slot's metadata is read");
    use std::os::unix::fs::MetadataExt;
    let slot_identity: StagedFolderIdentity =
        StagedFolderIdentity::of(&std::fs::File::open(slot.as_path()).expect("the slot opens"))
            .expect("the slot's identity is read");
    let pin: UserCachePin = UserCachePin {
        source: String::from("pool/cache"),
        root_inode: cache
            .metadata()
            .expect("the cache's metadata is read")
            .ino(),
        device: 1,
    };
    return Fixture {
        checkout,
        cache_path,
        cache,
        mount: 41,
        expected: ExpectedMount {
            mount_id: 41,
            parent_mount_id: 40,
            device: facts.dev(),
            inode: facts.ino(),
            canonical_slot: slot.clone(),
            source: String::from("pool/clones/one"),
            guid: guid(),
        },
        slot_identity,
        pin,
        calls: RecordingCalls {
            observed: slot.clone(),
            mount_id: 41,
            ..RecordingCalls::default()
        },
    };
}

/// The row every arm starts from.
fn row(expected: &ExpectedMount) -> crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts{
    return crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts {
        mount_id: expected.mount_id,
        parent_id: expected.parent_mount_id,
        root: PathBuf::from("/"),
        optional_fields: Vec::new(),
        mount_point: expected.canonical_slot.clone(),
        filesystem_type: String::from("zfs"),
        source: expected.source.clone(),
        mount_options: Vec::new(),
        super_options: Vec::new(),
    };
}

/// Run one arm with the fixture's facts and a mutation of the expectation.
fn run(
    fixture: &Fixture,
    change: impl FnOnce(&mut ExpectedMount, &mut RecordingCalls),
) -> UnmountOutcome {
    let mut expected: ExpectedMount = fixture.expected.clone();
    let mut calls = RecordingCalls {
        observed: fixture.calls.observed.clone(),
        mount_id: fixture.mount,
        table: std::cell::RefCell::new(Vec::new()),
        ..RecordingCalls::default()
    };
    change(&mut expected, &mut calls);
    *calls.facts.borrow_mut() = Some(row(&fixture.expected));
    *calls.table.borrow_mut() = vec![row(&fixture.expected)];
    let walk = FakeWalk {
        slot: fixture.expected.canonical_slot.clone(),
        again: fixture.expected.mount_id,
    };
    let guids = FakeGuids {
        guid: guid(),
    };
    let request = UnmountRequest {
        checkout: fixture.checkout.as_path(),
        slot: "one",
        nonce: &the_nonce(),
        expected: &expected,
        slot_identity: &fixture.slot_identity,
        pin: &fixture.pin,
        cache: &fixture.cache,
        cache_path: fixture.cache_path.as_path(),
        boot: "this-boot",
        calls: &calls,
        walk: &walk,
        guids: &guids,
        force: None,
        preflight: None,
    };
    let outcome: UnmountOutcome = unmount_the_clone(&request);
    assert!(
        !calls.ran(StagingCall::Bind),
        "an arm that refuses before the bind makes no bind call"
    );
    assert!(
        !calls.ran(StagingCall::Move),
        "an arm that refuses before the bind makes no move call"
    );
    return outcome;
}

/// The fixture's own expectation passes every check.
#[test]
fn the_fixtures_expectation_passes_the_checks() {
    let fixture = fixture("unmount-turn-passes");
    let outcome: UnmountOutcome = run(&fixture, |_expected, _calls| {});
    assert_eq!(outcome.word(), "refused");
    match outcome {
        UnmountOutcome::Refused {
            step,
            ..
        } => assert_eq!(step, "user-cache-pin"),
        other => panic!("the passing arm reached the pin, and it answered {other:?}"),
    }
}

/// A mismatched mount id refuses before any move.
#[test]
fn a_mismatched_mount_id_refuses() {
    let fixture = fixture("unmount-turn-mount-id");
    let outcome: UnmountOutcome = run(&fixture, |expected, _calls| expected.mount_id = 42);
    assert!(
        matches!(outcome, UnmountOutcome::Refused { ref step, .. } if step == "mount-id"),
        "{outcome:?}"
    );
}

/// A mismatched device refuses before any move.
#[test]
fn a_mismatched_device_refuses() {
    let fixture = fixture("unmount-turn-device");
    let outcome: UnmountOutcome = run(&fixture, |expected, _calls| expected.device += 1);
    assert!(
        matches!(outcome, UnmountOutcome::Refused { ref step, .. } if step == "device"),
        "{outcome:?}"
    );
}

/// A mismatched inode refuses before any move.
#[test]
fn a_mismatched_inode_refuses() {
    let fixture = fixture("unmount-turn-inode");
    let outcome: UnmountOutcome = run(&fixture, |expected, _calls| expected.inode += 1);
    assert!(
        matches!(outcome, UnmountOutcome::Refused { ref step, .. } if step == "inode"),
        "{outcome:?}"
    );
}

/// A slot whose descriptor names another path refuses.
#[test]
fn a_mismatched_canonical_path_refuses() {
    let fixture = fixture("unmount-turn-path");
    let outcome: UnmountOutcome = run(&fixture, |expected, _calls| {
        expected.canonical_slot = PathBuf::from("/somewhere/else")
    });
    assert!(
        matches!(outcome, UnmountOutcome::Refused { ref step, .. } if step == "canonical-path"),
        "{outcome:?}"
    );
}

/// A row of another source refuses.
#[test]
fn a_mismatched_source_refuses() {
    let fixture = fixture("unmount-turn-source");
    let outcome: UnmountOutcome = run(&fixture, |expected, _calls| {
        expected.source = String::from("pool/clones/two")
    });
    assert!(
        matches!(outcome, UnmountOutcome::Refused { ref step, .. } if step == "source"),
        "{outcome:?}"
    );
}

/// A row on another parent mount refuses.
#[test]
fn a_mismatched_parent_mount_refuses() {
    let fixture = fixture("unmount-turn-parent");
    let outcome: UnmountOutcome = run(&fixture, |expected, _calls| expected.parent_mount_id = 39);
    assert!(
        matches!(outcome, UnmountOutcome::Refused { ref step, .. } if step == "parent-mount"),
        "{outcome:?}"
    );
}

/// A live GUID other than the removal's refuses.
#[test]
fn a_mismatched_guid_refuses() {
    let fixture = fixture("unmount-turn-guid");
    let outcome: UnmountOutcome = run(&fixture, |expected, _calls| {
        expected.guid = DatasetGuid::parse("78").expect("the other GUID parses")
    });
    assert!(
        matches!(outcome, UnmountOutcome::Refused { ref step, .. } if step == "guid"),
        "{outcome:?}"
    );
}

/// A second canonical lookup that reaches another mount refuses.
#[test]
fn a_changed_canonical_lookup_refuses() {
    let fixture = fixture("unmount-turn-look-again");
    let mut expected: ExpectedMount = fixture.expected.clone();
    let calls = RecordingCalls {
        observed: fixture.calls.observed.clone(),
        mount_id: fixture.mount,
        ..RecordingCalls::default()
    };
    *calls.facts.borrow_mut() = Some(row(&fixture.expected));
    *calls.table.borrow_mut() = vec![row(&fixture.expected)];
    let walk = FakeWalk {
        slot: expected.canonical_slot.clone(),
        again: 99,
    };
    let guids = FakeGuids {
        guid: expected.guid,
    };
    expected.mount_id = 41;
    let request = UnmountRequest {
        checkout: fixture.checkout.as_path(),
        slot: "one",
        nonce: &the_nonce(),
        expected: &expected,
        slot_identity: &fixture.slot_identity,
        pin: &fixture.pin,
        cache: &fixture.cache,
        cache_path: fixture.cache_path.as_path(),
        boot: "this-boot",
        calls: &calls,
        walk: &walk,
        guids: &guids,
        force: None,
        preflight: None,
    };
    let outcome = unmount_the_clone(&request);
    assert!(
        matches!(outcome, UnmountOutcome::Refused { ref step, .. } if step == "canonical-lookup"),
        "{outcome:?}"
    );
    assert!(!calls.ran(StagingCall::Bind));
}

/// A staging folder whose mode is not 0700 refuses before the record and the bind.
#[test]
fn a_staging_folder_of_another_mode_refuses() {
    let fixture = fixture("unmount-turn-folder-mode");
    let staging: std::path::PathBuf = fixture
        .cache_path
        .join(crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::staging_folder_name(guid()));
    std::fs::set_permissions(
        staging.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o777),
    )
    .expect("the fixture folder takes 0777");
    let outcome: UnmountOutcome = run(&fixture, |_expected, _calls| {});
    assert!(
        matches!(outcome, UnmountOutcome::Refused { ref step, .. } if step == "staging-folder"),
        "{outcome:?}"
    );
}

/// A staging folder that holds an entry refuses before the record and the bind.
#[test]
fn a_staging_folder_that_holds_an_entry_refuses() {
    let fixture = fixture("unmount-turn-folder-entries");
    let staging: std::path::PathBuf = fixture
        .cache_path
        .join(crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::staging_folder_name(guid()));
    std::fs::write(staging.join("sentinel"), b"keep").expect("the fixture sentinel is written");
    let outcome: UnmountOutcome = run(&fixture, |_expected, _calls| {});
    assert!(
        matches!(outcome, UnmountOutcome::Refused { ref step, .. } if step == "staging-folder"),
        "{outcome:?}"
    );
}

//region The turn's order and its checks after the move

/// The pin this host's own fixture cache mount answers,
/// which the live check compares.
fn live_pin(fixture: &Fixture) -> UserCachePin {
    let facts = crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin::cache_mount_facts(&fixture.cache)
        .expect("the fixture cache's mount reads");
    return UserCachePin {
        source: facts.source,
        root_inode: std::os::unix::fs::MetadataExt::ino(
            &fixture
                .cache
                .metadata()
                .expect("the fixture cache's metadata reads"),
        ),
        device: 1,
    };
}

/// One fixture carried through the whole turn with scripted calls,
/// so an arm can assert what the turn did and in which order.
fn through_the_turn(
    fixture: &Fixture,
    set_up: impl FnOnce(&mut RecordingCalls, &mut crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts),
) -> (UnmountOutcome, RecordingCalls) {
    let staging: std::path::PathBuf = fixture
        .cache_path
        .join(crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::staging_folder_name(guid()));
    let folder: std::fs::File =
        std::fs::File::open(staging.as_path()).expect("the fixture staging folder opens");
    let slot: std::fs::File = std::fs::File::open(fixture.expected.canonical_slot.as_path())
        .expect("the fixture slot opens");
    let mut calls = RecordingCalls {
        observed: fixture.expected.canonical_slot.clone(),
        mount_id: 41,
        ..RecordingCalls::default()
    };
    *calls.facts.borrow_mut() = Some(row(&fixture.expected));
    let mut shared: crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts = row(&fixture.expected);
    set_up(&mut calls, &mut shared);
    // Each arm scripts the ids after the slot's read and the bind's own read.
    let _ = &mut calls;
    *calls.bind.borrow_mut() = Some(Ok(
        std::fs::File::open(staging.as_path()).expect("the bind's fixture opens")
    ));
    calls.open_by_name.borrow_mut().push_back(Ok(folder));
    shared.mount_id = 41;
    calls.facts_by_id.borrow_mut().push((41, shared.clone()));
    let walk = FakeWalk {
        slot: fixture.expected.canonical_slot.clone(),
        again: 41,
    };
    let guids = FakeGuids {
        guid: guid(),
    };
    let outcome: UnmountOutcome = unmount_the_clone(&UnmountRequest {
        checkout: fixture.checkout.as_path(),
        slot: "one",
        nonce: &the_nonce(),
        expected: &fixture.expected,
        slot_identity: &fixture.slot_identity,
        pin: &live_pin(fixture),
        cache: &fixture.cache,
        cache_path: fixture.cache_path.as_path(),
        boot: "this-boot",
        calls: &calls,
        walk: &walk,
        guids: &guids,
        force: None,
        preflight: None,
    });
    drop(slot);
    return (outcome, calls);
}

/// The record is written before the first bind:
/// a record that cannot be written binds nothing.
#[test]
fn the_record_is_written_before_the_first_bind() {
    let fixture = fixture("turn-record-first");
    let staging: std::path::PathBuf = fixture
        .cache_path
        .join(crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::staging_folder_name(guid()));
    let (outcome, calls) = through_the_turn(&fixture, |calls, _row| {
        // A handle the kernel refuses stops the record, so the bind never runs.
        *calls.name_handle.borrow_mut() = Some(Err(StagingCallRefusal {
            call: StagingCall::NameHandle,
            errno: libc::EIO,
            detail: String::from("the control refuses a handle"),
        }));
    });
    assert!(
        matches!(outcome, UnmountOutcome::Refused { ref step, .. } if step == "name-handle"),
        "{outcome:?}"
    );
    assert!(
        !calls.ran(StagingCall::Bind),
        "a record that cannot be written binds nothing"
    );
    assert!(
        !std::fs::read_dir(staging.as_path())
            .expect("the folder lists")
            .any(|entry| return entry
                .is_ok_and(|found| return found.file_name().to_string_lossy().ends_with(".json"))),
        "no record was written"
    );
}

/// A topmost mount that is not the clone after the move is retained,
/// not unmounted.
#[test]
fn a_placement_of_another_mount_is_retained() {
    let fixture = fixture("turn-placement-mount");
    let (outcome, calls) = through_the_turn(&fixture, |calls, row| {
        row.parent_id = 40;
        // The slot's read, the bind's own read, then a topmost mount that is not the clone.
        calls.mount_ids.borrow_mut().extend([41, 40, 99]);
    });
    assert!(
        matches!(outcome, UnmountOutcome::Retained { ref step, .. } if step == "post-move-check"),
        "{outcome:?}"
    );
    assert!(
        !calls.ran(StagingCall::Unmount),
        "nothing is unmounted on a placement the turn did not make"
    );
}

/// A busy answer moves the same mount back,
/// which is the `EBUSY` to reattach dispatch.
#[test]
fn a_busy_answer_takes_the_checked_reattach() {
    let fixture = fixture("turn-busy-dispatch");
    let (outcome, calls) = through_the_turn(&fixture, |calls, row| {
        row.parent_id = 40;
        calls
            .mount_ids
            .borrow_mut()
            .extend([41, 40, 41, 41, 40, 41]);
        calls
            .unmount_results
            .borrow_mut()
            .push_back(Some(StagingCallRefusal {
                call: StagingCall::Unmount,
                errno: libc::EBUSY,
                detail: String::from("busy"),
            }));
        calls
            .open_by_name
            .borrow_mut()
            .push_back(Ok(std::fs::File::open(
                fixture
                    .cache_path
                    .join(
                        crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::staging_folder_name(
                            guid(),
                        ),
                    )
                    .as_path(),
            )
            .expect("the folder opens")));
    });
    assert!(
        matches!(
            outcome,
            UnmountOutcome::Reattached {
                cause: crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_answers::ReattachCause::Busy,
                ..
            }
        ),
        "{outcome:?}"
    );
    assert!(
        calls.ran(StagingCall::Move),
        "the reattach moves the mount back"
    );
}

/// After the clone leaves,
/// a topmost mount that is not the bind is retained and the bind is left.
#[test]
fn a_transition_that_leaves_another_mount_is_retained() {
    let fixture = fixture("turn-transition");
    let (outcome, calls) = through_the_turn(&fixture, |calls, row| {
        row.parent_id = 40;
        calls.mount_ids.borrow_mut().extend([41, 40, 41, 78]);
        calls
            .open_by_name
            .borrow_mut()
            .push_back(Ok(std::fs::File::open(
                fixture
                    .cache_path
                    .join(
                        crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::staging_folder_name(
                            guid(),
                        ),
                    )
                    .as_path(),
            )
            .expect("the folder opens")));
    });
    assert!(
        matches!(outcome, UnmountOutcome::Retained { ref step, .. } if step == "post-unmount"),
        "{outcome:?}"
    );
    assert_eq!(
        calls
            .words()
            .iter()
            .filter(|word| return **word == "unmount")
            .count(),
        1,
        "only the clone's unmount ran"
    );
}

/// A row of another filesystem type refuses before the bind.
#[test]
fn a_row_of_another_filesystem_refuses() {
    let fixture = fixture("turn-filesystem");
    let calls = RecordingCalls {
        observed: fixture.expected.canonical_slot.clone(),
        mount_id: fixture.mount,
        ..RecordingCalls::default()
    };
    let mut other: crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts = row(&fixture.expected);
    other.filesystem_type = String::from("ext4");
    *calls.facts.borrow_mut() = Some(other.clone());
    calls.facts_by_id.borrow_mut().push((fixture.mount, other));
    *calls.table.borrow_mut() = vec![row(&fixture.expected)];
    let walk = FakeWalk {
        slot: fixture.expected.canonical_slot.clone(),
        again: fixture.expected.mount_id,
    };
    let guids = FakeGuids {
        guid: guid(),
    };
    let outcome = unmount_the_clone(&UnmountRequest {
        checkout: fixture.checkout.as_path(),
        slot: "one",
        nonce: &the_nonce(),
        expected: &fixture.expected,
        slot_identity: &fixture.slot_identity,
        pin: &live_pin(&fixture),
        cache: &fixture.cache,
        cache_path: fixture.cache_path.as_path(),
        boot: "this-boot",
        calls: &calls,
        walk: &walk,
        guids: &guids,
        force: None,
        preflight: None,
    });
    assert!(
        matches!(outcome, UnmountOutcome::Refused { ref step, .. } if step == "filesystem"),
        "{outcome:?}"
    );
    assert!(!calls.ran(StagingCall::Bind));
}

/// A row whose root is not the dataset's root refuses before the bind.
#[test]
fn a_row_of_another_root_refuses() {
    let fixture = fixture("turn-root");
    let calls = RecordingCalls {
        observed: fixture.expected.canonical_slot.clone(),
        mount_id: fixture.mount,
        ..RecordingCalls::default()
    };
    let mut other: crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts = row(&fixture.expected);
    other.root = std::path::PathBuf::from("/a/subdirectory");
    *calls.facts.borrow_mut() = Some(other.clone());
    calls.facts_by_id.borrow_mut().push((fixture.mount, other));
    *calls.table.borrow_mut() = vec![row(&fixture.expected)];
    let walk = FakeWalk {
        slot: fixture.expected.canonical_slot.clone(),
        again: fixture.expected.mount_id,
    };
    let guids = FakeGuids {
        guid: guid(),
    };
    let outcome = unmount_the_clone(&UnmountRequest {
        checkout: fixture.checkout.as_path(),
        slot: "one",
        nonce: &the_nonce(),
        expected: &fixture.expected,
        slot_identity: &fixture.slot_identity,
        pin: &live_pin(&fixture),
        cache: &fixture.cache,
        cache_path: fixture.cache_path.as_path(),
        boot: "this-boot",
        calls: &calls,
        walk: &walk,
        guids: &guids,
        force: None,
        preflight: None,
    });
    assert!(
        matches!(outcome, UnmountOutcome::Refused { ref step, .. } if step == "root"),
        "{outcome:?}"
    );
    assert!(!calls.ran(StagingCall::Bind));
}

//endregion

//region The read every removal makes before the turn's first mount call

/// What:
///  A preflight a control states:
///  whether it was asked at all,
///  and the answer it gives.
/// Why:
///  The order and the trigger are the turn's own,
///  so a control needs a read that counts its own calls and answers what the
///  control says rather than a machine's holders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AStatedPreflight { asked = 0; constructor(readonly answer?: UnmountOutcome) {} beforeTheFirstMountCall() { this.asked += 1; return this.answer; } }
/// ```
struct AStatedPreflight {
    /// How often the turn asked it.
    asked: std::cell::Cell<usize>,
    /// The answer it gives,
    /// where a control states one.
    answer: Option<UnmountOutcome>,
}

impl crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_preflight::ThePreflightBeforeTheBind
    for AStatedPreflight
{
    fn before_the_first_mount_call(
        &self,
        _at: &crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_preflight::TheSlotTheBindIsAbout<'_>,
    ) -> Option<UnmountOutcome> {
        self.asked.set(self.asked.get() + 1);
        return self.answer.clone();
    }
}

/// One arm of the turn with a force word and a preflight of the control's own.
/// It answers what an artifact of this fixture would reach when the read lets it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = unmountTheClone({ ...fixture.request, force, preflight });
/// ```
fn run_with_a_preflight(
    fixture: &Fixture,
    force: Option<&crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::RequestNonce>,
    preflight: &dyn crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_preflight::ThePreflightBeforeTheBind,
) -> (UnmountOutcome, RecordingCalls) {
    let expected: ExpectedMount = fixture.expected.clone();
    let calls = RecordingCalls {
        observed: fixture.expected.canonical_slot.clone(),
        mount_id: fixture.mount,
        table: std::cell::RefCell::new(Vec::new()),
        ..RecordingCalls::default()
    };
    *calls.facts.borrow_mut() = Some(row(&fixture.expected));
    *calls.table.borrow_mut() = vec![row(&fixture.expected)];
    let walk = FakeWalk {
        slot: fixture.expected.canonical_slot.clone(),
        again: fixture.expected.mount_id,
    };
    let guids = FakeGuids {
        guid: guid(),
    };
    let request = UnmountRequest {
        checkout: fixture.checkout.as_path(),
        slot: "one",
        nonce: &the_nonce(),
        expected: &expected,
        slot_identity: &fixture.slot_identity,
        pin: &fixture.pin,
        cache: &fixture.cache,
        cache_path: fixture.cache_path.as_path(),
        boot: "this-boot",
        calls: &calls,
        walk: &walk,
        guids: &guids,
        force,
        preflight: Some(preflight),
    };
    let outcome: UnmountOutcome = unmount_the_clone(&request);
    return (outcome, calls);
}

/// The nonce every arm of these controls asks under,
/// which is also the force word a forced arm's clone carries.
fn the_nonce() -> crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::RequestNonce{
    return crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::RequestNonce::parse(
        "0123456789abcdef0123456789abcdef",
    )
    .expect("the fixture nonce parses");
}

/// The force word every forced arm of these controls carries,
/// which is the nonce the request answers under.
fn the_force_word() -> crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::RequestNonce{
    return the_nonce();
}

/// What:
///  A preflight that refuses stops the turn before the bind,
///  with the step word and the sentence the read answered.
/// Why:
///  A person's two forces buy the clone staying at its slot when a holder namespace cannot be finished with,
///  and a turn that took the bind before asking would have moved the clone first,
///  which is the departure this read closes.
#[test]
fn a_preflight_that_refuses_stops_the_turn_before_the_bind() {
    let fixture = fixture("turn-preflight-refuses");
    let refused = UnmountOutcome::Refused {
        step: String::from("holder-unendable"),
        errno: 0,
        said: String::from("the removal of the slot was asked to end the holders and could not."),
        mount: None,
    };
    let preflight = AStatedPreflight {
        asked: std::cell::Cell::new(0),
        answer: Some(refused),
    };
    let force = the_force_word();
    let (outcome, calls) = run_with_a_preflight(&fixture, Some(&force), &preflight);
    assert_eq!(
        preflight.asked.get(),
        1,
        "the turn asked the preflight once"
    );
    assert!(
        matches!(outcome, UnmountOutcome::Refused { ref step, .. } if step == "holder-unendable"),
        "{outcome:?}"
    );
    assert!(
        !calls.ran(StagingCall::Bind),
        "a turn the preflight refused makes no bind call"
    );
    assert!(
        !calls.ran(StagingCall::Move),
        "a turn the preflight refused makes no move call"
    );
}

/// What:
///  A preflight that refuses an ordinary removal stops the turn before the
///  bind,
///  with the step word and the sentence the read answered.
/// Why:
///  An ordinary removal ends no holder,
///  so a holder root's scan names stops it exactly where a forced removal's
///  unwinnable namespace does:
///  before the staging record and before the bind,
///  which is the order the owner's answer of 2026-12-07 asks for.
#[test]
fn a_preflight_that_refuses_an_ordinary_removal_stops_the_turn_before_the_bind() {
    let fixture = fixture("turn-preflight-refuses-ordinary");
    let refused = UnmountOutcome::Refused {
        step: String::from("holder-held"),
        errno: 0,
        said: String::from(
            "the removal of the slot stopped before it changed anything: a mount namespace keeps a copy.",
        ),
        mount: None,
    };
    let preflight = AStatedPreflight {
        asked: std::cell::Cell::new(0),
        answer: Some(refused),
    };
    let (outcome, calls) = run_with_a_preflight(&fixture, None, &preflight);
    assert_eq!(
        preflight.asked.get(),
        1,
        "an ordinary removal asks the preflight once"
    );
    assert!(
        matches!(outcome, UnmountOutcome::Refused { ref step, .. } if step == "holder-held"),
        "{outcome:?}"
    );
    assert!(
        !calls.ran(StagingCall::Bind),
        "a turn the preflight refused makes no bind call"
    );
    assert!(
        !calls.ran(StagingCall::Move),
        "a turn the preflight refused makes no move call"
    );
}

/// What:
///  Every removal asks the preflight,
///  whether its clone carries this request's force word,
///  no force word at all,
///  or another request's.
/// Why:
///  The owner answered on 2026-12-07 that root reads every holder namespace at
///  every removal,
///  so the force word decides what the read does with the holders it saw and
///  not whether the read happens;
///  a stale property left on a clone is an ordinary removal and is scanned as
///  one.
#[test]
fn every_removal_asks_the_preflight_before_the_bind() {
    let fixture = fixture("turn-preflight-every-removal");
    let preflight = AStatedPreflight {
        asked: std::cell::Cell::new(0),
        answer: None,
    };
    let (ordinary, calls) = run_with_a_preflight(&fixture, None, &preflight);
    assert_eq!(
        preflight.asked.get(),
        1,
        "a removal carrying no force word asks the preflight once"
    );
    assert!(
        matches!(ordinary, UnmountOutcome::Refused { ref step, .. } if step == "user-cache-pin"),
        "the turn went on to its own checks, and answered {ordinary:?}"
    );
    assert!(!calls.ran(StagingCall::Bind));
    let another = crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::RequestNonce::parse(
        "ffeeddccbbaa99887766554433221100",
    )
    .expect("the other fixture nonce parses");
    let (foreign, _foreign_calls) = run_with_a_preflight(&fixture, Some(&another), &preflight);
    assert_eq!(
        preflight.asked.get(),
        2,
        "a force word another request wrote is scanned as an ordinary removal"
    );
    assert!(
        matches!(foreign, UnmountOutcome::Refused { ref step, .. } if step == "user-cache-pin"),
        "the turn went on to its own checks, and answered {foreign:?}"
    );
    let force = the_force_word();
    let (forced, _forced_calls) = run_with_a_preflight(&fixture, Some(&force), &preflight);
    assert_eq!(
        preflight.asked.get(),
        3,
        "a forced removal asks the preflight once"
    );
    assert!(
        matches!(forced, UnmountOutcome::Refused { ref step, .. } if step == "user-cache-pin"),
        "the turn went on to its own checks, and answered {forced:?}"
    );
}

/// What:
///  The preflight is asked under the request's own nonce,
///  and with the count this removal carried.
/// Why:
///  The scan file is bound to the nonce and the wrapper reads it back under
///  the nonce it asked with,
///  so a turn that handed over another value would file a scan the wrapper
///  refuses as stale;
///  and the count is the one fact that decides whether a holder the scan names
///  is ended or refused.
#[test]
fn the_preflight_is_asked_under_the_requests_own_nonce_and_count() {
    let fixture = fixture("turn-preflight-question");
    let stated = ARecordingPreflight::default();
    let (ordinary, _ordinary_calls) = run_with_a_preflight(&fixture, None, &stated);
    assert!(
        matches!(ordinary, UnmountOutcome::Refused { ref step, .. } if step == "user-cache-pin"),
        "the turn went on to its own checks, and answered {ordinary:?}"
    );
    let force = the_force_word();
    let (forced, _forced_calls) = run_with_a_preflight(&fixture, Some(&force), &stated);
    assert!(
        matches!(forced, UnmountOutcome::Refused { ref step, .. } if step == "user-cache-pin"),
        "the turn went on to its own checks, and answered {forced:?}"
    );
    let questions: std::cell::RefCell<Vec<(String, bool)>> = stated.questions;
    let asked: Vec<(String, bool)> = questions.into_inner();
    assert_eq!(
        asked,
        vec![
            (the_nonce().as_str().to_string(), false),
            (the_nonce().as_str().to_string(), true),
        ],
        "each arm asked under its own nonce, and the second named the count"
    );
}

/// A preflight that records the two facts of every question it is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ARecordingPreflight { questions = []; beforeTheFirstMountCall(at) { this.questions.push([at.nonce.asStr(), at.forced]); return undefined; } }
/// ```
#[derive(Default)]
struct ARecordingPreflight {
    /// The nonce and the count of every question,
    /// in the order the turn asked them.
    questions: std::cell::RefCell<Vec<(String, bool)>>,
}

impl crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_preflight::ThePreflightBeforeTheBind
    for ARecordingPreflight
{
    fn before_the_first_mount_call(
        &self,
        at: &crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_preflight::TheSlotTheBindIsAbout<'_>,
    ) -> Option<UnmountOutcome> {
        self.questions
            .borrow_mut()
            .push((String::from(at.nonce.as_str()), at.forced));
        return None;
    }
}

//endregion
