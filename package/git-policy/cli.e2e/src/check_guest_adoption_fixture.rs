//! What:
//!  The names,
//!  paths,
//!  time bounds and expected marker lines the adoption guest driver and its arms share.
//! Why:
//!  The TypeScript `adoption-fixture.ts` holds one answer for every arm,
//!  and the reference capture pins every exported value.

/// Import the path segment type and the borrowed and owned path types.
///
/// What:
///     `Component` is one segment of a path,
///     `Path` is a borrowed filesystem path
///     and `PathBuf` its owned sibling;
///     their sibling a `String` would keep the platform separator in the path text.
/// Why:
///     the fixture checks each path segment of its crate folder and builds owned paths from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, sep } from 'node:path';
/// ```
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// The guest name a run uses when the command line names none.
pub const DEFAULT_GUEST_NAME: &str = "git-policy-cli-adoption";

/// The log folder a run uses when the command line names none,
/// relative to the wrapper package folder.
pub const DEFAULT_LOG_FOLDER: &str = "target/adoption-guest-logs";

/// Where the crate is unpacked and built inside the guest.
pub const CRATE_DIRECTORY: &str = "/opt/git-policy-cli-adoption";

/// The environment variable the adoption arm reads.
pub const ADOPTION_GUEST_VARIABLE: &str = "CLI_GIT_ZFS_ADOPTION_GUEST";

/// The environment variable the sweep arm reads.
pub const SWEEP_GUEST_VARIABLE: &str = "CLI_GIT_ZFS_SWEEP_GUEST";

/// The environment variable the holder-scan arm reads.
pub const SCAN_GUEST_VARIABLE: &str = "CLI_GIT_ZFS_SCAN_GUEST";

/// The environment variable the unmount arm reads.
pub const UNMOUNT_GUEST_VARIABLE: &str = "CLI_GIT_ZFS_UNMOUNT_GUEST";

/// The `PATH` the guest's OpenZFS 2.4.4 userspace needs.
pub const OPEN_ZFS_PATH: &str =
    "/opt/openzfs-2.4.4/sbin:/opt/openzfs-2.4.4/bin:/sbin:/usr/sbin:/bin:/usr/bin";

/// The `sbin` folder the guest's OpenZFS 2.4.4 tools live in.
pub const OPEN_ZFS_SBIN: &str = "/opt/openzfs-2.4.4/sbin";

/// The library folder the guest's OpenZFS 2.4.4 userspace needs.
pub const OPEN_ZFS_LIBRARY: &str = "/opt/openzfs-2.4.4/lib";

/// The store's path inside the guest.
pub const STORE_PATH: &str =
    "/var/lib/monochromatic-git-policy-cli/git-worktree-clone-slot-identities";

/// Where the publication-fsync arm writes inside the guest.
pub const FSYNC_FOLDER: &str = "/var/lib/monochromatic-git-policy-cli-probe";

/// The folder inside the probe's dataset that the probe creates and removes.
pub const FSYNC_ROUND_FOLDER: &str =
    "/var/lib/monochromatic-git-policy-cli-probe/round";

/// The pool the guest makes so the store is on a ZFS dataset.
pub const STORE_POOL: &str = "git-policy-cli-store";

/// The file-backed vdev the store's pool stands on.
pub const STORE_POOL_IMAGE: &str = "/var/lib/git-policy-cli-store-fixture/store.img";

/// The dataset the store's path is mounted from.
pub const STORE_DATASET: &str = "git-policy-cli-store/store";

/// The dataset beside the store's own where the publication-fsync probe runs.
pub const PROBE_DATASET: &str = "git-policy-cli-store/probe";

/// The checkout the holder-scan arms build their own layout inside.
pub const SCAN_CHECKOUT: &str = "/root/holder-scan-checkout";

/// The checkout the sweep arms walk inside the guest.
pub const SWEEP_CHECKOUT: &str = "/root/sweep-checkout";

/// The second checkout the stale sub-case mounts its own layout at.
pub const SWEEP_STALE_CHECKOUT: &str = "/root/sweep-stale-checkout";

/// The pool the delegation arm makes.
pub const DELEGATION_POOL: &str = "git-policy-cli-delegation";

/// The image the delegation arm's pool stands on.
pub const DELEGATION_IMAGE: &str = "/var/lib/git-policy-cli-delegation.img";

/// The checkout the delegation arm mounts its own dataset at.
pub const DELEGATION_CHECKOUT: &str = "/var/lib/delegation-checkout";

/// The account the guest image creates,
/// which the design delegates to.
pub const DELEGATION_ACCOUNT: &str = "ubuntu";

/// Seconds the publication-fsync arm runs.
pub const FSYNC_ROUNDS: &str = "60";

/// Milliseconds for a cold release build with one job.
pub const CRATE_BUILD_TIMEOUT_MILLISECONDS: i64 = 7_200_000;

