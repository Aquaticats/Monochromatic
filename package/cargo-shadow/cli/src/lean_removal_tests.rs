//! The tests of the removal primitive:
//! the identity is checked before the move and again before the unlink,
//! a swapped entry is never deleted,
//! nothing reached through a mount below a claimed tree is removed,
//! and a directory this user may not write is made writable first when this user owns it,
//! or left alone and named when it does not.

use std::{
    fs,
    os::unix::fs::{
        MetadataExt,
        PermissionsExt,
    },
    path::{
        Path,
        PathBuf,
    },
};

use rustix::process::geteuid;

use crate::lean_identity::Deadline;
/// What:
/// `TheAnswerAProcessIsGiven` and its install are how a build of the tests says what the kernel answers about a folder,
/// and `AsTheKernelAnswers` is the answer that asks the kernel itself.
/// Why:
/// The control that binds a folder below a claimed tree builds a real mount inside a private mount namespace,
/// and inside it the kernel's own answer is the state under test.
use crate::lean_mounts::{
    TheAnswerAProcessIsGiven,
    install_the_answer_about_mounts_now,
};
use crate::lean_removal::{
    Deleted,
    Item,
    Refusal,
    TrashSweep,
    claim_into_trash,
    delete_claimed,
    delete_claimed_as,
    delete_within,
    empty_trash,
    item_of,
    judged_identity_of_trash_name,
    modes_named,
    widened_mode,
};
/// What:
/// `start_the_same_test_inside_a_namespace` and `this_process_is_the_inner_half` are the re-execution that gives this
/// control a mount namespace of its own.
/// Why:
/// A state that needs a mount is built on a machine where one may be made,
/// and this suite mounts nothing in the namespace this machine's other work sees.
use crate::test_scratch::in_a_private_mount_namespace::{
    start_the_same_test_inside_a_namespace,
    this_process_is_the_inner_half,
};

/// The modes a claimed tree of this issue holds:
/// searchable but not writable,
/// readable but not writable,
/// and closed to its owner altogether.
const CLOSED_MODES: [u32; 3] = [0o500, 0o555, 0o000];

/// How deep below the claimed entry the closed directory sits,
/// one case per depth.
const DEPTHS: [usize; 3] = [1, 2, 3];

use crate::lean_test_support::length_bytes;
use crate::test_scratch::scratch;

/// What:
/// `fn an_entry_on_another_device_than_the_claimed_tree_is_left_and_named()` puts a claimed tree on a device the walk is told is
/// not the tree's,
/// which is what a mount inside a claimed tree looks like,
/// and requires the walk to leave it and name it.
/// Why:
/// A mount inside a claimed tree is somebody else's file system,
/// and a walk that entered it would empty the mount point and lose what the mount holds
/// (Low 8 of the alpha.20 read).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an entry on another device than the claimed tree is left and named', () => { ... });
/// ```
#[test]
fn an_entry_on_another_device_than_the_claimed_tree_is_left_and_named() {
    let root = scratch();
    let tree: PathBuf = root.path().join("tree");
    fs::create_dir_all(tree.join("inner")).expect("tree");
    fs::write(tree.join("inner").join("file"), vec![1_u8; 4096]).expect("file");
    let item: Item = item_of(&tree).expect("identity");
    let claimed: PathBuf = claim_into_trash(&item, &root.path().join("trash"), 1).expect("claim");
    // What: `fs::metadata("/proc").dev()` is the device number of a file system this fixture is not on, which is what a mount
    // inside a claimed tree looks like to the walk.
    // Why: the control needs a device number that is certainly another one, and no mount is made for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const anotherDevice = lstatSync('/proc').dev;
    // ```
    let another_device: u64 = fs::metadata("/proc").expect("the procfs").dev();
    assert_ne!(
        another_device, item.identity.device,
        "the fixture is not on the procfs"
    );
    let outcome = delete_within(&claimed, another_device, geteuid().as_raw(), length_bytes);
    let deleted: Deleted = match outcome {
        Err(Refusal::PartlyRemoved {
            deleted,
            ..
        }) => deleted,
        other => panic!(
            "a claimed tree on another device than the walk's is a partial removal: {other:?}"
        ),
    };
    assert!(
        claimed.join("inner").join("file").exists(),
        "nothing under an entry of another device is removed"
    );
    assert!(
        deleted.remaining.iter().any(|reason| {
            return reason.contains("is on device");
        }),
        "the removal says which entry it left and on which device: {deleted:?}"
    );
    // What: the same claim deleted with its own device is removed whole.
    // Why: the control above proves nothing about the boundary unless the boundary is what stops it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removed = deleteWithin(claimed, item.identity.device, uid, lengthBytes);
    // ```
    let own_device: Result<Deleted, Refusal> = delete_within(
        &claimed,
        item.identity.device,
        geteuid().as_raw(),
        length_bytes,
    );
    assert!(own_device.is_ok(), "{own_device:?}");
    assert!(
        !claimed.exists(),
        "the claimed tree goes when the device is its own"
    );
}

