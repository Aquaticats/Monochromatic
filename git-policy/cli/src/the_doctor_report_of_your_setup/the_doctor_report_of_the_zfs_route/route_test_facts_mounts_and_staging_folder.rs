//! What:
//!  One mount table in the kernel's own grammar,
//!  with the checkout mounted at its path and the clone container unmounted,
//!  the staging folder under the account's cache with no folder in it,
//!  and no staging claim under the repository's common Git directory.
//! Why:
//!  The mount checks read the mount table's rows,
//!  the staging folder's checks read the folder and the binds under it,
//!  and the claims check reads the claim folder and the cache's record names,
//!  so every fact is built here at the design's shape,
//!  and a control adds the one row,
//!  the one folder or the one claim it judges.
//!  Never part of the release executable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const rows = parseMountTable(healthyMountText()); const staging = { cache: rootDirectory('~/.cache', 0o700), account: 1000, folders: [] };
//! const claims = { folder: absent(`${CHECKOUT}/.git/${CLAIM_FOLDER}`), claims: [], strangers: [], cacheRecords: { kind: 'listed', orphans: [] } };
//! ```

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::control_home;
use super::mount_checks::MountCheckFacts;
use super::route_test_facts_names::{
    ACCOUNT,
    CHECKOUT,
    CHECKOUT_DATASET,
};
use super::route_test_facts_paths::{
    path_facts,
    root_directory,
};
use super::staging_claim_checks::StagingClaimFacts;
use super::staging_claim_observations::CacheRecordNames;
use super::staging_folder_checks::StagingFolderFacts;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_claim::CLAIM_FOLDER;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_paths_and_modes::PathState;
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::parse_mount_table;
use std::path::{
    Path,
    PathBuf,
};

/// One mountinfo row in the kernel's grammar.
pub(crate) fn mount_row(
    id: u32,
    parent: u32,
    root: &str,
    mount_point: &str,
    filesystem: &str,
    source: &str,
    optional: &str,
) -> String {
    let optional_fields: String = if optional.is_empty() {
        String::new()
    } else {
        format!("{optional} ")
    };
    return format!(
        "{id} {parent} 0:42 {root} {mount_point} rw,relatime {optional_fields}- {filesystem} {source} rw,xattr,posixacl"
    );
}

/// A mount table with the checkout mounted at its path and the container unmounted.
pub(crate) fn healthy_mount_text() -> String {
    return [
        mount_row(1, 0, "/", "/", "zfs", "zpcachyos/ROOT/cos/root", ""),
        mount_row(40, 1, "/", CHECKOUT, "zfs", CHECKOUT_DATASET, "shared:40"),
        mount_row(41, 1, "/", "/run", "tmpfs", "tmpfs", ""),
        mount_row(
            42,
            1,
            "/",
            control_home("user", ".cache"),
            "zfs",
            "zpcachyos/nosnap/user-cache",
            "shared:7",
        ),
    ]
    .join("\n");
}

/// The mount facts of the healthy table.
pub(crate) fn healthy_mounts() -> MountCheckFacts {
    return MountCheckFacts {
        checkout_path: PathBuf::from(CHECKOUT),
        checkout_dataset: String::from(CHECKOUT_DATASET),
        rows: parse_mount_table(healthy_mount_text().as_bytes()),
        root_copy_version_line: None,
    };
}

/// The cache with no staging folder under it.
pub(crate) fn healthy_staging() -> StagingFolderFacts {
    return StagingFolderFacts {
        cache: root_directory(control_home("user", ".cache"), 0o700),
        account: ACCOUNT,
        folders: Vec::new(),
    };
}

/// The repository's claim folder with no claim under it,
/// and a cache whose record names no claim names.
pub(crate) fn healthy_staging_claims() -> StagingClaimFacts {
    return StagingClaimFacts {
        folder: path_facts(
            Path::new(CHECKOUT)
                .join(".git")
                .join(CLAIM_FOLDER)
                .display()
                .to_string()
                .as_str(),
            PathState::Absent,
        ),
        claims: Vec::new(),
        strangers: Vec::new(),
        cache_records: CacheRecordNames::Listed {
            orphans: Vec::new(),
        },
    };
}
