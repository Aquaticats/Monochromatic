//! What:
//!  The fixed names,
//!  paths,
//!  bounds and marker lines of the checkout boot guest driver.
//! Why:
//!  The TypeScript `fixture.ts`,
//!  `layout.ts` and `migration-layout-names.ts`
//!  hold one answer for every arm;
//!  one Rust module keeps the scripts and tests on the same words.

/// The guest name a run uses when the command line names none.
pub const DEFAULT_GUEST_NAME: &str = "zfs-step19-arms";

/// The log folder below the CLI package's target folder when no flag names one.
pub const DEFAULT_LOG_FOLDER: &str = "target/step19-guest-logs";

/// The label the whole-run lifecycle prints in its lines.
pub const DRIVER_LABEL: &str = "zfs step 19 guest";

/// Where the crate is unpacked and built inside the guest.
pub const CRATE_DIRECTORY: &str = "/opt/git-policy-cli-step19";

/// The environment variable every arm reads so a stray run refuses.
pub const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_STEP19_GUEST";

/// The `PATH` the guest's OpenZFS 2.4.4 userspace needs.
pub const OPEN_ZFS_PATH: &str = "/opt/openzfs-2.4.4/sbin:/opt/openzfs-2.4.4/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin";

/// The folder the guest's OpenZFS 2.4.4 tools live in.
pub const OPEN_ZFS_SBIN: &str = "/opt/openzfs-2.4.4/sbin";

/// The library folder the guest's OpenZFS 2.4.4 userspace needs.
pub const OPEN_ZFS_LIBRARY: &str = "/opt/openzfs-2.4.4/lib";

/// The folder OpenZFS 2.4.4 was built in.
pub const OPEN_ZFS_SOURCE: &str = "/root/zfs-2.4.4";

/// The folder every arm builds inside the guest's root disk.
pub const FIXTURE_ROOT: &str = "/var/lib/zfs-step19-fixture";

/// The pool the boot arms build.
pub const POOL: &str = "zfsstep19";

/// The checkout dataset mounted at the checkout path.
pub const CHECKOUT_DATASET: &str = "zfsstep19/ROOT/home/monochromatic-git-checkout";

/// The unmounted clone container beside the checkout.
pub const CONTAINER_DATASET: &str =
    "zfsstep19/ROOT/home/monochromatic-git-worktree-clone-datasets";

/// The dataset whose mountpoint lies inside the checkout.
pub const NESTED_DATASET: &str = "zfsstep19/ROOT/home/vm-builder-output";

/// The checkout path the pool serves.
pub const CHECKOUT_PATH: &str =
    "/var/lib/zfs-step19-fixture/home-underlay/monochromatic-git-checkout";

/// The folder the checkout path falls through to while unmounted.
pub const UNDERLAY: &str = "/var/lib/zfs-step19-fixture/home-underlay";

/// The folder the immutable entry's arm protects.
pub const UNDERLAY_ENTRY_FOLDER: &str = "/var/lib/covered-entry-arm";

/// The nested dataset's mountpoint inside the checkout.
pub const NESTED_MOUNTPOINT: &str =
    "/var/lib/zfs-step19-fixture/home-underlay/monochromatic-git-checkout/package/vm-builder/cli/output";

/// The short word the nested dataset's unit name carries.
pub const NESTED_SLUG: &str = "output";

/// The second nested dataset whose mountpoint is a direct child.
pub const DIRECT_CHILD_DATASET: &str = "zfsstep19/ROOT/home/nested-output";

/// The direct child dataset's mountpoint.
pub const DIRECT_CHILD_MOUNTPOINT: &str =
    "/var/lib/zfs-step19-fixture/home-underlay/monochromatic-git-checkout/nested-output";

/// The short word the direct child dataset's unit name carries.
pub const DIRECT_CHILD_SLUG: &str = "direct-output";

/// The key provider the guest's boot arm requires.
pub const KEY_UNIT: &str = "zfs-key-provider-stand-in.service";

/// The slot one managed clone stands at.
pub const SLOT: &str = "one";

