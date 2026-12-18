//! What:
//!  The clone conversion fence beside the clone (option B of `doc/planning/cli-git-clone-rung-conversion-fence.md`):
//! the decline is decided from `git check-attr` before the first copy,
//! the rest of the fence (`git ls-tree`,
//! the  per-path decision) runs beside the copies,
//! and the index is installed from a seed the fence's answer has already prepared.
//! Why:
//!  The decline decides whether the clone rung runs at all,
//! and it needs nothing but the attributes,
//! so deciding it after the copies made a declined add pay the copy and then Git's whole checkout over it
//! (the 0.644 fixture measured 1.67 to 1.75 of `main`,
//!  where the fence decided before the copy measured 1.06 to 1.09).
//! The rest of the fence needs the blob sizes and costs a similar time to the copy,
//!  so running it beside the copies keeps the add's waiting path short without putting the decline after the copy.
//! The order that keeps every path honest is fixed here:
//!  the attributes are read and the decline decided first,
//! the bytes are copied next,
//! the fence's remaining reads answer beside the copies,
//! the index is written under a name of its own with the stat data of every path Git still has to write zeroed
//! (`subvolume_index::with_zeroed_stat`),
//!  Git is pointed at that file while it writes those paths,
//!  and only then does the file take the worktree's own name.
//! Nothing in that window vouches for a path Git had not written:
//!  the worktree holds no index until the write is done,
//!  so a `git status` there reads the bytes rather than a stat record,
//!  a process killed there leaves the unfinished shape the recovery already names
//! (`worktree_copy_interrupted_add_settlement::add_is_finished`),
//!  and the index that appears afterwards is the one Git's own `-u` recorded.
//! An index published before that write would be the defect:
//! the clean form of the source's bytes equals the blob,
//!  so a `git status` refreshes such an entry instead of reporting the path (issue 6323,
//! reached by a kill).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const held = fenceTheAttributes(source, context); // throws the reason: a decline ends the rung here
//! const beside = startTheRestBesideTheClone(source, context, held);
//! const cloned = cloneTrackedBytes(source, destination); // throws a reason
//! const fence = beside.join(); // throws the reason the rung cannot be proven
//! const seed = seedWithoutStat(source, fence); // the source's index, the written paths' stat zeroed
//! const pending = writeTheIndexUnderitsOwnName(admin, seed, cloned.stats, new Set(fence.gitWrites), hashLength);
//! // the tree difference and checkoutThroughGit, both against pending.path
//! pending.publish(admin);
//! ```

