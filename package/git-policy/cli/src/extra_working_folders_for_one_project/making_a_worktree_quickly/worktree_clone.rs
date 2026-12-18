//! What:
//!  Rung 2 of the cheap-worktree ladder:
//! each tracked file of the clean source is cloned (`FICLONE`) into the new worktree with the source's mode and times,
//! and the source's index is installed with fresh stat fields
//!  for the paths the rung's fence may carry.
//! Why:
//!  A clone shares every data block with the source on btrfs,
//! on XFS with reflink and inside an overlay,
//! which the snapshot rung cannot reach (overlayfs and XFS have reflink but no subvolumes).
//! It takes no less time than Git's checkout on btrfs (`doc/planning/cli-git-btrfs-worktree.md`,
//! option B),
//! so it saves disk,
//! not time,
//! and it is the accelerated rung where a snapshot is impossible.
//! The wrapper's own index writer is `rewrite_index_stat_with`:
//! with each file's size and modification time kept,
//! only the inode,
//! change time and device of every entry change.
//! A path the conversion fence leaves to Git is written with no stat data at all
//! (`install_the_index_beside_the_write`),
//! and the index keeps a name of its own until Git has written those paths
//! (`PendingIndex::publish`),
//!  so no worktree index exists while a converted path still carries the source's bytes.
//! The first failure ends the rung with its reason,
//! the entries this run created stay (a name cannot be checked and unlinked in one step),
//! and Git's own checkout completes the worktree and overwrites the tracked ones.
//!  Every source file is opened below a held handle of the source root without following a link,
//! and its descriptor's metadata,
//! not a path,
//! is compared with the frozen index entry before and after the clone;
//! every destination entry is created below a held handle of the destination.
//! A directory swapped for a link while the run goes on is an error,
//!  never a detour.
//! The rung is split across siblings because this file is over the line limit:
//! this one holds the run's entry points and the records it answers,
//! `worktree_clone_entry.rs` clones one entry,
//! `worktree_clone_entries.rs` runs the entries on this thread,
//! `worktree_clone_slices.rs` cuts them into slices of the blocking pool,
//! and `worktree_clone_index.rs` installs the index with the fields the clones recorded.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const cloned = cloneTrackedBytes(source, destination); // throws a reason
//! installTheIndex(admin, seed, cloned.stats, written, hashLength); // throws a reason
//! ```

use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::HostResources;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::side_by_side_on_the_runtime::AJob;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_rewrite_contract::StatFields;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::StatEntry;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::stored_stats;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_entries::clone_with_entries;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_entry::{
    Seams,
    do_nothing,
};
#[cfg(any(test, feature = "measurement-routes"))]
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_index::install_the_index;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_paths::Created;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_paths::Directories;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_slices::{
    clone_in_slices,
    clone_worker_count,
};
use crate::waits_logs_names_and_checksums_used_everywhere::lines_about_worktrees_and_large_files::message_when_a_step_on_a_path_fails::subject_failure;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::SnapshotSource;
use std::collections::HashMap;
#[cfg(any(test, feature = "measurement-routes"))]
use std::collections::HashSet;
use std::ffi::OsString;
use std::fs::File;
use std::path::Path;
use std::sync::Arc;

/// What:
///  What a successful clone run holds:
/// the entries it created.
/// Why:
///   A later step that fails (the tree difference) reports them;
/// Git's own checkout then overwrites the tracked ones,
/// and the rest stay as untracked files for the person to remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Cloned = { created: Created[] };
/// ```
#[derive(Debug)]
pub struct Cloned {
    /// The entries created,
    /// in creation order.
    created: Vec<Created>,
}

impl Cloned {
    /// The entries the run created,
    /// in creation order.
    pub fn created(&self) -> &[Created] {
        return self.created.as_slice();
    }

    /// The entries the run created,
    /// in creation order,
    /// as the caller's own.
    pub fn into_created(self) -> Vec<Created> {
        return self.created;
    }
}

/// What:
///  What a clone run holds before any index is installed:
/// the entries it created,
/// and the stat fields of every file and link it made,
///  by path.
/// Why:
///   The index install is a step of its own,
/// so the fence beside the clone can answer between the copy and the install,
/// and a path Git still has to write is written with no stat data and published only after Git writes it
/// (`worktree_clone_index`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClonedBytes = { created: Created[]; stats: Map<string, StatFields> };
/// ```
#[derive(Debug)]
pub struct ClonedBytes {
    /// The entries created,
    /// in creation order.
    created: Vec<Created>,
    /// The stat fields of the objects made,
    /// by path.
    stats: HashMap<Vec<u8>, StatFields>,
}

impl ClonedBytes {
    /// The entries the run created,
    /// in creation order.
    pub fn created(&self) -> &[Created] {
        return self.created.as_slice();
    }

    /// The stat fields of the objects made,
    /// by path.
    pub fn stats(&self) -> &HashMap<Vec<u8>, StatFields> {
        return &self.stats;
    }

