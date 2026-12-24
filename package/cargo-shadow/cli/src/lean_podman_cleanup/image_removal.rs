//! What:
//! The removal of the judged images:
//! the old ones,
//! and,
//! while room is short,
//! the images with no name that are still within the day,
//! the oldest first.
//! Why:
//! Each removal is asked for only after Podman was asked again about the image,
//! and only while no build of this account runs:
//! a build takes a layer of its cache by the image's id and holds no container on it while it does,
//! and `podman rmi` takes the unnamed parents of an image with it,
//! so nothing but the absence of a build shows that a layer is free.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function removeImages(pass: ImagePass, judged: ImageJudgement, room: RoomBudget | undefined): void
//! ```
/// Imports what the judgement answered.
use super::judgement::{
    ImageJudgement,
    parents_of,
};
/// Imports why a thing stays.
use super::kept::{
    KeepCause,
    Kept,
};
/// Imports the interface and one image row.
use super::podman_api::{
    Image,
    PodmanApi,
    PodmanOutcome,
};
/// Imports the words of a held image and the names Podman is asked for.
use super::{
    IN_USE,
    emit,
    image_references,
};
/// The free-room reading the build folders' step decides from.
use crate::lean_build_folders::RoomBudget;
/// The run's deadline.
use crate::lean_identity::Deadline;
/// The bar an image with no name is weighed against.
use crate::lean_policy::FOLDER_AGE_BAR_SECONDS;
/// The writer of a size a person reads.
use crate::lean_run_report::gib;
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

/// What one removal did.
enum Step {
    /// It was removed,
    /// or would be.
    Removed,
    /// It no longer existed.
    Gone,
    /// It stays;
    /// the reason is recorded.
    Kept,
}

/// What the removals of one pass share.
pub(super) struct ImagePass<'a> {
    /// Podman.
    pub(super) api: &'a dyn PodmanApi,
    /// The listed rows.
    pub(super) images: &'a [Image],
    /// How many containers were listed.
    pub(super) containers: usize,
    /// The grace period of a named image.
    pub(super) grace_seconds: i64,
    /// The pass's clock.
    pub(super) now: i64,
    /// Whether nothing is removed.
    pub(super) dry_run: bool,
    /// The run's bound.
    pub(super) deadline: &'a Deadline,
    /// The log lines.
    pub(super) log: &'a mut Vec<String>,
    /// What the pass did.
    pub(super) outcome: &'a mut PodmanOutcome,
    /// Why no further image is removed,
    /// once a build was seen or could not be ruled out.
    pub(super) held_by_builds: Option<String>,
}

