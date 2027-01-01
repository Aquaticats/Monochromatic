//! What:
//! The lines a Podman pass ends with:
//! what it removed,
//! and how many of each kind it kept for which reasons.
//! Why:
//! A person who reads them sees what holds the room,
//! without a line for each of hundreds of images.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function summaryLines(outcome: PodmanOutcome, dryRun: boolean): string[]
//! ```
/// Imports the count by reason.
use super::kept::{
    Kept,
    counted_by_cause,
};
/// Imports what a pass did.
use super::podman_api::PodmanOutcome;
/// The writer of a size a person reads.
use monochromatic_old_leftover_removal::free_room::gib;

/// What:
/// `pub fn summary_lines(outcome: &PodmanOutcome, dry_run: bool) -> Vec<String>` is the end of one pass.
/// Why:
/// A pass whose lists could not be asked must not read as one that looked and found nothing to do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function summaryLines(outcome: PodmanOutcome, dryRun: boolean): string[]
/// ```
pub fn summary_lines(
    outcome: &PodmanOutcome,
    dry_run: bool,
) -> Vec<String> {
    let verb: &str = if dry_run { "would remove" } else { "removed" };
    let mut unasked: Vec<&str> = Vec::new();
    if !outcome.images_listed {
        unasked.push("images");
    }
    if !outcome.volumes_listed {
        unasked.push("volumes");
    }
    let judged: String = format!(
        "{verb} {} images, {} working containers, {} stopped containers and {} volumes; {} images were gone when this run came to them; kept {} images, {} working containers, {} other containers and {} volumes; podman listed {} images",
        outcome.images.len(),
        outcome.containers.len(),
        outcome.stopped.len(),
        outcome.volumes.len(),
        outcome.gone_images.len(),
        outcome.kept_images.len(),
        outcome.kept_containers.len(),
        outcome.kept_stopped.len(),
        outcome.kept_volumes.len(),
        outcome.listed_images
    );
    let mut lines: Vec<String> = Vec::new();
    if unasked.is_empty() {
        lines.push(format!(
            "podman: {judged}; a volume's creation, never its last use, is the age it was judged on"
        ));
    } else {
        lines.push(format!(
            "podman: this pass judged no {} at all, because Podman could not be asked for the list; nothing of that kind was removed and the failures are named below",
            unasked.join(" and no ")
        ));
        lines.push(format!("  what this pass did judge: {judged}"));
    }
    if outcome.images_for_room > 0 {
        lines.push(format!(
            "  {} of those images had no name and were within the day: they went because free room was below the bound of {}",
            outcome.images_for_room,
            gib(outcome.room_bound_bytes)
        ));
    }
    let kinds: [(&str, &[Kept]); 4] = [
        ("images", &outcome.kept_images),
        ("working containers", &outcome.kept_containers),
        ("other containers", &outcome.kept_stopped),
        ("volumes", &outcome.kept_volumes),
    ];
    for (kind, kept) in kinds {
        if !kept.is_empty() {
            lines.push(format!(
                "  {kind} kept by reason: {}",
                counted_by_cause(kept)
            ));
        }
    }
    if outcome.cut {
        lines.push(String::from(
            "  the run's deadline passed while removing containers, images and volumes; what was not reached waits for the next run",
        ));
    }
    for failure in &outcome.failures {
        lines.push(format!("  podman failure: {failure}"));
    }
    return lines;
}
