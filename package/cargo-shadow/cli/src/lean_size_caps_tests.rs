//! The tests of mechanism E:
//! a profile directory over its cap loses its oldest entries until it fits,
//! one under its cap loses nothing,
//! and an entry within the grace period is never evicted.

use std::{
    fs,
    os::unix::fs::MetadataExt,
    path::{
        Path,
        PathBuf,
    },
    time::Duration,
};

use crate::lean_identity::Deadline;
use crate::lean_mounts::{
    TheAnswerAProcessIsGiven,
    install_the_answer_about_mounts_now,
};
use crate::lean_size_caps::SizeCap;
use crate::lean_sizes::tree_bytes;
use crate::lean_test_support::{
    DAY,
    HOUR,
    NOW,
    add_incremental,
    add_old_unit,
    length_bytes,
    make_profile,
    real_environment,
};
use crate::lean_unit_removal::{
    ProfileOutcome,
    apply_removals,
};
use crate::test_scratch::in_a_private_mount_namespace::{
    start_the_same_test_inside_a_namespace,
    this_process_is_the_inner_half,
};
use crate::test_scratch::scratch;

/// The grace period of these tests.
const GRACE: i64 = DAY;

/// Applies a cap to a profile directory for real.
fn cap(
    profile: &std::path::Path,
    cap_bytes: u64,
) -> ProfileOutcome {
    let planner: SizeCap = SizeCap {
        cap_bytes,
        grace_seconds: GRACE,
        deadline: Deadline::after(Duration::from_secs(60)),
        count_bytes: length_bytes,
    };
    let mut log: Vec<String> = Vec::new();
    return apply_removals(
        profile,
        &planner,
        &real_environment(),
        NOW,
        false,
        &Deadline::after(Duration::from_secs(60)),
        &mut log,
    );
}

#[test]
fn the_oldest_entries_go_first_until_the_directory_fits() {
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    let oldest: Vec<PathBuf> = add_old_unit(&profile, "a", "00000000000000a1", 7, NOW - 30 * DAY);
    let middle: Vec<PathBuf> = add_old_unit(&profile, "b", "00000000000000b2", 7, NOW - 20 * DAY);
    let newest: Vec<PathBuf> = add_old_unit(&profile, "c", "00000000000000c3", 7, NOW - 10 * DAY);
    let mut two_units: u64 = 0;
    for path in middle.iter().chain(newest.iter()) {
        two_units += tree_bytes(
            path,
            &Deadline::after(Duration::from_secs(60)),
            length_bytes,
        )
        .bytes;
    }
    // The cap fits the two newer units exactly,
    // so the oldest must go and nothing more.
    let outcome: ProfileOutcome = cap(&profile, two_units);
    assert_eq!(outcome.units, 1, "{outcome:?}");
    assert!(oldest.iter().all(|path| {
        return !path.exists();
    }));
    assert!(middle.iter().all(|path| {
        return path.exists();
    }));
    assert!(newest.iter().all(|path| {
        return path.exists();
    }));
}

#[test]
fn a_directory_under_its_cap_loses_nothing() {
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    let only: Vec<PathBuf> = add_old_unit(&profile, "a", "00000000000000a1", 7, NOW - 30 * DAY);
    let outcome: ProfileOutcome = cap(&profile, 10_000_000);
    assert_eq!((outcome.units, outcome.incremental), (0, 0));
    assert!(only.iter().all(|path| {
        return path.exists();
    }));
}

#[test]
fn an_entry_within_the_grace_period_is_never_evicted_even_over_the_cap() {
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    let fresh: Vec<PathBuf> = add_old_unit(&profile, "a", "00000000000000a1", 7, NOW - HOUR);
    let fresh_incremental: PathBuf = add_incremental(&profile, "a-1", NOW - HOUR);
    let outcome: ProfileOutcome = cap(&profile, 1);
    assert_eq!((outcome.units, outcome.incremental), (0, 0));
    assert!(fresh.iter().all(|path| {
        return path.exists();
    }));
    assert!(fresh_incremental.exists());
}