impl ImagePass<'_> {
    /// Records that an image stays.
    fn keep(
        &mut self,
        id: &str,
        cause: KeepCause,
        why: String,
    ) {
        let kept: Kept = (id.to_string(), cause, why);
        self.outcome.kept_images.push(kept);
    }

    /// Records that an image stays and says so.
    fn keep_and_say(
        &mut self,
        id: &str,
        cause: KeepCause,
        why: String,
    ) {
        emit(self.log, format!("keeping image {id}: {why}"));
        self.keep(id, cause, why);
    }

    /// Whether a build of this account keeps every image from here on.
    /// Asked before every removal,
    /// so a build that starts while the pass removes stops it.
    fn held_by_a_build(&mut self) -> Option<String> {
        if self.held_by_builds.is_none() {
            let why: Option<String> = match self.api.builds_running(self.deadline) {
                Ok(false) => None,
                Ok(true) => Some(String::from(
                    "a build of this account is running, and a layer of its cache cannot be told apart from a free one",
                )),
                Err(reason) => Some(format!(
                    "cannot tell whether a build of this account is running ({reason})"
                )),
            };
            if let Some(found) = &why {
                emit(self.log, format!("keeping every image not yet removed: {found}"));
            }
            self.held_by_builds = why;
        }
        return self.held_by_builds.clone();
    }

    /// Removes one judged image,
    /// after asking Podman again that it is still the image that was judged.
    fn remove_one(
        &mut self,
        id: &str,
        proof: &str,
    ) -> Step {
        // A removal already begun is allowed to finish, so the check is here and not inside the call.
        if self.deadline.passed() {
            self.outcome.cut = true;
            self.keep(
                id,
                KeepCause::Deadline,
                String::from("the run's deadline passed before this run came to it"),
            );
            return Step::Kept;
        }
        if let Some(why) = self.held_by_a_build() {
            self.keep(id, KeepCause::BuildRunning, why);
            return Step::Kept;
        }
        // Removing a child removes its untagged parents, so many judged images are gone by now.
        match self.api.image_exists(id) {
            Ok(true) => {}
            Ok(false) => {
                self.outcome.gone_images.push(id.to_string());
                return Step::Gone;
            }
            Err(reason) => {
                self.keep_and_say(
                    id,
                    KeepCause::ChangedOrUnanswered,
                    format!("whether it still exists could not be asked: {reason}"),
                );
                return Step::Kept;
            }
        }
        let rows: Vec<&Image> = self.images.iter().filter(|row| return row.id == id).collect();
        let named: Vec<String> = image_references(&rows, id);
        // The listing may be long past, and `rmi repo:tag` removes whatever that tag names when it runs.
        // The question reads and changes nothing, so a dry run asks it too.
        let mut still_naming: Vec<String> = Vec::new();
        let mut moved: Option<String> = None;
        let mut gone: Option<String> = None;
        let mut unaskable: Option<String> = None;
        for reference in &named {
            match self.api.image_id_of(reference) {
                Ok(Some(names)) if names == id => still_naming.push(reference.clone()),
                Ok(Some(other)) => {
                    if moved.is_none() {
                        moved = Some(format!(
                            "the reference {reference} now names the image {other}, not the judged {id}"
                        ));
                    }
                }
                Ok(None) => {
                    if gone.is_none() {
                        gone = Some(format!("the reference {reference} names no image now"));
                    }
                }
                Err(reason) => {
                    if unaskable.is_none() {
                        unaskable = Some(format!(
                            "the reference {reference} could not be asked again: {reason}"
                        ));
                    }
                }
            }
        }
        // An image judged for having no name may have been given one since: a build that ends tags a cached image.
        if named.len() == 1 && named[0] == id && unaskable.is_none() {
            match self.api.names_of(id) {
                Ok(names) if names.is_empty() => {}
                Ok(names) => {
                    moved = Some(format!(
                        "it was given a name after the listing: {}",
                        names.join(" ")
                    ));
                }
                Err(reason) => {
                    unaskable = Some(format!("its names could not be asked again: {reason}"));
                }
            }
        }
        if unaskable.is_some() || moved.is_some() || still_naming.is_empty() {
            // Another program can have removed it since the first question, and then nothing is kept.
            if self.api.image_exists(id) == Ok(false) {
                self.outcome.gone_images.push(id.to_string());
                return Step::Gone;
            }
            let why: String = unaskable
                .or(moved)
                .or(gone)
                .unwrap_or(String::from("no reference names it"));
            self.keep_and_say(id, KeepCause::ChangedOrUnanswered, why);
            return Step::Kept;
        }
        // The line that names the removal comes after every question, so a dry run's line is the promise a real pass keeps.
        emit(
            self.log,
            format!(
                "{} image {id} ({}): {proof}",
                if self.dry_run { "would remove" } else { "removing" },
                still_naming.join(" ")
            ),
        );
        if self.dry_run {
            self.outcome.images.push(id.to_string());
            return Step::Removed;
        }
        return match self.api.remove_image(&still_naming) {
            Ok(()) => {
                self.outcome.images.push(id.to_string());
                Step::Removed
            }
            // An image that went between the question and the removal is gone, whatever words the refusal had.
            Err(reason) => {
                if self.api.image_exists(id) == Ok(false) {
                    self.outcome.gone_images.push(id.to_string());
                    return Step::Gone;
                }
                if reason.contains(IN_USE) {
                    self.keep_and_say(
                        id,
                        KeepCause::UsedByContainer,
                        format!("a container holds it: {reason}"),
                    );
                } else {
                    let failure: String =
                        format!("podman rmi {}: {reason}", still_naming.join(" "));
                    self.keep(id, KeepCause::Refused, failure.clone());
                    self.outcome.failures.push(failure);
                }
                Step::Kept
            }
        };
    }

    /// The line's proof for an image judged by its age.
    fn proof_by_age(
        &self,
        id: &str,
    ) -> String {
        let listed: String = format!(
            "podman listed {} image rows and {} containers (any state)",
            self.images.len(),
            self.containers
        );
        let row: Option<&Image> = self.images.iter().find(|row| return row.id == id);
        if let Some(image) = row
            && image.repository == "<none>"
        {
            return format!(
                "{listed}; it carries no name, none of the containers that remain uses it, no image that stays is built on it, and it was created {} s ago (older than {FOLDER_AGE_BAR_SECONDS} s)",
                self.now - image.created
            );
        }
        return format!(
            "{listed}; none of the containers that remain uses it, no current source names a tag of it, it is not the newest of its repository, and it is older than {} s",
            self.grace_seconds
        );
    }

    /// Removes what the judgement answered:
    /// the old images,
    /// each child before its parent,
    /// and then,
    /// while free room is below the bound,
    /// the images with no name within the day,
    /// oldest first.
    pub(super) fn remove_judged(
        &mut self,
        judged: ImageJudgement,
    ) {
        let parents: HashMap<&str, &str> = parents_of(self.images);
        let mut sizes: HashMap<&str, u64> = HashMap::new();
        for row in self.images {
            sizes.insert(row.id.as_str(), row.size);
        }
        // What one image holds of its own: the listed size includes the parent's.
        let own_bytes = |id: &str| -> u64 {
            let below: u64 = parents
                .get(id)
                .map_or(0, |parent| return sizes.get(parent).copied().unwrap_or(0));
            return sizes.get(id).copied().unwrap_or(0).saturating_sub(below);
        };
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
                budget.credit(own_bytes(id));
            }
        }
        self.remove_for_room(&judged, &parents, &own_bytes, room);
    }

    /// The images with no name within the day,
    /// and the old ones under them.
    /// An image is taken only once nothing that stays is left on it,
    /// so the queue holds those with no child among the candidates and gains a parent when its last child goes.
    /// A young one goes only while room is short;
    /// an old one under it goes as soon as the young one did.
    fn remove_for_room(
        &mut self,
        judged: &ImageJudgement,
        parents: &HashMap<&str, &str>,
        own_bytes: &dyn Fn(&str) -> u64,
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
        let young: HashSet<&str> = judged.young.iter().map(String::as_str).collect();
        let candidates: Vec<&str> = judged
            .young
            .iter()
            .chain(&judged.under_young)
            .map(String::as_str)
            .collect();
        let among: HashSet<&str> = candidates.iter().copied().collect();
        let mut children: HashMap<&str, usize> = HashMap::new();
        for id in &candidates {
            if let Some(parent) = parents.get(id)
                && among.contains(parent)
            {
                *children.entry(parent).or_insert(0) += 1;
            }
        }
        let mut created: HashMap<&str, i64> = HashMap::new();
        for row in self.images {
            created.insert(row.id.as_str(), row.created);
        }
        let mut queue: BinaryHeap<Reverse<(i64, &str)>> = BinaryHeap::new();
        for id in &candidates {
            if !children.contains_key(id) {
                queue.push(Reverse((created[id], id)));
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
                budget.credit(own_bytes(id));
            }
            if let Some(parent) = parents.get(id)
                && let Some(left) = children.get_mut(parent)
            {
                *left -= 1;
                if *left == 0 {
                    queue.push(Reverse((created[parent], parent)));
                }
            }
        }
        for id in candidates {
            if settled.contains(id) {
                continue;
            }
            if young.contains(id) && !children.get(id).is_some_and(|left| return *left > 0) {
                self.keep(
                    id,
                    KeepCause::WithinADay,
                    format!(
                        "created within the bar of {FOLDER_AGE_BAR_SECONDS} s, and free room is enough or cannot be read"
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
