//! What:
//! The removal of what the judgement answered:
//! the old images,
//! each child before its parent,
//! and then those room asks for.
//! Why:
//! Each removal is asked for only after Podman was asked again about the image,
//! and only while no build of this account runs:
//! a build takes a layer of its cache by the image's id and holds no container on it while it does,
//! and `podman rmi` takes the unnamed parents of an image with it,
//! so nothing but the absence of a build shows that a layer is free.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function removeJudged(pass: ImagePass, judged: ImageJudgement): void
//! ```
/// Imports the shared state and what one removal answers.
use super::image_pass::{
    ImagePass,
    Step,
};
/// Imports what the judgement answered.
use super::judgement::ImageJudgement;
/// Imports who is built on whom and how large each image is.
use super::listing_tree::ListingTree;
/// The free-room reading the build folders' step decides from.
use monochromatic_old_leftover_removal::free_room::RoomBudget;

/// The removals of one pass.
impl ImagePass<'_> {
    /// Removes the old images,
    /// each child before its parent,
    /// and then,
    /// while free room is below the bound,
    /// the images with no name within the day,
    /// oldest first.
    pub(super) fn remove_judged(
        &mut self,
        judged: ImageJudgement,
    ) {
        let tree: ListingTree = ListingTree::of(self.images);
        // The reading is taken before the first removal, so what this pass frees is counted on top of it.
        let mut room: Option<RoomBudget> = if judged.young.is_empty() {
            None
        } else {
            self.api.storage_room()
        };
        for id in &judged.remove {
            let proof: String = self.proof_by_age(id);
            if matches!(self.remove_one(id, &proof), Step::Removed | Step::Gone)
                && !self.dry_run
                && let Some(budget) = &mut room
            {
                budget.credit(tree.own_bytes(id));
            }
        }
        self.remove_for_room(&judged, &tree, room);
    }
}