#[test]
fn an_item_is_claimed_and_deleted_and_its_bytes_are_reported() {
    let root = scratch();
    let path: PathBuf = root.path().join("unit");
    fs::create_dir_all(path.join("inner")).expect("directory");
    fs::write(path.join("inner").join("file"), vec![1_u8; 8192]).expect("file");
    let item: Item = item_of(&path).expect("identity");
    let claimed: PathBuf = claim_into_trash(&item, &root.path().join("trash"), 1).expect("claim");
    assert!(!path.exists());
    let deleted: Deleted = delete_claimed(&claimed, item.identity, length_bytes).expect("delete");
    assert!(deleted.bytes >= 8192, "{}", deleted.bytes);
    assert!(
        deleted.modes_added.is_empty(),
        "a writable tree needs no mode change: {deleted:?}"
    );
    assert!(!claimed.exists());
}

#[test]
fn a_path_swapped_for_another_entry_is_not_claimed() {
    let root = scratch();
    let path: PathBuf = root.path().join("unit");
    fs::create_dir_all(&path).expect("directory");
    let item: Item = item_of(&path).expect("identity");
    fs::remove_dir(&path).expect("remove the judged entry");
    fs::create_dir_all(&path).expect("put another entry in its place");
    fs::write(path.join("precious"), b"user data").expect("data");
    let outcome = claim_into_trash(&item, &root.path().join("trash"), 1);
    assert!(
        matches!(outcome, Err(Refusal::Changed { .. })),
        "{outcome:?}"
    );
    assert!(
        path.join("precious").exists(),
        "the other entry stays where it is"
    );
}

#[test]
fn a_claimed_entry_that_changed_before_the_unlink_is_not_deleted() {
    let root = scratch();
    let path: PathBuf = root.path().join("unit");
    fs::create_dir_all(&path).expect("directory");
    let item: Item = item_of(&path).expect("identity");
    let claimed: PathBuf = claim_into_trash(&item, &root.path().join("trash"), 1).expect("claim");
    fs::remove_dir(&claimed).expect("another owner removes it");
    fs::create_dir_all(&claimed).expect("and a different entry takes the name");
    fs::write(claimed.join("precious"), b"user data").expect("data");
    let outcome = delete_claimed(&claimed, item.identity, length_bytes);
    assert!(
        matches!(outcome, Err(Refusal::Changed { .. })),
        "{outcome:?}"
    );
    assert!(claimed.join("precious").exists());
}

#[test]
fn an_item_another_owner_already_removed_is_gone_not_an_error() {
    let root = scratch();
    let path: PathBuf = root.path().join("unit");
    fs::create_dir_all(&path).expect("directory");
    let item: Item = item_of(&path).expect("identity");
    fs::remove_dir(&path).expect("another owner");
    assert!(matches!(
        claim_into_trash(&item, &root.path().join("trash"), 1),
        Err(Refusal::Gone(_))
    ));
}

#[test]
fn a_symbolic_link_is_removed_as_a_link_and_its_target_stays() {
    let root = scratch();
    let target: PathBuf = root.path().join("target-dir");
    fs::create_dir_all(&target).expect("target");
    fs::write(target.join("data"), b"keep").expect("data");
    let link: PathBuf = root.path().join("link");
    std::os::unix::fs::symlink(&target, &link).expect("link");
    let item: Item = item_of(&link).expect("identity");
    let claimed: PathBuf = claim_into_trash(&item, &root.path().join("trash"), 1).expect("claim");
    delete_claimed(&claimed, item.identity, length_bytes).expect("delete");
    assert!(
        target.join("data").exists(),
        "the link's target is untouched"
    );
}

