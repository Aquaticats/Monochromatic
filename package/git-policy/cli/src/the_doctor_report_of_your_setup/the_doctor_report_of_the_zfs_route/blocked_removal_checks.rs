//! What:
//!  The blocked-removal state one clone stands in:
//!  the `unmount` intent that stands on it,
//!  the snapshots a removal already destroyed,
//!  the objects that still stand,
//!  the namespaces whose holders stop it,
//!  the processes from this session among those holders,
//!  and whether anything here may end those holders.
//! Why:
//!  The design asks the report to show all of this for a blocked removal,
//!  including "whether the removal will cancel itself without `--force` or end
//!  the holders with it once the owed VM item shows that works"
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "What doctor checks and prints";
//!  plan step 18,
//!  "What it builds").
//!  An incomplete scan cannot establish absence.
//!  When a holder is visible,
//!  explain the difference between passing a cleanliness check and stopping a process.
//!  A session match does not establish protection.
//!  Two forces can reach the caller's own shell if it holds the clone.
//!  See the amendment in `doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md`.
//!  Show cancellation before destruction for both kinds of refusal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = checkBlockedRemoval(facts); // pass | finding('removal'|'intent') | unknown
//! ```

use super::check_outcome::{
    CheckOutcome,
    finding,
    pass,
    unknown,
};
use super::holder_checks::HolderFacts;
use super::removal_plan_checks::RecordedSnapshot;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::add_state_commands::THE_REMOVALS_WORDS;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::SnapshotOutcome;

/// What:
///  Everything the blocked-removal line reads.
/// Why:
///  The intent,
///  the plan's names,
///  the scan and the caller's session are four different reads of one clone,
///  and a line that took three of them would describe a state nobody saw.
///  The plan's presence is its own fact beside its lines,
///  because a removal of a clone that holds no snapshot of its own writes a plan whose line set is empty,
///  and reading "no lines" as "no plan" would call a removal in flight an intent with nothing behind it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BlockedRemovalFacts = { slot; clone; intent?: string; planStands: boolean; recorded: RecordedSnapshot[]; holders: HolderFacts; inTheCallersSession: number[]; forcedArmMeasured: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BlockedRemovalFacts {
    /// The slot the removal is for.
    pub slot: String,
    /// The clone dataset the removal is about.
    pub clone: String,
    /// The nonce of the `unmount` intent standing on the clone,
    /// and nothing when no intent of the clone's own stands.
    pub intent: Option<String>,
    /// Whether a destruction plan stands for the clone.
    pub plan_stands: bool,
    /// Every name the destruction plan holds,
    /// with the outcome its history ends on,
    /// and nothing when no plan stands.
    pub recorded: Vec<RecordedSnapshot>,
    /// The all-namespace scan's answer for this clone.
    pub holders: HolderFacts,
    /// The representative tasks that belong to the caller's own session.
    pub in_the_callers_session: Vec<u32>,
    /// Whether the forced arm's ending of holders has been measured.
    pub the_forced_arm_is_measured: bool,
}

/// Offer inspection before deletion.
/// The guard checks the clone and its records,
/// and a name beginning with a dash still needs to be read as the slot.
fn the_cancel_way_back(slot: &str) -> String {
    let operand_slot: String =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(slot.as_bytes());
    return format!(
        "To inspect your files, wait for the removal and its child processes to exit. In the original checkout run `git monochromatic-git-policy-cli cancel-worktree-removal {operand_slot}`. It checks the records before requesting a mount and refuses if it cannot verify the clone or account for a deletion. It ends no holder. It reports destroyed snapshots and restores none of them. Cleanup can fail with exit 1 even after the mount returns."
    );
}

