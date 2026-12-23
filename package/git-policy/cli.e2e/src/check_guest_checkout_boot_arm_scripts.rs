//! What:
//!  The unit,
//!  underlay,
//!  snapdir and refusal arm scripts.
//! Why:
//!  Each arm's environment and shell script is byte-captured from the TypeScript arm modules.

/// What:
///  The shared step 19 fixture names this file's scripts interpolate:
///  `CHECKOUT_PATH`,
///  `NESTED_DATASET`,
///  `NESTED_MOUNTPOINT`,
///  `NESTED_SLUG` and `KEY_UNIT` are the checkout path,
///  the nested dataset,
///  its mountpoint,
///  its unit word and the key provider the units arm's export lines name;
///  `UNDERLAY_ENTRY_FOLDER` is the folder the immutable entry prelude cleans;
///  `CONTAINER_DATASET`,
///  `POOL`,
///  `FIXTURE_ROOT`,
///  `OPEN_ZFS_PATH` and `OPEN_ZFS_LIBRARY` are the clone container,
///  the pool,
///  the fixture root and the tool paths the snapdir arm's script sets.
/// Why:
///  Each script is the byte-captured text of a TypeScript arm module,
///  so the strings it writes must spell the same constant values the guest tests assert,
///  and taking them from the shared constants module keeps the script and the test from naming different folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   CHECKOUT_PATH,
///   CONTAINER_DATASET,
///   FIXTURE_ROOT,
///   KEY_UNIT,
///   NESTED_DATASET,
///   NESTED_MOUNTPOINT,
///   NESTED_SLUG,
///   OPEN_ZFS_LIBRARY,
///   OPEN_ZFS_PATH,
///   POOL,
///   UNDERLAY_ENTRY_FOLDER,
/// } from './check_guest_checkout_boot_constants.ts';
/// ```
use crate::check_guest_checkout_boot_constants::{
    CHECKOUT_PATH,
    CONTAINER_DATASET,
    FIXTURE_ROOT,
    KEY_UNIT,
    NESTED_DATASET,
    NESTED_MOUNTPOINT,
    NESTED_SLUG,
    OPEN_ZFS_LIBRARY,
    OPEN_ZFS_PATH,
    POOL,
    UNDERLAY_ENTRY_FOLDER,
};

/// The environment the units arm's test reads.
pub fn units_environment() -> Vec<String> {
    return vec![
        format!("export CLI_GIT_ZFS_STEP19_CHECKOUT={CHECKOUT_PATH}"),
        format!("export CLI_GIT_ZFS_STEP19_NESTED={NESTED_DATASET}"),
        format!("export CLI_GIT_ZFS_STEP19_NESTED_MOUNTPOINT={NESTED_MOUNTPOINT}"),
        format!("export CLI_GIT_ZFS_STEP19_NESTED_SLUG={NESTED_SLUG}"),
        format!("export CLI_GIT_ZFS_STEP19_KEY_UNIT={KEY_UNIT}"),
    ];
}

/// The script that cleans the immutable entry's fixture before its reading.
pub fn underlay_prelude_script() -> String {
    return [
        String::from("set -eu"),
        format!("mkdir --parents {UNDERLAY_ENTRY_FOLDER}"),
        format!(
            "umount {UNDERLAY_ENTRY_FOLDER}/monochromatic-git-checkout 2>/dev/null || true"
        ),
        format!(
            "chattr -i {UNDERLAY_ENTRY_FOLDER}/monochromatic-git-checkout 2>/dev/null || true"
        ),
        format!(
            "chmod 0755 {UNDERLAY_ENTRY_FOLDER}/monochromatic-git-checkout 2>/dev/null || true"
        ),
        format!(
            "rm --recursive --force {UNDERLAY_ENTRY_FOLDER}/monochromatic-git-checkout"
        ),
        String::from("echo \"STEP19-UNDERLAY-PRELUDE clean\""),
    ]
    .join("\n");
}

/// The environment the immutable entry arm's test reads.
pub fn underlay_environment() -> Vec<String> {
    return vec![format!(
        "export CLI_GIT_ZFS_STEP19_UNDERLAY={UNDERLAY_ENTRY_FOLDER}"
    )];
}

/// The snapdir inheritance shell script.
pub fn snapdir_script() -> String {
    let container: String = CONTAINER_DATASET.to_owned();
    let pool_checkout: String = format!("{POOL}/ROOT/home/monochromatic-git-checkout");
    let clone: String = format!("{container}/snapdir-arm");
    return [
        format!("export PATH={OPEN_ZFS_PATH}"),
        format!("export LD_LIBRARY_PATH={OPEN_ZFS_LIBRARY}"),
        String::from("set -eu"),
        format!("zfs set snapdir=disabled {pool_checkout}"),
        format!("zfs set snapdir=disabled {container}"),
        format!("checkout_value=$(zfs get -H -o value snapdir {pool_checkout})"),
        format!("checkout_source=$(zfs get -H -o source snapdir {pool_checkout})"),
        format!("container_value=$(zfs get -H -o value snapdir {container})"),
        format!("container_source=$(zfs get -H -o source snapdir {container})"),
        String::from("echo \"SNAPDIR-INHERITANCE checkout=$checkout_value $checkout_source\""),
        String::from("echo \"SNAPDIR-INHERITANCE container=$container_value $container_source\""),
        format!("zfs destroy -r -f {clone} || true"),
        format!("zfs destroy {pool_checkout}@snapdir-arm || true"),
        format!("zfs snapshot {pool_checkout}@snapdir-arm"),
        format!("zfs clone {pool_checkout}@snapdir-arm {clone}"),
        format!("zfs set mountpoint={FIXTURE_ROOT}/snapdir-clone {clone}"),
        format!("clone_value=$(zfs get -H -o value snapdir {clone})"),
        format!("clone_source=$(zfs get -H -o source snapdir {clone})"),
        String::from("echo \"SNAPDIR-INHERITANCE clone=$clone_value inherited-from=$clone_source\""),
        format!("mountpoint=$(zfs get -H -o value mountpoint {clone})"),
        String::from("mount --make-private \"$mountpoint\""),
        format!("zfs snapshot {clone}@snapdir-arm"),
        String::from(
            "if ls -a \"$mountpoint\" | grep --quiet --extended-regexp \"^[.]zfs$\"; then listed=true; else listed=false; fi",
        ),
        String::from(
            "if ls \"$mountpoint/.zfs/snapshot/snapdir-arm\" > /dev/null 2>&1; then entered=true; else entered=false; fi",
        ),
        String::from("test \"$listed\" = false"),
        String::from("test \"$entered\" = false"),
        String::from("echo \"SNAPDIR-INHERITANCE clone-hides-the-directory=true\""),
        format!("zfs unmount {clone}"),
        format!("zfs destroy -r {clone}"),
        format!("zfs destroy {pool_checkout}@snapdir-arm"),
        String::from("echo \"SNAPDIR-INHERITANCE done\""),
    ]
    .join("\n");
}

/// The two offline-verifier questions kept as the refusal evidence.
pub fn refusals_script() -> String {
    return [
        String::from("set -eu"),
        String::from("echo \"STEP19-REFUSAL drop-in:\""),
        String::from(
            "systemd-analyze verify /etc/systemd/system/reconcile-git-worktree-clone-mounts.service.d/zz-checkout-stop-failure-mode.conf 2>&1 || true",
        ),
        String::from("echo \"STEP19-REFUSAL propagation-service:\""),
        String::from(
            "systemd-analyze verify /etc/systemd/system/checkout-propagation.service 2>&1 || true",
        ),
    ]
    .join("\n");
}