/// The ZED history event name the installed program stands under.
pub const ZED_HISTORY_EVENT_NAME: &str = "history_event-mount_git_worktree_clone_datasets";

/// The root-owned program every unit line starts.
pub const INSTALLED_PROGRAM: &str =
    "/usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets";

/// The release binary inside the guest's build.
pub const RELEASE_BINARY: &str =
    "/opt/git-policy-cli-step19/package/git-policy/cli/target/release/monochromatic-git-policy-cli";

/// The library test binary's own working folder.
pub const CRATE_PACKAGE: &str = "/opt/git-policy-cli-step19/package/git-policy/cli";

/// The boot unit plan test's exact name.
pub const BOOT_TEST: &str = "the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::guest_tests::the_plan_parses_and_reports_the_owner_s_order_in_a_guest";

/// The boot arm test's exact name.
pub const REBOOT_TEST: &str = "the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::guest_tests::reboot_tests::the_plan_the_setup_writes_orders_a_real_boot_in_a_guest";

/// The immutable entry arm's exact test name.
pub const UNDERLAY_TEST: &str = "the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_dataset_the_checkout_sits_on::underlay_entry_verdict::guest_tests::the_verdict_reads_a_real_immutable_folder_in_a_guest";

/// The expected unit markers.
pub const EXPECTED_UNIT_MARKERS: &[&str] = &[
    "STEP19-GUEST verified=/etc/systemd/system/reconcile-git-worktree-clone-mounts.service",
    "STEP19-GUEST propagation-pair-offline-limit=",
    "STEP19-GUEST verified=/etc/systemd/system/git-worktree-nested-output-mount.service",
    "STEP19-GUEST gate-orders-and-bounds-read",
    "STEP19-GUEST drop-ins-read",
    "STEP19-GUEST nested-unit-orders-after-the-gate",
    "STEP19-GUEST plan-written-parsed-and-removed",
];

/// The expected immutable entry markers.
pub const EXPECTED_UNDERLAY_MARKERS: &[&str] = &[
    "STEP19-UNDERLAY plain verdict=unprotected same-device-as-parent=true immutable=false attributes-reported=true",
    "STEP19-UNDERLAY flagged verdict=protected same-device-as-parent=true immutable=true attributes-reported=true",
    "STEP19-UNDERLAY mounted verdict=unprotected same-device-as-parent=false",
    "STEP19-UNDERLAY unmounted-again verdict=protected",
    "STEP19-UNDERLAY other-owner verdict=unprotected",
    "STEP19-UNDERLAY rolled-back verdict=unprotected",
    "STEP19-UNDERLAY done",
];

/// The expected snapdir markers.
pub const EXPECTED_SNAPDIR_MARKERS: &[&str] = &[
    "SNAPDIR-INHERITANCE checkout=disabled local",
    "SNAPDIR-INHERITANCE container=disabled local",
    "SNAPDIR-INHERITANCE clone=disabled inherited-from=",
    "SNAPDIR-INHERITANCE clone-hides-the-directory=true",
    "SNAPDIR-INHERITANCE done",
];

/// The expected healthy boot markers.
pub const EXPECTED_HEALTHY_BOOT_MARKERS: &[&str] = &[
    "STEP19-BOOT healthy-boot read",
    "STEP19-BOOT clone-attached=",
];

/// The expected failed boot markers.
pub const EXPECTED_FAILED_BOOT_MARKERS: &[&str] = &["STEP19-BOOT failed-boot read"];

/// The changeover markers before the reboot.
pub const EXPECTED_CHANGEOVER_BEFORE_MARKERS: &[&str] = &[
    "STEP19-CHANGEOVER old=0.6.1-alpha.106 new=0.6.1-alpha.110",
    "STEP19-CHANGEOVER before=private",
    "STEP19-CHANGEOVER step1=root-copy-replaced",
    "STEP19-CHANGEOVER step2=nonroot-refused units=one-changed",
    "STEP19-CHANGEOVER step3=manager-reloaded",
    "STEP19-CHANGEOVER step4=shared",
    "STEP19-CHANGEOVER step5=add-remove-done",
    "STEP19-CHANGEOVER step6=root-run-already-shared",
    "STEP19-CHANGEOVER before-done",
];

