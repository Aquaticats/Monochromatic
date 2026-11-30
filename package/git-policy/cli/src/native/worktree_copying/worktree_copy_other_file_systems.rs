//! What:
//!  Whether one entry of a source worktree lies on the file system the worktree itself is on,
//!  and the reading of an entry's file system.
//! Why:
//!  A checkout can hold a directory that another file system is mounted on,
//!  and whatever that file system holds is no part of the checkout's own state:
//!  on 2026-11-29 the main checkout held `package/vm-builder/cli/output/`,
//!  the mount point of another dataset,
//!  with one disk image of 3,966,238,720 bytes in it,
//!  and every ignored-state copy read and wrote that whole image
//!  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "What was found").
//!  A copy stays on the checkout's own file system,
//!  so a mount point inside a checkout is left out whole and said in one line,
//!  and a worktree added from that checkout costs what the checkout itself costs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const own = deviceOf(sourceRoot);
//! if (leavesOutAnotherFileSystem(own, lstatSync(entry))) continue;
//! ```

use std::path::Path;

/// What:
///  The identifier of the file system one path stands on,
///  as the kernel reports it,
///  or nothing where the platform or a refused lookup cannot say.
/// Why:
///   Two paths on one file system answer the same number,
///  so a walk of a checkout can tell its own files from those another file system was mounted over,
///  and a path nothing can be read about is never taken for another file system's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deviceOf(path: string): bigint | undefined {
///   try { return BigInt(statSync(path, { bigint: true }).dev); } catch { return undefined; }
/// }
/// ```
#[cfg(unix)]
pub(crate) fn device_of(path: &Path) -> Option<u64> {
    use std::os::unix::fs::MetadataExt;
    // A symbolic link is not followed: the link itself is an entry of the directory that holds it.
    let metadata: std::fs::Metadata = std::fs::symlink_metadata(path).ok()?;
    return Some(metadata.dev());
}

/// What:
///  No file system number on a platform this lane does not read one on.
/// Why:
///   The copy walks the same entries everywhere,
///  and a platform that cannot answer leaves every entry in the manifest rather than inventing a rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deviceOf(path: string): bigint | undefined { return undefined; }
/// ```
// UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
#[cfg(not(unix))]
pub(crate) fn device_of(_path: &Path) -> Option<u64> {
    return None;
}

/// What:
///  The file system number of one entry the walk has already read,
///  or nothing where the platform reports none.
/// Why:
///   The walk reads each entry's metadata anyway,
///  so the file system of an entry costs no second lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deviceOfEntry(metadata: Stats): bigint | undefined { return metadata.dev; }
/// ```
#[cfg(unix)]
pub(crate) fn device_of_entry(metadata: &std::fs::Metadata) -> Option<u64> {
    use std::os::unix::fs::MetadataExt;
    return Some(metadata.dev());
}

/// What:
///  No file system number from an entry on a platform this lane does not read one on.
/// Why:
///   Keeps the walk's one call site identical on every platform.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deviceOfEntry(metadata: Stats): bigint | undefined { return undefined; }
/// ```
// UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
#[cfg(not(unix))]
pub(crate) fn device_of_entry(_metadata: &std::fs::Metadata) -> Option<u64> {
    return None;
}

/// What:
///  Whether an entry stands on another file system than the walk's own root,
///  so the walk leaves it out whole.
/// Why:
///   A mount point inside a checkout is another file system's,
///  and reading it costs what that file system holds:
///  the image measured on 2026-11-29 cost every copy 3.7 GB of reading and writing,
///  and no worktree builds anything from a VM's disk.
///  A walk root whose own file system cannot be read,
///  and an entry whose file system cannot be read,
///  are not left out:
///  nothing was proven about either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const leavesOut = (own: bigint | undefined, entry: bigint | undefined) => own !== undefined && entry !== undefined && own !== entry;
/// ```
pub(crate) fn leaves_out_another_file_system(
    own_device: Option<u64>,
    entry_device: Option<u64>,
) -> bool {
    let (Some(own), Some(entry)) = (own_device, entry_device) else {
        return false;
    };
    return own != entry;
}

/// Controls of the file system reading stay out of the release executable.
#[cfg(test)]
#[path = "worktree_copy_other_file_systems_tests.rs"]
mod tests;
