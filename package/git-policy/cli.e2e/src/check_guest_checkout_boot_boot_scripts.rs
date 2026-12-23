//! What:
//!  The boot arm's environment,
//!  host questions and failing-provider scripts.
//! Why:
//!  The boot phases share one export list,
//!  the boot answer lines are pure strings,
//!  and each failing boot breaks and restores one provider.

/// Import the fixture names the boot arm's export lines and failing-provider scripts spell.
/// What:
///     The step 19 fixture constants name the guest's ZFS pool (`POOL`),
///     the mounted checkout and its container (`CHECKOUT_DATASET`,
///     `CHECKOUT_PATH`,
///     `CONTAINER_DATASET`),
///     the two nested datasets with their mountpoints and unit slugs (`NESTED_DATASET`,
///     `NESTED_MOUNTPOINT`,
///     `NESTED_SLUG`,
///     `DIRECT_CHILD_DATASET`,
///     `DIRECT_CHILD_MOUNTPOINT`,
///     `DIRECT_CHILD_SLUG`),
///     the key provider unit name `KEY_UNIT`,
///     the fixture root `FIXTURE_ROOT`,
///     the protected entry folder `UNDERLAY_ENTRY_FOLDER`,
///     the slot word `SLOT`,
///     the pool cache file `POOL_CACHE_FILE`,
///     and the guest's OpenZFS program folders `OPEN_ZFS_PATH`,
///     `OPEN_ZFS_SBIN` and `OPEN_ZFS_LIBRARY`.
/// Why:
///     The export lines,
///     the clone-and-module question and the failing-provider scripts all spell these same guest paths,
///     and taking them from the one constants module keeps the script text and the guest tests that read it on the same names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkoutDataset, checkoutPath, containerDataset, directChildDataset, directChildMountpoint, directChildSlug, fixtureRoot, keyUnit, nestedDataset, nestedMountpoint, nestedSlug, openZfsLibrary, openZfsPath, openZfsSbin, pool, poolCacheFile, slot, underlayEntryFolder } from './fixture.ts';
/// ```
use crate::check_guest_checkout_boot_constants::{
    CHECKOUT_DATASET,
    CHECKOUT_PATH,
    CONTAINER_DATASET,
    DIRECT_CHILD_DATASET,
    DIRECT_CHILD_MOUNTPOINT,
    DIRECT_CHILD_SLUG,
    FIXTURE_ROOT,
    KEY_UNIT,
    NESTED_DATASET,
    NESTED_MOUNTPOINT,
    NESTED_SLUG,
    OPEN_ZFS_LIBRARY,
    OPEN_ZFS_PATH,
    OPEN_ZFS_SBIN,
    POOL,
    POOL_CACHE_FILE,
    SLOT,
    UNDERLAY_ENTRY_FOLDER,
};

/// How often the reboot wait asks which boot the guest is in.
pub const REBOOT_POLL_MILLISECONDS: i64 = 10_000;

/// Milliseconds one host boot question is given.
pub const BOOT_QUESTION_MILLISECONDS: i64 = 120_000;

/// The word the guest answer carries when a managed clone stands.
pub const CLONE_STANDS_WORD: &str = "step19-clone=stands";

/// The word the guest answer's module line starts with.
pub const MODULES_WORD: &str = "step19-modules ";

/// The line a failing provider half prints before its commands.
pub fn boot_environment(
    hostname: &str,
    names_the_slot: bool,
) -> Vec<String> {
    let mut lines: Vec<String> = vec![
        format!("export CLI_GIT_ZFS_STEP19_CHECKOUT={CHECKOUT_PATH}"),
        format!("export CLI_GIT_ZFS_STEP19_NESTED={NESTED_DATASET}"),
        format!("export CLI_GIT_ZFS_STEP19_NESTED_MOUNTPOINT={NESTED_MOUNTPOINT}"),
        format!("export CLI_GIT_ZFS_STEP19_NESTED_SLUG={NESTED_SLUG}"),
        format!("export CLI_GIT_ZFS_STEP19_NESTED_DIRECT={DIRECT_CHILD_DATASET}"),
        format!(
            "export CLI_GIT_ZFS_STEP19_NESTED_DIRECT_MOUNTPOINT={DIRECT_CHILD_MOUNTPOINT}"
        ),
        format!("export CLI_GIT_ZFS_STEP19_NESTED_DIRECT_SLUG={DIRECT_CHILD_SLUG}"),
        format!("export CLI_GIT_ZFS_STEP19_KEY_UNIT={KEY_UNIT}"),
        format!("export CLI_GIT_ZFS_STEP19_UNDERLAY={UNDERLAY_ENTRY_FOLDER}"),
    ];
    if names_the_slot {
        lines.push(format!("export CLI_GIT_ZFS_STEP19_SLOT={SLOT}"));
    }
    lines.extend([
        format!("export CLI_GIT_ZFS_STEP19_SBIN={OPEN_ZFS_SBIN}"),
        format!("export CLI_GIT_ZFS_STEP19_CHECKOUT_DATASET={CHECKOUT_DATASET}"),
        format!("export CLI_GIT_ZFS_STEP19_CONTAINER={CONTAINER_DATASET}"),
        format!("export CLI_GIT_ZFS_STEP19_GUEST={hostname}"),
    ]);
    return lines;
}

