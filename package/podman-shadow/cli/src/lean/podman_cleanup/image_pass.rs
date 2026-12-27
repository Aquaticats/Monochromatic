//! What:
//! What the removals of one pass share:
//! Podman,
//! the listing,
//! what the pass did,
//! and the three things said about one image,
//! that it stays,
//! that a build holds it,
//! and why it may go.
//! Why:
//! The removal of one image,
//! of the old ones and of those room asks for are separate files over this one state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class ImagePass { keep(id, cause, why): void; heldByABuild(): string | undefined; proofByAge(id): string }
//! ```
/// The log writer.
use super::emit;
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
/// The bar an image with no name is weighed against.
use crate::lean::age_bars::BUILD_LEFTOVER_AGE_SECONDS;
/// The run's deadline.
use monochromatic_old_leftover_removal::deadline::Deadline;

/// What one removal did.
pub(super) enum Step {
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

/// What is said about one image.
impl ImagePass<'_> {
    /// Records that an image stays.
    pub(super) fn keep(
        &mut self,
        id: &str,
        cause: KeepCause,
        why: String,
    ) {
        let kept: Kept = (id.to_string(), cause, why);
        self.outcome.kept_images.push(kept);
    }

    /// Records that an image stays and says so.
    pub(super) fn keep_and_say(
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
    pub(super) fn held_by_a_build(&mut self) -> Option<String> {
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
                emit(
                    self.log,
                    format!("keeping every image not yet removed: {found}"),
                );
            }
            self.held_by_builds = why;
        }
        return self.held_by_builds.clone();
    }

    /// The listed rows of one image,
    /// one for each name it carries.
    pub(super) fn rows_of(
        &self,
        id: &str,
    ) -> Vec<&Image> {
        let mut rows: Vec<&Image> = Vec::new();
        for row in self.images {
            if row.id == id {
                rows.push(row);
            }
        }
        return rows;
    }

    /// The line's proof for an image judged by its age.
    pub(super) fn proof_by_age(
        &self,
        id: &str,
    ) -> String {
        let listed: String = format!(
            "podman listed {} image rows and {} containers (any state)",
            self.images.len(),
            self.containers
        );
        let row: Option<&Image> = self.rows_of(id).first().copied();
        if let Some(image) = row
            && image.repository == "<none>"
        {
            return format!(
                "{listed}; it carries no name, none of the containers that remain uses it, no image that stays is built on it, and it was created {} s ago (older than {BUILD_LEFTOVER_AGE_SECONDS} s)",
                self.now - image.created
            );
        }
        return format!(
            "{listed}; none of the containers that remain uses it, no current source names a tag of it, it is not the newest of its repository, and it is older than {} s",
            self.grace_seconds
        );
    }
}
