//! What:
//! The older finished copies of one tool in one toolchain root,
//! newest first,
//! each with the directory it sits in and the declared bins it really holds.
//! Why:
//! A copy the winner makes redundant is a version of the tool that finished installing
//! and is older than the winner,
//! and only a bin whose file is there is a bin a link could have been made to,
//! so both questions are answered while the copies are collected rather than later per link.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-older-copies-in-a-root.ts
//! function olderCopiesIn(root: string, tool: LockedTool, winner: WinningCopy): LoserCopy[]
//! ```

/// Imports `Ordering` from `std::cmp`,
/// the answer of a comparison,
/// whose siblings are a boolean and the `PartialOrd` ordering an optional comparison gives.
use std::cmp::Ordering;
/// Imports `Path` and `PathBuf` from `std::path`,
/// the borrowed path of the root the copies are looked for in and the owned path of one bin inside it.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `compare_versions` from the crate's version module,
/// the one comparison of two version strings this crate uses.
use crate::version::compare_versions;

/// Imports `WinningCopy` from the across roots module,
/// the newest copy of the tool in either root,
/// which decides which versions of this root are older.
use super::super::across_roots::WinningCopy;
/// Imports `finished_versions_of` from the cargo installs module,
/// the versions of a tool in a root whose install finished.
use super::super::cargo_installs::finished_versions_of;
/// Imports `LockedTool` from the toolchain model,
/// the record of a tool the lock names.
use super::super::model::LockedTool;
/// Imports `LoserCopy` from the sibling file that holds the shapes of a plan,
/// the record of one older copy.
use super::the_shapes_a_plan_is_made_of::LoserCopy;
/// Imports where one version's copy sits in a root,
/// and the file of one declared bin inside it.
use super::where_a_versions_copy_sits_in_a_root::{
    bin_in,
    version_dir_in,
};

/// The older copies of the tool in `root`,
/// newest first,
/// each with its declared bins.
pub(super) fn older_copies_in(
    root: &Path,
    tool: &LockedTool,
    winner: &WinningCopy,
) -> Vec<LoserCopy> {
    let mut copies: Vec<LoserCopy> = Vec::new();
    for version in finished_versions_of(root, tool) {
        if compare_versions(&version, &winner.version) != Ordering::Less {
            continue;
        }
        let Some(directory) = version_dir_in(root, tool, &version) else {
            continue;
        };
        let mut bins: Vec<(String, PathBuf)> = Vec::new();
        for bin in &tool.declaration.bins {
            if let Some(file) = bin_in(&directory, tool, bin) {
                bins.push((bin.clone(), file));
            }
        }
        copies.push(LoserCopy {
            version,
            directory,
            bins,
        });
    }
    return copies;
}