/// The line that names the boot's loaded modules,
/// with or without the managed-clone question first.
pub fn clone_and_module_line(modules_only: bool) -> String {
    let modules_line: String = format!(
        "echo \"{MODULES_WORD}zfs-version=$(cat /sys/module/zfs/version 2>/dev/null || echo none) zfs-file=$(modinfo --field filename zfs 2>/dev/null || echo none) spl-file=$(modinfo --field filename spl 2>/dev/null || echo none)\""
    );
    if modules_only {
        return modules_line;
    }
    return [
        format!("export PATH={OPEN_ZFS_PATH}"),
        format!("export LD_LIBRARY_PATH={OPEN_ZFS_LIBRARY}"),
        format!(
            "if zfs list -H -o name {CONTAINER_DATASET}/{SLOT} > /dev/null 2>&1; then echo {CLONE_STANDS_WORD}; else echo step19-clone=none; fi"
        ),
        modules_line,
    ]
    .join("\n");
}

/// The guest script one failing provider's half runs.
pub fn failing_half(
    lines: &[String],
    header: &str,
) -> String {
    let mut all: Vec<String> = vec![
        format!("export PATH={OPEN_ZFS_SBIN}:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"),
        format!("export LD_LIBRARY_PATH={OPEN_ZFS_LIBRARY}"),
        String::from("set -eu"),
        format!("echo \"STEP19-FAILING half={header}\""),
    ];
    all.extend(lines.iter().cloned());
    return all.join("\n");
}

/// What:
///  The line that prints every mount in the checkout.
/// Why:
///  An unmount refused as busy names nothing,
///  so the step's log has to show what stood there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `findmnt --noheadings --raw --output TARGET,SOURCE --submounts ${checkoutPath}`;
/// ```
fn list_what_stands_in_the_checkout() -> String {
    return format!(
        "findmnt --noheadings --raw --output TARGET,SOURCE --submounts {CHECKOUT_PATH}"
    );
}

/// What:
///  The line that unmounts the checkout with every mount in it.
/// Why:
///  The restored pool's sweep puts the worktree clone back at its slot in the checkout,
///  and nothing unmounts a folder another mount stands in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `umount --recursive ${checkoutPath}`;
/// ```
fn unmount_the_checkout_and_all_in_it() -> String {
    return format!("umount --recursive {CHECKOUT_PATH}");
}

/// One provider's breaks and restores for one failing boot.
pub fn failing_provider(
    name: &str,
) -> (Vec<String>, Vec<String>) {
    return match name {
        "import" => (
            vec![
                format!("zfs unmount {NESTED_MOUNTPOINT} > /dev/null 2>&1 || true"),
                format!(
                    "zfs unmount {DIRECT_CHILD_MOUNTPOINT} > /dev/null 2>&1 || true"
                ),
                format!("zpool export -f {POOL}"),
                format!("rm --force {POOL_CACHE_FILE}"),
            ],
            vec![
                format!("zpool import -d {FIXTURE_ROOT} {POOL}"),
                format!("zpool set cachefile={POOL_CACHE_FILE} {POOL}"),
                String::from("zfs load-key -a"),
                String::from("zfs mount -a"),
                format!("mount --make-rprivate {CHECKOUT_PATH}"),
            ],
        ),
        "key" => (
            vec![
                format!("zfs unmount {NESTED_MOUNTPOINT} > /dev/null 2>&1 || true"),
                format!(
                    "zfs unmount {DIRECT_CHILD_MOUNTPOINT} > /dev/null 2>&1 || true"
                ),
                list_what_stands_in_the_checkout(),
                unmount_the_checkout_and_all_in_it(),
                format!(
                    "mv {FIXTURE_ROOT}/checkout-key {FIXTURE_ROOT}/checkout-key.aside"
                ),
            ],
            vec![
                format!(
                    "mv {FIXTURE_ROOT}/checkout-key.aside {FIXTURE_ROOT}/checkout-key"
                ),
                format!("zfs load-key {CHECKOUT_DATASET}"),
                format!("zfs mount {CHECKOUT_DATASET}"),
                format!("mount --make-rprivate {CHECKOUT_PATH}"),
            ],
        ),
        _ => (
            vec![
                format!("zfs unmount {NESTED_MOUNTPOINT} > /dev/null 2>&1 || true"),
                format!(
                    "zfs unmount {DIRECT_CHILD_MOUNTPOINT} > /dev/null 2>&1 || true"
                ),
                list_what_stands_in_the_checkout(),
                unmount_the_checkout_and_all_in_it(),
                format!("zfs set canmount=off {CHECKOUT_DATASET}"),
            ],
            vec![
                format!("zfs set canmount=on {CHECKOUT_DATASET}"),
                format!("zfs mount {CHECKOUT_DATASET}"),
                format!("mount --make-rprivate {CHECKOUT_PATH}"),
            ],
        ),
    };
}

/// The three providers in the boot arm's order.
pub const FAILING_PROVIDER_NAMES: [&str; 3] = [
    "import",
    "key",
    "checkout-mount",
];
