//! What:
//!  Controls for the unmount at the slot:
//!  every identity comparison before the call,
//!  the topmost mount read before and after it,
//!  the busy answer,
//!  the refusals of the parent open and the table reads,
//!  and the preflight that runs before anything changes.
//! Why:
//!  A control on this host cannot unmount,
//!  so the kernel calls are the recording double and the checks around them are proved here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = unmountTheClone({ ...request, expected: { ...expected, mountId: 42 } });
//! expect(outcome.step).toBe('mount-id'); expect(calls.ran('unmount')).toBe(false);
//! ```

use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts;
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
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_calls_contract::StagingCalls;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_calls_control::RecordingCalls;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_checks::ExpectedMount;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn::unmount_the_clone;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_answers::{
    ReattachCause,
    UnmountOutcome,
};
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

/// The nonce every arm asks under.
fn the_nonce() -> crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::RequestNonce{
    return crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::RequestNonce::parse(
        "0123456789abcdef0123456789abcdef",
    )
    .expect("the fixture nonce parses");
}

/// The walk a control drives:
/// one fixture folder in place of the slot's mount.
struct FakeWalk {
    slot: PathBuf,
    again: u64,
    parent_refuses: bool,
}

impl SlotWalk for FakeWalk {
    fn open_the_parent(
        &self,
        _checkout: &Path,
    ) -> Result<std::fs::File, StagingCallRefusal> {
        if self.parent_refuses {
            return Err(StagingCallRefusal {
                call: StagingCall::OpenSlot,
                errno: libc::EACCES,
                detail: String::from("the parent folder refused"),
            });
        }
        let parent: &Path = self
            .slot
            .parent()
            .expect("the fixture slot hangs in a parent folder");
        return std::fs::File::open(parent).map_err(|error| {
            return StagingCallRefusal {
                call: StagingCall::OpenSlot,
                errno: error.raw_os_error().unwrap_or(0),
                detail: error.to_string(),
            };
        });
    }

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
}

/// Make the checkout and the slot.
fn fixture(name: &str) -> Fixture {
    let checkout: PathBuf = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_root().join(name);
    let slot: PathBuf = checkout.join(".claude/worktrees/one");
    std::fs::create_dir_all(slot.as_path()).expect("the fixture slot is made");
    let cache_path: PathBuf = checkout.join("home/.cache");
    std::fs::create_dir_all(cache_path.as_path()).expect("the fixture cache is made");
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
    };
}