    /// The entries the run created,
    /// in creation order,
    /// as the caller's own.
    pub fn into_created(self) -> Vec<Created> {
        return self.created;
    }
}

/// What:
///  The components of a path joined with slashes,
/// as text.
/// Why:
///   The report names a few of the entries the clones created.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// names.join('/')
/// ```
fn joined_names(names: &[OsString]) -> String {
    let mut parts: Vec<String> = Vec::new();
    for name in names {
        parts.push(name.to_string_lossy().into_owned());
    }
    return parts.join("/");
}

/// What:
///  The report of entries a clone run created and leaves in place.
/// Why:
///   The tracked ones are overwritten by the checkout that completes the worktree;
/// any other stays as an untracked file,
/// and the person is told where to look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = leftover_report(created, destination);
/// ```
pub fn leftover_report(
    created: &[Created],
    destination: &Path,
) -> String {
    // The first three entries that are not directories, as `filter` and `take` chose them.
    let mut shown: Vec<String> = Vec::new();
    for entry in created {
        if entry.directory {
            continue;
        }
        if shown.len() == 3 {
            break;
        }
        shown.push(joined_names(entry.names.as_slice()));
    }
    // What:
    //  Name the example only when a file was created, so a run that made only directories is not reported as
    //  "(for example )".
    // Why:
    //  The entries left behind are mostly directories from a run that ended early, and an empty parenthesis reads as a
    //  missing name rather than as no file.
    let example: String = match shown.is_empty() {
        true => String::new(),
        false => format!(" (for example {})", shown.join(", ")),
    };
    return format!(
        "{} entries the clones created stay in {}{example}; the checkout that completes the worktree overwrites the tracked ones, and `git -C {} status` lists any other as untracked",
        created.len(),
        destination.display(),
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_under_a_dot_slash(
            destination.as_os_str().as_encoded_bytes()
        )
    );
}

/// The run itself for one entry set:
/// every entry in the slices the budget of `host` allows,
/// with the caller's job beside them when it has one;
/// the caller installs the index,
/// and removes `created` when this fails.
fn clone_these_entries<S, T>(
    source: &SnapshotSource,
    entries: Vec<StatEntry>,
    destination: &File,
    created: &mut Vec<Created>,
    host: &HostResources,
    mut beside: Option<AJob<S, T>>,
) -> Result<(HashMap<Vec<u8>, StatFields>, Option<T>), String>
where
    S: Clone + Send + 'static,
    T: Send + 'static,
{
    let workers: usize = clone_worker_count(entries.len(), host);
    if workers > 1 {
        return clone_in_slices(
            source,
            Arc::from(entries),
            destination,
            created,
            workers,
            beside,
        );
    }
    // A repository below the clone's break-even has no second thread for the copies, so the work beside them runs
    // first: it is the same answer, and on this size running it beside a one-thread copy would buy nothing.
    let mut beside_answer: Option<T> = None;
    if let Some((state, work)) = beside.take() {
        beside_answer = Some(work(state));
    }
    let mut directories: Directories = HashMap::new();
    directories.insert(
        Vec::new(),
        subject_failure(
            destination.try_clone(),
            &"the destination handle",
            "cannot be kept",
        )?,
    );
    let mut seams: Seams<'_> = Seams {
        after_lookup: &mut do_nothing,
        after_clone: &mut do_nothing,
        before_index: &mut do_nothing,
    };
    return match clone_with_entries(
        source,
        entries.as_slice(),
        &mut directories,
        created,
        &mut seams,
    ) {
        Ok(stats) => Ok((stats, beside_answer)),
        Err(reason) => Err(reason),
    };
}

/// The run itself:
/// every tracked file in the slices the host's budget allows;
/// the caller installs the index,
/// and removes `created` when this fails.
fn clone_all<S, T>(
    source: &SnapshotSource,
    entries: Option<Vec<StatEntry>>,
    destination: &File,
    created: &mut Vec<Created>,
    beside: Option<AJob<S, T>>,
) -> Result<(HashMap<Vec<u8>, StatFields>, Option<T>), String>
where
    S: Clone + Send + 'static,
    T: Send + 'static,
{
    let Some(read) = (match entries {
        Some(read) => Some(read),
        None => stored_stats(
            source.clean.index_bytes.as_slice(),
            source.clean.hash_length,
        ),
    }) else {
        return Err(String::from("the source's index changed shape"));
    };
    // What:
    //  The host this run's budget is derived from, read once here for the copies that follow.
    // Why:
    //  This rung has no caller to name one, and one reading serves the whole entry set; the partial rung hands the host
    //  in instead, which is what lets a control state the processors and the memory its own run is budgeted on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const host = readHost();
    // ```
    let host: HostResources = HostResources::read();
    return clone_these_entries(source, read, destination, created, &host, beside);
}