#[test]
fn old_incremental_state_is_evicted_with_the_units_by_age() {
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    let unit: Vec<PathBuf> = add_old_unit(&profile, "a", "00000000000000a1", 7, NOW - 5 * DAY);
    let old_incremental: PathBuf = add_incremental(&profile, "a-1", NOW - 40 * DAY);
    let mut unit_bytes: u64 = 0;
    for path in &unit {
        unit_bytes += tree_bytes(
            path,
            &Deadline::after(Duration::from_secs(60)),
            length_bytes,
        )
        .bytes;
    }
    // The cap fits the unit exactly and not the incremental directory beside it.
    let outcome: ProfileOutcome = cap(&profile, unit_bytes);
    assert_eq!(outcome.incremental, 1, "{outcome:?}");
    assert!(!old_incremental.exists());
    assert!(unit.iter().all(|path| {
        return path.exists();
    }));
}

/// What:
/// The variable that says this process is the inner half of the control,
/// which is the half that makes the mounts.
/// Why:
/// It stands outside the test so the child that runs inside the namespace,
/// where `--exact` starts only the named test,
/// inherits one name and not a copy of it.
const INSIDE_A_MOUNT_NAMESPACE: &str = "CARGO_SHADOW_LEAN_SIZE_CAP_MOUNT_NAMESPACE";

/// What:
/// The phrase this control gives the re-execution as what it mounts and why,
/// which the failure lines of `in_a_private_mount_namespace.rs` carry.
/// Why:
/// The reader of a log needs to know what the mount was for,
/// and this control mounts two things below one unit.
const WHY_A_NAMESPACE: &str = "a folder of the same file system bound below a unit of a profile directory, and a tmpfs beside it";

/// What:
/// The bytes this control writes into each of the two folders it mounts below the unit.
/// Why:
/// The cap below fits the units' own files and not these,
/// so a measured figure that counts either of them crosses it.
const MEGABYTE: u64 = 1024 * 1024;

