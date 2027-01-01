//! What:
//!  Controls of the walk from the checkout's opened mount to the mountpoint,
//!  and of the mount placed on the folder that walk opened:
//!  a mountpoint whose whole relative path is its last component,
//!  a missing intermediate component,
//!  the checkout itself as the mountpoint,
//!  and a component that is a symbolic link.
//! Why:
//!  No control on this host may mount a ZFS dataset,
//!  so every refusal the placement answers is held here whole,
//!  and the one state that would place a mount is held as far as the primitive's own refusal:
//!  by then the placement has opened the mountpoint through the checkout's own descriptor,
//!  which is the whole of what a mountpoint one name under the checkout turns on.
//!  A mount that really stands under the checkout after a reboot is the step 19 boot arm's,
//!  `the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::guest_tests::reboot_tests`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = placeTheMount(plan); // { kind: 'mount-failed' } | { kind: 'mountpoint-unusable'; because }
//! ```

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use std::os::unix::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};

/// The dataset these controls state,
/// which no pool holds:
/// the shape the design gives this machine's nested dataset,
/// and a name this control makes up rather than one read from a pool.
const DATASET: &str = "zpcachyos/nosnap/vm-builder-output";

/// The sentence a mountpoint one name under the checkout was refused with before this round's change,
/// copied from the boot arm's own journal line for that state
/// (`package/git-policy/cli/doc/the-step-19-boot-arm-reboots-the-guest-and-boots-the-built-openzfs.md`,
/// "The nested dataset's depth").
const HELD_NO_DESCRIPTOR: &str = "the walk held no descriptor";

/// What:
///  One folder holding this control's own checkout,
///  opened as the walk's own root.
/// Why:
///  every control writes a fixture of its own,
///  so two of them never share one folder,
///  and the checkout is canonicalized before the plan states it,
///  because `open_root` refuses a path it reaches through a link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Fixture { constructor(name: string) { this.checkout = realpath(join(fixture(name), 'checkout')); } }
/// ```
struct Fixture {
    /// The folder this control made,
    /// which it removes when it ends.
    folder: PathBuf,
    /// The checkout the placement walks from,
    /// as its canonical path.
    checkout: PathBuf,
}

impl Fixture {
    /// A folder of this control's own with one checkout inside it.
    fn new(name: &str) -> Fixture {
        let folder: PathBuf = fixture(format!("mount-descendant-placement-{name}").as_str());
        let made: PathBuf = folder.join("checkout");
        std::fs::create_dir_all(made.as_path()).expect("the fixture's checkout is made");
        return Fixture {
            folder,
            checkout: std::fs::canonicalize(made.as_path())
                .expect("the fixture's checkout has a canonical path"),
        };
    }

    /// The plan one case hands the placement,
    /// with this control's checkout and the mountpoint the case names.
    fn plan(
        &self,
        mountpoint: &Path,
    ) -> super::MountPlan {
        return super::MountPlan {
            dataset: String::from(DATASET),
            checkout: self.checkout.clone(),
            mountpoint: mountpoint.to_path_buf(),
            attributes: 0,
        };
    }

    /// Take this control's folder away,
    /// which the fixture's own thread would do at its end as well.
    fn remove(&self) {
        remove(self.folder.as_path());
    }
}

/// What:
///  A mountpoint whose whole relative path is its last component is placed beneath the checkout's own descriptor.
/// Why:
///  the walk to a mountpoint one name under the checkout holds nothing,
///  so the folder the mount is placed on is the descriptor that walk started from,
///  and a placement that answered "the walk held no descriptor" left the dataset unmounted at every boot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = placeTheMount(plan(checkout, join(checkout, 'nested-output')));
/// expect(answer).toEqual({ kind: 'mount-failed', refusal: {/* fsopen's own refusal */} });
/// ```
#[test]
fn a_mountpoint_one_name_under_the_checkout_is_placed_beneath_the_checkouts_own_descriptor() {
    let fixture: Fixture = Fixture::new("one-name");
    let checkout: PathBuf = fixture.checkout.clone();
    let mountpoint: PathBuf = checkout.join("nested-output");
    let answer = super::place_the_mount(&fixture.plan(mountpoint.as_path()));
    let failure = answer.expect_err(
        "this host mounts no ZFS dataset, so the placement reached the primitive's own refusal",
    );
    let said: String = failure.message();
    assert!(
        !said.contains(HELD_NO_DESCRIPTOR),
        "the placement took the checkout's own descriptor for the folder the mount is placed on: {said}"
    );
    assert!(
        matches!(
            failure,
            super::MountPathDescendantFailure::MountFailed { .. }
        ),
        "the placement opened the mountpoint and asked the primitive to mount the dataset: {said}"
    );
    let made: std::fs::Metadata = std::fs::metadata(mountpoint.join(".."))
        .expect("the mountpoint the placement made has a parent");
    let root: std::fs::Metadata =
        std::fs::metadata(checkout.as_path()).expect("the fixture's checkout is there");
    assert_eq!(
        (made.dev(), made.ino()),
        (root.dev(), root.ino()),
        "the mountpoint was made inside the checkout: {}",
        mountpoint.display()
    );
    assert!(
        mountpoint.is_dir(),
        "the missing last component was created as a folder: {}",
        mountpoint.display()
    );
    fixture.remove();
}