/// What:
///  What one clone's removal is doing,
///  as a pass when nothing is pending,
///  a finding that names the blocked state,
///  or unknown when the scan could not prove the absence of holders.
/// Why:
///  A person who finds a clone unmounted with a plan beside it needs to know what is already gone,
///  what still stands,
///  what stops the removal,
///  and whether anything in this release can finish or undo it.
///  A removal that is in flight and not blocked is the plan's own line and not this one,
///  so this check answers only the blocked state and the state where an intent stands with no plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = checkBlockedRemoval(facts); // pass | finding('removal'|'intent') | unknown
/// ```
pub fn check_blocked_removal(facts: &BlockedRemovalFacts) -> CheckOutcome {
    let clone: &str = facts.clone.as_str();
    if !facts.plan_stands {
        return match &facts.intent {
            None => pass(format!(
                "no destruction plan stands for `{clone}` and no unmount intent does, so no removal is pending for it and nothing is blocked"
            )),
            Some(nonce) => {
                // An unmount can finish after its caller exits. Give the way back before describing deletion.
                let way_back: String = the_cancel_way_back(facts.slot.as_str());
                return finding(
                    "intent",
                    format!(
                        "the clone `{clone}` still has an unmount request (`{nonce}`), but no destruction plan was written. A later event can still unmount the clone. This request alone proves no snapshot loss. {way_back} {THE_REMOVALS_WORDS}."
                    ),
                );
            }
        };
    }
    if facts.holders.holders.is_empty() && !facts.holders.incomplete.is_empty() {
        // What: an unknown line that names why the scan did not answer,
        //       without claiming the scan found no holder.
        // Why:  the root scan file being absent, unreadable or older is said as that,
        //  and the blocked state stays unproved.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return unknown(`A destruction plan stands for ${clone}, and whether anything holds it is unproved: ${incompleteReport()}. Whether this removal is blocked is unproved.`);
        // ```
        return unknown(format!(
            "A destruction plan stands for `{clone}`, and whether anything holds it is unproved: {}. Whether this removal is blocked is unproved.",
            facts.holders.incomplete_read_report()
        ));
    }
    if facts.holders.holders.is_empty() {
        return pass(format!(
            "a destruction plan stands for `{clone}` and no namespace holds the clone, so the removal is not blocked by a holder"
        ));
    }
    let destroyed: Vec<String> = facts
        .recorded
        .iter()
        .filter(|line| return line.outcome == SnapshotOutcome::Destroyed)
        .map(|line| return line.name.clone())
        .collect();
    let remaining: Vec<String> = facts
        .recorded
        .iter()
        .filter(|line| return line.outcome != SnapshotOutcome::Destroyed)
        .map(|line| return line.name.clone())
        .collect();
    let loss: String = if destroyed.is_empty() {
        String::from("no snapshot of the clone is recorded as destroyed, so nothing is lost yet")
    } else {
        format!(
            "{} snapshot(s) are recorded as destroyed and cannot be restored: {}",
            destroyed.len(),
            destroyed.join(", ")
        )
    };
    let standing: String = if remaining.is_empty() {
        format!("The clone's head `{clone}` and no other name this plan holds")
    } else {
        format!(
            "The clone's head `{clone}` and {} name(s) the plan does not record as destroyed: {}",
            remaining.len(),
            remaining.join(", ")
        )
    };
    let intent: String = match &facts.intent {
        Some(nonce) => format!(
            "The clone's own `unmount` intent stands under nonce `{nonce}`, so this is the state a removal asked for."
        ),
        None => String::from(
            "No `unmount` intent of the clone's own stands, so nothing the wrapper wrote keeps it unmounted.",
        ),
    };
    let blocked_by: Vec<String> = facts
        .holders
        .holders
        .iter()
        .map(|holder| {
            // What: one blocking holder named by its namespace, path and the process behind its task.
            // Why:  a person reading a blocked removal needs the program, its process number and when it started.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return `${holder.namespace} mounts it at ${holder.mountPoint}: ${holder.processWords}`;
            // ```
            return format!(
                "{} mounts it at {}: {}",
                holder.namespace,
                holder.mount_point.display(),
                holder.process_words
            );
        })
        .collect();
    let caller: String = if facts.in_the_callers_session.is_empty() {
        String::from("None of the identified holders belongs to this session.")
    } else {
        format!(
            "{} holder(s) belong to this session ({}). Save your work, close open files and leave the folder before trying removal again.",
            facts.in_the_callers_session.len(),
            facts
                .in_the_callers_session
                .iter()
                .map(u32::to_string)
                .collect::<Vec<String>>()
                .join(", ")
        )
    };
    let force = if facts.the_forced_arm_is_measured {
        "One `--force` does not stop processes, but it can discard unchecked changes. Using `--force --force` can stop processes holding the clone, including your shell. Unsaved work can be lost."
    } else {
        "A required wait has no measurement yet in this build. Close the processes holding the clone before trying removal again."
    };
    // Put the command that recovers files before either destructive option.
    let cancel: String = the_cancel_way_back(facts.slot.as_str());
    return finding(
        "removal",
        format!(
            "the removal of `{clone}` at the slot `{}` is blocked by a holder: {} namespace(s) hold it: {}. {intent} {loss}. {standing}. {caller} {cancel} Without `--force` the removal cancels itself when a holder blocks it. A successful cancellation puts the clone back at its slot. {force}",
            facts.slot,
            facts.holders.holders.len(),
            blocked_by.join("; ")
        ),
    );
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "blocked_removal_checks_tests.rs"]
mod tests;
