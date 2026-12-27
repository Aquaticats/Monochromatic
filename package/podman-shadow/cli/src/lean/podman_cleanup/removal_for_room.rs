//! What:
//! The removal of the images with no name within the day,
//! the oldest first,
//! while free room on Podman's drive is below the bound,
//! and of the old ones under them.
//! Why:
//! The owner's rule of 2026-12-23 for build folders:
//! when the drive is short of room,
//! what no build holds goes before its day.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function removeForRoom(pass: ImagePass, judged: ImageJudgement, listing: Listing, room: RoomBudget | undefined): void
//! ```
/// The log writer.
use super::emit;
/// Imports the shared state and what one removal answers.
use super::image_pass::{
    ImagePass,
    Step,
};
/// Imports what the judgement answered.
use super::judgement::ImageJudgement;
/// Imports why a thing stays.
use super::kept::KeepCause;
/// Imports who is built on whom and how large each image is.
use super::listing_tree::ListingTree;
/// The bar an image with no name is weighed against.
use crate::lean::age_bars::BUILD_LEFTOVER_AGE_SECONDS;
/// The free-room reading the build folders' step decides from.
use monochromatic_old_leftover_removal::free_room::RoomBudget;
/// The writer of a size a person reads.
use monochromatic_old_leftover_removal::free_room::gib;
/// The queue that hands out the oldest image first,
/// and the tables of the pass.
use std::{
    cmp::Reverse,
    collections::{
        BinaryHeap,
        HashMap,
        HashSet,
    },
};

/// The removal for room.
impl ImagePass<'_> {
    /// The images with no name within the day,
    /// and the old ones under them.
    /// An image is taken only once nothing that stays is left on it,
    /// so the queue holds those with no child among the candidates and gains a parent when its last child goes.
    /// A young one goes only while room is short;
    /// an old one under it goes as soon as the young one did.
    pub(super) fn remove_for_room(
        &mut self,
        judged: &ImageJudgement,
        tree: &ListingTree,
        mut room: Option<RoomBudget>,
    ) {
        if judged.young.is_empty() {
            return;
        }
        if room.is_none() {
            emit(
                self.log,
                String::from(
                    "free room of Podman's storage could not be read, so no image within the day was removed for room",
                ),
            );
        }
        let mut young: HashSet<&str> = HashSet::new();
        for id in &judged.young {
            young.insert(id.as_str());
        }
        let mut candidates: Vec<&str> = Vec::new();
        let mut among: HashSet<&str> = HashSet::new();
        for id in judged.young.iter().chain(&judged.under_young) {
            candidates.push(id.as_str());
            among.insert(id.as_str());
        }
        // How many candidates are built on each candidate.
        let mut children: HashMap<&str, usize> = HashMap::new();
        for id in &candidates {
            if let Some(parent) = tree.parent(id)
                && among.contains(parent)
            {
                *children.entry(parent).or_insert(0) += 1;
            }
        }
        let mut queue: BinaryHeap<Reverse<(i64, &str)>> = BinaryHeap::new();
        for id in &candidates {
            if !children.contains_key(id) {
                queue.push(Reverse((tree.created(id), id)));
            }
        }
        let mut settled: HashSet<&str> = HashSet::new();
        while let Some(Reverse((made, id))) = queue.pop() {
            let proof: String = if young.contains(id) {
                let Some(budget) = &mut room else {
                    continue;
                };
                if budget.below_bound() != Some(true) {
                    continue;
                }
                self.outcome.room_bound_bytes = budget.bound_bytes();
                format!(
                    "it carries no name, none of the containers that remain uses it, no image that stays is built on it, free room of Podman's storage is below the bound of {}, and it is the oldest such image left, created {} s ago",
                    gib(budget.bound_bytes()),
                    self.now - made
                )
            } else {
                self.proof_by_age(id)
            };
            settled.insert(id);
            let step: Step = self.remove_one(id, &proof);
            if matches!(step, Step::Kept) {
                continue;
            }
            if young.contains(id) && matches!(step, Step::Removed) {
                self.outcome.images_for_room += 1;
            }
            if !self.dry_run
                && let Some(budget) = &mut room
            {
                budget.credit(tree.own_bytes(id));
            }
            if let Some(parent) = tree.parent(id)
                && let Some(left) = children.get_mut(parent)
            {
                *left -= 1;
                if *left == 0 {
                    queue.push(Reverse((tree.created(parent), parent)));
                }
            }
        }
        for id in candidates {
            if settled.contains(id) {
                continue;
            }
            let childless: bool = children.get(id).copied().unwrap_or(0) == 0;
            if young.contains(id) && childless {
                self.keep(
                    id,
                    KeepCause::WithinADay,
                    format!(
                        "created within the bar of {BUILD_LEFTOVER_AGE_SECONDS} s, and free room is enough or cannot be read"
                    ),
                );
            } else {
                self.keep(
                    id,
                    KeepCause::ParentOfOneThatStays,
                    String::from("an image that stays is built on it"),
                );
            }
        }
    }
}
