//! What:
//!  The blocked-removal state one clone stands in:
//!  the `unmount` intent that stands on it,
//!  the snapshots a removal already destroyed,
//!  the objects that still stand,
//!  the namespaces whose holders stop it,
//!  the caller's own session among the processes a removal spares,
//!  and whether anything here may end those holders.
//! Why:
//!  The design asks the report to show all of this for a blocked removal,
//!  including "whether the removal will cancel itself without `--force` or end
//!  the holders with it once the owed VM item shows that works"
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "What doctor checks and prints";
//!  plan step 18,
//!  "What it builds").
//!  Three facts decide the words:
//!  a holder the scan saw blocks the removal,
//!  a scan that could not read every task proves no absence,
//!  and the forced arm's holder-ending has no measurement yet,
//!  so nothing here offers it until that flag is set.
//!  A removal without `--force` cancels itself,
//!  which the project decided,
//!  and the caller and its session are never ended:
//!  where the caller's own
//!  session holds the clone the removal refuses instead
//!  (`doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md`).
//!  The kept `cancel-worktree-removal <slot>` command is the way back to the
//!  files,
//!  this release's management grammar admits it with the mark that ends its
//!  options,
//!  and a removal run again while a holder stands cancels itself,
//!  so this line names the way back before it names any destruction,
//!  prints the slot through the crate's one quoter,
//!  and says nothing is destroyed until the holders let go.
//!  The command is guarded:
//!  it proves the slot, the clone and the removal's records agree under the
//!  clone's removal claim,
//!  restores no destroyed snapshot,
//!  ends no holder,
//!  and refuses where it cannot prove one of them,
//!  so this line promises the way back and never that a run of it succeeds.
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
///  the scan and the caller's session are four
///  different reads of one clone,
///  and a line that took three of them would describe a state nobody saw.
///  The plan's presence is its own fact beside its lines,
///  because a removal of a clone that holds no snapshot of its own writes a
///  plan whose line set is empty,
///  and reading "no lines" as "no plan" would call a removal in flight an
///  intent with nothing behind it.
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

/// What:
///  The way back from a removal that stopped before it finished,
///  as one sentence:
///  the cancel command with its slot,
///  what the command proves and asks for,
///  what it cannot bring back,
///  and every way it can refuse.
/// Why:
///  A person who reads either state this check reports needs their files back
///  before anything destroys them,
///  and the command is the way back:
///  it proves the slot, the clone and the removal's records agree under the
///  clone's removal claim,
///  asks the handler for one `mount` request that puts the clone back at its
///  slot,
///  restores no destroyed snapshot,
///  and refuses rather than attaching over a record it cannot prove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wayBack = theCancelWayBack('topic'); // "The way back to the files is `… cancel-worktree-removal -- topic` …"
/// ```
fn the_cancel_way_back(slot: &str) -> String {
    // What: the slot as one word a shell reads back, after the mark that ends this command's own options.
    // Why:  a slot holding `$`, a quote or a backslash reaches the command as the one name it is, and a name that begins
    //       with a dash reaches it as a slot rather than as an option.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const operandSlot = operandAfterTheEndOfOptions(Buffer.from(slot, 'utf8'));
    // ```
    let operand_slot: String =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(slot.as_bytes());
    // What: the sentence both states print, with the quoted operand in the command it names and the rest written here.
    // Why:  one way back written in one place is what keeps the two lines from telling a person different stories.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `The way back to the files is \`git monochromatic-git-policy-cli cancel-worktree-removal ${operandSlot}\`, run in the original checkout …`;
    // ```
    return format!(
        "The way back to the files is `git monochromatic-git-policy-cli cancel-worktree-removal {operand_slot}`, run in the original checkout with the slot's name alone: it checks that the slot, the clone and the removal's records agree under the clone's removal claim, reports every snapshot recorded as destroyed and restores none of them, and, where the mount still needs reversing, asks the handler for one `mount` request under a fresh nonce that puts the clone back at its slot, so the folder can be read again. It destroys nothing, forces no unmount and ends no holder, and it refuses instead of attaching where it cannot prove the clone, where the clone's head is gone or where a destroy outcome cannot be attributed, which leaves every record as it stands; a staging folder or record it then cannot clean up still exits 1 after the clone is back. Run it only after a forced removal's child has ended, because that child holds the slot's removal claim until it does."
    );
}