/// What:
/// `fn closed_tree(root: &Path, mode: u32, depth: usize) -> (PathBuf, PathBuf)` builds a tree whose directory at the given
/// depth has the given mode,
/// and returns the tree and that directory's path below it.
/// Why:
/// The cases of unlink failing with `EACCES` are a directory this user may not write,
/// at the top of what the walk enters and below other directories,
/// and one that holds both a file and a directory,
/// so both the unlink and the descent are refused without the mode change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function closedTree(root: string, mode: number, depth: number): [string, string]
/// ```
fn closed_tree(
    root: &Path,
    mode: u32,
    depth: usize,
) -> (PathBuf, PathBuf) {
    let tree: PathBuf = root.join("tree");
    fs::create_dir_all(&tree).expect("tree");
    let mut below: PathBuf = PathBuf::new();
    let mut directory: PathBuf = tree.clone();
    for level in 0..depth {
        below = below.join(format!("level-{level}"));
        directory = tree.join(&below);
        fs::create_dir_all(&directory).expect("directory");
        fs::write(directory.join("file"), b"x").expect("file");
    }
    fs::create_dir_all(directory.join("under")).expect("under");
    fs::write(directory.join("under").join("deep-file"), b"x").expect("deep file");
    fs::set_permissions(&directory, fs::Permissions::from_mode(mode)).expect("mode");
    return (tree, below);
}

#[test]
fn a_claimed_tree_whose_directory_this_user_may_not_write_is_still_removed_whole() {
    for mode in CLOSED_MODES {
        for depth in DEPTHS {
            let root = scratch();
            let (tree, below) = closed_tree(root.path(), mode, depth);
            let item: Item = item_of(&tree).expect("identity");
            let claimed: PathBuf =
                claim_into_trash(&item, &root.path().join("trash"), 1).expect("claim");
            let deleted: Deleted = match delete_claimed(&claimed, item.identity, length_bytes) {
                Ok(deleted) => deleted,
                Err(refusal) => panic!("mode {mode:04o} at depth {depth}: {refusal}"),
            };
            assert!(
                !claimed.exists(),
                "mode {mode:04o} at depth {depth}: the whole tree is gone"
            );
            assert_eq!(
                deleted.modes_added,
                vec![claimed.join(&below)],
                "mode {mode:04o} at depth {depth}: the one directory this removal changed the mode of is named"
            );
            let named: String = modes_named(&deleted.modes_added);
            assert!(
                named.contains("mode changed on 1 directories"),
                "mode {mode:04o} at depth {depth}: {named}"
            );
        }
    }
}

#[test]
fn a_symbolic_link_inside_a_claimed_tree_that_names_a_closed_directory_outside_it_leaves_it_untouched()
 {
    let root = scratch();
    let outside: PathBuf = root.path().join("outside");
    fs::create_dir_all(&outside).expect("outside directory");
    fs::write(outside.join("kept"), b"a person's file").expect("file");
    // Hold the directory itself so cleanup still reaches it after the tree moves.
    let directory = fs::File::open(&outside).expect("hold the fixture directory");
    // Restore exactly the permissions this test took away.
    let original = directory
        .metadata()
        .expect("read the fixture mode")
        .permissions();
    directory
        .set_permissions(fs::Permissions::from_mode(0o500))
        .expect("mode");
    let tree: PathBuf = root.path().join("tree");
    fs::create_dir_all(tree.join("inner")).expect("tree");
    let link: PathBuf = tree.join("inner").join("to-outside");
    std::os::unix::fs::symlink(&outside, &link).expect("link");
    let item: Item = item_of(&tree).expect("identity");
    let claimed: PathBuf = claim_into_trash(&item, &root.path().join("trash"), 1).expect("claim");
    let deleted: Deleted = delete_claimed(&claimed, item.identity, length_bytes).expect("delete");
    assert!(!claimed.exists(), "the claimed tree is gone");
    assert_eq!(
        fs::symlink_metadata(&outside)
            .expect("the outside directory")
            .mode()
            & 0o7777,
        0o500,
        "the mode of a directory outside the claimed tree is as it was"
    );
    assert!(
        outside.join("kept").exists(),
        "what lies outside the claimed tree is untouched"
    );
    assert!(
        deleted.modes_added.is_empty(),
        "nothing outside the claimed tree was made writable: {deleted:?}"
    );
    // Restore write access only after proving the removal left the protected directory alone.
    directory
        .set_permissions(original)
        .expect("restore the fixture mode");
    // An implicit drop would hide a cleanup failure until the next scheduled pass.
    root.close().expect("remove this test's scratch directory");
}

