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
//! function unitProfiles(base: string | undefined, checkouts: string[], deadline: Deadline): ProfileListing | undefined
//! const byProfile = (left: [string, number], right: [string, number]): number => ...
//! const sameProfile = (left: [string, number], right: [string, number]): boolean => ...
//! ```
/// Imports the tree listing and the profile directories of one tree,
/// and the answer a walk the deadline stopped gives.
use crate::lean_build_trees::{
    NotRead,
    WalkUnknown,
};
/// The remembered tree walks and the walk that answers the directories shaping one.
use crate::lean_build_trees::{
    list_trees_with_memory_and_roots,
    profile_dirs_of_keyed,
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
/// The sample size used when a folder could not be listed.
use crate::lean_run_report::FOLDER_EXAMPLES;
/// The remembered walks,
/// their keys and their pruning.
use crate::lean_units_listings::{
    ListingsMemory,
    TARGET_RETRY_SECONDS,
    TargetListing,
    dir_key,
    prune_listings,
};
/// Imports the borrowed and owned path types a profile directory is named by.
use std::{
    collections::HashSet,
    path::{
        Path,
        PathBuf,
    },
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
/// Profiles from complete walks and the checkout targets a local error kept out of this pass.
/// Why:
/// A partial target could hide evidence needed to judge that target.
/// The other targets and the shared base still have complete walks of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProfileListing = { profiles: ListedProfile[], skipped: number, examples: string[] };
/// ```
#[derive(Default)]
pub(crate) struct ProfileListing {
    /// The sorted list that progress positions index.
    pub(crate) profiles: Vec<ListedProfile>,
    /// Count every omitted checkout target even when the sample is full.
    skipped: usize,
    /// Concrete target paths and reasons for keeping them.
    examples: Vec<String>,
}

/// Count targets separately from the profile list used to resume a pass.
impl ProfileListing {
    /// Keep a bounded sample while counting every incomplete target exactly once.
    fn leave_target_alone(
        &mut self,
        target: &Path,
        refusal: NotRead,
    ) {
        self.skipped += 1;
        if self.examples.len() < FOLDER_EXAMPLES {
            self.examples.push(format!(
                "  left {} alone because the profile walk stopped at {}: {}",
                target.display(),
                refusal.folder.display(),
                refusal.why,
            ));
        }
    }

    /// Explain which targets the profile count excludes and how to check again.
    pub(crate) fn report_skipped_targets(
        self,
        lines: &mut Vec<String>,
    ) {
        if self.skipped == 0 {
            return;
        }
        lines.push(format!(
            "  checkout targets left out of the profile count: {}. Showing {}. Check the paths and retry with cargo-shadow lean run --dry-run --only units.",
            self.skipped, self.examples.len(),
        ));
        lines.extend(self.examples);
    }
}

/// What:
/// `pub fn unit_profiles_with_memory(base, checkouts, deadline, memory) -> Option<ProfileListing>` lists every profile directory and remembers each walked target in `memory`.
/// Why:
/// An unchanged checkout target then costs one stat of the target itself instead of a directory read and marker checks,
/// its answer is made again after six hours at the latest,
/// and a complete listing drops every remembered walk whose root it no longer names.
pub fn unit_profiles_with_memory(
    base: Option<&Path>,
    checkouts: &[PathBuf],
    deadline: &Deadline,
    memory: &mut ListingsMemory,
) -> Option<ProfileListing> {
    let mut listing = ProfileListing::default();
    let mut seen_roots: HashSet<PathBuf> = HashSet::new();
    for checkout in checkouts {
        for target in target_directories(checkout) {
            let now: i64 = crate::lean_clock::pass_now();
            if let Some(found) = target_listing_still_holds(memory, &target, now) {
                seen_roots.insert(target.clone());
                for profile in found {
                    listing.profiles.push((
                        profile,
                        IN_TREE_PROFILE_CAP_BYTES,
                        ProfilePlace::Checkout,
                    ));
                }
                continue;
            }
            let key_before: String = dir_key(&target);
            let found = match profile_dirs_of_keyed(&target, deadline) {
                Ok((whole_target, _visited)) => {
                    seen_roots.insert(target.clone());
                    remember_target_listing(memory, &target, whole_target.clone(), key_before, now);
                    whole_target
                }
                Err(WalkUnknown::DeadlinePassed) => return None,
                Err(WalkUnknown::FolderNotRead(refusal)) => {
                    listing.leave_target_alone(&target, refusal);
                    continue;
                }
            };
            for profile in found {
                listing
                    .profiles
                    .push((profile, IN_TREE_PROFILE_CAP_BYTES, ProfilePlace::Checkout));
            }
        }
    }
    if let Some(found) = base {
        let (trees, roots) = list_trees_with_memory_and_roots(found, deadline, memory)?;
        seen_roots.extend(roots);
        for (_tree, inside_the_tree) in trees.tree_profiles {
            for profile in inside_the_tree {
                listing
                    .profiles
                    .push((profile, HOST_PROFILE_CAP_BYTES, ProfilePlace::Shared));
            }
        }
    }
    prune_listings(memory, &seen_roots);
    listing.profiles.sort_by(by_profile);
    listing.profiles.dedup_by(same_profile);
    return Some(listing);
}

/// What:
/// `fn target_listing_still_holds(memory, root, now) -> Option<Vec<PathBuf>>` answers a checkout target's remembered profile list
/// when its own key still holds and the answer is younger than six hours.
/// Why:
/// An unchanged target then costs one stat of the target itself and nothing below it;
/// a changed key or an answer that reached its age walks the target again.
fn target_listing_still_holds(
    memory: &ListingsMemory,
    root: &Path,
    now: i64,
) -> Option<Vec<PathBuf>> {
    let remembered: &TargetListing = memory.targets.get(root)?;
    if now < remembered.searched_at {
        return None;
    }
    if now.saturating_sub(remembered.searched_at) >= TARGET_RETRY_SECONDS {
        return None;
    }
    if dir_key(root) != remembered.key {
        return None;
    }
    return Some(remembered.profiles.clone());
}

/// What:
/// `fn remember_target_listing(memory, root, profiles, key, searched_at)` stores a checkout target walk's answer
/// with the target's own key taken before the walk and the second the walk ran.
/// Why:
/// The next pass trusts the profile list while the target keeps its key and six hours have not passed.
fn remember_target_listing(
    memory: &mut ListingsMemory,
    root: &Path,
    profiles: Vec<PathBuf>,
    key: String,
    searched_at: i64,
) {
    // The answer an earlier release kept for this target names every folder below it, and nothing reads it any more.
    memory.listings.remove(root);
    memory.targets.insert(
        root.to_path_buf(),
        TargetListing {
            searched_at,
            key,
            profiles,
        },
    );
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