/// What:
///  A mountpoint with a missing intermediate component refuses,
///  and the sentence names the component.
/// Why:
///  this mode creates the mountpoint and never a tree above it,
///  so a component above the last one sends a person to the folder that is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(placeTheMount(plan(checkout, join(checkout, 'missing', 'output'))).because).toContain('component 1');
/// ```
#[test]
fn a_missing_intermediate_component_refuses_and_names_the_component() {
    let fixture: Fixture = Fixture::new("missing-intermediate");
    let checkout: PathBuf = fixture.checkout.clone();
    let missing: PathBuf = checkout.join("missing");
    let mountpoint: PathBuf = missing.join("output");
    let answer = super::place_the_mount(&fixture.plan(mountpoint.as_path()));
    let failure = answer.expect_err("no tree above the last component is made");
    let said: String = failure.message();
    assert!(
        matches!(
            failure,
            super::MountPathDescendantFailure::MountpointUnusable { .. }
        ),
        "a missing intermediate component is the walk's own refusal: {said}"
    );
    assert!(
        said.contains("component 1"),
        "the sentence names the component that stopped the walk: {said}"
    );
    assert!(
        said.contains("No such file or directory"),
        "the sentence keeps the system's own answer: {said}"
    );
    assert!(
        !missing.exists(),
        "the mode made no folder above the mountpoint's last component: {}",
        missing.display()
    );
    fixture.remove();
}

/// What:
///  The checkout itself as the mountpoint refuses,
///  and the refusal names that state.
/// Why:
///  a mount on the checkout's own descriptor would hide the checkout the route proved,
///  so the placement answers before it walks anywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(placeTheMount(plan(checkout, checkout)).because).toBe('the mountpoint is the checkout itself');
/// ```
#[test]
fn the_checkout_itself_as_the_mountpoint_refuses() {
    let fixture: Fixture = Fixture::new("checkout-itself");
    let checkout: PathBuf = fixture.checkout.clone();
    let answer = super::place_the_mount(&fixture.plan(checkout.as_path()));
    let failure = answer.expect_err("a mount on the checkout would hide the checkout");
    let said: String = failure.message();
    assert!(
        matches!(
            failure,
            super::MountPathDescendantFailure::MountpointUnusable { .. }
        ),
        "the checkout itself is no mountpoint of this mode: {said}"
    );
    assert!(
        said.contains("the mountpoint is the checkout itself"),
        "the refusal names that state: {said}"
    );
    fixture.remove();
}

/// What:
///  A component that is a symbolic link refuses,
///  and the sentence names the link it did not follow.
/// Why:
///  the walk follows no link at any component,
///  because a link is what an account plants where the walk would otherwise reach another folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// symlink(join(checkout, 'real'), join(checkout, 'linked'));
/// expect(placeTheMount(plan(checkout, join(checkout, 'linked', 'output'))).because).toContain('`linked`');
/// ```
#[test]
fn a_component_that_is_a_symbolic_link_refuses() {
    let fixture: Fixture = Fixture::new("linked");
    let checkout: PathBuf = fixture.checkout.clone();
    let real: PathBuf = checkout.join("real");
    std::fs::create_dir_all(real.as_path()).expect("the fixture's folder the link names");
    std::os::unix::fs::symlink(real.as_path(), checkout.join("linked"))
        .expect("the fixture's link");
    let mountpoint: PathBuf = checkout.join("linked").join("output");
    let answer = super::place_the_mount(&fixture.plan(mountpoint.as_path()));
    let failure = answer.expect_err("the walk follows no link");
    let said: String = failure.message();
    assert!(
        matches!(
            failure,
            super::MountPathDescendantFailure::MountpointUnusable { .. }
        ),
        "a link in the way is the walk's own refusal: {said}"
    );
    assert!(
        said.contains("`linked`"),
        "the sentence names the component that is a link: {said}"
    );
    assert!(
        said.contains("is a link"),
        "the sentence says what that component is: {said}"
    );
    assert!(
        !real.join("output").exists(),
        "nothing was made behind the link: {}",
        real.join("output").display()
    );
    fixture.remove();
}