/// The clone's own row.
fn row(expected: &ExpectedMount) -> MountFacts {
    return MountFacts {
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

/// One fixture carried through the turn with a scripted table sequence.
fn through_the_turn(
    fixture: &Fixture,
    change: impl FnOnce(&mut ExpectedMount, &mut RecordingCalls),
    tables: Vec<Vec<MountFacts>>,
) -> (UnmountOutcome, RecordingCalls) {
    let mut expected: ExpectedMount = fixture.expected.clone();
    let mut calls = RecordingCalls {
        observed: fixture.expected.canonical_slot.clone(),
        mount_id: fixture.mount,
        ..RecordingCalls::default()
    };
    *calls.facts.borrow_mut() = Some(row(&fixture.expected));
    for table in tables {
        calls.tables.borrow_mut().push_back(table);
    }
    change(&mut expected, &mut calls);
    let walk = FakeWalk {
        slot: fixture.expected.canonical_slot.clone(),
        again: fixture.expected.mount_id,
        parent_refuses: false,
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
    return (outcome, calls);
}

/// The passing arm unmounts at the slot after both table reads and reports done.
#[test]
fn the_clone_is_unmounted_at_its_slot_after_the_table_reads() {
    let fixture = fixture("unmount-turn-passes");
    let clone_row: MountFacts = row(&fixture.expected);
    let (outcome, calls) = through_the_turn(
        &fixture,
        |_expected, _calls| {},
        vec![vec![clone_row], Vec::new()],
    );
    assert_eq!(outcome.word(), "done", "{outcome:?}");
    assert!(calls.ran(StagingCall::Unmount));
    let words: Vec<&'static str> = calls.words();
    let unmount_position: usize = words
        .iter()
        .position(|word| return *word == "unmount")
        .expect("the unmount ran");
    assert!(
        words[..unmount_position].contains(&"mount-table")
            && words[unmount_position + 1..].contains(&"mount-table"),
        "the table is read before and after the unmount: {words:?}"
    );
}

/// Each mismatched field refuses before any unmount call.
#[test]
fn each_mismatched_field_refuses_before_the_unmount() {
    let cases: [(&'static str, fn(&mut ExpectedMount)); 7] = [
        ("mount-id", |expected| return expected.mount_id = 42),
        ("device", |expected| return expected.device += 1),
        ("inode", |expected| return expected.inode += 1),
        ("canonical-path", |expected| {
            return expected.canonical_slot = PathBuf::from("/somewhere/else");
        }),
        ("source", |expected| {
            return expected.source = String::from("pool/clones/two");
        }),
        ("parent-mount", |expected| {
            return expected.parent_mount_id = 39;
        }),
        ("guid", |expected| {
            return expected.guid = DatasetGuid::parse("78").expect("the other GUID parses");
        }),
    ];
    for (word, change) in cases {
        let fixture = fixture(format!("unmount-turn-{word}").as_str());
        let (outcome, calls) = through_the_turn(
            &fixture,
            |expected, _calls| change(expected),
            vec![vec![row(&fixture.expected)], Vec::new()],
        );
        assert!(
            matches!(outcome, UnmountOutcome::Refused { ref step, .. } if step == word),
            "the {word} arm answered {outcome:?}"
        );
        assert!(
            !calls.ran(StagingCall::Unmount),
            "the {word} arm made no unmount call"
        );
    }
}

/// A second canonical lookup that reaches another mount refuses before any unmount.
#[test]
fn a_changed_canonical_lookup_refuses() {
    let fixture = fixture("unmount-turn-look-again");
    let calls = RecordingCalls {
        observed: fixture.expected.canonical_slot.clone(),
        mount_id: fixture.mount,
        ..RecordingCalls::default()
    };
    *calls.facts.borrow_mut() = Some(row(&fixture.expected));
    let walk = FakeWalk {
        slot: fixture.expected.canonical_slot.clone(),
        again: 99,
        parent_refuses: false,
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
        pin: &fixture.pin,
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
        matches!(outcome, UnmountOutcome::Refused { ref step, .. } if step == "canonical-lookup"),
        "{outcome:?}"
    );
    assert!(!calls.ran(StagingCall::Unmount));
}

/// A topmost mount that is not the clone refuses before the call.
#[test]
fn another_topmost_mount_at_the_slot_refuses_before_the_call() {
    let fixture = fixture("unmount-turn-topmost-other");
    let mut other: MountFacts = row(&fixture.expected);
    other.mount_id = 78;
    let (outcome, calls) = through_the_turn(
        &fixture,
        |_expected, _calls| {},
        vec![vec![row(&fixture.expected), other]],
    );
    assert!(
        matches!(outcome, UnmountOutcome::Retained { ref step, .. } if step == "pre-call-check"),
        "{outcome:?}"
    );
    assert!(!calls.ran(StagingCall::Unmount));
}

/// A table that lists no mount at the slot refuses before the call.
#[test]
fn no_row_at_the_slot_refuses_before_the_call() {
    let fixture = fixture("unmount-turn-topmost-none");
    let (outcome, calls) = through_the_turn(&fixture, |_expected, _calls| {}, vec![Vec::new()]);
    assert!(
        matches!(outcome, UnmountOutcome::Retained { ref step, .. } if step == "pre-call-check"),
        "{outcome:?}"
    );
    assert!(!calls.ran(StagingCall::Unmount));
}

/// A mount table that cannot be read before the call retains the clone.
#[test]
fn a_table_that_cannot_be_read_before_the_call_retains() {
    let fixture = fixture("unmount-turn-table-before");
    let (outcome, calls) = through_the_turn(
        &fixture,
        |_expected, calls| {
            *calls.table_refusal.borrow_mut() = Some(StagingCallRefusal {
                call: StagingCall::MountTable,
                errno: libc::EIO,
                detail: String::from("the table refused"),
            });
        },
        Vec::new(),
    );
    assert!(
        matches!(outcome, UnmountOutcome::Retained { ref step, .. } if step == "mount-table"),
        "{outcome:?}"
    );
    assert!(!calls.ran(StagingCall::Unmount));
}

/// A parent descriptor that cannot be opened refuses before any table read or call.
#[test]
fn a_parent_that_cannot_be_opened_refuses_before_the_call() {
    let fixture = fixture("unmount-turn-parent-open");
    let calls = RecordingCalls {
        observed: fixture.expected.canonical_slot.clone(),
        mount_id: fixture.mount,
        ..RecordingCalls::default()
    };
    *calls.facts.borrow_mut() = Some(row(&fixture.expected));
    let walk = FakeWalk {
        slot: fixture.expected.canonical_slot.clone(),
        again: fixture.expected.mount_id,
        parent_refuses: true,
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
        pin: &fixture.pin,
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
        matches!(outcome, UnmountOutcome::Refused { ref step, .. } if step == "open-parent"),
        "{outcome:?}"
    );
    assert!(!calls.ran(StagingCall::Unmount));
}

/// A busy unmount leaves the clone at its slot and answers the busy reattach outcome.
#[test]
fn a_busy_answer_leaves_the_clone_at_its_slot() {
    let fixture = fixture("unmount-turn-busy");
    let clone_row: MountFacts = row(&fixture.expected);
    let (outcome, calls) = through_the_turn(
        &fixture,
        |_expected, calls| {
            calls
                .unmount_results
                .borrow_mut()
                .push_back(Some(StagingCallRefusal {
                    call: StagingCall::Unmount,
                    errno: libc::EBUSY,
                    detail: String::from("busy"),
                }));
        },
        vec![vec![clone_row]],
    );
    assert!(
        matches!(
            outcome,
            UnmountOutcome::Reattached {
                cause: ReattachCause::Busy,
                bind_gone: true,
                ..
            }
        ),
        "{outcome:?}"
    );
    assert!(calls.ran(StagingCall::Unmount));
    assert!(!calls.ran(StagingCall::Move));
}

/// Any other refusal retains the clone with the kernel's errno.
#[test]
fn another_unmount_refusal_retains_the_clone() {
    let fixture = fixture("unmount-turn-refused");
    let clone_row: MountFacts = row(&fixture.expected);
    let (outcome, calls) = through_the_turn(
        &fixture,
        |_expected, calls| {
            calls
                .unmount_results
                .borrow_mut()
                .push_back(Some(StagingCallRefusal {
                    call: StagingCall::Unmount,
                    errno: libc::EINVAL,
                    detail: String::from("Invalid argument"),
                }));
        },
        vec![vec![clone_row]],
    );
    assert!(
        matches!(outcome, UnmountOutcome::Retained { ref step, errno, .. } if step == "unmount" && errno == libc::EINVAL),
        "{outcome:?}"
    );
    assert!(calls.ran(StagingCall::Unmount));
}

/// A successful call after which the clone's mount id is still in the table is retained.
#[test]
fn a_clone_that_stays_after_the_call_is_retained() {
    let fixture = fixture("unmount-turn-stays");
    let clone_row: MountFacts = row(&fixture.expected);
    let (outcome, _calls) = through_the_turn(
        &fixture,
        |_expected, _calls| {},
        vec![vec![clone_row.clone()], vec![clone_row]],
    );
    assert!(
        matches!(outcome, UnmountOutcome::Retained { ref step, .. } if step == "post-unmount"),
        "{outcome:?}"
    );
}

/// A topmost mount that remains at the slot after the call is retained.
#[test]
fn a_row_that_remains_at_the_slot_after_the_call_is_retained() {
    let fixture = fixture("unmount-turn-row-remains");
    let clone_row: MountFacts = row(&fixture.expected);
    let mut another: MountFacts = row(&fixture.expected);
    another.mount_id = 79;
    another.source = String::from("other/source");
    let (outcome, _calls) = through_the_turn(
        &fixture,
        |_expected, _calls| {},
        vec![vec![clone_row], vec![another]],
    );
    assert!(
        matches!(outcome, UnmountOutcome::Retained { ref step, .. } if step == "post-unmount"),
        "{outcome:?}"
    );
}

/// A row of another filesystem type refuses before the call.
#[test]
fn a_row_of_another_filesystem_refuses() {
    let fixture = fixture("unmount-turn-filesystem");
    let calls = RecordingCalls {
        observed: fixture.expected.canonical_slot.clone(),
        mount_id: fixture.mount,
        ..RecordingCalls::default()
    };
    let mut other: MountFacts = row(&fixture.expected);
    other.filesystem_type = String::from("ext4");
    *calls.facts.borrow_mut() = Some(other.clone());
    calls.facts_by_id.borrow_mut().push((fixture.mount, other));
    let walk = FakeWalk {
        slot: fixture.expected.canonical_slot.clone(),
        again: fixture.expected.mount_id,
        parent_refuses: false,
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
        pin: &fixture.pin,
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
    assert!(!calls.ran(StagingCall::Unmount));
}

/// A row whose root is not the dataset's root refuses before the call.
#[test]
fn a_row_of_another_root_refuses() {
    let fixture = fixture("unmount-turn-root");
    let calls = RecordingCalls {
        observed: fixture.expected.canonical_slot.clone(),
        mount_id: fixture.mount,
        ..RecordingCalls::default()
    };
    let mut other: MountFacts = row(&fixture.expected);
    other.root = PathBuf::from("/a/subdirectory");
    *calls.facts.borrow_mut() = Some(other.clone());
    calls.facts_by_id.borrow_mut().push((fixture.mount, other));
    let walk = FakeWalk {
        slot: fixture.expected.canonical_slot.clone(),
        again: fixture.expected.mount_id,
        parent_refuses: false,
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
        pin: &fixture.pin,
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
    assert!(!calls.ran(StagingCall::Unmount));
}

/// A preflight that refuses stops the turn before any unmount.
#[test]
fn a_preflight_that_refuses_stops_the_turn_before_the_unmount() {
    use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_preflight::{
        ThePreflightBeforeTheBind,
        TheSlotTheBindIsAbout,
    };
    struct AStatedPreflight {
        asked: std::cell::Cell<usize>,
        answer: Option<UnmountOutcome>,
        said_forced: std::cell::Cell<bool>,
    }
    impl ThePreflightBeforeTheBind for AStatedPreflight {
        fn before_the_first_mount_call(
            &self,
            at: &TheSlotTheBindIsAbout<'_>,
        ) -> Option<UnmountOutcome> {
            self.asked.set(self.asked.get() + 1);
            self.said_forced.set(at.forced);
            return self.answer.clone();
        }
    }
    let fixture = fixture("unmount-turn-preflight");
    let refused = UnmountOutcome::Refused {
        step: String::from("holder-held"),
        errno: 0,
        said: String::from("a mount namespace keeps a copy"),
        mount: None,
    };
    let preflight = AStatedPreflight {
        asked: std::cell::Cell::new(0),
        answer: Some(refused),
        said_forced: std::cell::Cell::new(false),
    };
    let calls = RecordingCalls {
        observed: fixture.expected.canonical_slot.clone(),
        mount_id: fixture.mount,
        ..RecordingCalls::default()
    };
    let walk = FakeWalk {
        slot: fixture.expected.canonical_slot.clone(),
        again: fixture.expected.mount_id,
        parent_refuses: false,
    };
    let guids = FakeGuids {
        guid: guid(),
    };
    let nonce = the_nonce();
    let outcome = unmount_the_clone(&UnmountRequest {
        checkout: fixture.checkout.as_path(),
        slot: "one",
        nonce: &nonce,
        expected: &fixture.expected,
        slot_identity: &fixture.slot_identity,
        pin: &fixture.pin,
        cache: &fixture.cache,
        cache_path: fixture.cache_path.as_path(),
        boot: "this-boot",
        calls: &calls,
        walk: &walk,
        guids: &guids,
        force: None,
        preflight: Some(&preflight),
    });
    assert_eq!(preflight.asked.get(), 1);
    assert!(!preflight.said_forced.get());
    assert!(
        matches!(outcome, UnmountOutcome::Refused { ref step, .. } if step == "holder-held"),
        "{outcome:?}"
    );
    assert!(!calls.ran(StagingCall::Unmount));
}

/// The real staging calls,
/// with the slot exchanged between the pre-call table read and the unmount.
struct SwapAtPreCall {
    slot_path: PathBuf,
    moved_path: PathBuf,
    other_path: PathBuf,
    expected_mount_id: u64,
    kind: SwapKind,
    tables_read: std::cell::Cell<usize>,
}

/// What the control does to the slot after the pre-call table read.
#[derive(Clone, Copy)]
enum SwapKind {
    LinkToOther,
    FolderOnly,
    AnotherMount,
}

fn mount_tmpfs(
    source: &str,
    target: &Path,
) {
    use std::os::unix::ffi::OsStrExt;
    let source_text: std::ffi::CString =
        std::ffi::CString::new(source).expect("the source holds no NUL");
    let target_text: std::ffi::CString =
        std::ffi::CString::new(target.as_os_str().as_bytes()).expect("the target holds no NUL");
    let filesystem: std::ffi::CString =
        std::ffi::CString::new("tmpfs").expect("the type holds no NUL");
    // SAFETY: every pointer is this call's own and outlives it, and the mount lives only in this namespace.
    let mounted: libc::c_int = unsafe {
        libc::mount(
            source_text.as_ptr(),
            target_text.as_ptr(),
            filesystem.as_ptr(),
            libc::MS_NOSUID | libc::MS_NODEV,
            std::ptr::null(),
        )
    };
    assert_eq!(
        mounted,
        0,
        "the control's tmpfs mounts at {}: {}",
        target.display(),
        std::io::Error::last_os_error()
    );
}

fn move_mount_path(
    from: &Path,
    to: &Path,
) {
    use std::os::unix::ffi::OsStrExt;
    let from_text: std::ffi::CString =
        std::ffi::CString::new(from.as_os_str().as_bytes()).expect("the source holds no NUL");
    let to_text: std::ffi::CString =
        std::ffi::CString::new(to.as_os_str().as_bytes()).expect("the target holds no NUL");
    // SAFETY: both paths outlive the call and name entries of this namespace.
    let moved: libc::c_long = unsafe {
        libc::syscall(
            libc::SYS_move_mount,
            libc::AT_FDCWD,
            from_text.as_ptr(),
            libc::AT_FDCWD,
            to_text.as_ptr(),
            0,
        )
    };
    assert_eq!(
        moved,
        0,
        "the control moves the mount from {} to {}: {}",
        from.display(),
        to.display(),
        std::io::Error::last_os_error()
    );
}

fn detach_mount(path: &Path) {
    use std::os::unix::ffi::OsStrExt;
    let text: std::ffi::CString =
        std::ffi::CString::new(path.as_os_str().as_bytes()).expect("the path holds no NUL");
    // SAFETY: the path outlives the call; a detach only takes this namespace's mount away.
    let _detached: libc::c_int = unsafe { libc::umount2(text.as_ptr(), libc::MNT_DETACH) };
}

impl SwapAtPreCall {
    fn exchange_the_slot(&self) {
        move_mount_path(self.slot_path.as_path(), self.moved_path.as_path());
        match self.kind {
            SwapKind::LinkToOther => {
                std::fs::remove_dir(self.slot_path.as_path())
                    .expect("the moved mount's folder is removed");
                std::os::unix::fs::symlink(self.other_path.as_path(), self.slot_path.as_path())
                    .expect("the link to the other mount stands at the slot");
            }
            SwapKind::FolderOnly => {}
            SwapKind::AnotherMount => {
                mount_tmpfs("other/clone", self.slot_path.as_path());
            }
        }
    }
}

impl StagingCalls for SwapAtPreCall {
    fn bind_the_folder(
        &self,
        folder: &std::fs::File,
        cache: &std::fs::File,
        name: &std::ffi::OsStr,
    ) -> Result<std::fs::File, StagingCallRefusal> {
        return super::staging_calls::LiveStagingCalls.bind_the_folder(folder, cache, name);
    }

    fn make_private(
        &self,
        bind: &std::fs::File,
    ) -> Result<(), StagingCallRefusal> {
        return super::staging_calls::LiveStagingCalls.make_private(bind);
    }

    fn move_clone(
        &self,
        clone: &std::fs::File,
        bind: &std::fs::File,
    ) -> Result<(), StagingCallRefusal> {
        return super::staging_calls::LiveStagingCalls.move_clone(clone, bind);
    }

    fn unmount_top(
        &self,
        held: &std::fs::File,
    ) -> Result<(), StagingCallRefusal> {
        return super::staging_calls::LiveStagingCalls.unmount_top(held);
    }

    fn unmount_at_slot(
        &self,
        parent: &std::fs::File,
        slot: &str,
    ) -> Result<(), StagingCallRefusal> {
        return super::staging_calls::LiveStagingCalls.unmount_at_slot(parent, slot);
    }

    fn name_handle(
        &self,
        folder: &std::fs::File,
    ) -> Result<(i32, Vec<u8>), StagingCallRefusal> {
        return super::staging_calls::LiveStagingCalls.name_handle(folder);
    }

    fn open_from_handle(
        &self,
        cache: &std::fs::File,
        handle_type: i32,
        handle: &[u8],
    ) -> Result<std::fs::File, StagingCallRefusal> {
        return super::staging_calls::LiveStagingCalls.open_from_handle(cache, handle_type, handle);
    }

    fn open_by_name(
        &self,
        cache: &std::fs::File,
        name: &std::ffi::OsStr,
    ) -> Result<std::fs::File, StagingCallRefusal> {
        return super::staging_calls::LiveStagingCalls.open_by_name(cache, name);
    }

    fn mount_id(
        &self,
        file: &std::fs::File,
    ) -> Result<u64, StagingCallRefusal> {
        return super::staging_calls::LiveStagingCalls.mount_id(file);
    }

    fn observed_path(
        &self,
        file: &std::fs::File,
    ) -> Result<PathBuf, StagingCallRefusal> {
        return super::staging_calls::LiveStagingCalls.observed_path(file);
    }

    fn mount_facts(
        &self,
        mount_id: u64,
    ) -> Result<MountFacts, StagingCallRefusal> {
        let mut facts: MountFacts = super::staging_calls::LiveStagingCalls.mount_facts(mount_id)?;
        if facts.mount_id == self.expected_mount_id {
            facts.filesystem_type = String::from("zfs");
        }
        return Ok(facts);
    }

    fn mount_table(&self) -> Result<Vec<MountFacts>, StagingCallRefusal> {
        let table: Vec<MountFacts> = super::staging_calls::LiveStagingCalls.mount_table()?;
        let read: usize = self.tables_read.get();
        self.tables_read.set(read + 1);
        if read == 0 {
            self.exchange_the_slot();
        }
        return Ok(table);
    }

    fn namespace_pair(&self) -> Result<(u64, u64), StagingCallRefusal> {
        return super::staging_calls::LiveStagingCalls.namespace_pair();
    }

    fn boot(&self) -> Result<String, StagingCallRefusal> {
        return super::staging_calls::LiveStagingCalls.boot();
    }
}

/// The real turn over a tmpfs clone whose slot is exchanged before its unmount call.
fn run_the_exchanged_slot(
    name: &str,
    kind: SwapKind,
) -> (UnmountOutcome, Fixture, PathBuf, PathBuf, u64) {
    let fixture: Fixture = fixture(name);
    let slot_path: PathBuf = fixture.expected.canonical_slot.clone();
    let parent_path: PathBuf = slot_path
        .parent()
        .expect("the slot hangs in the worktrees folder")
        .to_path_buf();
    let moved_path: PathBuf = parent_path.join("moved");
    let other_path: PathBuf = fixture.checkout.join("other");
    std::fs::create_dir_all(moved_path.as_path()).expect("the moved folder is made");
    std::fs::create_dir_all(other_path.as_path()).expect("the other folder is made");
    mount_tmpfs("pool/clones/one", slot_path.as_path());
    mount_tmpfs("other/clone", other_path.as_path());
    let slot_file: std::fs::File =
        std::fs::File::open(slot_path.as_path()).expect("the mounted slot opens");
    let parent_file: std::fs::File =
        std::fs::File::open(parent_path.as_path()).expect("the worktrees folder opens");
    let calls_for_reads: super::staging_calls::LiveStagingCalls =
        super::staging_calls::LiveStagingCalls;
    let mount_id: u64 = calls_for_reads
        .mount_id(&slot_file)
        .expect("the clone mount's number reads");
    let parent_mount_id: u64 = calls_for_reads
        .mount_id(&parent_file)
        .expect("the parent's mount number reads");
    let facts: std::fs::Metadata = slot_file.metadata().expect("the slot's metadata reads");
    let table: Vec<MountFacts> = calls_for_reads
        .mount_table()
        .expect("the real mount table reads");
    let canonical_slot: PathBuf = table
        .iter()
        .find(|row| return row.mount_id == mount_id)
        .map(|row| return row.mount_point.clone())
        .expect("the clone mount's row is in the real table");
    let other_id: u64 = {
        let other_file: std::fs::File =
            std::fs::File::open(other_path.as_path()).expect("the other mount opens");
        calls_for_reads
            .mount_id(&other_file)
            .expect("the other mount's number reads")
    };
    let mut expected: ExpectedMount = fixture.expected.clone();
    expected.mount_id = mount_id;
    expected.parent_mount_id = parent_mount_id;
    expected.device = {
        use std::os::unix::fs::MetadataExt;
        facts.dev()
    };
    expected.inode = {
        use std::os::unix::fs::MetadataExt;
        facts.ino()
    };
    expected.canonical_slot = canonical_slot.clone();
    expected.source = String::from("pool/clones/one");
    let calls: SwapAtPreCall = SwapAtPreCall {
        slot_path: slot_path.clone(),
        moved_path: moved_path.clone(),
        other_path: other_path.clone(),
        expected_mount_id: mount_id,
        kind,
        tables_read: std::cell::Cell::new(0),
    };
    let walk = super::slot_walk_calls::LiveSlotWalk;
    let guids = FakeGuids {
        guid: guid(),
    };
    let outcome: UnmountOutcome = unmount_the_clone(&UnmountRequest {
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
    });
    return (outcome, fixture, moved_path, other_path, other_id);
}

/// The real unmount refuses a link at the slot,
/// names what stands there and where the clone is,
/// and the other mount stands.
/// Without `UMOUNT_NOFOLLOW` the kernel follows the link and unmounts it.
#[test]
fn the_slot_link_to_another_mount_is_refused_and_the_other_mount_stands() {
    if !monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::root_namespace_test_support::in_a_root_namespace(
        "CLI_GIT_UNMOUNT_TURN_LINK_ROOT",
        "making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn::tests::the_slot_link_to_another_mount_is_refused_and_the_other_mount_stands",
    ) {
        return;
    }
    let (outcome, _fixture, moved_path, other_path, other_id): (
        UnmountOutcome,
        Fixture,
        PathBuf,
        PathBuf,
        u64,
    ) = run_the_exchanged_slot("unmount-turn-real-link", SwapKind::LinkToOther);
    let other_file: std::fs::File =
        std::fs::File::open(other_path.as_path()).expect("the other mount opens");
    let calls: super::staging_calls::LiveStagingCalls = super::staging_calls::LiveStagingCalls;
    let other_after: u64 = calls
        .mount_id(&other_file)
        .expect("the other mount's number reads");
    assert_eq!(
        other_after, other_id,
        "the other mount stands after the call"
    );
    match &outcome {
        UnmountOutcome::Retained {
            step,
            errno,
            said,
            ..
        } => {
            assert_eq!(step, "unmount", "{outcome:?}");
            assert_eq!(*errno, libc::EINVAL, "{outcome:?}");
            assert!(
                said.contains("Nothing was unmounted"),
                "the turn says nothing was unmounted: {said}"
            );
            assert!(
                said.contains("symbolic link"),
                "the turn says a link stands at the slot: {said}"
            );
            assert!(
                said.contains(&moved_path.display().to_string()),
                "the turn says where the clone's mount is: {said}"
            );
        }
        other => panic!("a link at the slot is refused by the unmount, and this is {other:?}"),
    }
    detach_mount(other_path.as_path());
    detach_mount(moved_path.as_path());
}

/// The real unmount refuses a plain folder the account put at the slot while the clone mount stands elsewhere.
#[test]
fn a_swapped_folder_at_the_slot_is_refused_and_names_what_stands_there() {
    if !monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::root_namespace_test_support::in_a_root_namespace(
        "CLI_GIT_UNMOUNT_TURN_FOLDER_ROOT",
        "making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn::tests::a_swapped_folder_at_the_slot_is_refused_and_names_what_stands_there",
    ) {
        return;
    }
    let (outcome, _fixture, moved_path, other_path, _other_id): (
        UnmountOutcome,
        Fixture,
        PathBuf,
        PathBuf,
        u64,
    ) = run_the_exchanged_slot("unmount-turn-real-folder", SwapKind::FolderOnly);
    match &outcome {
        UnmountOutcome::Retained {
            step,
            errno,
            said,
            ..
        } => {
            assert_eq!(step, "unmount", "{outcome:?}");
            assert_eq!(*errno, libc::EINVAL, "{outcome:?}");
            assert!(
                said.contains("Nothing was unmounted"),
                "the turn says nothing was unmounted: {said}"
            );
            assert!(
                said.contains("a folder"),
                "the turn says a folder stands at the slot: {said}"
            );
            assert!(
                said.contains(&moved_path.display().to_string()),
                "the turn says where the clone's mount is: {said}"
            );
        }
        other => panic!("a swapped folder is refused by the unmount, and this is {other:?}"),
    }
    detach_mount(other_path.as_path());
    detach_mount(moved_path.as_path());
}

/// Another mount on the slot after the table read is caught by the check after the call,
/// never reported as the clone unmounted.
#[test]
fn another_mount_at_the_slot_after_the_read_is_not_reported_as_unmounted() {
    if !monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::root_namespace_test_support::in_a_root_namespace(
        "CLI_GIT_UNMOUNT_TURN_OTHER_ROOT",
        "making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn::tests::another_mount_at_the_slot_after_the_read_is_not_reported_as_unmounted",
    ) {
        return;
    }
    let (outcome, _fixture, moved_path, other_path, _other_id): (
        UnmountOutcome,
        Fixture,
        PathBuf,
        PathBuf,
        u64,
    ) = run_the_exchanged_slot("unmount-turn-real-other", SwapKind::AnotherMount);
    match &outcome {
        UnmountOutcome::Retained {
            step,
            said,
            ..
        } => {
            assert_eq!(step, "post-unmount", "{outcome:?}");
            assert!(
                said.contains("Nothing is reported as unmounted"),
                "the turn refuses the answer it cannot confirm: {said}"
            );
            assert!(
                said.contains(&moved_path.display().to_string()),
                "the turn says where the clone's mount still stands: {said}"
            );
        }
        other => {
            panic!("another mount at the slot is caught after the call, and this is {other:?}")
        }
    }
    detach_mount(other_path.as_path());
    detach_mount(moved_path.as_path());
}
