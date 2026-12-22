//! What:
//!  The digest of a mounted clone's tree,
//!  and the refusal that keeps a tree holding what the add did not put there.
//! Why:
//!  A settle that fails leaves the clone mounted and half-filled.
//!  A person may write into that worktree before a later add resumes the settle,
//!  and destroying the clone would destroy what they wrote.
//!  The tree the refused attempt left is digested before the first destructive step and kept in the settle marker;
//!  a later resume digests the mounted tree again and keeps the clone,
//!  its snapshot and the tree when they differ,
//!  naming the slot and the objects kept.
//!  Directory times are left out of the digest so a file added and then removed leaves the tree the add made.
//!  The copied index contributes its staged data,
//!  including a staged mode change.
//!  Refreshing only its cached file times leaves this evidence unchanged.
//! Gotcha:
//!  The walk is descriptor-relative and follows no link,
//!  so a name swapped for a link cannot redirect it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const digest = digestOfTheTree(slot);
//! if (digest !== baseline) throw keepTheTree(slot, record);
//! ```

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::{
    metadata_of_siblings,
    read_link_at,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::{
    publish_fill_tree,
    read_fill_tree,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_directory_chain::DirectoryChain;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::entry_names;
use sha2::Digest as _;
use std::ffi::OsString;
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::MetadataExt as _;
use std::path::{
    Path,
    PathBuf,
};

/// The kind byte the digest carries for a directory.
const DIRECTORY_TAG: u8 = 1;
/// The kind byte the digest carries for a regular file.
const REGULAR_TAG: u8 = 2;
/// The kind byte the digest carries for a symbolic link.
const LINK_TAG: u8 = 3;
/// The kind byte the digest carries for any other entry.
const OTHER_TAG: u8 = 4;

/// Add one length-prefixed field to the digest.
fn add_bytes(
    encoded: &mut Vec<u8>,
    bytes: &[u8],
) {
    encoded.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
    encoded.extend_from_slice(bytes);
}

/// Add one entry's path and its own facts to the digest.
fn add_entry(
    encoded: &mut Vec<u8>,
    relative: &Path,
    folder: &std::fs::File,
    name: &OsString,
    metadata: &std::fs::Metadata,
) -> Result<(), String> {
    let path = relative.as_os_str().as_bytes();
    add_bytes(encoded, path);
    let tag: u8 = if metadata.is_dir() {
        DIRECTORY_TAG
    } else if metadata.is_symlink() {
        LINK_TAG
    } else if metadata.is_file() {
        REGULAR_TAG
    } else {
        OTHER_TAG
    };
    encoded.push(tag);
    if tag == DIRECTORY_TAG {
        return Ok(());
    }
    if tag == REGULAR_TAG && path == b".git/index" {
        // What: bind this entry to the staged state or, for an unknown format,
        // to the exact bytes. The format byte keeps those cases distinct.
        // Why: an index refresh changes timestamps and size, but dropping the
        // index would discard evidence of a staged change with no other writes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { normalized, digest } = readCopiedIndexAt(folder, name);
        // ```
        let proof = crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_options::copied_index_proof(
            folder,
            Path::new(name),
        );
        let (normalized, digest) = match proof {
            Ok(checked) => checked,
            Err(error) => return Err(format!("the copied index could not be checked ({error})")),
        };
        encoded.extend_from_slice(&[u8::from(normalized), u8::from(metadata.mode() & 0o100 != 0)]);
        encoded.extend_from_slice(&digest);
        return Ok(());
    }
    encoded.extend_from_slice(&metadata.len().to_le_bytes());
    encoded.extend_from_slice(&metadata.mtime().to_le_bytes());
    encoded.extend_from_slice(&metadata.mtime_nsec().to_le_bytes());
    encoded.extend_from_slice(&metadata.ctime().to_le_bytes());
    encoded.extend_from_slice(&metadata.ctime_nsec().to_le_bytes());
    encoded.push(u8::from(metadata.mode() & 0o100 != 0));
    if tag == LINK_TAG {
        let target: PathBuf = match read_link_at(folder, name.as_os_str()) {
            Ok(target) => target,
            Err(error) => return Err(format!("the link {name:?} cannot be read ({error})")),
        };
        add_bytes(encoded, target.as_os_str().as_bytes());
    }
    return Ok(());
}

/// A directory queued by name must still be the one seen through its parent.
/// A replacement must never stand in for the tree the add meant to check.
fn check_queued_directory(
    folder: &std::fs::File,
    expected: (u64, u64),
    root: &Path,
    relative: &Path,
) -> Result<(), String> {
    let opened = match folder.metadata() {
        Ok(metadata) => metadata,
        Err(error) => {
            return Err(format!(
                "cannot inspect {} ({error})",
                root.join(relative).display()
            ));
        }
    };
    if (opened.dev(), opened.ino()) != expected {
        return Err(format!(
            "the folder {} changed while the tree was being checked",
            root.join(relative).display()
        ));
    }
    return Ok(());
}

/// What:
///  The SHA-256 digest of every path and file fact in one mounted tree.
/// Why:
///  The digest is the settle marker's record of the tree the refused attempt left,
///  so a later resume can tell the add's own tree from one a person wrote into.
///
/// # Errors
/// The root cannot be opened without a link,
/// a folder cannot be opened,
/// or an entry cannot be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const digest = digestOfTheTree(slot); // hex SHA-256
/// ```
pub(crate) fn digest_of_the_tree(root_path: &Path) -> Result<String, String> {
    return walk_tree(root_path, CopiedGit::Together);
}

/// A settle or an old fill record binds everything in one digest.
/// New fills record the children of the top-level copied Git folder separately.
/// The root entry itself is always checked alongside the other top-level names.
enum CopiedGit<'a> {
    /// Preserve the byte order used by earlier releases.
    Together,
    /// Read all the files at mount and again at rollback.
    Separate(&'a mut sha2::Sha256),
    /// Validate the original combined proof with exactly the bytes used for the new copied part.
    Upgrade(&'a mut sha2::Sha256),
    /// Only the working files can be changed by a fill before the exchange.
    Retain,
}

/// Walk the same paths in the same order for either record format.
/// A retained subtree never needs opening during a working file update.
fn walk_tree(
    root_path: &Path,
    mut copied: CopiedGit<'_>,
) -> Result<String, String> {
    let root: std::fs::File = match open_root(root_path) {
        Ok(root) => root,
        Err(error) => {
            return Err(format!(
                "the tree at {} cannot be opened without a link ({error})",
                root_path.display()
            ));
        }
    };
    let mut hasher: sha2::Sha256 = sha2::Sha256::new();
    // The digest visits the sorted entries of each folder before descending into
    // the last sibling first. Keep that order without holding every sibling open.
    let mut chain = match DirectoryChain::new(&root) {
        Ok(chain) => chain,
        Err(error) => {
            return Err(format!(
                "cannot inspect the tree at {} ({error})",
                root_path.display()
            ));
        }
    };
    let mut pending = vec![(PathBuf::new(), None)];
    // Allocate once for the largest entry. Both legacy and split proofs consume the same encoding.
    let mut encoded = Vec::new();
    while let Some((mut relative, expected)) = pending.pop() {
        // The test is by path component so neither .gitmodules nor a nested
        // repository belongs to the top-level administrative directory.
        let (target, mut also_copy) = match &mut copied {
            CopiedGit::Retain if relative == Path::new(".git") => continue,
            CopiedGit::Separate(git) if relative.starts_with(".git") => (&mut **git, None),
            CopiedGit::Upgrade(git) if relative.starts_with(".git") => (&mut hasher, Some(&mut **git)),
            _ => (&mut hasher, None),
        };
        let components: Vec<OsString> = relative.iter().map(OsString::from).collect();
        let folder = match chain.directory(&components) {
            Ok(held) => held,
            Err(error) => {
                return Err(format!(
                    "the folder {} of the tree cannot be opened without a link ({error})",
                    root_path.join(&relative).display()
                ));
            }
        };
        if let Some(identity) = expected {
            check_queued_directory(folder, identity, root_path, &relative)?;
        }
        let mut names: Vec<OsString> = match entry_names(folder) {
            Ok(names) => names,
            Err(error) => {
                return Err(format!(
                    "the folder {} of the tree cannot be listed ({error})",
                    root_path.join(relative.as_path()).display()
                ));
            }
        };
        names.sort_unstable_by(os_string_bytes_order);
        for (name, facts) in metadata_of_siblings(folder, names) {
            let metadata: std::fs::Metadata = match facts {
                Ok(metadata) => metadata,
                Err(error) => {
                    return Err(format!(
                        "the entry {} of the tree cannot be read ({error})",
                        root_path.join(relative.join(name.as_os_str())).display()
                    ));
                }
            };
            // Reuse the folder's path allocation across its entries.
            relative.push(&name);
            encoded.clear();
            add_entry(&mut encoded, relative.as_path(), folder, &name, &metadata)?;
            target.update(&encoded);
            if let Some(second) = also_copy.as_deref_mut() {
                second.update(&encoded);
            }
            if metadata.is_dir() {
                pending.push((relative.clone(), Some((metadata.dev(), metadata.ino()))));
            }
            relative.pop();
        }
    }
    return Ok(hexadecimal(sha256_digest(hasher)));
}

/// The two hex digests cannot be mistaken for a legacy record.
/// A previous release comparing its plain digest to this text keeps the tree.
const SPLIT_TREE: &str = "copied-git:";

/// Start a fill proof or read the entire live tree before a rollback.
/// No recovery path accepts the stored administrative digest in place of a walk.
fn read_both_parts(root: &Path) -> Result<String, String> {
    let mut git = sha2::Sha256::new();
    let files = walk_tree(root, CopiedGit::Separate(&mut git))?;
    let administration = hexadecimal(sha256_digest(git));
    return Ok(format!("{SPLIT_TREE}{administration}:{files}"));
}

/// Compare the entire live tree using the layout chosen by the original add.
/// Old and malformed records never opt out of reading the copied Git folder.
pub(super) fn digest_for_rollback(
    root: &Path,
    recorded: &str,
) -> Result<String, String> {
    if recorded.starts_with(SPLIT_TREE) {
        return read_both_parts(root);
    }
    return digest_of_the_tree(root);
}

/// What:
///  Save both parts immediately after mounting this attempt's new clone.
/// Why:
///  Only the first mount can establish the copied Git directory's identity.
///  The working tree will change during the fill,
///  while the Git copy must not.
pub(super) fn record_first_mount(
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
    clone_root: &Path,
) -> Result<(), String> {
    // A kill before the mount phase is durable can leave this attempt's
    // first checkpoint behind. A second reply cannot establish a new baseline.
    if let Some(saved) = read_fill_tree(home, slot, nonce)? {
        if digest_for_rollback(clone_root, &saved)? != saved {
            return Err(format!(
                "the clone at {slot} differs from this add's first mount record, so the clone and record are kept"
            ));
        }
        return Ok(());
    }
    let digest: String = read_both_parts(clone_root)?;
    return publish_fill_tree(home, slot, nonce, digest.as_str());
}

/// The fill stores each SHA-256 as two lowercase hex digits per byte.
fn is_fill_digest(digits: &str) -> bool {
    let length: usize = sha2::Sha256::output_size() * 2;
    return digits.len() == length
        && digits.bytes().all(crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::is_lowercase_hexadecimal);
}

/// What:
///  Take the Git evidence from the mount,
///  never from a partially changed clone.
/// Why:
///  A damaged record,
///  a missing file or another add's nonce cannot prove that a
///  draft under the copied administration belongs to the original checkout.
///  A legacy record covers the entire tree.
///  Before the first change,
///  compare that entire tree with the old record before using a separate Git digest.
pub(super) fn copied_git_before_fill(
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
    clone_root: &Path,
) -> Result<String, String> {
    let Some(saved) = read_fill_tree(home, slot, nonce)? else {
        return Err(format!(
            "the fill tree record for {slot} is missing or belongs to another add, so the clone is kept"
        ));
    };
    if let Some(pair) = saved.strip_prefix(SPLIT_TREE) {
        if let Some((git, files)) = pair.split_once(':')
            && is_fill_digest(git)
            && is_fill_digest(files)
        {
            return Ok(String::from(git));
        }
        return Err(format!(
            "the fill tree record for {slot} has an invalid copied Git or working tree digest, so the clone is kept"
        ));
    }
    if !is_fill_digest(saved.as_str()) {
        return Err(format!(
            "the fill tree record for {slot} is not a complete tree digest, so the clone is kept"
        ));
    }
    // A legacy checkpoint proves the combined tree. Only keep the copied part
    // if those very same file observations also reproduce the legacy record.
    let mut git = sha2::Sha256::new();
    if walk_tree(clone_root, CopiedGit::Upgrade(&mut git))? != saved {
        return Err(format!(
            "the tree at {slot} no longer matches its original fill record, so the clone is kept"
        ));
    }
    return Ok(hexadecimal(sha256_digest(git)));
}

/// Publish the step's working files with the original administrative digest.
/// A later write under the copied Git directory must still prevent rollback.
pub(super) fn record_fill_change(
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
    clone_root: &Path,
    administration: &str,
) -> Result<(), String> {
    let files = walk_tree(clone_root, CopiedGit::Retain)?;
    let digest: String = format!("{SPLIT_TREE}{administration}:{files}");
    return publish_fill_tree(home, slot, nonce, digest.as_str());
}

/// Finish the hasher's digest.
fn sha256_digest(hasher: sha2::Sha256) -> [u8; 32] {
    return hasher.finalize().into();
}

/// Bytes as lowercase hexadecimal.
fn hexadecimal(digest: [u8; 32]) -> String {
    return crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::bytes_as_hexadecimal(digest.as_slice());
}

/// What:
///  Explain why the add cannot safely discard this tree.
/// Why:
///  A later resume must not destroy a person's work in a half-filled worktree,
///  so it names the slot,
///  the clone and the snapshot kept,
///  and gives the two commands that get the slot out of its state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = the_tree_is_kept_line(slot, cloneDataset, snapshot, why);
/// ```
pub(crate) fn the_tree_is_kept_line(
    slot: &str,
    slot_path: &Path,
    clone_dataset: &str,
    origin_snapshot: &str,
    why: &str,
) -> String {
    return format!(
        "the add cannot prove that the worktree at `{slot}` ({}) is unchanged ({why}). An interrupted fill can leave a difference even without an edit. The tree, clone `{clone_dataset}` and snapshot `{origin_snapshot}` are kept. The checks include file length, mode, modification time and change time. Save your work elsewhere first. If you can undo the difference, run the add again at `{slot}`. If you no longer need this copy, request removal with `git worktree remove --force -- {slot}`",
        slot_path.display()
    );
}

/// What:
///  Order two names by their exact bytes.
/// Why:
///  The digest sorts entries by raw bytes,
///  and `sort_unstable_by` asks a named function rather than a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function osStringBytesOrder(left: OsString, right: OsString): number {
///   return Buffer.compare(left, right);
/// }
/// ```
fn os_string_bytes_order(
    left: &OsString,
    right: &OsString,
) -> std::cmp::Ordering {
    return left.as_bytes().cmp(right.as_bytes());
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_proof_tree_tests.rs"]
mod tests;