#[test]
fn a_closed_directory_of_another_user_stays_and_the_removal_says_so() {
    // The removal runs as a user id the fixture's directories do not have,
    // which is what a directory of another user looks like to the walk.
    let root = scratch();
    let somebody_else: u32 = geteuid().as_raw() ^ 1;
    let tree: PathBuf = root.path().join("tree");
    fs::create_dir_all(tree.join("mine")).expect("tree");
    fs::write(tree.join("mine").join("file"), b"x").expect("file");
    let theirs: PathBuf = tree.join("theirs");
    fs::create_dir_all(&theirs).expect("their directory");
    fs::write(theirs.join("file"), b"x").expect("file");
    // Hold the directory itself so cleanup still reaches it after the tree moves.
    let directory = fs::File::open(&theirs).expect("hold the fixture directory");
    // Restore exactly the permissions this test took away.
    let original = directory
        .metadata()
        .expect("read the fixture mode")
        .permissions();
    directory
        .set_permissions(fs::Permissions::from_mode(0o500))
        .expect("mode");
    let item: Item = item_of(&tree).expect("identity");
    let claimed: PathBuf = claim_into_trash(&item, &root.path().join("trash"), 1).expect("claim");
    let deleted: Deleted =
        match delete_claimed_as(&claimed, item.identity, somebody_else, length_bytes) {
            Err(Refusal::PartlyRemoved {
                deleted,
                ..
            }) => deleted,
            other => panic!("a directory of another user is a partial removal: {other:?}"),
        };
    assert_eq!(
        fs::symlink_metadata(claimed.join("theirs"))
            .expect("their directory")
            .mode()
            & 0o7777,
        0o500,
        "their mode is not changed"
    );
    assert!(
        claimed.join("theirs").join("file").exists(),
        "what lies under their directory stays"
    );
    assert!(
        !claimed.join("mine").exists(),
        "what this user owns is still removed"
    );
    assert!(
        deleted.modes_added.is_empty(),
        "nothing was made writable: {deleted:?}"
    );
    assert!(
        deleted.remaining.iter().any(|reason| {
            return reason.contains("is owned by uid") && reason.contains("was not changed");
        }),
        "the reason names the owner and says the mode was not changed: {deleted:?}"
    );
    // Restore write access only after proving the removal left the protected directory alone.
    directory
        .set_permissions(original)
        .expect("restore the fixture mode");
    // An implicit drop would hide a cleanup failure until the next scheduled pass.
    root.close().expect("remove this test's scratch directory");
}

#[test]
fn the_display_of_a_partial_removal_says_what_went_and_what_stayed() {
    let refusal: Refusal = Refusal::PartlyRemoved {
        path: PathBuf::from("/base/.cargo-shadow-trash/1-2-0-tree"),
        deleted: Deleted {
            bytes: 4096,
            modes_added: vec![PathBuf::from("/base/.cargo-shadow-trash/1-2-0-tree/closed")],
            remaining: vec![String::from(
                "/base/.cargo-shadow-trash/1-2-0-tree/theirs is owned by uid 70 and the removal runs as uid 1000, so its mode 0500 was not changed",
            )],
        },
    };
    let text: String = refusal.to_string();
    assert!(text.contains("was only partly removed"), "{text}");
    assert!(text.contains("4096 disk bytes are gone"), "{text}");
    assert!(text.contains("mode changed on 1 directories"), "{text}");
    assert!(text.contains("is owned by uid 70"), "{text}");
    assert!(!text.contains("skipped"), "{text}");
}

#[test]
fn a_widened_directory_gets_this_users_read_write_and_search_and_keeps_every_other_bit() {
    for (found, widened) in [
        (0o500, 0o700),
        (0o555, 0o755),
        (0o000, 0o700),
        (0o540, 0o740),
        (0o2750, 0o2750 | 0o700),
        (0o1755, 0o1755),
    ] {
        assert_eq!(widened_mode(found), widened, "mode {found:04o}");
    }
}

/// What:
/// The variable the outer half of the control below sets for the child it starts,
/// so the re-executed test knows which half of itself it is.
/// Why:
/// One name serves this control,
/// because the child is started with `--exact` for exactly one test,
/// so no other test of the same binary ever reads it.
const INSIDE_A_MOUNT_NAMESPACE: &str = "CARGO_SHADOW_LEAN_REMOVAL_MOUNT_NAMESPACE";

/// What:
/// The phrase this control gives the re-execution as what it mounts and why,
/// which the failure lines of `in_a_private_mount_namespace.rs` carry.
/// Why:
/// The reason is a folder of the same file system bound below a claimed tree,
/// and the reader of a log needs to know what the mount was for.
const WHY_A_NAMESPACE: &str =
    "a bind mount of a folder of the same file system below a claimed tree";

