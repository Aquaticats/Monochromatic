//! What:
//!  Whether a path already holds what a putting back would write there.
//! Why:
//!  A merge that was never installed left the person's files and index entries as they were,
//!  and writing them back once more would take the index lock,
//!  so a command would wait up to its ceiling for another program in order to change nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (holdsAlready(location, write)) continue;
//! ```

/// The reader that opens a plain file alone,
/// so a pipe at the path cannot hold a command.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file;
/// What the putting back plans for one file.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_write_forms::FileWrite;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// The mode Git records for a symbolic link.
const LINK_MODE: &str = "120000";

/// The mode Git records for a file its owner may run.
const RUNNABLE_MODE: &str = "100755";

/// What:
///  Whether the entry at `location` is already what `planned` would leave there:
///  the same kind,
///  the same bytes and the same permission bits.
/// Why:
///  The bytes on disk are compared rather than the object Git records,
///  because two different files can clean to one object.
///  Anything that cannot be read answers no,
///  and the path is written as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdsAlready(location: string, planned: FileWrite): boolean;
/// ```
#[cfg(unix)]
pub(crate) fn holds_already(
    location: &Path,
    planned: &FileWrite,
) -> bool {
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::PermissionsExt;
    let found: std::io::Result<std::fs::Metadata> = std::fs::symlink_metadata(location);
    let (bytes, mode, the_persons_bits): (&[u8], &str, Option<u32>) = match planned {
        FileWrite::Leave => return true,
        FileWrite::Remove => {
            return matches!(found, Err(error) if error.kind() == std::io::ErrorKind::NotFound);
        }
        FileWrite::Bytes {
            bytes,
            mode,
            the_persons_bits,
        } => (bytes.as_slice(), mode.as_str(), *the_persons_bits),
    };
    let Ok(metadata) = found else {
        return false;
    };
    if mode == LINK_MODE {
        return match std::fs::read_link(location) {
            Ok(target) => target.as_os_str().as_bytes() == bytes,
            Err(_unread) => false,
        };
    }
    if !metadata.is_file() {
        return false;
    }
    let bits: u32 = metadata.permissions().mode() & 0o7777;
    let bits_match: bool = match the_persons_bits {
        Some(wanted) => bits == wanted & 0o7777,
        None => (bits & 0o100 != 0) == (mode == RUNNABLE_MODE),
    };
    // A file longer than what would be written is refused by the limit, so it is not read whole to learn that it differs.
    if !bits_match {
        return false;
    }
    return match read_plain_file(location, bytes.len() as u64) {
        Ok(held) => held == bytes,
        Err(_unread) => false,
    };
}

/// Where permission bits cannot be read this way,
/// every path is written.
#[cfg(not(unix))]
pub(crate) fn holds_already(
    _location: &Path,
    planned: &FileWrite,
) -> bool {
    return matches!(planned, FileWrite::Leave);
}
