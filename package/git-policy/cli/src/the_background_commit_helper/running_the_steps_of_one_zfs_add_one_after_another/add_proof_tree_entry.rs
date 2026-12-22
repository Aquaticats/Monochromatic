//! Encode the fields of a single mounted entry in the order used in rollback records.
//! Both record formats consume the same bytes so a legacy upgrade can use one observation.

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::read_link_at;
use std::ffi::OsString;
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};

/// The kind byte the digest carries for a directory.
pub(super) const DIRECTORY_TAG: u8 = 1;
/// The kind byte the digest carries for a regular file.
pub(super) const REGULAR_TAG: u8 = 2;
/// The kind byte the digest carries for a symbolic link.
pub(super) const LINK_TAG: u8 = 3;
/// The kind byte the digest carries for any other entry.
const OTHER_TAG: u8 = 4;

/// Encode one length-prefixed field.
fn add_bytes(
    encoded: &mut Vec<u8>,
    bytes: &[u8],
) {
    encoded.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
    encoded.extend_from_slice(bytes);
}

/// Append the path followed by the entry type and the fields that apply to that type.
pub(super) fn add_entry(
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
