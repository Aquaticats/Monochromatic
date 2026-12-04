//! What:
//! The removal of the older versions of this repository's own release-archive tools,
//! which the walk over the version directories does not judge.
//! Why:
//! Older repository-published tools are never kept,
//! whichever route installed them,
//! and only a tool some known lock names is judged here:
//! an archive directory nothing names cannot be told from a third-party tool's.
//! A version a running process holds stays,
//! so the files it is reading are not unlinked under it.
//! It sits in a file of its own because the prune next to it is longer than a person reads at once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-release-archives.ts
//! export function pruneArchives(scope: Scope, named: Map<string, NamedArchive>, dryRun: boolean, removed: string[], running: WhatTheRunningProcessesHold): void;
//! ```

/// Imports the sorted collection the tools some known lock names are held in.
use std::collections::BTreeMap;
/// Imports what this file uses from `std::path`:
/// the toolchain root it works under,
/// and the path of a version directory it removes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;

/// Imports `ToolchainError` from `super::super::super::error`.
use super::super::super::error::ToolchainError;
/// Imports the install directory of one tool version.
use super::super::super::layout::tool_install_dir;
/// Imports the release-archive tools a lock names,
/// their removal plan and their link.
use super::super::super::published_archive::{
    NamedArchive,
    plan_archive_prune,
    point_current_at_newest_archive,
    present_archive_versions,
};
/// Imports the scope whose toolchain root this prune works on.
use super::super::super::scope::Scope;
/// Imports what a failed run says it removed.
use super::super::what_a_failed_run_says_it_removed::{
    after_removing,
    remove_a_version_directory,
};
/// Imports the answer a running process is judged by,
/// which keeps a version a process holds.
use super::super::what_the_running_processes_hold::WhatTheRunningProcessesHold;

/// What:
/// Deletes (or,
/// with `dry_run`,
/// lists) the versions of repository-published release-archive tools that are older than the newest finished one,
/// and points each tool's `current` link at that version.
/// Why:
/// Older repository-published tools are never kept,
/// whichever route installed them.
/// Only tools some known lock names are judged:
/// an archive directory nothing names cannot be told from a third-party tool's.
/// A version a running process holds stays,
/// so the files it is reading are not unlinked under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function pruneArchives(scope: Scope, named: Map<string, NamedArchive>, dryRun: boolean, removed: string[], running: WhatTheRunningProcessesHold): void
/// ```
pub(super) fn prune_archives(
    scope: &Scope,
    named: &BTreeMap<String, NamedArchive>,
    dry_run: bool,
    removed: &mut Vec<PathBuf>,
    running: &WhatTheRunningProcessesHold,
) -> Result<(), ToolchainError> {
    let present = present_archive_versions(&scope.toolchain_root, named);
    if !dry_run {
        // What: every named archive tool's `current` is repointed before anything is deleted.
        // Why: it names the newest finished version, which is never one of the deletions below,
        // so moving the link first leaves a run killed at any later point with a link that resolves.
        for (id, archive) in named {
            point_current_at_newest_archive(&scope.toolchain_root, id, &archive.first_bin)
                .map_err(|error| return after_removing(error, removed))?;
        }
    }
    for (id, version) in plan_archive_prune(&present) {
        let directory: PathBuf = tool_install_dir(&scope.toolchain_root, &id, &version)
            .map_err(|error| return after_removing(error, removed))?;
        // What: whether a running process holds this version.
        // Why: the files a running program reads are unlinked under it by a removal,
        // so a version a process holds is no version this pass deletes, and the next pass judges it again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (running.keeps(directory)) continue;
        // ```
        if running.keeps(&directory) {
            continue;
        }
        // What: whether this run unlinked the copy, which is false when another prune took it first.
        // Why: the same rule the cargo versions follow, on the same window between this run's read and its deletions.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!dryRun && removeAVersionDirectory(directory, removed)) removed.push(directory);
        // ```
        if !dry_run && !remove_a_version_directory(&directory, removed)? {
            continue;
        }
        removed.push(directory);
    }
    return Ok(());
}
