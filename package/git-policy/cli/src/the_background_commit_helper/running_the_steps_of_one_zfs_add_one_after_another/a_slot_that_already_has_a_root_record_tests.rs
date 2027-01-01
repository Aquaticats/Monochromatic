//! What:
//!  Check mountable names,
//!  blocked retries,
//!  removals and changes to a recorded parent.
//! Why:
//!  A real repeat add created a clone that the handler could never attach.
//!  Holding the old directory under a second name rules out inode reuse here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! recordParent(); expect(blockage()).toBeUndefined(); recordSlot(); removeSlot(); expect(blockage()).toBeDefined();
//! ```

/// Shared checks for the mount name and the recorded directory.
use super::{RouteFacts, check_the_slot_before_add, why_a_new_folder_cannot_be_recorded};
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::clone_slot_walk_to_the_parent::hold_the_worktrees_parent;
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::slot_identity_store::SlotIdentityStore;
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::slot_identity_store_publication::{publish_parent_identity, publish_slot_identity};
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::clone_folder_identity::CloneFolderIdentity;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;

/// The live pool interface without opening a device.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::{DatasetReader, ListedChild, ReadFailure};
/// A lookup returns the dataset's identity or a specific kernel error.
use monochromatic_zfs_request_to_openzfs_kernel_device::DatasetIdentity;

/// What:
///  Answer only for the candidate clone and never enumerate the pool.
/// Why:
///  Only a proven missing dataset permits the fallback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pool = { identity: name => { assert.equal(name, expected); throw errno; } };
/// ```
struct CloneLookup {
    /// The complete dataset name including the configured parent.
    expected: String,
    /// The distinction between an absent clone and an unreadable one.
    errno: i32,
}

impl DatasetReader for CloneLookup {
    /// Report the requested failure only for the proposed clone.
    fn identity(
        &self,
        dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        // Compare the caller's input with the independently supplied name.
        assert_eq!(dataset, self.expected);
        // Keep the error number so only ENOENT can prove absence.
        return Err(ReadFailure {
            said: String::from("test clone lookup"),
            errno: Some(self.errno),
        });
    }

    /// A sibling cannot prove this name vacant.
    fn next_child(
        &self,
        _parent: &str,
        _cursor: u64,
    ) -> Result<Option<ListedChild>, String> {
        panic!("the fallback must look up the proposed clone by name");
    }
}

/// A vacant worktree path under the test’s own checkout.
fn test_route(
    label: &str,
    slot: &str,
) -> RouteFacts {
    // Use only the test's own checkout and record paths.
    let root = fixture(label);
    let parent = root.join(".claude/worktrees");
    // The parent exists and the requested directory does not.
    std::fs::create_dir_all(&parent).expect("prepare the checkout");
    return RouteFacts {
        common_dir: root.join(".git"),
        git_dir: root.join(".git"),
        destination: parent.join(slot),
        source_root: root,
        slot: String::from(slot),
        checkout_dataset: String::from("tank/main"),
        container_dataset: String::from("tank/clones"),
        pool: String::from("tank"),
    };
}

/// What:
///  Exercise the fresh add's choice for a legal dataset name which the handler cannot mount.
/// Why:
///  A timestamp containing an uppercase T left a locked registration and an unmounted clone on a real boot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(freshAdd('releaseT1', missing)).toDecline('lowercase ASCII');
/// ```
#[test]
fn an_unmountable_name_needs_a_proven_vacant_slot_before_ordinary_git_can_use_it() {
    let slot = "releaseT1";
    let route = test_route("add-refused-by-the-mount-handlers-name-rule", slot);
    // The wrapper must reject the managed route even though OpenZFS accepts the name.
    let pool = CloneLookup {
        expected: format!("tank/clones/{slot}"),
        errno: libc::ENOENT,
    };
    // Borrow the test inputs so the checks can inspect them again.
    let decline = check_the_slot_before_add(&route, &pool, false)
        .expect("the name is available for ordinary Git")
        .expect("a name the mount handler refuses must never create a clone");
    // The reason must name the rejected component and explain the accepted spelling.
    let line = decline.line();
    assert!(
        line.contains(slot) && line.contains("lowercase ASCII"),
        "{line}"
    );
    // A decline must leave the slot and the checkout's records untouched.
    assert!(!route.destination.exists() && !route.common_dir.exists());
}