/// What:
/// `fn a_mount_below_a_unit_is_counted_neither_by_the_size_cap_nor_by_its_figure()` builds the state of L-1 of the
/// second-pass read of `0.1.5-alpha.33`
/// (issue 6895),
/// on a machine where a mount may be made:
/// a profile directory with an older unit past its grace period and a newer unit that holds a bind mount of a folder and a
/// tmpfs below it,
/// the two folders those mounts go on made before either unit is measured,
/// and a cap the units' own files stay under,
/// and requires the pass to remove nothing.
/// Why:
/// The walk that measures a profile directory entered every directory below a unit with no device comparison and no mount
/// question,
/// so the figure said "over the cap" on what a mount showed and the cap evicted the older unit on a figure that was not the
/// profile directory's.
/// The bind mount carries the unit's own device number,
/// so only the kernel's own answer finds it;
/// the tmpfs carries another device number,
/// which is the arm an older kernel's device comparison finds when the kernel cannot answer the mount question.
/// No control may mount anything in the namespace this machine's other work sees,
/// so the outer half of this test starts the same test again inside a user and mount namespace of its own and the inner half
/// makes the mounts there
/// (`src/test_scratch/in_a_private_mount_namespace.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a mount below a unit is counted neither by the size cap nor by its figure', () => { ... });
/// ```
#[test]
fn a_mount_below_a_unit_is_counted_neither_by_the_size_cap_nor_by_its_figure() {
    if !this_process_is_the_inner_half(INSIDE_A_MOUNT_NAMESPACE) {
        start_the_same_test_inside_a_namespace(INSIDE_A_MOUNT_NAMESPACE, WHY_A_NAMESPACE);
        return;
    }
    // What: `AsTheKernelAnswers` makes every question about a folder this process's own `statx`, inside the namespace the mounts
    // were made in.
    // Why: the state under test is a real mount, so the answer has to be the kernel's and not a control's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // installTheAnswerAboutMountsNow('as-the-kernel-answers');
    // ```
    install_the_answer_about_mounts_now(TheAnswerAProcessIsGiven::AsTheKernelAnswers);
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    let older: Vec<PathBuf> = add_old_unit(&profile, "a", "00000000000000a1", 7, NOW - 30 * DAY);
    let newer: Vec<PathBuf> = add_old_unit(&profile, "b", "00000000000000b2", 7, NOW - HOUR);
    // What: `unit_folder` is the build directory the fixture wrote for the newer unit, `profile/build/<package>-<hash>`, and
    // `mount_point` and `tmpfs_folder` are the two folders below it that the mounts go on.
    // Why: both folders are made before either unit is measured, because a directory's size follows its entries on ZFS and on
    // btrfs, so a figure taken before they exist is smaller than the unit the pass then measures, and the cap below would sit
    // between those two figures and remove the older unit on that difference alone (issue 6903).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // The unit's own folder is the build directory the fixture wrote, `profile/build/<pkg>-<hash>`.
    // const unitFolder = newer[1];
    // const mountPoint = join(unitFolder, 'bound-below-the-unit'); mkdirSync(mountPoint);
    // const tmpfsFolder = join(unitFolder, 'a-tmpfs-below-the-unit'); mkdirSync(tmpfsFolder);
    // ```
    let unit_folder: &Path = newer.get(1).expect("the unit's build folder").as_path();
    let mount_point: PathBuf = unit_folder.join("bound-below-the-unit");
    fs::create_dir_all(&mount_point).expect("the folder the bind mount goes on");
    let tmpfs_folder: PathBuf = unit_folder.join("a-tmpfs-below-the-unit");
    fs::create_dir_all(&tmpfs_folder).expect("the folder the tmpfs goes on");
    // What: `own_bytes` is every byte of both units as the walk counts them with no mount anywhere below the profile directory,
    // the two folders the mounts go on included, and the cap is one byte over it.
    // Why: the cap has to fit the units' own files and nothing else, so it is measured once the fixture is the shape the pass will
    // meet and before either mount exists: a figure taken on a shape the pass never sees is the figure of nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ownBytes = older.concat(newer).reduce((sum, path) => sum + treeBytes(path, deadline, lengthBytes).bytes, 0);
    // const capBytes = ownBytes + 1;
    // ```
    let deadline: Deadline = Deadline::after(Duration::from_secs(60));
    let mut own_bytes: u64 = 0;
    for path in older.iter().chain(newer.iter()) {
        own_bytes += tree_bytes(path, &deadline, length_bytes).bytes;
    }
    // What: `bound` is a folder of this file system holding a byte for every one of `MEGABYTE`, it is bound on `mount_point`,
    // and a tmpfs is mounted on `tmpfs_folder`, both of them inside the newer unit.
    // Why: the bind mount is the state the finding is about, and the tmpfs is an entry of another device number, which is the arm
    // the device comparison finds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bound = join(root, 'bound'); mkdirSync(bound); writeFileSync(join(bound, 'a-large-file'), Buffer.alloc(MEGABYTE));
    // mountBind(bound, mountPoint);
    // ```
    let bound: PathBuf = root.path().join("bound");
    fs::create_dir_all(&bound).expect("the bound folder");
    fs::write(bound.join("a-large-file"), vec![3_u8; MEGABYTE as usize])
        .expect("the bound folder's file");
    rustix::mount::mount_bind(&bound, &mount_point)
        .expect("a folder of this file system is bound below the unit");
    mount_a_tmpfs(&tmpfs_folder);
    fs::write(
        tmpfs_folder.join("a-large-file"),
        vec![5_u8; MEGABYTE as usize],
    )
    .expect("the tmpfs's file");
    // What: the mount point carries the unit's own device number and shows the bound folder's file, which is the state the
    // finding is about; the tmpfs carries another one.
    // Why: without the first, the control would prove nothing about a mount the device comparison cannot find, and without the
    // second it would prove nothing about the entry the device comparison does find.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(statSync(mountPoint).dev).toBe(statSync(unitFolder).dev);
    // expect(existsSync(join(mountPoint, 'a-large-file'))).toBe(true);
    // expect(statSync(tmpfsFolder).dev).not.toBe(statSync(unitFolder).dev);
    // ```
    assert_eq!(
        fs::metadata(&mount_point)
            .expect("the mount point's own metadata")
            .dev(),
        fs::metadata(unit_folder)
            .expect("the unit folder's own metadata")
            .dev(),
        "a bind mount of a folder of the unit's own file system is on the unit's own device"
    );
    assert!(
        mount_point.join("a-large-file").exists(),
        "the mount point shows what the bound folder holds"
    );
    assert_ne!(
        fs::metadata(&tmpfs_folder)
            .expect("the tmpfs's own metadata")
            .dev(),
        fs::metadata(unit_folder)
            .expect("the unit folder's own metadata")
            .dev(),
        "a tmpfs mounted below the unit is on another device than the unit"
    );
    let outcome: ProfileOutcome = cap(&profile, own_bytes + 1);
    // What: nothing is removed, and every file of both units is where it was.
    // Why: the units' own bytes are under the cap, so a pass that removes anything removed it on what a mount showed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(outcome.units).toBe(0); expect(older.concat(newer).every((path) => existsSync(path))).toBe(true);
    // ```
    assert_eq!(
        outcome.units,
        0,
        "the units' own {} bytes are under a cap of {} bytes, and the pass removed {} unit(s): {outcome:?}",
        own_bytes,
        own_bytes + 1,
        outcome.units
    );
    assert!(
        older.iter().chain(newer.iter()).all(|path| {
            return path.exists();
        }),
        "every path of both units is where it was: {outcome:?}"
    );
    assert!(
        mount_point.join("a-large-file").exists(),
        "the bound folder's file is still there: {outcome:?}"
    );
    assert!(
        tmpfs_folder.join("a-large-file").exists(),
        "the tmpfs's file is still there: {outcome:?}"
    );
    // What: `unmount` takes the two mounts away inside this namespace, so the fixture goes as it was found.
    // Why: a mount left on the folder a test's own `TempDir` removes at the end of its body would refuse that removal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // unmount(tmpfsFolder); unmount(mountPoint);
    // ```
    rustix::mount::unmount(&tmpfs_folder, rustix::mount::UnmountFlags::empty())
        .expect("the tmpfs is taken away again");
    rustix::mount::unmount(&mount_point, rustix::mount::UnmountFlags::empty())
        .expect("the bind mount is taken away again");
}

/// What:
/// `fn mount_a_tmpfs(folder: &Path)` mounts one tmpfs at a folder,
/// with the options the kernel gives a tmpfs nobody sized.
/// Why:
/// The device comparison of the measuring walk is the arm this state is about,
/// and a tmpfs is a file system of another device number,
/// which a bind mount of the unit's own file system is not.
/// It is called only inside the namespace this control was re-executed in,
/// where this process is root and may mount,
/// and the mount lives in that namespace alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountATmpfs(folder: string): void; // throws when the mount is refused
/// ```
fn mount_a_tmpfs(folder: &Path) {
    // What: `rustix::mount::mount` is the kernel's `mount`: the file-system type, the folder it goes on, the same type again, its
    // flags, and its options.
    // Why: it is the safe wrapper this crate already depends on in its tests, so no raw pointer is written here.
    let mounted: Result<(), rustix::io::Errno> = rustix::mount::mount(
        "tmpfs",
        folder,
        "tmpfs",
        rustix::mount::MountFlags::empty(),
        None::<&std::ffi::CStr>,
    );
    assert!(
        mounted.is_ok(),
        "a tmpfs is mounted at {}: {:?}",
        folder.display(),
        mounted.err()
    );
}
