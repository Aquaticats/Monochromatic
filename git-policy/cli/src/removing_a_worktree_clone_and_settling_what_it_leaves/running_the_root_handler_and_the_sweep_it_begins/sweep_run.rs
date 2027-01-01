//! What:
//!  One whole sweep run:
//!  every immediate child of the pinned parent,
//!  one turn of `sweep_one_clone` for each,
//!  and the count and the lines a mode reports.
//! Why:
//!  The design's sweep enumerates the pinned parent's immediate children and reconciles each clone's durable intent
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "ZED reconciliation and mount safety").
//!  A clone that refused does not stop the run,
//!  because one malformed clone must not leave every later clone unmounted,
//!  while a listing that stopped does end it:
//!  the clones already attached keep their mounts,
//!  and the run says where it stopped.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const run = sweep(context); // { children, reached, stopped }
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::{
    ChildrenRefusal,
    Listing,
    ListedChild,
    MAXIMUM_CHILDREN,
};
use super::sweep_one_clone::sweep_one_clone;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_turn_context_and_outcome::{
    CloneOutcome,
    SweepContext,
};

/// What:
///  What one run reached and what it answered.
/// Why:
///  A mode reports one line and a caller reads every clone's own line,
///  and a run that stopped mid-listing must say so rather than look complete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SweepRun = { parentDataset; children; reached; stopped };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SweepRun {
    /// The parent the run enumerated.
    pub parent_dataset: String,
    /// How many children the listing gave.
    pub children: usize,
    /// What each child's turn answered,
    /// in the kernel's order.
    pub reached: Vec<CloneOutcome>,
    /// Why the listing stopped,
    /// or nothing when it reached the end.
    pub stopped: Option<String>,
}

impl SweepRun {
    /// How many clones the run attached.
    pub fn attached(&self) -> usize {
        return count_the_outcomes(&self.reached, an_attached_outcome);
    }

    /// How many clones unmounted.
    pub fn unmounted(&self) -> usize {
        return count_the_outcomes(&self.reached, an_unmounted_outcome);
    }

    /// How many clones reattached.
    pub fn reattached(&self) -> usize {
        return count_the_outcomes(&self.reached, a_reattached_outcome);
    }

    /// How many clones asked for nothing.
    pub fn nothing_asked(&self) -> usize {
        return count_the_outcomes(&self.reached, a_nothing_asked_outcome);
    }

    /// How many clones the run refused.
    pub fn refused(&self) -> usize {
        return count_the_outcomes(&self.reached, a_refused_outcome);
    }

    /// How many clones failed at a step.
    pub fn failed(&self) -> usize {
        return count_the_outcomes(&self.reached, a_failed_outcome);
    }

    /// How many slots another sweep held.
    pub fn held(&self) -> usize {
        return count_the_outcomes(&self.reached, a_held_outcome);
    }

    /// Whether the listing reached the end of the parent's children.
    pub fn completed(&self) -> bool {
        return self.stopped.is_none();
    }

    /// The one line a mode says about the run.
    pub fn summary(&self) -> String {
        let (children, extent, closing): (&str, &str, String) = match &self.stopped {
            Some(reason) => (
                "listed children",
                " (total unknown)",
                format!("The listing stopped: {reason}"),
            ),
            None => (
                "children",
                "",
                String::from("The listing reached the end of the parent's children."),
            ),
        };
        return format!(
            "the clone-mount sweep reached {} of the {} {children} of `{}`{extent}: {} attached, {} unmounted, {} reattached, {} asked for nothing, {} refused, {} failed and {} held for another sweep. {closing}",
            self.reached.len(),
            self.children,
            self.parent_dataset,
            self.attached(),
            self.unmounted(),
            self.reattached(),
            self.nothing_asked(),
            self.refused(),
            self.failed(),
            self.held()
        );
    }

    /// The summary and every clone's own line,
    /// which is what a guest arm and an operator read.
    pub fn report(&self) -> String {
        let mut lines: Vec<String> = vec![self.summary()];
        for outcome in &self.reached {
            lines.push(outcome.line());
        }
        return lines.join("\n");
    }
}

