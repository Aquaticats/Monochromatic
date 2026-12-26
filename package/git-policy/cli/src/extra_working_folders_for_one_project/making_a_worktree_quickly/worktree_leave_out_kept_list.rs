//! What:
//!  The list of folders a full walk found to leave out of a new worktree,
//!  written beside its slot's record for a later add to follow.
//! Why:
//!  A later add reads the list and only walks what changed since that snapshot,
//!  so the list goes beside the record it belongs to,
//!  is written through one rename,
//!  and its bytes and names are the format module's and the record folder's own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! writeKeptListAtomically(path, list);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
use std::io::Write as _;
use std::path::{
    Path,
    PathBuf,
};

pub use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_list_format::{
    KeptLeftOut,
    KeptList,
    LEAVE_OUT_RULES_VERSION,
    ObjectIdentity,
    decode_kept_list,
    encode_kept_list,
    read_kept_list,
};
pub use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::SnapshotIdentity;
pub(crate) use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::{
    LEAVE_OUT_LIST_SUFFIX,
    leave_out_list_file_name,
    list_file_owner,
};

/// A digest of the index-tracked directory set,
/// independent of how the set was iterated.
pub(crate) fn tracked_dirs_digest(tracked: &std::collections::HashSet<Vec<u8>>) -> u64 {
    let mut sorted: Vec<&Vec<u8>> = tracked.iter().collect();
    sorted.sort();
    let mut digest: u64 = 0xcbf2_9ce4_8422_2325;
    for path in sorted {
        digest ^= path.len() as u64;
        digest = digest.wrapping_mul(0x0000_0100_0000_01b3);
        for byte in path {
            digest ^= u64::from(*byte);
            digest = digest.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    return digest;
}

/// The mode bits whose file type says whether an object is a folder.
/// Why:
///  A renamed or created object's identity carries its mode,
/// so the change set says whether it is a folder.
pub fn mode_is_folder(mode: u32) -> bool {
    return (mode & (libc::S_IFMT as u32)) == (libc::S_IFDIR as u32);
}

/// Write a list to `path` through a temporary file and one rename,
/// or write nothing.
/// Why:
///  A kill or a failed write leaves the previous list in place,
/// never half of this one.
///
/// # Errors
/// The list does not fit,
/// the temporary file cannot be written,
/// or the rename fails.
pub fn write_kept_list_atomically(
    path: &Path,
    list: &KeptList,
) -> Result<(), String> {
    let mut nothing: NoAfterTheWrite = NoAfterTheWrite;
    return write_kept_list_atomically_with(path, list, &mut nothing);
}

/// What a caller does after the temporary file is written and before the rename.
pub(crate) trait AfterTheWrite {
    /// Called after the temporary file is written and before the rename.
    fn after_the_write(&mut self);
}

/// Does nothing after the temporary file is written.
pub(crate) struct NoAfterTheWrite;

impl AfterTheWrite for NoAfterTheWrite {
    fn after_the_write(&mut self) {}
}

/// Write the new temporary file,
/// or answer the write failure.
fn write_the_new_file(
    temporary: &Path,
    bytes: &[u8],
) -> std::io::Result<()> {
    let mut file: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(temporary)?;
    file.write_all(bytes)?;
    return Ok(());
}

/// Write a list to `path` through a temporary file and one rename,
/// calling `after_write` after the temporary file is written and before the rename,
/// or write nothing.
///
/// # Errors
/// The list does not fit,
/// the temporary file cannot be written,
/// or the rename fails.
pub(crate) fn write_kept_list_atomically_with(
    path: &Path,
    list: &KeptList,
    after_write: &mut dyn AfterTheWrite,
) -> Result<(), String> {
    let bytes: Vec<u8> = encode_kept_list(list)?;
    let parent: &Path = match path.parent() {
        Some(folder) => folder,
        None => return Err(String::from("the kept list path has no parent folder")),
    };
    let unique: String = match random_uuid() {
        Ok(name) => name.replace('-', ""),
        Err(error) => {
            return Err(format!(
                "no temporary name for the kept list could be made ({})",
                error.0
            ));
        }
    };
    let temporary: PathBuf = parent.join(format!(".cli-git-leave-out-list-{unique}"));
    let written: std::io::Result<()> =
        write_the_new_file(temporary.as_path(), bytes.as_slice());
    if let Err(error) = written {
        let _ignored: std::io::Result<()> = std::fs::remove_file(temporary.as_path());
        return Err(format!("the kept list cannot be written ({error})"));
    }
    after_write.after_the_write();
    if let Err(error) = std::fs::rename(temporary.as_path(), path) {
        let _ignored: std::io::Result<()> = std::fs::remove_file(temporary.as_path());
        return Err(format!(
            "the kept list cannot be renamed into place ({error})"
        ));
    }
    return Ok(());
}
