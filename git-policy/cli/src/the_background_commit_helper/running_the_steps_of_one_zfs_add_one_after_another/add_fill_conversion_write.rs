//! What:
//!  The fill's conversion write:
//!  the tracked paths a `.gitattributes` rule reaches,
//!  written through Git's own conversion against the private index.
//! Why:
//!  A clone carries the snapshot's working files and the source's index,
//!  so a path holding the blob's bytes is one Git's checkout rewrites,
//!  because `ident` expands,
//!  a line-ending rule adds carriage returns,
//!  and an encoding or a filter rewrites every byte.
//!  That class is GitHub issue 6323's,
//!  and `package/git-policy/cli/SPEC.md` states it for every clone rung.
//!  The reset alone does not fix it:
//!  `git read-tree --reset -u` rewrites only a path it sees changed,
//!  and a clone keeps the inode and the times the source's index recorded,
//!  so a fenced path's entry still vouches for the file the write replaces.
//!  Only Git can answer what a conversion makes of a blob,
//!  so the write is one `git checkout-index --force -u -z --stdin`,
//!  naming the fence's paths.
//!  A large file (Git LFS) the clone already holds as that checkout would write it is left out of the run
//!  (`add_fill_large_files_the_clone_already_holds.rs`),
//!  because writing it again only runs its bytes through the filter.
//!  Each name travels NUL-terminated,
//!  because a name may hold a space,
//!  a quote or a newline,
//!  as `AGENTS.md`'s rules `SYB` and `STB` require.
//!  The entries are zeroed just before that run,
//!  which is what makes Git write a path whose stat data still matches:
//!  `git checkout-index` passes over such a path,
//!  as `entry.c`'s `checkout_entry_ca` decides.
//!  The run is pointed at `index.pending`,
//!  so the write lands in the file that becomes the worktree's index,
//!  and the worktree holds no index until the tree is proven.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const written = writeTheConversionPaths(source, context, { adminPath, cloneRoot }, { hashLength, sourceIndexMtime }); // throws the reason Git could not write them
//! ```

use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_index::PENDING_INDEX_NAME;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// What:
///     `note` adds one named fact to the timing record of the add being made.
/// Why:
///     A real add then says how many large files it left and how many of them it read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { note } from '../../waits_logs_names_and_checksums_used_everywhere/.../add_timing_steps.ts';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::note;
/// What:
///     The step that takes the large files the clone already holds out of the paths Git writes,
///     and the places it looks in.
/// Why:
///     Only what is not already right goes to Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Decided, WhereTheFillWorks, leaveTheLargeFilesTheCloneHolds } from './add_fill_large_files_the_clone_already_holds.ts';
/// ```
use super::add_fill_large_files_the_clone_already_holds::{
    Decided,
    WhereTheFillWorks,
    leave_the_large_files_the_clone_holds,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_fence::{
    Fence,
    decide_the_paths,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_fence_attributes::{
    AttributeFence,
    fence_the_attributes_however_many_convert,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_fence_write::write_through_git_at;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::SnapshotSource;
use std::path::{
    Path,
    PathBuf,
};

/// Tag used for diagnostics from this module.
const TAG: &str = "addFillConversionWrite";

/// What:
///  Read the conversion fence:
///  the attributes Git answers for every tracked path,
///  the rules and the recorded blob sizes,
///  and the paths each side leaves to Git.
/// Why:
///  The fence decides which paths a clone may carry,
///  reading Git's own attributes,
///  `core.autocrlf`,
///  `core.eol` and the sizes Git recorded.
///  Its decision is `worktree_clone_conversion_rules::decide`'s,
///  so the paths it leaves are the ones Git must write.
///  The decline rule is the rung's and not this step's:
///  a rung that has claimed nothing leaves for Git's own checkout,
///  when a rule reaches more than a quarter of the tracked paths;
///  this add has already made its clone,
///  so it writes those paths whatever their count.
///  The reads need only the source and the Git context,
///  and write nothing,
///  so a restore beside them can run while they are asked.
///
/// # Errors
/// The fence refused.
pub(super) fn read_the_conversion_fence(
    source: &SnapshotSource,
    context: &GitContext,
) -> Result<Fence, String> {
    let read: AttributeFence = fence_the_attributes_however_many_convert(source, context)?;
    return decide_the_paths(source, context, read);
}

/// What:
///  Write the paths a conversion fence left to Git,
///  and answer how many there were.
/// Why:
///  The fence's paths are the ones Git must write,
///  and the write runs after the restore has made the clone equal to its commit.
///  Nothing is written for a source where the fence leaves nothing,
///  which is most sources,
///  so such an add runs no Git beyond the restore's own.
///  A path the new commit does not carry is dropped by the write itself,
///  whose zeroing is `worktree_clone_conversion_fence_write`'s,
///  and whose answer is intersected with the private index's entries.
///
/// # Errors
/// Git could not write the paths the fence left.
pub(super) fn write_the_conversion_paths(
    source: &SnapshotSource,
    context: &GitContext,
    (admin_path, clone_root): (&Path, &Path),
    (hash_length, source_index_mtime): (usize, (i64, u32)),
    fence: Fence,
) -> Result<usize, String> {
    let Fence {
        git_writes: fenced,
        carried: _carried,
    }: Fence = fence;
    if fenced.is_empty() {
        return Ok(0);
    }
    // What: `WhereTheFillWorks { .. }` builds the value from named fields; `&source.common_dir` lends the path.
    // Why:  the step judges each large file where the new worktree stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const places = { adminPath, cloneRoot, commonDir: source.commonDir, hashLength, sourceIndexMtime };
    // ```
    let places: WhereTheFillWorks<'_> = WhereTheFillWorks {
        admin_path,
        clone_root,
        common_dir: &source.common_dir,
        hash_length,
        source_index_mtime,
    };
    let Decided {
        git_writes,
        left_unread,
        left_after_hashing,
    }: Decided = leave_the_large_files_the_clone_holds(context, &places, fenced);
    // What: `&left_unread.to_string()` turns the count into an owned text and lends it.
    // Why:  the record holds texts.
    note("largeFilesLeftUnread", &left_unread.to_string());
    note(
        "largeFilesLeftAfterHashing",
        &left_after_hashing.to_string(),
    );
    if git_writes.is_empty() {
        return Ok(0);
    }
    let index: PathBuf = admin_path.join(PENDING_INDEX_NAME);
    write_through_git_at(
        (admin_path, clone_root, context),
        index.as_path(),
        git_writes.as_slice(),
        hash_length,
    )?;
    debug(
        TAG,
        format!(
            "wrote {} paths through Git's own conversion against {}",
            git_writes.len(),
            index.display()
        )
        .as_str(),
    );
    return Ok(git_writes.len());
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_fill_conversion_write_tests.rs"]
mod tests;
