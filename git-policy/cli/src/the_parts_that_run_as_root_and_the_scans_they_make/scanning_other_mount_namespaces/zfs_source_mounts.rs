//! What:
//!  Which mounts of one table are mounts of one exact ZFS dataset:
//!  the filesystem type `zfs` and the source equal to the dataset's name,
//!  character for character.
//! Why:
//!  "Unmounted" means absent in every mount namespace holding the clone's ZFS source,
//!  and the check is the ZFS filesystem and the exact dataset source,
//!  not a slot's spelling and not a working directory
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Mounts held by other namespaces").
//!  Equal is the whole name:
//!  a dataset whose name begins with this one is another dataset,
//!  and a table that spelled it as a prefix would hide its own holder,
//!  so no prefix and no case folding is applied here.
//!  A bind of the clone carries the clone's own superblock,
//!  so it names the same filesystem type and source and is found too,
//!  whatever its root within the clone is.
//!  This is the source match the start probe's arm 7 and the root handler's holder scan both call,
//!  so the two cannot disagree about what "a mount of this dataset" means.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const held = mountsOfSource(table, 'zpcachyos/…/clones/one'); // MountFacts[]
//! ```

use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts;
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::attach_the_clones_words::ZFS_FILE_SYSTEM_TYPE;

/// What:
///  Every mount in one table that is a mount of the exact ZFS source.
/// Why:
///   One namespace can hold the clone more than once,
///  at its slot and bound somewhere else,
///  and every one of them is a holder,
///  so the whole list is returned rather than the first match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = mountsOfSource(table, source);
/// ```
pub fn mounts_of_source<'a>(
    mounts: &'a [MountFacts],
    source: &str,
) -> Vec<&'a MountFacts> {
    let mut held: Vec<&'a MountFacts> = Vec::new();
    for facts in mounts {
        if is_of_source(facts, source) {
            held.push(facts);
        }
    }
    return held;
}

/// Whether one mount is a mount of the exact ZFS source.
pub fn is_of_source(
    facts: &MountFacts,
    source: &str,
) -> bool {
    return facts.filesystem_type == ZFS_FILE_SYSTEM_TYPE && facts.source == source;
}

/// What:
///  Whether a mount of a clone follows the host's unmount of it.
/// Why:
///  An unmount at the slot under a shared parent reaches every copy whose mount carries `shared:` or `master:`,
///  so such a copy is gone once the host unmounts the clone and is no holder that keeps it.
///  A private or detached copy carries neither and stays mounted in its own namespace.
///  A copy made shared again in a group of its own carries `shared:` and does not follow:
///  no run has met one,
///  and nothing is lost by it,
///  because ZFS refuses to destroy a clone that is still mounted anywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const follows = (facts) => facts.optionalFields.some((field) => field.startsWith('shared:') || field.startsWith('master:'));
/// ```
pub(crate) fn a_copy_follows_the_host_unmount(facts: &MountFacts) -> bool {
    return facts.optional_field("shared:").is_some() || facts.optional_field("master:").is_some();
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "zfs_source_mounts_tests.rs"]
mod tests;