/// What:
/// `fn a_folder_bound_below_a_claimed_tree_is_left_and_every_file_of_it_stays()` builds the state of M-1 of the
/// second-pass read of `0.1.5-alpha.32` (issue 6891) on a machine where a mount may be made:
/// a claimed tree with a bind mount of a folder of the same file system below it,
/// the removal run through `delete_claimed`,
/// every file of the bound folder still there afterwards,
/// and the line the removal prints naming what stayed.
/// Why:
/// The walk's only boundary is the device number,
/// and a bind mount of a folder of the same file system carries the tree's own device number,
/// so a walk that tested the device alone deleted a person's folder through the mount point.
/// No control may mount anything in the namespace this machine's other work sees,
/// so the outer half of this test starts the same test again inside a user and mount namespace of its own and the
/// inner half makes the mount there
/// (`src/test_scratch/in_a_private_mount_namespace.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a folder bound below a claimed tree is left and every file of it stays', () => { ... });
/// ```
#[test]
fn a_folder_bound_below_a_claimed_tree_is_left_and_every_file_of_it_stays() {
    if !this_process_is_the_inner_half(INSIDE_A_MOUNT_NAMESPACE) {
        start_the_same_test_inside_a_namespace(INSIDE_A_MOUNT_NAMESPACE, WHY_A_NAMESPACE);
        return;
    }
    // What: `AsTheKernelAnswers` makes every question about a folder this process's own `statx`, inside the namespace the mount
    // was made in.
    // Why: the state under test is a real mount, so the answer has to be the kernel's and not a control's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // installTheAnswerAboutMountsNow('as-the-kernel-answers');
    // ```
    install_the_answer_about_mounts_now(TheAnswerAProcessIsGiven::AsTheKernelAnswers);
    let root = scratch();
    let bound: PathBuf = root.path().join("bound");
    fs::create_dir_all(&bound).expect("the bound folder");
    let a_persons_file: PathBuf = bound.join("a-person's-own-file");
    fs::write(
        &a_persons_file,
        b"a person's own file, which no build makes again",
    )
    .expect("the bound folder's file");
    fs::write(bound.join("and-another"), b"and another")
        .expect("a second file of the bound folder");
    let tree: PathBuf = root.path().join("tree");
    fs::create_dir_all(tree.join("inner")).expect("the tree");
    fs::write(tree.join("inner").join("build-output"), vec![1_u8; 4096])
        .expect("the tree's own file");
    let mount_point: PathBuf = tree.join("mounted");
    fs::create_dir_all(&mount_point).expect("the folder the mount goes on");
    // What: `mount_bind(&bound, &mount_point)` is the kernel's `mount --bind`: it mounts the bound folder at the mount point.
    // Why: it is the state the walk cannot tell from an ordinary directory, because both are on one device.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mountBind(bound, mountPoint);
    // ```
    rustix::mount::mount_bind(&bound, &mount_point)
        .expect("a folder of this file system is bound below the tree");
    // What: the two device numbers are equal, and the mount point shows the bound folder's file, which is the state of the
    // finding: the walk's device test cannot tell this directory from an ordinary one.
    // Why: without them the control would prove nothing about the device the walk tests.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(statSync(mountPoint).dev).toBe(statSync(tree).dev);
    // expect(existsSync(join(mountPoint, "a-person's-own-file"))).toBe(true);
    // ```
    assert_eq!(
        fs::metadata(&mount_point)
            .expect("the mount point's own metadata")
            .dev(),
        fs::metadata(&tree).expect("the tree's own metadata").dev(),
        "a bind mount of a folder of the claimed tree's own file system is on the tree's own device"
    );
    assert!(
        mount_point.join("a-person's-own-file").exists(),
        "the mount point shows what the bound folder holds"
    );
    let item: Item = item_of(&tree).expect("the tree's identity");
    let claimed: PathBuf =
        claim_into_trash(&item, &root.path().join("trash"), 1).expect("the claim");
    let outcome: Result<Deleted, Refusal> = delete_claimed(&claimed, item.identity, length_bytes);
    let deleted: Deleted = match outcome {
        Err(Refusal::PartlyRemoved {
            deleted,
            ..
        }) => deleted,
        other => panic!(
            "a claimed tree with a folder of the same file system bound below it is a partial removal, and this run \
             answered {other:?}; a claim refused with a busy device is a kernel that refuses to rename a directory holding \
             a mount point, where nothing below the mount is reached through it"
        ),
    };
    // What: every file of the bound folder is where it was.
    // Why: this is the property the issue is about: nothing reached through a mount below a claimed tree is removed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(existsSync(aPersonsFile)).toBe(true);
    // ```
    assert!(
        a_persons_file.exists(),
        "the file of the bound folder is still there: {deleted:?}"
    );
    assert!(
        bound.join("and-another").exists(),
        "every file of the bound folder is still there: {deleted:?}"
    );
    // What: what the tree held that the mount does not show is gone, so the walk removed the rest of the tree and not all of
    // nothing.
    // Why: a walk that kept the whole tree would pass the two assertions above and remove far more than this issue asks for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(existsSync(join(claimed, 'inner'))).toBe(false);
    // ```
    assert!(
        !claimed.join("inner").exists(),
        "what the tree held and the mount does not show is removed: {deleted:?}"
    );
    // What: `named` is the path of the mount point as the removal saw it, which is the trash the tree was claimed into.
    // Why: the line the removal prints has to name what stayed, and the path it names is the one under the claim.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = join(claimed, 'mounted');
    // ```
    let named: String = claimed.join("mounted").display().to_string();
    assert!(
        deleted.remaining.iter().any(|reason| {
            return reason.contains(named.as_str()) && reason.contains("is the root of a mount");
        }),
        "the removal's line names {named} and says why it stayed: {deleted:?}"
    );
    // What: `unmount` takes the bind mount away inside this namespace, so the fixture goes as it was found.
    // Why: a mount left on the trash folder would refuse the removal of the scratch folder a test's own `TempDir` makes at the
    // end of its body.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // unmount(join(claimed, 'mounted'));
    // ```
    rustix::mount::unmount(
        claimed.join("mounted"),
        rustix::mount::UnmountFlags::empty(),
    )
    .expect("the bind mount is taken away again");
}