/// What:
///  What one clone's removal is doing,
///  as a pass when nothing is pending,
///  a finding that names the blocked state,
///  or unknown when the scan could not prove the absence of holders.
/// Why:
///  A person who finds a clone unmounted with a plan beside it needs to know
///  what is already gone,
///  what still stands,
///  what stops the removal,
///  and whether anything in this release can finish or undo it.
///  A removal that is in flight and not blocked is the plan's own line and not
///  this one,
///  so this check answers only the blocked state and the state where an intent
///  stands with no plan.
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
                // What: the way back both states print, built from this clone's slot.
                // Why:  the state a killed removal leaves is one a person gets their folder back from, and the removal that
                //       destroys is the last thing this line names.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const wayBack = theCancelWayBack(facts.slot);
                // ```
                let way_back: String = the_cancel_way_back(facts.slot.as_str());
                return finding(
                    "intent",
                    format!(
                        "the clone `{clone}` carries an `unmount` intent under nonce `{nonce}` and no destruction plan was written for it, which is the state a removal killed between its intent and its first write leaves, or one whose unmount the handler has not answered. Nothing about the pool changed by itself and no snapshot is proved destroyed, though the request stays on the clone and a later trigger may still act on it. {way_back} {THE_REMOVALS_WORDS}."
                    ),
                );
            }
        };
    }
    if facts.holders.holders.is_empty() && !facts.holders.incomplete.is_empty() {
        return unknown(format!(
            "a destruction plan stands for `{clone}` and the scan found no holder of it, and {} task(s) or table(s) could not be read ({}), so whether this removal is blocked is unproved",
            facts.holders.incomplete.len(),
            facts.holders.incomplete.join("; ")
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
            return format!(
                "{} (task {}) mounts it at {}",
                holder.namespace,
                holder.representative_pid,
                holder.mount_point.display()
            );
        })
        .collect();
    let caller: String = if facts.in_the_callers_session.is_empty() {
        String::from("No holder belongs to the caller's own session.")
    } else {
        format!(
            "{} holder(s) belong to the caller's own session ({}), and a removal never ends the caller or its session even with `--force`, so it refuses here instead: leave the folder and run the command again from outside it.",
            facts.in_the_callers_session.len(),
            facts
                .in_the_callers_session
                .iter()
                .map(u32::to_string)
                .collect::<Vec<String>>()
                .join(", ")
        )
    };
    let force: String = if facts.the_forced_arm_is_measured {
        String::from(
            "Without `--force` the removal cancels itself and puts the clone back at its slot, so nothing is destroyed until the holders let go; with it, every holder other than the caller and its session is ended, which is the measured arm.",
        )
    } else {
        String::from(
            "Without `--force` the removal cancels itself and puts the clone back at its slot, so nothing is destroyed until the holders let go. The arm that ends the holders with `--force` has no measurement yet, so nothing here offers it and the holders have to let go for the removal to go on.",
        )
    };
    // What: the way back this clone's slot is reached by, named before the arm that ends holders.
    // Why:  a person gets the folder back first and reads it, and only then decides about a removal that destroys.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cancel = theCancelWayBack(facts.slot);
    // ```
    let cancel: String = the_cancel_way_back(facts.slot.as_str());
    return finding(
        "removal",
        format!(
            "the removal of `{clone}` at the slot `{}` is blocked by a holder: {} namespace(s) hold it: {}. {intent} {loss}. {standing}. {caller} {cancel} {force}",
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