/// A clone accepted by OpenZFS can still be rejected by the handler.
/// Exercise the other characters the add's dataset check allows.
#[test]
fn only_names_the_handler_can_mount_may_resume_as_managed_clones() {
    // Keep the dataset lookup unable to prove absence during a retry.
    let mut route = test_route("add-held-name-check", "topic-2");
    let pool = CloneLookup {
        expected: String::new(),
        errno: libc::EIO,
    };
    // A legal name with a binding must reach its own resume checks.
    assert!(
        check_the_slot_before_add(&route, &pool, true)
            .expect("the handler accepts the recorded name")
            .is_none()
    );
    // Each spelling is legal in a dataset. None is a mountable slot.
    for name in [
        "Topic",
        "releaseT1",
        "topic_2",
        "topic.2",
        "topic:2",
        "-topic",
        "topic-",
    ] {
        // Only the proposed slot changes. The parent and device stay the same.
        route.slot = String::from(name);
        route.destination = route.worktrees_parent().join(name);
        // An old binding prevents the fallback even if no folder is visible.
        let Err(blocked) = check_the_slot_before_add(&route, &pool, true) else {
            panic!("a binding for {name} must stay protected");
        };
        let message = blocked.message;
        assert!(
            message.contains(name) && message.contains("binding") && message.contains("doctor"),
            "{message}"
        );
        assert!(!route.destination.exists());
    }
}

/// Neither a failed pool read nor a pre-existing path is permission to use ordinary Git.
#[test]
fn a_name_refusal_keeps_the_pool_and_folder_checks() {
    // The uppercase name alone is insufficient for a decline.
    let route = test_route("add-name-without-vacancy", "Release");
    let unknown = CloneLookup {
        expected: String::from("tank/clones/Release"),
        errno: libc::EIO,
    };
    // A failed probe must identify the missing proof.
    let Err(unreadable) = check_the_slot_before_add(&route, &unknown, false) else {
        panic!("an unreadable dataset must stop both routes");
    };
    assert!(
        unreadable.message.contains("could not be checked"),
        "{}",
        unreadable.message
    );
    // Even an empty directory could be a mount point whose dataset is offline.
    std::fs::create_dir(&route.destination).expect("occupy the path");
    let vacant = CloneLookup {
        errno: libc::ENOENT,
        ..unknown
    };
    let Err(occupied) = check_the_slot_before_add(&route, &vacant, false) else {
        panic!("an occupied path must stop both routes");
    };
    assert!(
        occupied.message.contains("is occupied"),
        "{}",
        occupied.message
    );
    assert!(route.destination.is_dir() && !route.common_dir.exists());
}