/// What:
/// `fn judged_tree_in_the_trash(root: &Path, trash: &Path, name: &str) -> PathBuf` is a tree claimed into a trash directory the
/// way the tools claim one,
/// holding a file of one file-system block.
/// Why:
/// The sweep's cases are about what a claim leaves behind,
/// so their fixtures are claims and not directories somebody named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function judgedTreeInTheTrash(root: string, trash: string, name: string): string
/// ```
fn judged_tree_in_the_trash(
    root: &Path,
    trash: &Path,
    name: &str,
) -> PathBuf {
    let path: PathBuf = root.join(name);
    fs::create_dir_all(&path).expect("directory");
    fs::write(path.join("file"), vec![4_u8; 4096]).expect("file");
    let item: Item = item_of(&path).expect("identity");
    return claim_into_trash(&item, trash, 1).expect("claim");
}
/// What:
/// `fn spare_time() -> Deadline` is a deadline no fixture of these tests comes near.
/// Why:
/// Every removal and sweep takes the run's deadline,
/// and the cases that are not about it want one the loops never meet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const spareTime = (): Deadline => deadlineAfter(60_000);
/// ```
fn spare_time() -> Deadline {
    return Deadline::after(std::time::Duration::from_secs(60));
}

/// The state a refusal leaves behind is never swept away by the next pass:
/// a claimed entry that another owner swapped for a directory of their own is left in the trash by the check before the unlink,
/// and the sweep that finishes stopped claims must not delete what that check refused.
#[test]
fn a_trash_entry_the_identity_check_refused_is_left_by_the_next_passs_sweep() {
    let root = scratch();
    let trash: PathBuf = root.path().join("trash");
    let path: PathBuf = root.path().join("tree");
    fs::create_dir_all(&path).expect("directory");
    fs::write(
        path.join("judged-file"),
        b"a build artifact that was judged",
    )
    .expect("judged file");
    let item: Item = item_of(&path).expect("identity");
    let claimed: PathBuf = claim_into_trash(&item, &trash, 1).expect("claim");
    fs::remove_dir_all(&claimed).expect("another owner removes the claimed entry");
    fs::create_dir_all(&claimed).expect("and a different entry takes the name");
    fs::write(claimed.join("precious"), b"user data that was never judged").expect("data");
    let refused = delete_claimed(&claimed, item.identity, length_bytes);
    assert!(
        matches!(refused, Err(Refusal::Changed { .. })),
        "{refused:?}"
    );
    let sweep: TrashSweep = empty_trash(&trash, &spare_time());
    assert!(
        claimed.join("precious").exists(),
        "what the check refused is not deleted later without being checked again: {sweep:?}"
    );
    assert!(sweep.bytes == 0, "nothing was freed: {sweep:?}");
    let named: bool = sweep.failures.iter().any(|reason| {
        return reason.contains(&claimed.display().to_string())
            && reason.contains("is not the entry that was judged");
    });
    assert!(named, "the sweep names the entry it left: {sweep:?}");
}

