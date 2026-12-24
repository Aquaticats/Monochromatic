//! What:
//! The removal of one judged image,
//! after Podman was asked again about it.
//! Why:
//! The listing may be long past,
//! and a removal that took a fresh image or one a build holds cannot be undone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function removeOne(pass: ImagePass, id: string, proof: string): 'removed' | 'gone' | 'kept'
//! ```
/// Imports the shared state and what one removal answers.
use super::image_pass::{
    ImagePass,
    Step,
};
/// Imports why a thing stays.
use super::kept::KeepCause;
/// Imports one image row.
use super::podman_api::Image;
/// Imports the words of a held image and the names Podman is asked for.
use super::{
    IN_USE,
    emit,
    image_references,
};

/// The one removal.
impl ImagePass<'_> {
    /// Removes one judged image,
    /// after asking Podman again that it is still the image that was judged.
    pub(super) fn remove_one(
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
        let rows: Vec<&Image> = self.rows_of(id);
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
                if self.dry_run {
                    "would remove"
                } else {
                    "removing"
                },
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
}
