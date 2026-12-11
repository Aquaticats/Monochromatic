//! What:
//! The profile directories mechanisms B and E read,
//! each with the cap that applies to it,
//! in the order a recorded position indexes.
//! Why:
//! Both mechanisms read the same directories with the same caps,
//! and two runs must walk them in the same order or a recorded position names another place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function unitProfiles(base: string | undefined, checkouts: string[]): [string, number][]
//! const byProfile = (left: [string, number], right: [string, number]): number => ...
//! const sameProfile = (left: [string, number], right: [string, number]): boolean => ...
//! ```
/// Imports the tree listing and the profile directories of one tree,
/// and the answer a walk the deadline stopped gives.
use crate::lean_build_trees::{
    WalkUnknown,
    list_trees_with_the_folders_not_listed,
    profile_dirs_of,
};
/// Imports the run's deadline.
use crate::lean_identity::Deadline;
/// Imports the caps that apply inside a checkout and in the host build base.
use crate::lean_policy::{
    HOST_PROFILE_CAP_BYTES,
    IN_TREE_PROFILE_CAP_BYTES,
};
/// Imports the target directories of one checkout.
use crate::lean_run_discovery::target_directories;
/// Imports the borrowed and owned path types a profile directory is named by.
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `pub enum ProfilePlace` says where in the world a profile directory sits:
/// in the shared build folder the owner's words name,
/// or in a checkout's own `target/` directory.
/// Why:
/// Removal by age reaches only the shared build folder
/// (the owner's words name "cargo's build folder"),
/// while the older-compiler sweep and the size caps reach both,
/// so the pass has to tell them apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProfilePlace = 'shared-build-folder' | 'checkout-target'
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProfilePlace {
    /// A profile directory under the shared build folder.
    Shared,
    /// A profile directory under a checkout's own `target/`.
    Checkout,
}

/// What:
/// `pub type ListedProfile` is one profile directory with the cap that applies to it and the place it sits.
/// Why:
/// The three travel together from the listing to the pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListedProfile = { profile: string; capBytes: number; place: ProfilePlace };
/// ```
pub type ListedProfile = (PathBuf, u64, ProfilePlace);
/// What:
/// `pub fn unit_profiles(base: Option<&Path>, checkouts: &[PathBuf], deadline: &Deadline) -> Option<Vec<ListedProfile>>` lists every profile directory
/// the sweep and the size caps reach,
/// each with the cap that applies to it and where it sits,
/// and answers nothing when the deadline stopped the listing.
/// Why:
/// Mechanisms B and E read the same directories with the same caps,
/// in the checkout's own `target/` directories and in the host build base,
/// and the list is sorted so a recorded position names the same place on the next run.
/// Listing fifty thousand trees is itself longer than a bound,
/// so a cut answers no list at all rather than a shorter one:
/// a pass that reported a part of the base as the directories it listed would read as a finished listing.
/// A tree whose profile directories could not all be found is left out with no line here,
/// because nothing may be swept or capped in a directory the walk did not finish,
/// and the tree pass is the one that names such a tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unitProfiles(base: string | undefined, checkouts: string[], deadline: Deadline): ListedProfile[] | undefined
/// ```
pub fn unit_profiles(
    base: Option<&Path>,
    checkouts: &[PathBuf],
    deadline: &Deadline,
) -> Option<Vec<ListedProfile>> {
    let mut profiles: Vec<ListedProfile> = Vec::new();
    for checkout in checkouts {
        for target in target_directories(checkout) {
            let Ok(found) = profile_dirs_of(&target, deadline) else {
                // What: a walk the deadline stopped, and a folder nothing could list, leave the same answer here: no list at all.
                // Why: a pass that swept part of a checkout's `target/` and reported the rest as absent is the misreport a bound must
                // never cause, and the next pass lists it again.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (profiles.kind !== 'read') return undefined;
                // ```
                return None;
            };
            for profile in found {
                profiles.push((profile, IN_TREE_PROFILE_CAP_BYTES, ProfilePlace::Checkout));
            }
        }
    }
    if let Some(found) = base {
        for tree in list_trees_with_the_folders_not_listed(found, deadline)?.trees {
            // What: `profile_dirs_of(&tree.path, deadline)` answers why the walk did not finish, and a cut stops the whole listing.
            // Why: the tree's directories are the ones this pass would judge, so a cut here is the same answer as a cut of the tree
            // listing itself.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const found = profileDirsOf(tree.path, deadline); if (found.kind === 'deadline-passed') return undefined; if (found.kind === 'folder-not-read') continue;
            // ```
            match profile_dirs_of(&tree.path, deadline) {
                Ok(inside_the_tree) => {
                    for profile in inside_the_tree {
                        profiles.push((profile, HOST_PROFILE_CAP_BYTES, ProfilePlace::Shared));
                    }
                }
                Err(WalkUnknown::DeadlinePassed) => return None,
                // What: a folder nothing could list leaves this tree out of the sweep and the cap.
                // Why: a directory whose profile directories were not all found is one nothing may be removed from, and the trees
                // pass names it in its own line.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // Err(FolderNotRead): continue;
                // ```
                Err(WalkUnknown::FolderNotRead(_)) => continue,
            }
        }
    }
    profiles.sort_by(by_profile);
    profiles.dedup_by(same_profile);
    return Some(profiles);
}

/// What:
/// `fn by_profile(left: &(PathBuf, u64), right: &(PathBuf, u64)) -> std::cmp::Ordering` is the order a recorded position
/// indexes.
/// Why:
/// The units pass continues after a key,
/// so two runs must walk the profile directories in the same order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const byProfile = (left: [string, number], right: [string, number]): number => left[0] < right[0] ? -1 : left[0] > right[0] ? 1 : 0;
/// ```
fn by_profile(
    left: &ListedProfile,
    right: &ListedProfile,
) -> std::cmp::Ordering {
    return left.0.cmp(&right.0);
}

/// What:
/// `fn same_profile(left: &mut (PathBuf, u64), right: &mut (PathBuf, u64)) -> bool` says whether two entries name the same
/// directory.
/// Why:
/// A checkout and a build tree can name one profile directory,
/// and judging it twice would pay for it twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sameProfile = (left: [string, number], right: [string, number]): boolean => left[0] === right[0];
/// ```
fn same_profile(
    left: &mut ListedProfile,
    right: &mut ListedProfile,
) -> bool {
    return left.0 == right.0;
}