/// What:
///  Clone every tracked file of the frozen index into the held `destination`.
/// On an error nothing is removed:
/// the entries this run created stay and are counted in the reason.
/// Why:
///   The bytes come first and the index install is a step of its own,
/// so the conversion fence can read its inputs and decide while these files are copied,
/// and no index exists until every path has its bytes.
/// The destination may hold files of other writers,
/// and they are not this run's to remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cloned = cloneTrackedBytes(source, destination); // throws a reason
/// ```
pub fn clone_tracked_bytes(
    source: &SnapshotSource,
    destination: &File,
) -> Result<ClonedBytes, String> {
    let mut created: Vec<Created> = Vec::new();
    return match clone_all(
        source,
        None,
        destination,
        &mut created,
        None::<AJob<(), ()>>,
    ) {
        Ok((stats, _beside)) => Ok(ClonedBytes {
            created,
            stats,
        }),
        Err(reason) => Err(if created.is_empty() {
            reason
        } else {
            format!("{reason}; {} entries it created stay", created.len())
        }),
    };
}

/// What:
///  Copy every tracked file while the caller's job runs beside the copies,
///  and give both answers.
/// Why:
///   The conversion fence's reads are the work this carries:
/// they need no runtime,
/// they change nothing the copies read,
///  and the copy is the same wait whether they run beside it or not.
/// The copies are one task of the process's runtime,
/// so the add's own thread is free while they run:
/// it runs the job itself,
///  and only then waits for the copies.
///
/// The index entries the caller already read are handed in rather than parsed again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [cloned, beside] = cloneTrackedBytesBeside(source, entries, destination, job); // throws a reason
/// ```
pub fn clone_tracked_bytes_beside<S, T>(
    source: &SnapshotSource,
    entries: Option<Vec<StatEntry>>,
    destination: &File,
    beside: AJob<S, T>,
) -> Result<(ClonedBytes, Option<T>), String>
where
    S: Clone + Send + 'static,
    T: Send + 'static,
{
    let mut created: Vec<Created> = Vec::new();
    return match clone_all(source, entries, destination, &mut created, Some(beside)) {
        Ok((stats, answered)) => Ok((
            ClonedBytes {
                created,
                stats,
            },
            answered,
        )),
        Err(reason) => Err(if created.is_empty() {
            reason
        } else {
            format!("{reason}; {} entries it created stay", created.len())
        }),
    };
}

/// What:
///  Clone every tracked file of the frozen index into the held `destination`,
/// and install that index in the held `admin` with the stat fields of every file and link made.
/// Why:
///   This is option A′ of the conversion fence's report
/// (`doc/planning/cli-git-clone-rung-conversion-fence.md`):
/// the fence was decided before the clone,
/// so every copied path is proven to hold its blob and the installed index may vouch for all of them.
/// It is kept only for a measurement build (`measurement-routes`);
/// the shipped shape
///  is `clone_tracked_bytes` and the install under a name of its own around a fence that runs beside the copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cloned = cloneTrackedFiles(source, destination, admin); // throws a reason
/// ```
#[cfg(any(test, feature = "measurement-routes"))]
pub fn clone_tracked_files(
    source: &SnapshotSource,
    destination: &File,
    admin: &File,
) -> Result<Cloned, String> {
    let cloned: ClonedBytes = clone_tracked_bytes(source, destination)?;
    install_the_index(
        admin,
        source.clean.index_bytes.as_slice(),
        cloned.stats(),
        &HashSet::new(),
        source.clean.hash_length,
    )?;
    return Ok(Cloned {
        created: cloned.created,
    });
}

/// What:
///  Copy `entries` of the source while the caller's job runs beside the copies,
///  within the budget of `host`,
///  and give both answers,
/// installing no index.
/// Why:
///   A source with uncommitted changes clones only the paths its proof settles,
/// which is a set the caller chose,
/// and its index is built from the tree rather than copied from the source;
/// the copies,
/// the slices and the work beside them are the whole rung's own,
/// so only the entry set differs.
/// The host is the caller's because the partial rung's caller names it,
/// and a control then asks about the processors and the memory it states (issue 6537).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [cloned, beside] = cloneTheseBytesBeside(source, entries, destination, host, job); // throws a reason
/// ```
pub fn clone_these_bytes_beside<S, T>(
    source: &SnapshotSource,
    entries: Vec<StatEntry>,
    destination: &File,
    host: &HostResources,
    beside: AJob<S, T>,
) -> Result<(ClonedBytes, Option<T>), String>
where
    S: Clone + Send + 'static,
    T: Send + 'static,
{
    let mut created: Vec<Created> = Vec::new();
    return match clone_these_entries(
        source,
        entries,
        destination,
        &mut created,
        host,
        Some(beside),
    ) {
        Ok((stats, answered)) => Ok((
            ClonedBytes {
                created,
                stats,
            },
            answered,
        )),
        Err(reason) => Err(if created.is_empty() {
            reason
        } else {
            format!("{reason}; {} entries it created stay", created.len())
        }),
    };
}

/// Clone rung controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_clone_tests.rs"]
mod tests;