/// Milliseconds one guest arm may take.
pub const ARM_TIMEOUT_MILLISECONDS: i64 = 900_000;

/// Milliseconds the host gives a detached script past its own bound.
pub const FINISH_MARGIN_MILLISECONDS: i64 = 120_000;

/// Milliseconds the host gives the crate's build past its own bound.
pub const BUILD_FINISH_MARGIN_MILLISECONDS: i64 = 180_000;

/// The lines a run must find in the guest's adoption arm log.
pub const EXPECTED_MARKERS: &[&str] = &[
    "ADOPTION recorded device=",
    "ADOPTION refused=wrong-device",
    "ADOPTION refused=link",
    "ADOPTION refused=mode-widened",
    "ADOPTION refused=slot-differs",
    "ADOPTION done",
    "STORE published=measured folder-mode=0755 record-mode=0644",
    "STORE replaced-parent=one-rename",
    "STORE killed-writer staging-removed=true",
];

/// The lines a run must find in the guest's snapdir log.
pub const EXPECTED_SNAPDIR_MARKERS: &[&str] = &[
    "SNAPDIR visible listed=true entered=true mounts-grown=true",
    "SNAPDIR hidden listed=false entered=true mounts-grown=true",
    "SNAPDIR disabled listed=false entered=false mounts-grown=false",
    "SNAPDIR account-cannot-set-it-back=true",
    "SNAPDIR release has-disabled=true",
    "SNAPDIR done",
];

/// The lines a run must find in the guest's delegation log.
pub const EXPECTED_DELEGATION_MARKERS: &[&str] = &[
    "DELEGATION create-under-container=allowed",
    "DELEGATION create-with-mountpoint=refused",
    "DELEGATION snapshot-of-checkout=allowed",
    "DELEGATION clone-named-the-leaf=allowed",
    "DELEGATION rename-onto-the-leaf=refused",
    "DELEGATION mount-as-account=refused",
    "DELEGATION set-mountpoint-as-account=refused",
    "DELEGATION set-canmount-as-account=refused",
    "DELEGATION create-pool-as-account=refused",
    "DELEGATION import-pool-as-account=refused",
    "DELEGATION root-mount-a=mounted-nothing-of-the-accounts",
    "DELEGATION done",
];

/// The lines a run must find in the guest's sweep-arm log.
pub const EXPECTED_SWEEP_MARKERS: &[&str] = &[
    "SWEEP attached item=1 slot=one origin=checkout-snapshot",
    "SWEEP first-attach outcome=attached slot=one",
    "SWEEP twice-swept receipt=done",
    "SWEEP second-request answered=done mounts=1",
    "SWEEP refusal item=5 step=checkout-propagation key=unloaded",
    "SWEEP attached item=5 slot=two",
    "SWEEP refusal item=2 step=intent",
    "SWEEP nothing inherited=true",
    "SWEEP refusal item=2 step=clone-origin",
    "SWEEP refusal item=2 step=clone-origin-foreign",
    "SWEEP rollback unmount=EBUSY",
    "SWEEP rollback unmount=ok",
    "SWEEP bound stopped=true",
    "SWEEP stale flags-changed=refused",
    "SWEEP stale replaced=refused",
    "SWEEP stale swapped=refused",
    "SWEEP no-configuration shape=no-file attached slot=one",
    "SWEEP no-configuration shape=empty-object attached slot=one",
    "SWEEP no-configuration shape=only-start-probe attached slot=one",
    "SWEEP no-configuration shape=dataset-names attached slot=one",
    "SWEEP no-configuration several=two-pools refused slot=one mounted=false",
    "STOPPAGE account-clone attached slot=monochromatic-git-checkout container=git-policy-cli-store/account-clones",
    "STOPPAGE probe passed container=git-policy-cli-store/account-clones",
    "PROBE listing several names-every-row=true container=git-policy-cli-store/account-clones",
    "PROBE listing none names-what-was-found=true",
    "STOPPAGE cleanup done container=git-policy-cli-store/account-clones",
    "SNAPDIR-REPLY local-visible=1 inherited-disabled=2 default=absent",
    "SWEEP done",
];

/// The lines a run must find in the guest's holder-scan log.
pub const EXPECTED_SCAN_MARKERS: &[&str] = &[
    "SCAN baseline own=1 holders=0",
    "SCAN HOLDER other-namespace=1",
    "SCAN H1 intent=mount holders=",
    "SCAN H1 intent=unmount holders=",
    "SCAN nonces differ=true",
    "SCAN unreadable-link",
    "SCAN thread-namespace found=",
    "SCAN leader-ended found=",
    "SCAN chrooted-lowest found=",
    "SCAN confined-consumer=",
    "SCAN churn scans=20",
    "SCAN detached-mount invisible=true",
    "SCAN pinned-namespace invisible=true",
    "SCAN done",
];

