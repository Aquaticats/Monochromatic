//! What:
//!  Controls for the later sweep's reading of a record.
//! Why:
//!  A sweep is a non-binding pass:
//!  an absent,
//!  void or unrecorded record unmounts nothing and reports which it found,
//!  and an empty folder on the cache's own mount is empty rather than a mount to take down.
//!  The unmount itself needs a mount and is proved in the guest.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(finishAStagedUnmount(sweep).word).toBe('empty');
//! ```

use super::{
    SweepOutcome,
    finish_a_staged_unmount,
};
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_identity::StagedFolderIdentity;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record::write_record;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record_text::StagedFolderRecord;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_unmount_recovery_outcome::{
    RecoveryOutcome,
    StagedSweep,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_call_words::{
    StagingCall,
    StagingCallRefusal,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_calls_contract::StagingCalls;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_calls_control::RecordingCalls;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::staging_folder_name;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_record::UserCachePin;
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;
use std::time::Duration;

/// What:
///  How long a control waits for the holder of its own it has just killed,
///  as a `Duration` (the sibling a reader might expect is a plain count of seconds,
///  `u64`).
/// Why:
///  The holder is a `sleep` this control started and ended,
///  so the wait presents no risk of its own,
///  and the bound only keeps a holder the kernel holds from holding the control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_CHILD_ENDS_WITHIN = 30_000; // ms
/// ```
const A_CHILD_ENDS_WITHIN: Duration = Duration::from_secs(30);

/// The GUID the fixtures use.
fn guid() -> DatasetGuid {
    return DatasetGuid::parse("808").expect("the fixture GUID parses");
}

/// The source in the current boot's staging record.
const RECORDED_CLONE: &str = "pool/clones/one";

/// A cache fixture with a staging folder and one record of this boot.
fn fixture(name: &str) -> (std::path::PathBuf, std::fs::File, UserCachePin) {
    let root: PathBuf = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_root().join(name);
    std::fs::create_dir_all(root.as_path()).expect("the fixture cache is made");
    let folder_path: PathBuf = root.join(staging_folder_name(guid()));
    std::fs::create_dir_all(folder_path.as_path()).expect("the fixture folder is made");
    let cache: std::fs::File =
        std::fs::File::open(root.as_path()).expect("the fixture cache opens");
    let folder: std::fs::File =
        std::fs::File::open(folder_path.as_path()).expect("the fixture folder opens");
    let record: StagedFolderRecord = StagedFolderRecord {
        component: staging_folder_name(guid()),
        dataset: String::from(RECORDED_CLONE),
        guid: guid(),
        identity: StagedFolderIdentity::of(&folder).expect("the fixture identity is read"),
        handle_type: 1,
        handle: vec![1, 2, 3],
        nonce: String::from("0123456789abcdef0123456789abcdef"),
        namespace_device: 7,
        namespace_inode: 9,
        boot: String::from("this-boot"),
    };
    write_record(&cache, &record).expect("the record is written");
    let pin: UserCachePin = UserCachePin {
        source: String::from("pool/cache"),
        root_inode: cache
            .metadata()
            .expect("the cache's metadata is read")
            .ino(),
        device: 1,
    };
    return (root, cache, pin);
}

/// An absent record is reported and nothing is unmounted.
#[test]
fn an_absent_record_is_reported() {
    let root: PathBuf = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_root().join("sweep-absent");
    std::fs::create_dir_all(root.as_path()).expect("the fixture cache is made");
    let cache: std::fs::File =
        std::fs::File::open(root.as_path()).expect("the fixture cache opens");
    let pin: UserCachePin = UserCachePin {
        source: String::from("pool/cache"),
        root_inode: cache
            .metadata()
            .expect("the cache's metadata is read")
            .ino(),
        device: 1,
    };
    let calls = RecordingCalls::default();
    let sweep = StagedSweep {
        cache: &cache,
        cache_path: root.as_path(),
        guid: guid(),
        boot: "this-boot",
        pin: &pin,
        calls: &calls,
    };
    let outcome: SweepOutcome = finish_a_staged_unmount(&sweep);
    assert_eq!(outcome.word(), "not-current");
    assert!(!calls.ran(crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_call_words::StagingCall::Unmount));
}

/// A record from another boot is void and its handle is not opened.
#[test]
fn another_boots_record_is_void() {
    let (root, cache, pin) = fixture("sweep-other-boot");
    let mut record: StagedFolderRecord =
        crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record::read_record_text(&cache, guid())
            .expect("the record is read")
            .map(|text| {
                return crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record_text::record_from_text(
                    text.as_str(),
                    guid(),
                )
                .expect("the record parses");
            })
            .expect("the record is there");
    record.boot = String::from("an-older-boot");
    write_record(&cache, &record).expect("the older record is written");
    let calls = RecordingCalls::default();
    let sweep = StagedSweep {
        cache: &cache,
        cache_path: root.as_path(),
        guid: guid(),
        boot: "this-boot",
        pin: &pin,
        calls: &calls,
    };
    let outcome: SweepOutcome = finish_a_staged_unmount(&sweep);
    assert_eq!(outcome.word(), "not-current");
    assert!(!calls.ran(crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_call_words::StagingCall::OpenHandle));
}

/// A current record is read,
/// and the pin is the next check before any unmount.
#[test]
fn a_current_record_reaches_the_pin_before_any_unmount() {
    let (root, cache, pin) = fixture("sweep-empty");
    let folder_path: PathBuf = root.join(staging_folder_name(guid()));
    let folder: std::fs::File =
        std::fs::File::open(folder_path.as_path()).expect("the fixture folder opens");
    let calls = RecordingCalls::default();
    *calls.open_handle.borrow_mut() = Some(Ok(folder));
    calls.mount_ids.borrow_mut().extend([7, 7, 7]);
    let sweep = StagedSweep {
        cache: &cache,
        cache_path: root.as_path(),
        guid: guid(),
        boot: "this-boot",
        pin: &pin,
        calls: &calls,
    };
    let outcome: SweepOutcome = finish_a_staged_unmount(&sweep);
    assert_eq!(outcome.word(), "empty", "{outcome:?}");
    assert!(!calls.ran(crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_call_words::StagingCall::Unmount));
}

/// A current record whose folder path a mount row names is not empty,
/// even though the handle reopens the folder on the cache mount.
#[test]
fn a_current_record_with_a_row_is_not_empty() {
    let (root, cache, pin) = fixture("sweep-row");
    let folder_path: PathBuf = root.join(staging_folder_name(guid()));
    let folder: std::fs::File =
        std::fs::File::open(folder_path.as_path()).expect("the fixture folder opens");
    let calls = RecordingCalls::default();
    *calls.open_handle.borrow_mut() = Some(Ok(folder));
    calls.mount_ids.borrow_mut().extend([7, 7]);
    *calls.table.borrow_mut() = vec![crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts {
        mount_id: 51,
        parent_id: 7,
        root: PathBuf::from("/"),
        optional_fields: Vec::new(),
        mount_point: folder_path.clone(),
        filesystem_type: String::from("zfs"),
        source: String::from("tmpfs"),
        mount_options: Vec::new(),
        super_options: Vec::new(),
    }];
    let sweep = StagedSweep {
        cache: &cache,
        cache_path: root.as_path(),
        guid: guid(),
        boot: "this-boot",
        pin: &pin,
        calls: &calls,
    };
    let outcome: SweepOutcome = finish_a_staged_unmount(&sweep);
    assert_ne!(
        outcome.word(),
        "empty",
        "a row at the folder path is not an empty folder: {outcome:?}"
    );
}

/// What:
///  A holder inside the staged mount makes the unmount answer `EBUSY`,
///  and the same call succeeds once the holder ends.
/// Why:
///  The busy answer must be the kernel's,
/// not a timed guess,
///  so the test starts its own holder and ends it between the two calls.
///  The mounts live in the user and mount namespace the control is re-run in,
///  so the host's table is never touched.
#[test]
fn a_holder_makes_the_staged_unmount_busy_then_it_succeeds() {
    let test: &str = "making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_unmount::tests::a_holder_makes_the_staged_unmount_busy_then_it_succeeds";
    if !in_a_mount_namespace("STAGED_UNMOUNT_BUSY_INSIDE", test) {
        return;
    }
    let root: PathBuf = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_root().join("staged-unmount-busy");
    let cache_path: PathBuf = root.join("cache");
    let staging: PathBuf = cache_path.join(staging_folder_name(guid()));
    let clone_path: PathBuf = root.join("clone");
    std::fs::create_dir_all(staging.as_path()).expect("the staging folder is made");
    std::fs::create_dir_all(clone_path.as_path()).expect("the clone folder is made");
    let cache: std::fs::File = std::fs::File::open(cache_path.as_path()).expect("the cache opens");
    let folder: std::fs::File =
        std::fs::File::open(staging.as_path()).expect("the staging folder opens");
    bind_staging(staging.as_path());
    let clone: std::fs::File = mount_a_tmpfs(clone_path.as_path());
    move_mount_onto(clone_path.as_path(), staging.as_path());
    // The descriptor on the moved mount would pin it, which is the EBUSY the design says to release first.
    drop(clone);
    // `folder` was opened before the bind and is therefore on the cache mount, which is the held descriptor the design
    // gives the unmount; a fresh open of the path would land on the moved mount and pin it.
    let mut holder: std::process::Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(std::process::Command::new("sh").args([
            "-c",
            format!("cd {} && exec sleep 60", staging.display()).as_str(),
        ]))
        .expect("the holder starts");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while std::time::Instant::now() < deadline {
        if std::fs::read_link(format!("/proc/{}/cwd", holder.id())).ok()
            == std::fs::canonicalize(staging.as_path()).ok()
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let busy = crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_unmount_held::unmount_the_staged_mount(
        &crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_unmount_held::HeldUnmount {
            cache: &cache,
            folder: &folder,
            name: staging_folder_name(guid()).as_str(),
            clone_source: "tmpfs",
            calls: &crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_calls::LiveStagingCalls,
        },
    );
    assert!(
        matches!(busy, crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_unmount_held::HeldOutcome::Retained { ref step, errno: libc::EBUSY, .. } if step == "unmount"),
        "the holder forces EBUSY: {busy:?}"
    );
    let _ = holder.kill();
    let _ = wait_within(holder, A_CHILD_ENDS_WITHIN);
    let free = crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_unmount_held::unmount_the_staged_mount(
        &crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_unmount_held::HeldUnmount {
            cache: &cache,
            folder: &folder,
            name: staging_folder_name(guid()).as_str(),
            clone_source: "tmpfs",
            calls: &crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_calls::LiveStagingCalls,
        },
    );
    assert!(
        matches!(
            free,
            crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_unmount_held::HeldOutcome::Unmounted { .. }
        ),
        "the unmount succeeds after the holder ends: {free:?}"
    );
}

/// Bind one staging folder onto itself for the old staged-mount scene.
fn bind_staging(staging: &std::path::Path) {
    use std::os::unix::ffi::OsStrExt;
    let at = std::ffi::CString::new(staging.as_os_str().as_bytes()).expect("a path holds no NUL");
    // SAFETY: the path outlives the call and the namespace is a private mount namespace.
    let bound: libc::c_int = unsafe {
        libc::mount(
            at.as_ptr(),
            at.as_ptr(),
            std::ptr::null(),
            libc::MS_BIND,
            std::ptr::null(),
        )
    };
    assert_eq!(
        bound,
        0,
        "the fixture folder binds: {}",
        std::io::Error::last_os_error()
    );
}

/// Move one mount from its path onto another mount's path.
fn move_mount_onto(
    from: &std::path::Path,
    to: &std::path::Path,
) {
    use std::os::unix::ffi::OsStrExt;
    let from_text =
        std::ffi::CString::new(from.as_os_str().as_bytes()).expect("a path holds no NUL");
    let to_text = std::ffi::CString::new(to.as_os_str().as_bytes()).expect("a path holds no NUL");
    // SAFETY: both paths outlive the call and name entries of this private mount namespace.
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
        "the tmpfs moves onto the bind: {}",
        std::io::Error::last_os_error()
    );
}

/// Mount a fresh tmpfs at one fixture folder and answer a descriptor on it.
fn mount_a_tmpfs(target: &std::path::Path) -> std::fs::File {
    use std::os::unix::ffi::OsStrExt;
    let at = std::ffi::CString::new(target.as_os_str().as_bytes()).expect("a path holds no NUL");
    let kind = std::ffi::CString::new("tmpfs").expect("no NUL in a type");
    let data =
        std::ffi::CString::new("size=64k,nr_inodes=16,mode=0700").expect("no NUL in an option");
    // SAFETY: every pointer is this call's own and outlives it.
    let mounted: libc::c_int = unsafe {
        libc::mount(
            kind.as_ptr(),
            at.as_ptr(),
            kind.as_ptr(),
            libc::MS_NOSUID | libc::MS_NODEV,
            data.as_ptr().cast::<libc::c_void>(),
        )
    };
    assert_eq!(
        mounted,
        0,
        "the fixture tmpfs mounts: {}",
        std::io::Error::last_os_error()
    );
    return std::fs::File::open(target).expect("the mounted folder opens");
}

/// Whether this run is the inner half of a private user and mount namespace,
/// and the re-execution that makes it one.
/// Why:
///  A bind and a mount need both namespaces,
///  and the file-ownership helper unshares only the user one.
fn in_a_mount_namespace(
    variable: &str,
    test: &str,
) -> bool {
    if std::env::var_os(variable).is_some() {
        return true;
    }
    // The inner half is this test binary in a mount namespace of its own, and its pass is this control's assertion.
    let environment: [(&str, &std::ffi::OsStr); 1] = [(variable, std::ffi::OsStr::new("1"))];
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::passed(monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
        exact_test: test,
        environment: environment.as_slice(),
        running_program: Some(monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ProgramRunningTheTest {
            program: "unshare",
            arguments_before_the_test_binary: &[
                "--user",
                "--map-root-user",
                "--mount",
                "--propagation",
                "private",
            ],
        }),
        ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
    });
    return false;
}

/// One mount row of one arm's scripting.
fn row(
    mount_id: u64,
    parent: u64,
    root: &std::path::Path,
    folder_path: &std::path::Path,
    source: &str,
) -> crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts{
    return crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts {
        mount_id,
        parent_id: parent,
        root: root.to_path_buf(),
        optional_fields: Vec::new(),
        mount_point: folder_path.to_path_buf(),
        filesystem_type: String::from("zfs"),
        source: String::from(source),
        mount_options: Vec::new(),
        super_options: Vec::new(),
    };
}

/// What:
///  A control's sweep over one fixture,
///  with the folder's own name read through the calls it scripts.
/// Why:
///  The branch the recovery takes is the mount the kernel lands on at the folder's name,
///  so a control scripts that read rather than a row list it picked itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sweep = sweepOf({ root: root, cache: cache, pin: pin, calls: calls });
/// ```
fn sweep_of<'a>(
    root: &'a std::path::Path,
    cache: &'a std::fs::File,
    pin: &'a UserCachePin,
    calls: &'a RecordingCalls,
) -> StagedSweep<'a> {
    return StagedSweep {
        cache,
        cache_path: root,
        guid: guid(),
        boot: "this-boot",
        pin,
        calls,
    };
}

