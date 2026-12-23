//! What:
//!  Removing a fixture tree of any depth without ever following a link out of it.
//! Why:
//!  `std::fs::remove_dir_all` opens each folder beneath the one it holds and refuses a link there,
//!  so a program that swaps a folder for a link meanwhile cannot lead the removal into another tree.
//!  It holds one open folder per level,
//!  and a user service starts with a lower soft limit of open files than a session,
//!  so a deep tree ended there with `Too many open files`.
//!  The removal stays the standard library's,
//!  and only the limit moves while it runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // fixture-tree-removal-that-follows-no-link.ts: removeTheTree(root)
//! ```

/// What:
///  `Path` is a borrowed filesystem path;
///  its owned sibling is `PathBuf` and its text sibling is `&str`.
/// Why:
///  The removal only reads where the tree is,
///  and a folder's name on disk need not be text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string there.
/// ```
use std::path::Path;

/// What:
///  Remove the tree at `root`,
///  a second time with every open file the process may have when the first ran out of them.
/// Why:
///  A walk of paths would need fewer open files,
///  but it opens a folder again by its name later and would follow a link that took the name meanwhile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeTheTree(root: string): void {
///   try { rmSync(root, { recursive: true }); }
///   catch (error) {
///     if (error.code !== 'EMFILE') throw error;
///     withTheHighestLimit(() => rmSync(root, { recursive: true }));
///   }
/// }
/// ```
#[cfg(unix)]
pub(super) fn remove_the_tree(root: &Path) -> std::io::Result<()> {
    let refused: std::io::Error = match std::fs::remove_dir_all(root) {
        Ok(()) => return Ok(()),
        Err(error) => error,
    };
    if refused.raw_os_error() != Some(libc::EMFILE) {
        return Err(refused);
    }
    let mut before: libc::rlimit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: the pointer names `before`, a whole `rlimit` that outlives the call.
    let read: libc::c_int = unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &raw mut before) };
    if read != 0 || before.rlim_cur == before.rlim_max {
        // Nothing is left to raise, so the first answer is the true one.
        return Err(refused);
    }
    let raised: libc::rlimit = libc::rlimit {
        rlim_cur: before.rlim_max,
        rlim_max: before.rlim_max,
    };
    // SAFETY: the pointer names `raised`, a whole `rlimit` that outlives the call.
    let set: libc::c_int = unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &raw const raised) };
    if set != 0 {
        return Err(refused);
    }
    let removed: std::io::Result<()> = std::fs::remove_dir_all(root);
    // What: the limit goes back to what the test process had.
    // Why:  a test after this removal may measure that very limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.setrlimit('nofile', before);
    // ```
    // SAFETY: the pointer names `before`, which `getrlimit` filled.
    let restored: libc::c_int = unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &raw const before) };
    if restored != 0 {
        return Err(std::io::Error::last_os_error());
    }
    return removed;
}

/// What:
///  Remove the tree at `root` where no such limit exists.
/// Why:
///  The standard library's removal is the whole job there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeTheTree(root: string): void { rmSync(root, { recursive: true }); }
/// ```
#[cfg(not(unix))]
pub(super) fn remove_the_tree(root: &Path) -> std::io::Result<()> {
    return std::fs::remove_dir_all(root);
}

#[cfg(all(test, unix))]
#[path = "fixture_tree_removal_that_follows_no_link_tests.rs"]
mod tests;