/// An entry in a trash directory whose name records no identity was never claimed by these tools,
/// so the sweep leaves it however old it is and says so.
#[test]
fn a_trash_entry_whose_name_records_no_judgement_is_left() {
    let root = scratch();
    let trash: PathBuf = root.path().join("trash");
    let stranger: PathBuf = trash.join("somebodys-directory");
    fs::create_dir_all(&stranger).expect("a directory this tool did not claim");
    fs::write(
        stranger.join("precious"),
        b"user data that was never judged",
    )
    .expect("data");
    let sweep: TrashSweep = empty_trash(&trash, &spare_time());
    assert!(stranger.join("precious").exists(), "{sweep:?}");
    let named: bool = sweep
        .left
        .iter()
        .any(|line| return line.contains(&stranger.display().to_string()));
    assert!(named, "the sweep names the entry it left: {sweep:?}");
}

/// Use the filesystem's own maximum component length so only the display label can be shortened.
/// The durable identity must still let the next pass finish the original claim.
#[test]
fn a_maximum_length_basename_keeps_the_complete_judgement_after_a_restart() {
    let root = scratch();
    let trash = root.path().join("trash");
    let maximum = rustix::fs::statvfs(root.path())
        .expect("filesystem limits")
        .f_namemax;
    let name = "x".repeat(usize::try_from(maximum).expect("component length"));
    let claimed = judged_tree_in_the_trash(root.path(), &trash, &name);
    let original = item_of(&claimed).expect("identity of the tree after rename");
    assert_eq!(
        judged_identity_of_trash_name(&claimed),
        Some(original.identity)
    );
    assert_ne!(claimed.file_name(), root.path().join(&name).file_name());
    let result = empty_trash(&trash, &spare_time());
    assert!(result.failures.is_empty(), "{result:?}");
    assert_eq!(result.deleted, [claimed.display().to_string()]);
    assert!(!claimed.exists());
}

/// Keep a real claim's device and inode unchanged and replace only the fingerprint.
/// This exercises the mismatch even on a filesystem which does not immediately reuse an inode.
#[test]
fn a_different_fingerprint_alone_keeps_the_entry_on_every_sweep() {
    let root = scratch();
    let trash = root.path().join("trash");
    let label = "original-label-with-hyphens";
    let claimed = judged_tree_in_the_trash(root.path(), &trash, label);
    let name = claimed.file_name().expect("claim").to_str().expect("text");
    let head = name
        .strip_suffix(label)
        .expect("original name")
        .strip_suffix('-')
        .expect("separator");
    let (prefix, digest) = head.rsplit_once('-').expect("fingerprint field");
    let changed_digit = if digest.starts_with('0') { "1" } else { "0" };
    let changed = format!("{changed_digit}{}", &digest[changed_digit.len()..]);
    let swapped = trash.join(format!("{prefix}-{changed}-{label}"));
    let original = item_of(&claimed).expect("live entry").identity;
    let recorded = judged_identity_of_trash_name(&swapped).expect("other valid fingerprint");
    assert_eq!(
        (recorded.device, recorded.inode),
        (original.device, original.inode)
    );
    assert_ne!(original, recorded);
    for broken in [
        "",
        &digest[changed_digit.len()..],
        &format!("{digest}0"),
        &format!("g{digest}"),
    ] {
        let malformed = trash.join(format!("{prefix}-{broken}-{label}"));
        assert_eq!(judged_identity_of_trash_name(&malformed), None, "{broken}");
    }
    fs::rename(&claimed, &swapped).expect("same numbers with a different fingerprint");
    let payload = swapped.join("file");
    let contents = fs::read(&payload).expect("fixture data");
    let outcome = delete_claimed(&swapped, recorded, length_bytes);
    assert!(
        matches!(outcome, Err(Refusal::Changed { .. })),
        "{outcome:?}"
    );
    let result = empty_trash(&trash, &spare_time());
    assert!(result.deleted.is_empty(), "{result:?}");
    assert!(
        result
            .failures
            .iter()
            .any(|failure| return failure.contains("is not the entry that was judged")),
        "{result:?}"
    );
    assert_eq!(fs::read(&payload).expect("retained file"), contents);
}