/// The pin the fixture's own cache reads.
fn the_fixture_pin(cache: &std::fs::File) -> UserCachePin {
    let facts = crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin::cache_mount_facts(cache)
        .expect("the cache row reads");
    return UserCachePin {
        source: facts.source.clone(),
        root_inode: cache.metadata().expect("the cache metadata reads").ino(),
        device: 1,
    };
}

/// A mount with this clone's name can still be a subtree or a different filesystem.
#[derive(Clone, Copy)]
struct AtTheSlot<'a> {
    source: &'a str,
    filesystem: &'a str,
    root: &'a str,
}

/// The only single row that can pass the request to the ordinary unmount.
const RETURNED: AtTheSlot<'static> = AtTheSlot {
    source: RECORDED_CLONE,
    filesystem: "zfs",
    root: "/",
};

/// What:
///  Recover a current record with nothing mounted over its staging folder.
/// Why:
///  The same empty folder can accompany a completed unmount or a clone returned to its slot.
///  Keep the folder reads identical and vary only what the slot's mount table shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recoverEmptyStage({ name, rows, unreadable });
/// ```
fn recover_empty_stage(
    name: &str,
    rows: &[AtTheSlot<'_>],
    unreadable: bool,
) -> RecoveryOutcome {
    let (root, cache, _pin) = fixture(name);
    let pin = the_fixture_pin(&cache);
    let calls = RecordingCalls::default();
    let held = std::fs::File::open(root.join(staging_folder_name(guid())).as_path())
        .expect("the staged folder opens");
    *calls.open_handle.borrow_mut() = Some(Ok(held));
    let at_the_name = std::fs::File::open(root.as_path()).expect("the fixture cache opens");
    calls.open_by_name.borrow_mut().push_back(Ok(at_the_name));
    let cache_row = crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin::cache_mount_facts(&cache)
        .expect("the cache row reads");
    let cache_id = cache_row.mount_id;
    // The cache, the folder and its parent all answer on the same mount.
    calls
        .mount_ids
        .borrow_mut()
        .extend([cache_id, cache_id, cache_id]);
    calls.facts_by_id.borrow_mut().push((cache_id, cache_row));
    let slot = root.join("slot");
    let mut mount = cache_id;
    for standing in rows {
        mount += 1;
        let mut facts = row(
            mount,
            cache_id,
            std::path::Path::new(standing.root),
            slot.as_path(),
            standing.source,
        );
        facts.filesystem_type = String::from(standing.filesystem);
        calls.table.borrow_mut().push(facts);
    }
    if unreadable {
        *calls.table_refusal.borrow_mut() = Some(StagingCallRefusal {
            call: StagingCall::MountTable,
            errno: libc::EIO,
            detail: String::from("the slot table is unreadable"),
        });
    }
    let outcome = crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_unmount_recovery::recover_a_staged_unmount(
        &sweep_of(root.as_path(), &cache, &pin, &calls),
        slot.as_path(),
        calls.mount_id,
    );
    assert!(!calls.ran(StagingCall::Unmount));
    return outcome;
}

#[test]
fn a_finished_state_is_finished_by_the_next_run() {
    assert_eq!(
        recover_empty_stage("recover-finished", &[], false),
        RecoveryOutcome::Finished {
            mount_id: RecordingCalls::default().mount_id,
        }
    );
}

#[test]
fn a_clone_returned_to_its_slot_needs_the_ordinary_unmount_even_with_a_current_record() {
    assert_eq!(
        recover_empty_stage("recover-returned", &[RETURNED], false),
        RecoveryOutcome::NotStaged
    );
}

#[test]
fn a_foreign_or_covered_slot_never_earns_an_unmount_receipt() {
    let foreign = AtTheSlot {
        source: "pool/other",
        ..RETURNED
    };
    let subtree = AtTheSlot {
        root: "/part",
        ..RETURNED
    };
    let another_disk = AtTheSlot {
        filesystem: "ext4",
        ..RETURNED
    };
    for (name, rows) in [
        ("recover-foreign-slot", &[foreign][..]),
        ("recover-covered-slot", &[RETURNED, foreign][..]),
        ("recover-stacked-slot", &[RETURNED, RETURNED][..]),
        ("recover-bound-subtree", &[subtree][..]),
        ("recover-same-source-other-filesystem", &[another_disk][..]),
    ] {
        let answer = recover_empty_stage(name, rows, false);
        assert!(
            matches!(answer, RecoveryOutcome::Refused { .. }),
            "{answer:?}"
        );
    }
}

#[test]
fn a_slot_whose_table_cannot_be_read_never_earns_an_unmount_receipt() {
    let answer = recover_empty_stage("recover-unreadable-slot", &[], true);
    let RecoveryOutcome::Refused {
        said,
        ..
    } = answer
    else {
        panic!("the unreadable table must stop the unmount: {answer:?}");
    };
    assert!(said.contains("slot table is unreadable"), "{said}");
}

/// What:
///  A mount of something else at the folder refuses rather than being taken for the clone.
/// Why:
///  The recovery unmounts what the folder's name lands on only when that mount is the clone or the cache's own bind,
///  so a filesystem the account put there is reported instead of taken down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(recoverAStagedUnmount(sweep, slot, 41).step).toBe('pre-call-check');
/// ```
#[test]
fn a_foreign_mount_refuses_recovery() {
    let (root, cache, _pin) = fixture("recover-foreign");
    let pin = the_fixture_pin(&cache);
    let calls = RecordingCalls::default();
    let held = std::fs::File::open(root.join(staging_folder_name(guid())).as_path())
        .expect("the staged folder opens");
    *calls.open_handle.borrow_mut() = Some(Ok(held));
    let at_the_name = std::fs::File::open(root.as_path()).expect("the fixture cache opens");
    calls.open_by_name.borrow_mut().push_back(Ok(at_the_name));
    // The cache's row, then the folder's own, whose mount is the foreign one.
    calls.mount_ids.borrow_mut().extend([7, 51, 7]);
    let cache_row = crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin::cache_mount_facts(&cache)
        .expect("the cache row reads");
    calls.facts_by_id.borrow_mut().push((7, cache_row));
    let folder_path: PathBuf = root.join(staging_folder_name(guid()));
    let mut foreign = row(
        51,
        7,
        std::path::Path::new("/"),
        folder_path.as_path(),
        "foreign",
    );
    foreign.filesystem_type = String::from("tmpfs");
    calls.facts_by_id.borrow_mut().push((51, foreign));
    let outcome = crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_unmount_recovery::recover_a_staged_unmount(
        &sweep_of(root.as_path(), &cache, &pin, &calls),
        root.join("slot").as_path(),
        41,
    );
    assert!(
        matches!(outcome, crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_unmount_recovery_outcome::RecoveryOutcome::Refused { ref step, .. } if step == "pre-call-check"),
        "{outcome:?}"
    );
    assert!(!calls.ran(crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_call_words::StagingCall::Unmount));
}

/// What:
///  A bind left over an empty folder with the clone gone is unbound and finished.
/// Why:
///  An interrupted removal that had already put its clone back leaves the bind standing,
///  and the next turn binds that folder again,
///  so the leftover is taken down and the folder is proved empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(calls.ran('unmount')).toBe(true);
/// ```
#[test]
fn a_leftover_bind_is_unbound_and_finished() {
    let (root, cache, _pin) = fixture("recover-bind");
    let pin = the_fixture_pin(&cache);
    let calls = RecordingCalls::default();
    let held = std::fs::File::open(root.join(staging_folder_name(guid())).as_path())
        .expect("the staged folder opens");
    *calls.open_handle.borrow_mut() = Some(Ok(held));
    let folder_path: PathBuf = root.join(staging_folder_name(guid()));
    let source: String = crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin::cache_mount_facts(&cache)
        .expect("the cache's row reads")
        .source;
    let cache_row = crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin::cache_mount_facts(&cache)
        .expect("the cache row reads");
    calls.facts_by_id.borrow_mut().push((7, cache_row));
    calls.facts_by_id.borrow_mut().push((
        52,
        row(
            52,
            7,
            folder_path.as_path(),
            folder_path.as_path(),
            source.as_str(),
        ),
    ));
    let at_the_name = std::fs::File::open(root.as_path()).expect("the fixture cache opens");
    let after_the_call = std::fs::File::open(root.as_path()).expect("the fixture cache opens");
    calls.open_by_name.borrow_mut().push_back(Ok(at_the_name));
    calls
        .open_by_name
        .borrow_mut()
        .push_back(Ok(after_the_call));
    // The cache's row, the bind's own two reads, and then the transition check's two reads once the bind is gone.
    calls.mount_ids.borrow_mut().extend([7, 52, 7, 7, 7]);
    let outcome = crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_unmount_recovery::recover_a_staged_unmount(
        &sweep_of(root.as_path(), &cache, &pin, &calls),
        root.join("slot").as_path(),
        41,
    );
    assert_eq!(
        outcome,
        crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_unmount_recovery_outcome::RecoveryOutcome::Finished {
            mount_id: 41
        },
        "{outcome:?}"
    );
    assert!(calls.ran(crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_call_words::StagingCall::Unmount));
}

/// What:
///  A record of another boot with a mount standing on the folder names the boot reader.
/// Why:
///  The removal's own sentence prints the receipt's step word and nothing else,
///  so a step that only said `staging-folder` left a person no way to learn which
///  reader of the record answered instead,
///  and the next run's ordinary turn opened the folder by name and refused there
///  (issue 6673).
///  A folder something stands on is a staged state whatever the record says,
///  so the answer names the reader and the boot it read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(recoverAStagedUnmount(sweep, slot, 0).step).toBe('staged-record-another-boot');
/// ```
#[test]
fn a_mounted_folder_with_a_record_of_another_boot_names_the_boot_reader() {
    let (root, cache, _pin) = fixture("recover-another-boot");
    let mut record: StagedFolderRecord =
        crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record::read_record_text(&cache, guid())
            .expect("the record is read")
            .map(|text| {
                return crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record_text::record_from_text(
                    text.as_str(),
                    guid(),
                )
                .expect("the record parses");
            })
            .expect("the record is there");
    record.boot = String::from("an-older-boot");
    write_record(&cache, &record).expect("the older record is written");
    let pin = the_fixture_pin(&cache);
    let calls = RecordingCalls::default();
    let folder_path: PathBuf = root.join(staging_folder_name(guid()));
    let at_the_name = std::fs::File::open(root.as_path()).expect("the fixture cache opens");
    calls.open_by_name.borrow_mut().push_back(Ok(at_the_name));
    calls.mount_ids.borrow_mut().extend([7, 51, 7]);
    calls.facts_by_id.borrow_mut().push((
        7,
        crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin::cache_mount_facts(&cache)
            .expect("the cache row reads"),
    ));
    calls.facts_by_id.borrow_mut().push((
        51,
        row(
            51,
            7,
            std::path::Path::new("/"),
            folder_path.as_path(),
            "pool/clones/one",
        ),
    ));
    let outcome = crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_unmount_recovery::recover_a_staged_unmount(
        &sweep_of(root.as_path(), &cache, &pin, &calls),
        root.join("slot").as_path(),
        0,
    );
    let crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_unmount_recovery_outcome::RecoveryOutcome::Refused {
        step,
        said,
    } = outcome
    else {
        panic!("the recovery names the reader that refused: {outcome:?}");
    };
    assert_eq!(step, "staged-record-another-boot", "{said}");
    assert!(
        said.contains("an-older-boot"),
        "the refusal says which boot the record names: {said}"
    );
    assert!(!calls.ran(crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_call_words::StagingCall::Unmount));
}

/// What:
///  The same record with nothing standing on the folder leaves the turn as it was.
/// Why:
///  A folder nothing stands on is nothing staged,
///  and the ordinary turn owes it the same read as before the reader's word was added,
///  so the refusal above is about a mount standing there and not about the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(recoverAStagedUnmount(sweep, slot, 0)).toEqual({ kind: 'not-staged' });
/// ```
#[test]
fn a_record_of_another_boot_with_nothing_standing_is_still_nothing_staged() {
    let (root, cache, _pin) = fixture("recover-another-boot-nothing-staged");
    let mut record: StagedFolderRecord =
        crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record::read_record_text(&cache, guid())
            .expect("the record is read")
            .map(|text| {
                return crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record_text::record_from_text(
                    text.as_str(),
                    guid(),
                )
                .expect("the record parses");
            })
            .expect("the record is there");
    record.boot = String::from("an-older-boot");
    write_record(&cache, &record).expect("the older record is written");
    let pin = the_fixture_pin(&cache);
    let calls = RecordingCalls::default();
    let at_the_name = std::fs::File::open(root.as_path()).expect("the fixture cache opens");
    calls.open_by_name.borrow_mut().push_back(Ok(at_the_name));
    calls.mount_ids.borrow_mut().extend([7, 7]);
    let outcome = crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_unmount_recovery::recover_a_staged_unmount(
        &sweep_of(root.as_path(), &cache, &pin, &calls),
        root.join("slot").as_path(),
        0,
    );
    assert_eq!(
        outcome,
        crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_unmount_recovery_outcome::RecoveryOutcome::NotStaged,
        "{outcome:?}"
    );
    assert!(!calls.ran(crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_call_words::StagingCall::Unmount));
}

/// What:
///  A clone standing on the folder is unmounted there whatever number its own mount carries.
/// Why:
///  A moved mount keeps the number it was given,
///  so the clone's number can be lower than the bind's:
///  guest arm 1 measured `id 310 parent 322` for the clone over `id 322 parent 72` for the bind,
///  and a read that ordered the folder's rows by number answered the bind while the clone stood on it.
///  The turn then reported a mount number the clone never had,
///  and nothing proved the folder empty (issue 6673).
///  The branch is decided by the mount the kernel lands on,
///  which is the same read the two unmount calls make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(recoverAStagedUnmount(sweep, slot, 41)).toEqual({ kind: 'finished', mountId: 310 });
/// ```
#[test]
fn a_moved_clones_mount_is_taken_even_when_its_number_is_the_lower_one() {
    let (root, cache, _pin) = fixture("recover-moved-clone");
    let pin = the_fixture_pin(&cache);
    let calls = RecordingCalls::default();
    let folder_path: PathBuf = root.join(staging_folder_name(guid()));
    let held = std::fs::File::open(folder_path.as_path()).expect("the staged folder opens");
    *calls.open_handle.borrow_mut() = Some(Ok(held));
    let cache_row = crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin::cache_mount_facts(&cache)
        .expect("the cache row reads");
    let cache_source: String = cache_row.source.clone();
    calls.facts_by_id.borrow_mut().push((7, cache_row));
    // The two rows guest arm 1 printed: the clone stands on the bind, and the bind was made after the clone was
    // mounted at its slot, so the clone's number is the lower of the two.
    calls.facts_by_id.borrow_mut().push((
        322,
        row(
            322,
            7,
            folder_path.as_path(),
            folder_path.as_path(),
            cache_source.as_str(),
        ),
    ));
    calls.facts_by_id.borrow_mut().push((
        310,
        row(
            310,
            322,
            std::path::Path::new("/"),
            folder_path.as_path(),
            "pool/clones/one",
        ),
    ));
    calls.table.borrow_mut().extend([
        row(
            322,
            7,
            folder_path.as_path(),
            folder_path.as_path(),
            cache_source.as_str(),
        ),
        row(
            310,
            322,
            std::path::Path::new("/"),
            folder_path.as_path(),
            "pool/clones/one",
        ),
    ]);
    // Every step that opens the folder by name takes a descriptor of it: the branch's read, the pair's three
    // topmost reads, and the transition check's own read.
    for _step in 0..5 {
        let opened = std::fs::File::open(root.as_path()).expect("the fixture cache opens");
        calls.open_by_name.borrow_mut().push_back(Ok(opened));
    }
    // The cache's row, then what the name lands on before each call and after the last one.
    calls
        .mount_ids
        .borrow_mut()
        .extend([7, 310, 7, 310, 322, 7, 7, 7]);
    let outcome = crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_unmount_recovery::recover_a_staged_unmount(
        &sweep_of(root.as_path(), &cache, &pin, &calls),
        root.join("slot").as_path(),
        41,
    );
    assert_eq!(
        outcome,
        crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_unmount_recovery_outcome::RecoveryOutcome::Finished {
            mount_id: 310
        },
        "the clone's own mount number is the answer, not the slot's: {outcome:?}"
    );
    assert!(calls.ran(crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_call_words::StagingCall::Unmount));
}
