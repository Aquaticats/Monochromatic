//! What:
//!  Walking the clone and its fresh copy for the recovery comparison.
//! Why:
//!  The comparison needs each path's facts and each directory's identity
//!  to match away the folders the leave-out moved into the trash,
//!  without following a link or running Git.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const current = entriesOf(cloneRoot); const fresh = entriesOf(freshRoot);
//! ```

use super::add_proof_origin_records::LeftOutChanges;
use super::add_proof_tree_entry::add_entry;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_directory_chain::DirectoryChain;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::SiblingMetadata;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::{
    ObjectId,
    identity_at,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::plain_components;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::{
    MANIFEST_FILE_NAME,
    TRASH_PARENT,
};
use crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_own_manifest;
use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::MetadataExt as _;
use std::path::{
    Path,
    PathBuf,
};

/// One entry of a walked tree.
pub(super) struct TreeEntry {
    /// The facts of the entry,
    /// without its path.
    pub(super) facts: Vec<u8>,
    /// Whether the entry is a directory.
    pub(super) is_dir: bool,
    /// The entry's filesystem identity.
    pub(super) identity: ObjectId,
}

/// Walk one tree and map each path's bytes to its entry.
fn names_in_bytes_order(
    left: &OsString,
    right: &OsString,
) -> std::cmp::Ordering {
    return left.as_bytes().cmp(right.as_bytes());
}

/// The byte that separates path components.
fn is_slash(byte: &u8) -> bool {
    return *byte == b'/';
}

/// Read one path below the tree root for an error message.
fn shown_path(
    root: &Path,
    relative: &Path,
) -> String {
    return root.join(relative).display().to_string();
}

/// Walk one tree and map each path's bytes to its entry.
pub(super) fn entries_of(root: &Path) -> Result<BTreeMap<Vec<u8>, TreeEntry>, String> {
    let root_file: std::fs::File = match open_root(root) {
        Ok(file) => file,
        Err(error) => return Err(format!("the tree {} cannot be opened ({error})", root.display())),
    };
    let mut chain: DirectoryChain = match DirectoryChain::new(&root_file) {
        Ok(chain) => chain,
        Err(error) => return Err(format!("the tree {} cannot be inspected ({error})", root.display())),
    };
    let mut pending: Vec<(PathBuf, Option<(u64, u64)>)> = vec![(PathBuf::new(), None)];
    let mut entries: BTreeMap<Vec<u8>, TreeEntry> = BTreeMap::new();
    let mut encoded: Vec<u8> = Vec::new();
    while let Some((mut relative, expected)) = pending.pop() {
        let components: Vec<OsString> = relative.iter().map(OsString::from).collect();
        let folder = match chain.directory(&components) {
            Ok(found) => found,
            Err(error) => {
                return Err(format!(
                    "the folder {} cannot be opened ({error})",
                    shown_path(root, relative.as_path())
                ));
            }
        };
        if let Some((dev, ino)) = expected {
            let metadata = match folder.metadata() {
                Ok(found) => found,
                Err(error) => {
                    return Err(format!(
                        "the folder {} cannot be inspected ({error})",
                        shown_path(root, relative.as_path())
                    ));
                }
            };
            if (metadata.dev(), metadata.ino()) != (dev, ino) {
                return Err(format!(
                    "the folder {} changed while being read",
                    shown_path(root, relative.as_path())
                ));
            }
        }
        let mut names: Vec<OsString> = match crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::entry_names(folder) {
            Ok(found) => found,
            Err(error) => {
                return Err(format!(
                    "the folder {} cannot be listed ({error})",
                    shown_path(root, relative.as_path())
                ));
            }
        };
        names.sort_unstable_by(names_in_bytes_order);
        let mut siblings = SiblingMetadata::new(folder);
        for name in names {
            let metadata = match siblings.read(&name) {
                Ok(found) => found,
                Err(error) => {
                    return Err(format!(
                        "the entry {} cannot be read ({error})",
                        shown_path(root, relative.join(name.as_os_str()).as_path())
                    ));
                }
            };
            relative.push(&name);
            encoded.clear();
            add_entry(&mut encoded, relative.as_path(), siblings.directory, &name, &metadata)?;
            let path_bytes: Vec<u8> = relative.as_os_str().as_bytes().to_vec();
            let skip: usize = 8 + path_bytes.len();
            let facts: Vec<u8> = encoded[skip..].to_vec();
            let identity: ObjectId = match identity_at(siblings.directory, name.as_os_str()) {
                Ok(found) => found,
                Err(error) => {
                    return Err(format!(
                        "the entry {} cannot be identified ({error})",
                        shown_path(root, relative.as_path())
                    ));
                }
            };
            entries.insert(path_bytes, TreeEntry {
                facts,
                is_dir: metadata.is_dir(),
                identity,
            });
            if metadata.is_dir() {
                pending.push((relative.clone(), Some((metadata.dev(), metadata.ino()))));
            }
            relative.pop();
        }
    }
    return Ok(entries);
}

/// The entry at one path below the root,
/// without following a link or walking the rest of the tree.
pub(super) fn entry_of_path(
    root: &Path,
    path_bytes: &[u8],
) -> Result<Option<TreeEntry>, String> {
    let relative: PathBuf = PathBuf::from(std::ffi::OsStr::from_bytes(path_bytes));
    let names: Vec<OsString> = match plain_components(relative.as_path()) {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "the path {} is not plain ({error})",
                relative.display()
            ));
        }
    };
    let Some((name, parents)) = names.split_last() else {
        return Err(String::from("the path names the root itself"));
    };
    let root_file: std::fs::File = match open_root(root) {
        Ok(file) => file,
        Err(error) => return Err(format!("the tree {} cannot be opened ({error})", root.display())),
    };
    let mut chain: DirectoryChain = match DirectoryChain::new(&root_file) {
        Ok(chain) => chain,
        Err(error) => return Err(format!("the tree {} cannot be inspected ({error})", root.display())),
    };
    let folder = match chain.directory(parents) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(format!(
                "the folder above {} cannot be opened ({error})",
                relative.display()
            ));
        }
    };
    let mut siblings = SiblingMetadata::new(folder);
    let metadata = match siblings.read(name) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(format!(
                "the entry {} cannot be read ({error})",
                relative.display()
            ));
        }
    };
    let mut encoded: Vec<u8> = Vec::new();
    add_entry(&mut encoded, relative.as_path(), folder, name, &metadata)?;
    let skip: usize = 8 + path_bytes.len();
    let facts: Vec<u8> = encoded[skip..].to_vec();
    let identity: ObjectId = match identity_at(folder, name.as_os_str()) {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "the entry {} cannot be identified ({error})",
                relative.display()
            ));
        }
    };
    return Ok(Some(TreeEntry {
        facts,
        is_dir: metadata.is_dir(),
        identity,
    }));
}

