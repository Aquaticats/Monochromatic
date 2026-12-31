//! What:
//!  The package and build state a copy leaves out,
//!  asked of `chromapm leaves-out`.
//! Why:
//!  Chromapm owns every package manager's store,
//!  cache and build-state names,
//!  and the wrapper owns only Git,
//!  worktrees and its own records.
//!  A missing,
//!  old or failing chromapm therefore leaves out no package state at all:
//!  the copy carries more and the worktree is still made.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = await packageLeaveOuts(folder, trackedPaths, searchPath, startDirectory);
//! ```

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The repository paths chromapm answered for one folder,
///  sorted so one prefix check answers for each walked path.
/// Why:
///  A path and everything below it are left out,
///  and a sorted set finds every ancestor prefix of a path without reading a list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PackageLeaveOuts = ReadonlySet<string>;
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct PackageLeaveOuts {
    /// The validated paths chromapm named.
    paths: BTreeSet<Vec<u8>>,
}

impl PackageLeaveOuts {
    /// What:
    ///  The empty answer a failed or absent chromapm gives.
    /// Why:
    ///  A copy without an answer leaves out nothing for package reasons.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const none = new Set<string>();
    /// ```
    pub(crate) fn none() -> PackageLeaveOuts {
        return PackageLeaveOuts {
            paths: BTreeSet::new(),
        };
    }

    /// What:
    ///  Whether a repository path is one chromapm named or lies below one.
    /// Why:
    ///  The walk asks this for every entry it meets.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// leaveOuts.has(path) || leaveOuts.has(ancestorOf(path))
    /// ```
    pub(crate) fn skips(
        &self,
        relative_path: &[u8],
    ) -> bool {
        let mut end: usize = relative_path.len();
        loop {
            if self.paths.contains(&relative_path[..end]) {
                return true;
            }
            let Some(at) = relative_path[..end]
                .iter()
                .rposition(|byte| return *byte == b'/')
            else {
                return false;
            };
            end = at;
        }
    }
}

/// What:
///  The package leave-outs chromapm answers for one folder,
///  and one line to print when there is no answer.
/// Why:
///  Every copy path calls this one question;
///  no answer leaves out nothing for package reasons and says so once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packageLeaveOuts(folder: string, trackedPaths: string[], searchPath?: string, startDirectory = cwd()): [PackageLeaveOuts, string?]
/// ```
pub(crate) fn package_leave_outs(
    _folder: &Path,
    _tracked_paths: &[Vec<u8>],
    _search_path: Option<&OsStr>,
    _start_directory: &Result<PathBuf, String>,
) -> (PackageLeaveOuts, Option<String>) {
    return (PackageLeaveOuts::none(), None);
}

/// Controls of the package leave-outs a copy asks chromapm for.
#[cfg(test)]
#[path = "worktree_copy_leaves_out_tests.rs"]
mod tests;
