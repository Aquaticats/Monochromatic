//! What:
//!  The digest record of the mounted clone's tree while the fill writes it,
//!  its publication,
//!  and its reading.
//! Why:
//!  A recovery command that rolls back a mounted slot must prove the tree is the tree the add last wrote,
//!  so a person's edit is kept instead of destroyed with the clone.
//!  The digest is replaced whole after each step that changes the tree,
//!  and the nonce keeps another add's record from being read as this add's proof.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! publishFillTree(home, slot, nonce, digest);
//! const digest = readFillTree(home, slot, nonce); // null: absent
//! removeTheFillTree(home, slot);
//! ```

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::{
    ReadRefusal,
    read_regular_file,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file;
use std::path::{
    Path,
    PathBuf,
};

/// The suffix of the fill tree's digest record.
pub const FILL_TREE_SUFFIX: &str = ".fill-tree";

/// The most bytes of one fill tree record this reader takes.
const FILL_TREE_LIMIT: u64 = 1024;

/// The fill tree record's name for one slot.
pub fn fill_tree_name(slot: &str) -> String {
    return format!("{slot}{FILL_TREE_SUFFIX}");
}

/// What:
///  Publish the digest of the mounted clone's tree at the fill tree name.
/// Why:
///  A killed fill leaves the last digest it wrote,
///  and a recovery command compares the mounted tree with that digest
///  before it unmounts or destroys the clone.
///
/// # Errors
/// The record cannot be written.
pub fn publish_fill_tree(
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
    digest: &str,
) -> Result<(), String> {
    let path: PathBuf = home.join(fill_tree_name(slot));
    let text: String = format!("nonce={}\ntree={digest}\n", nonce.as_str());
    if let Err(error) = replace_private_file(path.as_path(), text.as_bytes()) {
        return Err(format!(
            "the fill tree record {} cannot be written ({error})",
            path.display()
        ));
    }
    return Ok(());
}

/// What:
///  Read the digest of this add's fill tree,
///  or nothing when no record of this add's nonce stands.
/// Why:
///  A missing record,
///  another add's record and a damaged record all fail to prove the tree is this add's own,
///  and the caller keeps the tree rather than guessing.
///
/// # Errors
/// The record cannot be read,
/// is not text,
/// or holds no tree line.
pub fn read_fill_tree(
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
) -> Result<Option<String>, String> {
    let path: PathBuf = home.join(fill_tree_name(slot));
    let bytes: Vec<u8> = match read_regular_file(path.as_path(), FILL_TREE_LIMIT) {
        Ok(found) => found,
        Err(ReadRefusal::Missing) => return Ok(None),
        Err(refusal) => {
            return Err(format!(
                "the fill tree record {} cannot be read ({refusal:?})",
                path.display()
            ));
        }
    };
    let text: String = match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(_not_text) => {
            return Err(format!(
                "the fill tree record {} is not text",
                path.display()
            ));
        }
    };
    let mut record_nonce: Option<String> = None;
    let mut tree: Option<String> = None;
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            return Err(format!(
                "the fill tree record {} holds a line without `=`",
                path.display()
            ));
        };
        match key {
            "nonce" => record_nonce = Some(String::from(value)),
            "tree" => tree = Some(String::from(value)),
            _other => {}
        }
    }
    if record_nonce.as_deref() != Some(nonce.as_str()) {
        return Ok(None);
    }
    let Some(digest) = tree else {
        return Err(format!(
            "the fill tree record {} names no tree digest",
            path.display()
        ));
    };
    return Ok(Some(digest));
}

/// Remove the fill tree record at the slot,
/// reading a name already gone as done.
pub fn remove_the_fill_tree(
    home: &Path,
    slot: &str,
) {
    let path: PathBuf = home.join(fill_tree_name(slot));
    let _removed: std::io::Result<()> = std::fs::remove_file(path.as_path());
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_fill_tree_store_tests.rs"]
mod tests;