/// The measurements the holder-scan arm prints beside the numbers they size.
pub const EXPECTED_SCAN_MEASUREMENTS: &[&str] = &["MEASUREMENT holder-scan-ms="];

/// The measurements the sweep arm prints beside the numbers they size.
pub const EXPECTED_SWEEP_MEASUREMENTS: &[&str] = &[
    "MEASUREMENT sweep-attach-ms=",
    "MEASUREMENT child-bound-listing-ms=",
];

/// The lines a run must find in the guest's unmount-arm log.
pub const EXPECTED_UNMOUNT_MARKERS: &[&str] = &[
    "UNMOUNT attached clone=",
    "UNMOUNT plain=unmounted receipt=done destroy=ok",
    "UNMOUNT busy=reattached holder=ended",
    "UNMOUNT reattach-then-unmounted=true",
    "UNMOUNT two-at-once=both-unmounted",
    "UNMOUNT handle-reopened=true",
    "UNMOUNT kill=staged finished=unmounted",
    "UNMOUNT kill=between-unmounts finished=unmounted",
    "UNMOUNT kill=bind-over-slot finished=unmounted",
    "UNMOUNT kill=none finished=unmounted",
    "UNMOUNT kill-points=done",
    "UNMOUNT done",
];

/// The lines a run must find in the guest's publication-fsync log.
pub const EXPECTED_FSYNC_MARKERS: &[&str] = &[
    "PROBE append with fsync of the file and the folder:",
    "PROBE publication of one slot record: stage, write, fsync, link, unlink, folder fsync:",
];

/// Copy one static marker list into the owned strings the shared checker takes.
pub fn owned_markers(markers: &[&str]) -> Vec<String> {
    return markers
        .iter()
        .map(|marker| return (*marker).to_owned())
        .collect();
}

/// The adoption arm markers as owned strings.
pub fn expected_markers() -> Vec<String> {
    return owned_markers(EXPECTED_MARKERS);
}

/// The delegation markers as owned strings.
pub fn expected_delegation_markers() -> Vec<String> {
    return owned_markers(EXPECTED_DELEGATION_MARKERS);
}

/// The holder-scan markers as owned strings.
pub fn expected_scan_markers() -> Vec<String> {
    return owned_markers(EXPECTED_SCAN_MARKERS);
}

/// The sweep markers as owned strings.
pub fn expected_sweep_markers() -> Vec<String> {
    return owned_markers(EXPECTED_SWEEP_MARKERS);
}

/// The sweep measurements as owned strings.
pub fn expected_sweep_measurements() -> Vec<String> {
    return owned_markers(EXPECTED_SWEEP_MEASUREMENTS);
}

/// The holder-scan measurements as owned strings.
pub fn expected_scan_measurements() -> Vec<String> {
    return owned_markers(EXPECTED_SCAN_MEASUREMENTS);
}

/// The unmount markers as owned strings.
pub fn expected_unmount_markers() -> Vec<String> {
    return owned_markers(EXPECTED_UNMOUNT_MARKERS);
}

/// The publication-fsync markers as owned strings.
pub fn expected_fsync_markers() -> Vec<String> {
    return owned_markers(EXPECTED_FSYNC_MARKERS);
}

/// The snapdir markers as owned strings.
pub fn expected_snapdir_markers() -> Vec<String> {
    return owned_markers(EXPECTED_SNAPDIR_MARKERS);
}

/// Normalize `..` components lexically,
/// as Node's `path.resolve` does.
fn resolved_against(
    base: &Path,
    relative: &str,
) -> String {
    let joined: PathBuf = base.join(relative);
    let mut normalized: PathBuf = PathBuf::new();
    for component in joined.components() {
        match component {
            Component::ParentDir => {
                normalized.pop();
            }
            _ => {
                normalized.push(component.as_os_str());
            }
        }
    }
    return normalized.to_string_lossy().into_owned();
}

/// The default log folder resolved from this crate's folder.
pub fn default_log_dir() -> String {
    return resolved_against(
        Path::new(env!("CARGO_MANIFEST_DIR")),
        "../cli/target/adoption-guest-logs",
    );
}

/// The repository package root,
/// two folders above this sidecar crate.
pub fn checkout_package_root() -> PathBuf {
    let manifest: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    match manifest.ancestors().nth(2) {
        Some(root) => return root.to_path_buf(),
        None => return manifest.to_path_buf(),
    }
}

/// The publication-fsync probe file inside the wrapper package.
pub fn probe_source_path() -> String {
    return resolved_against(
        Path::new(env!("CARGO_MANIFEST_DIR")),
        "../cli/doc/slot-identity-store-write-cost/probe-reaches-storage.py",
    );
}

/// Sidecar tests for the fixture constants.
#[cfg(test)]
#[path = "check_guest_adoption_fixture_tests.rs"]
mod tests;
