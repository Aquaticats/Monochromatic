//! What:
//!  The bounds,
//!  the checksums and the names the landing's index update reads before it touches the index file.
//! Why:
//!  An index entry's name is the hash of the blob header and the bytes,
//!  so the update computes the same checksum the index file carries,
//!  derives the names a path-limited reset rewrites from the commit's own trees,
//!  and declines on a file bigger than the bound the in-process query layer
//!  already puts on the same file rather than on a new measurement.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const checksum = (format, bytes) => format === 'sha1' ? sha1(bytes) : sha256(bytes);
//! const names = namesOf({ database, layout, newTree, paths }); // Uint8Array[]
//! ```

/// The names the update resets,
/// and the trees its derived names are read from.
use crate::the_background_commit_helper::landing_commits::index_reset_tree::{
    changed_paths,
    root_tree,
};
/// The index paths a caller hands the landing.
use crate::what_a_landed_commit_owes_the_index::service_land_follow_index_reset::IndexPaths;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repository_location_without_git::RepoLayout;
/// The most bytes of index file this reads,
/// which is the bound the in-process query layer already puts on it.
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::name_length;
/// The parsed index whose unmerged paths a derived update also resets.
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::the_whole_index_in_memory::FullIndex;
use std::collections::BTreeSet;
use crate::what_a_landed_commit_owes_the_index::owed_index_entries::names_with_unmerged;
/// Where the repository is,
/// and the object hash its names are spelled in.
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
/// The objects one commit's trees are read from.
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_object_database::ObjectDatabase;
/// The one object name that means "no commit before this one".
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::is_zero_object;
/// The SHA-1 and SHA-256 the checksum and an object name are computed with.
use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::{
    sha1,
    sha256,
};
/// The most bytes of index file this reads:
/// the bound the in-process query layer already puts on the same file (`repo_read_query.rs`,
/// `Context::index`),
/// not a new measurement.
pub(super) const INDEX_LIMIT: u64 = 1 << 30;

/// The hook Git runs after it writes an index.
pub(super) const POST_INDEX_HOOK: &str = "post-index-change";

/// The checksum of the format's object hash over `bytes`.
pub(crate) fn checksum(
    format: ObjectFormat,
    bytes: &[u8],
) -> Vec<u8> {
    return if name_length(format) == 20 {
        sha1_bytes(bytes)
    } else {
        sha256_bytes(bytes)
    };
}

/// The SHA-1 of `bytes` as a byte vector.
pub(crate) fn sha1_bytes(bytes: &[u8]) -> Vec<u8> {
    return sha1(bytes).to_vec();
}

/// The SHA-256 of `bytes` as a byte vector.
pub(crate) fn sha256_bytes(bytes: &[u8]) -> Vec<u8> {
    return sha256(bytes).to_vec();
}

/// The names (top-relative,
/// as bytes) the update resets.
pub(super) fn names_of(
    database: &ObjectDatabase,
    layout: &RepoLayout,
    new_tree: &[u8],
    paths: IndexPaths<'_>,
    index: &FullIndex,
) -> Option<Vec<Vec<u8>>> {
    return match paths {
        IndexPaths::Listed(listed) => {
            let mut names: Vec<Vec<u8>> = Vec::new();
            for path in listed {
                names.push(path.as_bytes().to_vec());
            }
            Some(names)
        }
        IndexPaths::Named(named) => Some(named.to_vec()),
        IndexPaths::Derived {
            old,
            clears_unmerged,
        } => {
            let old_tree: Option<Vec<u8>> = if is_zero_object(old) {
                None
            } else {
                Some(root_tree(database, old, layout.object_format)?)
            };
            let mut names: Vec<Vec<u8>> = changed_paths(
                database,
                old_tree.as_deref(),
                new_tree,
                layout.object_format,
            )?;
            if clears_unmerged {
                names = names_with_unmerged(names, unmerged_paths_of_index(index));
            }
            Some(names)
        }
    };
}

/// What:
///  The paths the index holds at a stage above zero,
///  each once.
/// Why:
///  A concluded operation clears the unmerged entries its commit took.
pub(super) fn unmerged_paths_of_index(index: &FullIndex) -> Vec<Vec<u8>> {
    let mut paths: BTreeSet<Vec<u8>> = BTreeSet::new();
    for entry in index.entries.iter() {
        if entry.stage() != 0 {
            paths.insert(entry.path.clone());
        }
    }
    return paths.into_iter().collect();
}
