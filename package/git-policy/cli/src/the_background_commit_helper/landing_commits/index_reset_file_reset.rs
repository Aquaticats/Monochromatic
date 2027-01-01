//! What:
//!  The update itself:
//!  read the private index and the commit's tree,
//!  reset the names to the commit,
//!  record the worktree's stat data where a file proves it holds the commit's bytes,
//!  and write the file back as Git would.
//! Why:
//!  Everything the follow-up `git reset --no-refresh` needed is in the
//!  repository files the wrapper already reads in process,
//!  and any index form,
//!  configuration or hook the port does not reproduce returns nothing so the caller runs Git's own command,
//!  which is why every decline below is one `?` rather than a partial write.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const names = resetFile({ git, repository, new, paths, built, times }); // Uint8Array[] | undefined
//! ```

/// The checksums the trailer is written with,
/// and the names this update resets.
use super::index_reset_file_names_and_checksums::{
    names_of,
    sha1_bytes,
    sha256_bytes,
};
/// The index file read into entries,
/// and the attribute directories its entries name.
use super::index_reset_file_reading::{
    indexed_attribute_directories,
    read_index,
};
/// The layout,
/// settings and objects the update reads around the index file.
use super::index_reset_file_surroundings::{
    Surroundings,
    surroundings,
};
/// The index file written as Git writes it,
/// and whether its checksum is written.
use crate::reading_what_git_saved_on_disk::writing_the_whole_index_file_as_git_writes_it::index_full_write::{
    Trailer,
    write_full_index,
};
/// The in-memory reset of the entries Git's own command performs.
use crate::the_background_commit_helper::landing_commits::index_reset::reset_paths;
/// The stat data learned before the lock was taken.
use crate::the_background_commit_helper::landing_commits::index_stat_refreshed_before_the_lock::StatRefreshedBeforeTheLock;
/// The rename that installs the written file over the live index.
use crate::the_background_commit_helper::landing_commits::index_reset_publish::publish;
/// The trees a path-limited reset reads.
use crate::the_background_commit_helper::landing_commits::index_reset_tree::{
    root_tree,
    tree_entries_at,
};
/// The stat data the index the commit was staged through can vouch for,
/// and the fewest paths a change list holds before reading that index is worth its cost.
use crate::the_background_commit_helper::landing_commits::index_reset_worktree_stat_carried::{
    CarriedStat,
    INDEX_ENTRIES_PER_PROVEN_PATH,
};
/// Where a new entry's stat data comes from,
/// and the proof that answers with the worktree's.
use crate::the_background_commit_helper::landing_commits::index_reset_worktree_stat_landing::LandingStat;
use crate::the_background_commit_helper::landing_commits::index_reset_worktree_stat_source::WorktreeStat;
/// The index paths a caller hands the landing.
use crate::what_a_landed_commit_owes_the_index::service_land_follow_index_reset::IndexPaths;
/// The length of one object name in the repository's hash.
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::name_length;
/// The object hash the file is written in.
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
/// One entry of the commit's tree.
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::trees_and_commits::FlatEntry;
/// The Git context the worktree's attributes are read in,
/// and the paths a caller resets.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// The path the private copy is written to.
use std::path::Path;
/// The update,
/// with every decline as `None`,
/// and the names it reset.
fn reset_file(
    git: &GitContext,
    repository: &Path,
    new: &str,
    paths: IndexPaths<'_>,
    built: &Path,
    times: Option<(std::time::SystemTime, std::time::SystemTime)>,
    staging: Option<&Path>,
    refreshed: &StatRefreshedBeforeTheLock,
) -> Option<Vec<Vec<u8>>> {
    let around: Surroundings = surroundings(git, repository)?;
    let (mut index, stamp) = read_index(built, around.layout.object_format)?;
    let new_tree: Vec<u8> = root_tree(&around.database, new, around.layout.object_format)?;
    let names: Vec<Vec<u8>> = names_of(
        &around.database,
        &around.layout,
        new_tree.as_slice(),
        paths,
        &index,
    )?;
    // An empty list resets nothing; `reset` with no path would reset the whole index, so the caller never asks it.
    //  Refreshed stat data is still written where there is some.
    if names.is_empty() && refreshed.is_empty() {
        return Some(names);
    }
    let tree: Vec<FlatEntry> = tree_entries_at(
        &around.database,
        new_tree.as_slice(),
        names.as_slice(),
        around.layout.object_format,
    )?;
    // What:
    //  Where the stat data of each entry the reset makes comes from:
    //  the worktree's own, for a path whose file provably holds the bytes the entry records.
    // Why:
    //  Native `git commit` leaves the worktree's stat data on the entries it writes,
    // and the all-zero value a reset writes makes the
    //   next commit hash every path the previous commit landed
    //  (`index_reset_worktree_stat.rs`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = new LandingStat({ worktreeRoot, format, stamp }); resetPaths(index, names, tree, settings, stamp, { recorded: source });
    // ```
    // What:
    //  The worktree held open and the attribute files Git would apply,
    //  which decide what stat data the reset may record.
    // Why:
    //  The proof reads the worktree below a held root,
    //  so a directory swapped for a link on the way is refused instead of read through,
    // and it refuses every path a
    //   conversion could change,
    // which it learns from the same attributes files the worktree's clean check reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = openRoot(layout.worktreeRoot); const environment = forContext(git);
    // const target = { root, gitDir: layout.gitDir, commonDir: layout.commonDir, environment, format };
    // const source = new LandingStat(root, target, stamp, new Cell(0));
    // ```
    let root: std::fs::File =
        crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root(around.layout.worktree_root.as_path()).ok()?;
    let environment: crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content_attribute_sources::ConversionEnvironment =
        crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content_attribute_sources::for_context(git);
    let target: crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_tree_walk_by_content::ContentTarget<'_> =
        crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_tree_walk_by_content::ContentTarget {
            root: around.layout.worktree_root.as_path(),
            git_dir: around.layout.git_dir.as_path(),
            common_dir: around.layout.common_dir.as_path(),
            environment: &environment,
            format: around.layout.object_format,
        };
    let hashed: std::cell::Cell<u64> = std::cell::Cell::new(0);
    let indexed: Vec<Vec<u8>> = indexed_attribute_directories(&index, tree.as_slice());
    let proof: LandingStat<'_> =
        LandingStat::new(&root, &target, stamp, &hashed, indexed.as_slice());
    // What:
    //  Where the stat data of a written entry comes from, now that the index the commit was staged through can answer for
    //  a path: the record that index took from the file, or this landing's own proof where it cannot.
    // Why:
    //  The staged index already hashed the file, so its record spares the landing one open, one read and one hash a path
    //  inside its index lock, and every path it cannot vouch for keeps exactly the answer the proof gave before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = new CarriedStat({ root: worktreeRoot, staging, format, stamp, proof });
    // ```
    // What:
    //  The index the commit was staged through,
    //  named only when the change list is long enough for its whole read to pay for itself.
    // Why:
    //  That read costs the same for one path as for a thousand,
    //  and what a carried record spares grows by a path at a time,
    //  so it starts at one path for every `INDEX_ENTRIES_PER_PROVEN_PATH` entries of this index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const carriedFrom = names.length * INDEX_ENTRIES_PER_PROVEN_PATH >= index.entries.length ? staging : undefined;
    // ```
    let carried_from: Option<&Path> =
        if names.len().saturating_mul(INDEX_ENTRIES_PER_PROVEN_PATH) >= index.entries.len() {
            staging
        } else {
            None
        };
    let source: CarriedStat<'_> = CarriedStat::new(
        around.layout.worktree_root.as_path(),
        carried_from,
        around.layout.object_format,
        stamp,
        &proof,
    );
    reset_paths(
        &mut index,
        names.as_slice(),
        tree.as_slice(),
        around.settings,
        stamp,
        WorktreeStat::Recorded(&source),
    )?;
    // What: `apply` writes into the entries in memory the stat data learned before the lock was taken.
    // Why:  it comes after the reset,
    //  whose check for entries as new as the index is about the index as it was read,
    //  and it leaves out the paths the reset wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // refreshed.apply(index, names);
    // ```
    refreshed.apply(&mut index, names.as_slice());
    let format: ObjectFormat = around.layout.object_format;
    let hash: fn(&[u8]) -> Vec<u8> = if name_length(format) == 20 {
        sha1_bytes
    } else {
        sha256_bytes
    };
    // The file ends as the configuration asks: Git writes zeros for a skipped hash, and the differential controls compare
    // the bytes, so this update writes what Git's own `reset` would.
    let trailer: Trailer = if around.settings.skip_hash {
        Trailer::Skipped {
            checksum_length: name_length(format),
        }
    } else {
        Trailer::Hashed
    };
    let bytes: Vec<u8> = write_full_index(&index, &hash, trailer)?;
    // A copy that could not be published is a decline, and Git's own reset then runs.
    // The published copy takes the live index's times with its bytes, in the one flush the step makes
    // (`index_reset_publish.rs`, `publish_with`).
    if publish(
        built,
        bytes.as_slice(),
        around.settings.shared_repository,
        times,
    )
    .is_err()
    {
        return None;
    }
    return Some(names);
}

/// The update of `reset_file`,
/// as the guard calls it with the Git context,
/// the repository,
/// the commit,
/// the paths,
/// the copy and its times,
/// and the index the commit was staged through.
pub(super) fn reset_file_guarded(
    (git, repository, new, paths, built, times, staging, refreshed): (
        &GitContext,
        &Path,
        &str,
        IndexPaths<'_>,
        &Path,
        Option<(std::time::SystemTime, std::time::SystemTime)>,
        Option<&Path>,
        &StatRefreshedBeforeTheLock,
    )
) -> Option<Vec<Vec<u8>>> {
    return reset_file(
        git, repository, new, paths, built, times, staging, refreshed,
    );
}