/// What:
///  Enumerate the pinned parent's children and take one turn of each.
/// Why:
///  Every clone's turn is one call,
///  so the run's order and its counts and its stop are the only things this function decides,
///  and a control drives the whole run with a scripted pool and attach.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run = sweep(context);
/// ```
pub fn sweep(context: &SweepContext<'_>) -> SweepRun {
    let snapshot_lines: Vec<String> = crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::origin_snapshot_mount_handler::reconcile_origin_snapshot_mounts(
        &crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::origin_snapshot_mount_places::OriginSnapshotMountPlaces::live(),
        &crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::origin_snapshot_mount_calls::LiveOriginSnapshotMountCalls,
        context.boot,
        &(context.time)(),
        context.claims,
    );
    for line in snapshot_lines {
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn("originSnapshotMount", line.as_str());
    }
    let mut reached: Vec<CloneOutcome> = Vec::new();
    let mut cursor: u64 = 0;
    let mut seen: usize = 0;
    let mut refusal: Option<ChildrenRefusal> = None;
    // Each clone takes its turn as the listing gives it, so a listing that stops later costs the clones already reached
    // nothing: their mounts stand and the run says where it stopped.
    loop {
        let step: Option<ListedChild> =
            match context.reader.next_child(context.parent_dataset, cursor) {
                Ok(step) => step,
                Err(reason) => {
                    refusal = Some(ChildrenRefusal::Read {
                        parent: String::from(context.parent_dataset),
                        cursor,
                        reason,
                    });
                    break;
                }
            };
        // The end is asked for even at the bound, so a parent holding exactly the bound is listed whole and only one more
        // child refuses.
        let Some(child) = step else {
            break;
        };
        if seen == MAXIMUM_CHILDREN {
            refusal = Some(ChildrenRefusal::TooMany {
                parent: String::from(context.parent_dataset),
                bound: MAXIMUM_CHILDREN,
            });
            break;
        }
        seen += 1;
        reached.push(sweep_one_clone(
            context,
            child.name.as_str(),
            child.identity,
        ));
        cursor = child.cursor;
    }
    let listing: Listing = Listing {
        seen,
        refusal,
    };
    return SweepRun {
        parent_dataset: String::from(context.parent_dataset),
        children: listing.seen,
        reached,
        stopped: listing.refusal.as_ref().map(ChildrenRefusal::message),
    };
}

/// What:
///  How many outcomes in one run a predicate accepts.
/// Why:
///  Each mode's count is one pass over the reached clones with its own named predicate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countTheOutcomes(outcomes, counted) { let total = 0; for (const outcome of outcomes) if (counted(outcome)) total += 1; return total; }
/// ```
fn count_the_outcomes(
    outcomes: &[CloneOutcome],
    counted: fn(&CloneOutcome) -> bool,
) -> usize {
    let mut total: usize = 0;
    for outcome in outcomes {
        if counted(outcome) {
            total += 1;
        }
    }
    return total;
}

/// Whether a clone attached.
fn an_attached_outcome(outcome: &CloneOutcome) -> bool {
    return matches!(outcome, CloneOutcome::Attached { .. });
}

/// Whether a clone unmounted.
fn an_unmounted_outcome(outcome: &CloneOutcome) -> bool {
    return matches!(outcome, CloneOutcome::Unmounted { .. });
}

/// Whether a clone reattached.
fn a_reattached_outcome(outcome: &CloneOutcome) -> bool {
    return matches!(outcome, CloneOutcome::Reattached { .. });
}

/// Whether a clone asked for nothing.
fn a_nothing_asked_outcome(outcome: &CloneOutcome) -> bool {
    return matches!(outcome, CloneOutcome::NothingAsked { .. });
}

/// Whether the run refused a clone.
fn a_refused_outcome(outcome: &CloneOutcome) -> bool {
    return matches!(outcome, CloneOutcome::Refused { .. });
}

/// Whether a clone failed at a step.
fn a_failed_outcome(outcome: &CloneOutcome) -> bool {
    return matches!(outcome, CloneOutcome::Failed { .. });
}

/// Whether another sweep held a slot.
fn a_held_outcome(outcome: &CloneOutcome) -> bool {
    return matches!(outcome, CloneOutcome::Held { .. });
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "sweep_run_tests.rs"]
mod tests;