/// The same name after a successful removal needs the fallback before the add claims a new identity.
#[test]
fn a_previous_slots_identity_keeps_a_fresh_add_off_the_clone_route() {
    let root = fixture("add-after-the-old-slot-was-removed");
    let parent = root.join(".claude/worktrees");
    std::fs::create_dir_all(&parent).expect("prepare the checkout");
    let folder = root.join("identities");
    let name = "event-live";
    let reason = || {
        return why_a_new_folder_cannot_be_recorded(&root, name, SlotIdentityStore::open(&folder));
    };
    assert!(
        reason().is_some(),
        "a missing store cannot serve a new mount"
    );
    std::fs::create_dir(&folder).expect("make the store");
    assert!(reason().is_some(), "no parent is recorded yet");
    let current = hold_the_worktrees_parent(&root).expect("open the parent");
    publish_parent_identity(&folder, &current.identity, &current.identity)
        .expect("record the parent");
    assert_eq!(reason(), None, "a new slot is the handler's to record");
    let slot = parent.join(name);
    std::fs::create_dir(&slot).expect("the original slot");
    let opened = std::fs::File::open(&slot).expect("open this slot");
    let identity = CloneFolderIdentity::capture(&opened).expect("the old folder identity");
    publish_slot_identity(&folder, name, &identity, &current.identity)
        .expect("record the old directory");
    std::fs::remove_dir(&slot).expect("remove the old folder as removal does");
    let before = std::fs::read(folder.join(name)).expect("read the slot's bytes");
    let message = reason().expect("a new add must decline this recorded name");
    assert!(
        message.contains(name) && message.contains("new worktree name"),
        "{message}"
    );
    assert_eq!(
        before,
        std::fs::read(folder.join(name)).expect("read the record again")
    );
    assert!(!slot.exists(), "the check creates no replacement folder");
    std::fs::write(folder.join(name), "a damaged record").expect("damage the disposable copy");
    assert!(
        reason().is_some(),
        "an unreadable record is no permission to attach"
    );
    std::fs::rename(&parent, root.join("old-parent")).expect("move the parent away");
    assert!(reason().is_some(), "the parent cannot be walked");
    std::fs::create_dir(&parent).expect("a replacement under the same name");
    let moved = reason().expect("the replacement parent cannot be used");
    assert!(
        moved.contains("inode") && moved.contains("doctor"),
        "{moved}"
    );
}

/// A pool that holds the proposed clone's dataset.
struct CloneStands;

impl DatasetReader for CloneStands {
    /// Answer that the dataset is there.
    fn identity(
        &self,
        _dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        return Ok(DatasetIdentity {
            stats: monochromatic_zfs_request_to_openzfs_kernel_device::DmuObjsetStats {
                dds_num_clones: 0,
                dds_creation_txg: 1,
                dds_guid: 1,
                dds_type: 2,
                dds_is_snapshot: 0,
                dds_inconsistent: 0,
                dds_redacted: 0,
                dds_origin: [0; 256],
                dds_flags: 0,
            },
            properties: monochromatic_zfs_request_to_openzfs_kernel_device::NvList::new(),
        });
    }

    /// The fallback looks the dataset up by name.
    fn next_child(
        &self,
        _parent: &str,
        _cursor: u64,
    ) -> Result<Option<ListedChild>, String> {
        panic!("the fallback must look up the proposed clone by name");
    }
}

/// A standing dataset of the slot's name keeps ordinary Git away from the slot,
/// unless it is the copy an add set aside,
/// which holds the dataset's name and no worktree.
#[test]
fn a_set_aside_clone_of_the_slot_does_not_keep_ordinary_git_away() {
    use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
    use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::record_naming;
    use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::given_up_clone_records::{
        given_up_folder,
        given_up_key,
    };
    use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::write_binding;
    let route = test_route("add-beside-a-set-aside-clone", "topic");
    assert!(
        super::the_fallback_for_an_unused_slot(&route, &CloneStands, String::from("why")).is_err(),
        "a clone nothing accounts for keeps the slot"
    );
    let mut record = record_naming(
        Phase::Settling,
        route.destination.as_path(),
        route.common_dir.join("worktrees").join("topic").as_path(),
        Some(b"gitdir: /fixture/.git/worktrees/topic\n".to_vec()),
    );
    record.clone_dataset = route.clone_dataset();
    let key = given_up_key(
        record
            .clone_guid
            .expect("a settling record names its clone"),
    );
    let folder = given_up_folder(route.common_dir.as_path()).join(key.as_str());
    std::fs::create_dir_all(folder.as_path()).expect("the copy's record folder");
    let held = std::fs::File::open(folder.as_path()).expect("the folder opens");
    write_binding(&held, key.as_str(), &record).expect("the binding writes");
    assert!(
        super::the_fallback_for_an_unused_slot(&route, &CloneStands, String::from("why"))
            .expect("the set-aside copy holds no worktree")
            .is_some()
    );
}