/// A missing path can safely drop out of a unit.
/// An unreadable path must refuse the unit even if the preceding path was readable.
#[test]
fn the_read_of_a_unit_distinguishes_a_missing_entry_from_a_failed_lookup() {
    let root = scratch();
    let regular = root.path().join("regular");
    let contents = b"keep this unit";
    fs::write(&regular, contents).expect("regular file");
    let readable = item_of(&regular).expect("live entry");
    let mut unit = crate::lean_unit_reader::Unit {
        label: "readable with another path".to_owned(),
        compiler: u64::default(),
        invoked: i64::default(),
        paths: vec![regular.clone(), root.path().join("already-gone")],
        last_use: None,
    };
    assert_eq!(
        crate::lean_unit_removal::items_of_unit(&unit).expect("one path remains"),
        [readable]
    );
    let impossible = regular.join("child-of-a-regular-file");
    unit.paths.push(impossible.clone());
    let refusal = crate::lean_unit_removal::items_of_unit(&unit).expect_err("unreadable member");
    assert!(
        refusal.contains(&impossible.display().to_string()),
        "{refusal}"
    );
    assert_eq!(fs::read(&regular).expect("retained file"), contents);
}

/// A legacy name can still match the current device and inode after another owner has replaced the entry.
/// The next pass must leave it in the trash without trusting those numbers alone.
#[test]
fn a_legacy_claim_matching_the_live_inode_does_not_authorize_the_next_sweep() {
    let root = scratch();
    let trash = root.path().join("trash");
    let original = root.path().join("legacy");
    fs::create_dir_all(&trash).expect("trash directory");
    fs::create_dir_all(&original).expect("directory with a reused identity");
    let item = item_of(&original).expect("live entry");
    let pid = std::process::id();
    let old_name = trash.join(format!(
        "{pid}-{pid}-{pid}-{:x}-{:x}-legacy",
        item.identity.device, item.identity.inode,
    ));
    fs::rename(&original, &old_name).expect("place an entry under a legacy claim");
    let precious = old_name.join("precious");
    let contents = b"not judged by this pass";
    fs::write(&precious, contents).expect("replacement data");
    let result = empty_trash(&trash, &spare_time());
    assert!(precious.is_file(), "{result:?}");
    assert_eq!(fs::read(&precious).expect("retained data"), contents);
    assert!(result.deleted.is_empty(), "{result:?}");
    assert!(
        result.left.contains(&old_name.display().to_string()),
        "{result:?}"
    );
}

/// A claim's name is read back as the identity it was judged at,
/// and a name from anything else is not a claim.
#[test]
fn a_claims_name_carries_the_identity_it_was_judged_at() {
    let root = scratch();
    let trash: PathBuf = root.path().join("trash");
    let path: PathBuf = root.path().join("tree");
    fs::create_dir_all(&path).expect("directory");
    let item: Item = item_of(&path).expect("identity");
    let claimed: PathBuf = claim_into_trash(&item, &trash, 7).expect("claim");
    assert_eq!(judged_identity_of_trash_name(&claimed), Some(item.identity));
    for not_a_claim in [
        "1-2-3-tree",
        "somebodys-directory",
        "1-2-3-zz-1-tree",
        "1-2-3-4-5-",
    ] {
        assert_eq!(
            judged_identity_of_trash_name(&trash.join(not_a_claim)),
            None,
            "{not_a_claim}"
        );
    }
}

/// A sweep with no time left deletes nothing and says it was cut:
/// the trash a killed pass filled may hold thousands of entries,
/// and nothing else bounds the loop.
#[test]
fn a_trash_sweep_with_no_time_left_deletes_nothing_and_says_it_was_cut() {
    let root = scratch();
    let trash: PathBuf = root.path().join("trash");
    let claimed: PathBuf = judged_tree_in_the_trash(root.path(), &trash, "one");
    let cut: TrashSweep = empty_trash(&trash, &Deadline::after(std::time::Duration::ZERO));
    assert!(cut.cut, "{cut:?}");
    assert_eq!(cut.bytes, 0, "{cut:?}");
    assert!(
        claimed.exists(),
        "the claimed entry stays for the next pass"
    );
    let finished: TrashSweep = empty_trash(&trash, &spare_time());
    assert!(!finished.cut, "{finished:?}");
    assert!(finished.failures.is_empty(), "{finished:?}");
    // What: the fixture's file is one block here and not eight, because the build folder this suite runs in is on a file system that
    // compresses a file of one repeated byte, so the bytes a deletion reports are the blocks it really took.
    // Why: the number that matters is that the entry's own bytes were counted at all, never a size the file system chose to store.
    assert!(finished.bytes > 0, "{finished:?}");
    assert!(!claimed.exists());
}