/// Whether two object identities name the same cloned object (device ignored).
pub(super) fn same_object(left: &ObjectId, right: &ObjectId) -> bool {
    if left.inode != right.inode {
        return false;
    }
    return match (left.birth, right.birth) {
        (Some((ls, ln)), Some((rs, rn))) => ls == rs && ln == rn,
        (None, None) => left.device == right.device,
        _ => false,
    };
}

/// Whether a path component names another command's private stage container.
pub(super) fn has_stage_component(path: &[u8]) -> bool {
    for component in path.split(is_slash) {
        if component.starts_with(b".cli-git-worktree-copy-") {
            return true;
        }
    }
    return false;
}

/// Read the manifest file of one trash and check the record's hash.
pub(super) fn trash_manifest(
    clone_root: &Path,
    record: &LeftOutChanges,
) -> Result<Option<crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::TrashManifest>, String> {
    let Some(name) = record.trash_name.as_deref() else {
        return Ok(None);
    };
    let Some(wanted_hash) = record.manifest_hash.as_deref() else {
        return Err(String::from("the left-out record carries no manifest hash"));
    };
    let path: PathBuf = clone_root
        .join(TRASH_PARENT)
        .join(name)
        .join(MANIFEST_FILE_NAME);
    let metadata = match std::fs::symlink_metadata(path.as_path()) {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "the trash manifest {} cannot be examined ({error})",
                path.display()
            ));
        }
    };
    if !metadata.is_file() {
        return Err(format!("the trash manifest {} is not one regular file", path.display()));
    }
    let bytes: Vec<u8> = match crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file(path.as_path(), crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::SMALL_FILE_LIMIT) {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "the trash manifest {} cannot be read ({error})",
                path.display()
            ));
        }
    };
    let got: String = hexadecimal_of_bytes(sha256(bytes.as_slice()).as_slice());
    if got != wanted_hash {
        return Err(format!("the trash manifest {} changed since the leave-out recorded it", path.display()));
    }
    let manifest = match worktree_trash_own_manifest::read(clone_root, name) {
        Some(found) => found,
        None => return Err(format!("the trash manifest {} is not this trash's own", path.display())),
    };
    return Ok(Some(manifest));
}