/// The changeover markers after the reboot.
pub const EXPECTED_CHANGEOVER_AFTER_MARKERS: &[&str] = &[
    "STEP19-CHANGEOVER step7=postboot-shared-dirty-intact",
    "STEP19-CHANGEOVER step8=way-back-old-private",
    "STEP19-CHANGEOVER restored=shared",
    "STEP19-CHANGEOVER done",
];

/// Milliseconds the guest's build may take.
pub const CRATE_BUILD_TIMEOUT_MILLISECONDS: i64 = 5_400_000;

/// Milliseconds one guest arm may take.
pub const ARM_TIMEOUT_MILLISECONDS: i64 = 900_000;

/// Milliseconds the guest's boot arms get beyond their own steps.
pub const REBOOT_TIMEOUT_MILLISECONDS: i64 = 600_000;

/// Milliseconds the host gives a detached script past its own bound.
pub const FINISH_MARGIN_MILLISECONDS: i64 = 180_000;

/// The migration's own pool.
pub const MIGRATION_POOL: &str = "zfsstep19mig";

/// The migration's home dataset.
pub const MIGRATION_HOME_DATASET: &str = "zfsstep19mig/ROOT/cos/home";

/// The folder the migration home dataset is mounted at.
pub const MIGRATION_HOME_PATH: &str = "/var/lib/zfs-step19-migration";

/// The checkout path the migration moves onto its own dataset.
pub const MIGRATION_CHECKOUT: &str = "/var/lib/zfs-step19-migration/Monochromatic";

/// The staging folder the migration fills.
pub const MIGRATION_STAGING: &str = "/mnt/checkout-migration";

/// The nested dataset inside the migrated checkout.
pub const MIGRATION_NESTED: &str = "zfsstep19mig/nosnap-vm-builder-output";

/// The checkout dataset the migration makes.
pub const MIGRATION_CHECKOUT_DATASET: &str =
    "zfsstep19mig/ROOT/cos/home/monochromatic-git-checkout";

/// The migration's file-backed pool image.
pub const MIGRATION_IMAGE: &str = "/var/lib/zfs-step19-fixture/migration.img";

/// The migration snapshot name prefix.
pub const MIGRATION_SNAPSHOT_PREFIX: &str = "before-checkout-migration-";

/// The installed OpenZFS prefix.
pub const INSTALLED_OPEN_ZFS_PREFIX: &str = "/opt/openzfs-2.4.4";

/// The pool cache file the release's import unit reads.
pub const POOL_CACHE_FILE: &str = "/opt/openzfs-2.4.4/etc/zfs/zpool.cache";

/// The folder where the store's slot records live.
pub const STORE_FOLDER: &str =
    "/var/lib/monochromatic-git-policy-cli/git-worktree-clone-slot-identities";

/// The root mode's checkout record path.
pub const CHECKOUT_RECORD: &str =
    "/var/lib/monochromatic-git-policy-cli/git-worktree-clone-checkout.json";

/// The root-owned handler configuration path.
pub const CONFIGURATION_PATH: &str =
    "/etc/monochromatic-git-policy-cli/git-worktree-clone-mounts.jsonc";

/// The steps the ordered step table names,
/// in its map order.
pub const KNOWN_STEPS: [&str; 26] = [
    "create",
    "prepare",
    "destroy",
    "layout",
    "build",
    "rebuild",
    "harness",
    "record",
    "units",
    "refusals",
    "underlay",
    "snapdir",
    "boot",
    "boot-install",
    "boot-clone",
    "boot-reboot",
    "boot-read",
    "boot-read-failed",
    "migration",
    "shutdown",
    "changeover",
    "refused-removal",
    "enclosed-unit",
    "claim-owner",
    "built-removal",
    "remove",
];

/// Copy one static marker list into the owned strings the shared checker takes.
pub fn owned_markers(markers: &[&str]) -> Vec<String> {
    return markers
        .iter()
        .map(|marker| return (*marker).to_owned())
        .collect();
}