use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::side_by_side_on_the_runtime::AJob;
use crate::converting_the_main_checkout::subvolume_index_file_zeroed_stat::with_zeroed_stat;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_rewrite_contract::StatFields;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::where_worktree_add_spent_its_time::{
    begin_work,
    end_work,
};
#[cfg(test)]
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_fence::fence_the_clone;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_fence::{
    Fence,
    decide_the_paths,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_fence_attributes::AttributeFence;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_index::{
    PendingIndex,
    install_the_index_beside_the_write,
};
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::SnapshotSource;
use std::collections::{
    HashMap,
    HashSet,
};

/// The name the fence's own duration is noted under in the add's record,
/// where it runs on a thread the join waits for.
/// Why:
///   A step is recorded on the thread that runs it,
/// so the fence's time in its parallel window is named as work,
///  beside the window's own step.
const WORK: &str = "fenceBesideTheClone";

/// What:
///  Which shape the clone rung's conversion fence takes in this build.
/// Why:
///   The shipped shape reads the attributes and decides the decline before the copies and the rest beside them;
/// option A′ decides the whole fence before anything is copied,
/// and it is kept only in a measurement build,
/// because its `git ls-tree` sits on the add's waiting path where the shipped shape runs it beside the copies;
/// options C and D decide a fence before the copies too,
///  and are measurement builds alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CloneFence = { when: 'beside'; held: AttributeFence } | { when: 'before'; fence: Fence };
/// ```
pub enum CloneFence {
    /// The attributes were read and the decline was decided before the copies;
    /// the rest runs beside them (option B,
    /// shipped).
    Beside(AttributeFence),
    /// The whole fence was decided before anything was copied (option A′,
    /// or option C or D,
    /// measurement only).
    #[cfg(feature = "measurement-routes")]
    BeforeTheClone(Fence),
}

/// What:
///  The fence the clone rung of this build will run:
/// the attributes and the decline first,
/// then whatever this build's routes add.
/// Why:
///   One place names the shapes,
/// so the ladder only carries the answer:
/// a shipped build always answers the beside-the-copies shape,
/// and a measurement build may decide the whole fence here instead
/// (`beforeclone` is option A′;
///  `decline` and `all` are options C and D,
/// which the fence read above already decides).
/// A refusal or a decline is the caller's signal to take Git's own checkout,
///  and it comes out of the attributes half,
/// before the rung's record is claimed.
/// The attributes are read by the caller and handed in:
/// the rung's whole-tree limit sums the bytes the clones would carry,
/// which is the attributes' answer,
///  so the limit is asked from this read rather than after it
/// (`decline_before_cloning`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theFenceOfThisBuild(source, context, held): CloneFence; // throws the reason the rung cannot be proven
/// ```
pub fn the_fence_of_this_build(
    source: &SnapshotSource,
    context: &GitContext,
    held: AttributeFence,
) -> Result<CloneFence, String> {
    #[cfg(feature = "measurement-routes")]
    if let Some(decided) =
        crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_fence_measurement_routes::fence_of_the_measurement_route(
            source,
        )
    {
        return Ok(CloneFence::BeforeTheClone(decided?));
    }
    #[cfg(feature = "measurement-routes")]
    if std::env::var("MONOCHROMATIC_CLONE_FENCE").unwrap_or_default() == "beforeclone" {
        return Ok(CloneFence::BeforeTheClone(decide_the_paths(
            source, context, held,
        )?));
    }
    // The source and the context are what the measurement shapes read; the shipped shape decides from the attributes
    // this call was handed.
    let _ = (source, context);
    return Ok(CloneFence::Beside(held));
}

/// What:
///  The fence's remaining job for the clone's join:
/// the attributes the add already read and the function that decides with them.
/// Why:
///   The work beside the copies runs on the add's own thread
/// (`worktree_clone_slices.rs` starts the copies as one task of the process's runtime and runs this job before it
///  waits for them):
/// the thread would otherwise sit idle,
///  and the fence's Git runs cannot run inside the runtime at all.
/// The job records its own duration as work,
/// because a timing step belongs to the thread that runs it and this thread is not the one the copies ran on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const job = fenceBesideTheClone(source, context, held); // [state, decideTheRest]
/// ```
pub fn fence_beside_the_clone(
    source: &SnapshotSource,
    context: &GitContext,
    held: AttributeFence,
) -> AJob<(SnapshotSource, GitContext, AttributeFence), Result<Fence, String>> {
    return ((source.clone(), context.clone(), held), run_the_fence);
}

/// What:
///  The job itself:
/// the fence's remaining reads over the source the add proved clean.
/// Why:
///   The job owns what it reads,
/// so it takes the source,
/// the Git context and the attributes by value and answers the fence or its reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runTheFence([source, context, held]) { return decideThePaths(source, context, held); }
/// ```
fn run_the_fence(state: (SnapshotSource, GitContext, AttributeFence)) -> Result<Fence, String> {
    let began: std::time::Instant = begin_work();
    let outcome: Result<Fence, String> = decide_the_paths(&state.0, &state.1, state.2);
    end_work(WORK, began);
    return outcome;
}

/// What:
///  The source's index,
/// with the stat data of every path the fence leaves to Git set to zero,
/// as the seed the destination's index is installed from.
/// Why:
///   The source's index bytes are the ones the clean check proved,
/// so the object names and modes are kept;
/// only the stat data of the written paths goes,
/// because those paths' bytes on disk are not Git's checkout's yet,
///  and an entry whose stat data matches is exactly what makes Git skip a file.
/// A seed the reader cannot walk is the rung's reason:
///  the add then takes Git's own checkout,
/// which is correct.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const seed = seedWithoutStat(source, fence); // throws the reason the rung cannot be proven
/// ```
pub fn seed_without_stat(
    source: &SnapshotSource,
    fence: &Fence,
) -> Result<Vec<u8>, String> {
    let written: HashSet<Vec<u8>> = fence.git_writes.iter().cloned().collect();
    return match with_zeroed_stat(
        source.clean.index_bytes.as_slice(),
        &written,
        source.clean.hash_length,
    ) {
        Some(bytes) => Ok(bytes),
        None => Err(String::from(
            "the source's index has a layout the reader does not know, so the paths Git must write cannot be installed without stat data",
        )),
    };
}

/// What:
///  Write the destination's index for one fence beside the clone under a name of its own,
/// waiting for the worktree's name:
/// the source's index as a seed with the paths Git must write stripped of their stat data,
///  and the stat fields the copies recorded for the rest.
/// Why:
///   This is the one place the order is decided after both sides answered,
///  so a control can read the file it wrote and see that no path Git still has to write is vouched for;
/// the file takes the worktree's own name only after those paths are written
/// (`PendingIndex::publish`),
///  so no window exists in which the worktree's index could vouch for a path Git had not written yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pending = installBesideTheClone([admin, adminPath], source, fence, cloned.stats); // throws the reason the rung cannot be proven
/// ```
pub(crate) fn install_beside_the_clone(
    (admin, admin_path): (&std::fs::File, &std::path::Path),
    source: &SnapshotSource,
    fence: &Fence,
    stats: &HashMap<Vec<u8>, StatFields>,
) -> Result<PendingIndex, String> {
    let seed: Vec<u8> = seed_without_stat(source, fence)?;
    let written: HashSet<Vec<u8>> = fence.git_writes.iter().cloned().collect();
    return install_the_index_beside_the_write(
        (admin, admin_path),
        seed.as_slice(),
        stats,
        &written,
        source.clean.hash_length,
    );
}

/// Fence-beside-the-clone controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_clone_conversion_beside_the_clone_tests.rs"]
mod tests;
