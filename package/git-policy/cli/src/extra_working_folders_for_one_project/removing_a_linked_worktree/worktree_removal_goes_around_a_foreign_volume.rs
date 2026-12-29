//! What:
//!  The removal that goes around a subvolume or a mount point it did not make:
//!  the words it says on the person's command,
//!  the line a landed sweep prints and the record a later command shows,
//!  and the line a later `git worktree add` adds to Git's own refusal.
//! Why:
//!  A worktree can hold a snapshot someone took there,
//! a container's storage or a mounted image,
//! and none of the removal's other routes may take it:
//! the kernel cannot destroy a subvolume that contains another one (`ENOTEMPTY`),
//! and Git's own removal descends into a mount point and deletes what is mounted there.
//! The project decided on 2026-11-12 ("Remove around it") that such a worktree is removed except for
//!  what was not the removal's:
//! the volume and the directories that lead to it stay where they stand,
//! Git forgets the worktree,
//! and the person is told what is left and what frees the path.
//! Both routes make the same decision:
//! the removal a person typed and the one a merge's sweep or the commit service performs.
//! The words live here because four callers say them,
//! and the line a later add prints must not disagree with the removal's own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const report = aroundRemovalReport(target, left);
//! const line = landedAroundLine(landed, worktree, branch, left);
//! await recordLeftInPlace(commonDir, worktree, branch, left);
//! for (const notice of leftInPlaceNotices(commonDir)) notice.show(stderr);
//! const addLine = addBesideAVolumeLine(destination, left);
//! ```
//! This file is one part of the module:
//! the look for the volumes a removal goes around,
//! and the report of a removal that emptied around them and could not finish.
//! The words a person reads are in `worktree_removal_goes_around_a_foreign_volume_reports.rs`,
//! and the record a later command shows is in `worktree_removal_goes_around_a_foreign_volume_records.rs`;
//! both were split out because this module was over the line limit,
//! and each name they defined is re-exported here so no caller changes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const foreign = volumesBelow('/repo/wt'); // Boundary[]
//! const report = aroundIncompleteReport({ target, admin, commonDir, left, reason });
//! ```

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::subvolume_remove_around_look::{
    BoundaryLook,
    look_for_boundaries,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::emptying_a_held_folder_step_by_step::find_boundary_below_except;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::subvolume_remove_walk_boundary_and_refusal::Boundary;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_clears_the_ahead_pool::data_folders;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume_reports::{
    PREFIX,
    items,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_holds_the_worktree::Held;
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::leaving_folder_name::is_a_leaving_name;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::Registration;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_reports::{
    registration_volume_report,
    unwalkable_registration_report,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The subvolumes and mount points a tree holds that its removal did not make,
///  and nothing when it may take the tree as it always did.
/// Why:
///   A tree holding one is never given to Git,
/// whose own removal deletes what is mounted at a mount point and unlinks the files of a nested worktree;
/// this is the one look every route makes,
/// and it changes nothing it judges.
/// The names this program leaves a subvolume under while its commit service deletes it are no reason to go around:
/// they hold nothing of the person's,
/// and the removal moves them out before it destroys anything.
/// A tree that cannot be looked at reports nothing here and is the caller's own decision,
/// because a rescue from a look that failed is not a proof.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const foreign = volumesBelow('/repo/wt'); // Boundary[]
/// ```
pub(crate) fn volumes_below(target: &Path) -> Vec<Boundary> {
    return what_stands_below(target).volumes;
}

/// What:
///  What one look below a tree met that a removal has to know:
///  the volumes it goes around,
///  the `.git` files of anything inside,
///  and why the look stopped short when it did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatStandsBelow = { volumes: Boundary[]; gitPointers: string[]; unread?: string };
/// ```
#[derive(Debug)]
pub(crate) struct WhatStandsBelow {
    /// The subvolumes and mount points the removal did not make.
    pub(crate) volumes: Vec<Boundary>,
    /// The `.git` entries below the tree that are no directories.
    pub(crate) git_pointers: Vec<PathBuf>,
    /// Why some directory below the tree was not looked at.
    pub(crate) unread: Option<String>,
}

/// What:
///  The one walk of every directory below `target` that a removal makes before it deletes anything,
///  with everything it met.
/// Why:
///  The removal already lists every directory to find volumes,
///  so the `.git` files are read off the same walk and no second one is made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const below = whatStandsBelow('/repo/wt');
/// ```
pub(crate) fn what_stands_below(target: &Path) -> WhatStandsBelow {
    // What:     `let Ok(root) = .. else { .. };` takes the opened directory out of a success and returns on a failure.
    // Why:      a tree that cannot be opened was not looked at, which `unread` says.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let root; try { root = openRoot(target); } catch (error) { return { volumes: [], gitPointers: [], unread: String(error) }; }
    // ```
    let Ok(root) = open_root(target) else {
        return WhatStandsBelow {
            volumes: Vec::new(),
            git_pointers: Vec::new(),
            unread: Some(format!("{} cannot be opened", target.display())),
        };
    };
    let look: BoundaryLook = look_for_boundaries(&root, target);
    let mut foreign: Vec<Boundary> = Vec::new();
    for found in look.found {
        if !is_a_leaving_name(found.path.as_path()) {
            foreign.push(found);
        }
    }
    return WhatStandsBelow {
        volumes: foreign,
        git_pointers: look.git_pointers,
        unread: look.unreadable,
    };
}

/// What:
///  The report of a removal that emptied the worktree around the volumes it did not make and could not finish:
///  the worktree still holds what was left,
///  and Git still lists it.
/// Why:
///   The report for a removal whose files a destroy took says the subvolume was destroyed and the directory is
///   already gone,
/// and neither is true here:
/// the path still stands with what was left in it,
/// and the worktree is the one Git lists.
/// A person who read those words would look for a directory that is there and for
///  a registration no command of theirs explains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = aroundIncompleteReport({ target, admin, commonDir, left, reason });
/// ```
pub fn around_incomplete_report(
    target: &Path,
    admin: &Path,
    common_dir: &Path,
    left: &[Boundary],
    reason: &str,
) -> String {
    let prune: String = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_reports::prune_command(common_dir);
    return format!(
        "{PREFIX}the worktree {target} was emptied around what someone else put inside it, and every entry of the worktree \
         except these was removed, but its registration {admin} was not: {reason}\n{items}\nGit still lists the worktree, \
         and the path still holds what is listed above. To finish, run `{prune}`; it forgets every registration whose \
         directory is missing, and `{prune} --dry-run --verbose` lists them first. Running this removal again finishes it \
         too, and what is listed above stays exactly as it is.",
        target = target.display(),
        admin = admin.display(),
        reason = reason,
        items = items(left),
        prune = prune
    );
}

/// What:
///  The report of a removal a volume this program does not own stands in the way of,
///  or nothing when the registration it is about to empty can be.
/// Why:
///   The registration is emptied after the destroy,
///  and that emptying refuses a nested subvolume,
///  so a volume this program does not own inside it would leave the files gone and the registration stuck,
///  with a notice on every later command.
///  It is proved before the destroy,
///  while the worktree and every file of it are still there,
///  so the person reads what stands in the way instead of a removal that cannot finish.
///  This program's own folders there are left out of the proof:
///  the clear that ran before it emptied their pools,
///  a fill that made a pool of its own in the moments since is this program's as well,
///  and it is taken before the destroy rather than refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = aVolumeItCannotTake('/x/y', registration, held); // string | undefined
/// ```
pub(crate) fn a_volume_it_cannot_take(
    target: &Path,
    registration: &Registration,
    held: &Held,
) -> Result<(), String> {
    // What: the two folders of the registration that hold the snapshots one add made ahead
    //       of another, which the proof below leaves out.
    // Why:  a pool that made itself in the moments since the clear is this program's, not a
    //       stranger's, and it is taken before the destroy rather than refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const own = dataFolders(registration.admin);
    // ```
    let own: [PathBuf; 2] = data_folders(registration.admin.as_path());
    let except: [&Path; 2] = [own[0].as_path(), own[1].as_path()];
    return match find_boundary_below_except(&held.admin, registration.admin.as_path(), &except) {
        Ok(None) => Ok(()),
        Ok(Some(found)) => Err(registration_volume_report(
            target,
            registration.admin.as_path(),
            &found,
        )),
        Err(error) => Err(unwalkable_registration_report(
            target,
            registration.admin.as_path(),
            error.to_string().as_str(),
        )),
    };
}

/// Words and records of a removal that went around a volume stay under the release's own readers.
#[cfg(test)]
#[path = "worktree_removal_goes_around_a_foreign_volume_tests.rs"]
mod tests;
