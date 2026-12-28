//! What:
//!  What one run of the cancel command leaves,
//!  as the report names it,
//!  and the lines and status a person reads.
//! Why:
//!  A run that reversed a removal and a run that found it already cancelled print different
//!  first lines and the same facts,
//!  so one report carries both,
//!  and it stands in its own file so the command stays within the code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Report = { alreadyCancelled: boolean; slot; dataset; guid; destroyed; mountState; staged; plans; nonce?; mountId? };
//! ```

/// What became of the plan,
/// and nothing when no checked answer let it be acted on.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_plan_it_leaves::ThePlansFate;
/// What became of the staged state,
/// and nothing when no checked answer let it be settled.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_staged_state::StagedSettlement;

/// The exit code of a reversal,
/// and of a removal that had already been cancelled.
pub const REVERSED: i32 = 0;

/// What:
///  What one run leaves,
///  as the report names it.
/// Why:
///  A run that reversed a removal and a run that found it already cancelled print different
///  first lines and the same facts,
///  so one report carries both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Report = { alreadyCancelled: boolean; slot; dataset; guid; destroyed; mountState; staged; plans; nonce?; mountId? };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TheCancelReport {
    /// Whether the removal had already been cancelled,
    /// so no request was written.
    pub already_cancelled: bool,
    /// Whether the clone was a filled worktree nobody was removing,
    /// whose own mount request was the add's own,
    /// so the command moved any bare folder's entries aside and mounted it.
    pub(crate) never_removed: bool,
    /// The slot the command proved.
    pub slot: String,
    /// The clone's dataset name.
    pub dataset: String,
    /// The clone's recorded GUID.
    pub guid: String,
    /// Every snapshot the removal destroyed.
    pub destroyed: Vec<String>,
    /// Whether the reversing request did not finish and the mount was read as back anyway.
    pub reversal_unanswered: bool,
    /// Where the clone stands after the run,
    /// in words.
    pub mount_state: String,
    /// What became of the staged state,
    /// and nothing when no checked answer let it be settled.
    pub staged: Option<StagedSettlement>,
    /// What became of the plan,
    /// and nothing when no checked answer let it be acted on.
    pub plans: Option<ThePlansFate>,
    /// The nonce the reversing request was filed under,
    /// where one was written.
    pub nonce: Option<String>,
    /// The mount the answer observed,
    /// where one was asked for.
    pub mount_id: Option<u64>,
    /// What is still open after the mount is back or after a refusal,
    /// one sentence per item.
    pub open: Vec<String>,
    /// The kept folder the entries of the bare slot folder moved into,
    /// where any moved.
    pub(crate) entries_set_aside: Option<std::path::PathBuf>,
    /// Whether this run looked at the bare slot folder's entries.
    pub(crate) entries_were_checked: bool,
}

impl TheCancelReport {
    /// What:
    ///  The report a person reads on standard error.
    /// Why:
    ///  Each line is a fact the design asks the report to name:
    ///  the slot,
    ///  the dataset and GUID,
    ///  the destroyed set and that it cannot be restored,
    ///  the mount state,
    ///  any retained staged state,
    ///  and the next step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.error(report.lines().join('\n'));
    /// ```
    pub fn lines(&self) -> Vec<String> {
        let mut lines: Vec<String> = Vec::with_capacity(8);
        if self.already_cancelled {
            lines.push(format!(
                "the removal of `{slot}` was already cancelled: `{dataset}` (GUID `{guid}`) stands where its removal left it and its own request asks for the mount.",
                slot = self.slot,
                dataset = self.dataset,
                guid = self.guid
            ));
        } else if self.reversal_unanswered {
            lines.push(format!(
                "the clone of `{slot}` (`{dataset}`, GUID `{guid}`) is back at its slot, while the reversing request did not finish.",
                slot = self.slot,
                dataset = self.dataset,
                guid = self.guid
            ));
        } else if self.never_removed {
            lines.push(format!(
                "the slot `{slot}` was not being removed: mounted its clone `{dataset}` (GUID `{guid}`) at its slot.",
                slot = self.slot,
                dataset = self.dataset,
                guid = self.guid
            ));
        } else {
            lines.push(format!(
                "cancelled the removal of `{slot}` (`{dataset}`, GUID `{guid}`).",
                slot = self.slot,
                dataset = self.dataset,
                guid = self.guid
            ));
        }
        if self.destroyed.is_empty() {
            lines.push(String::from("No snapshot was destroyed."));
        } else {
            let mut names: Vec<String> = Vec::with_capacity(self.destroyed.len());
            for name in &self.destroyed {
                names.push(format!("- `{name}`"));
            }
            lines.push(format!(
                "The removal destroyed {} snapshot(s), which do not come back:\n{}",
                self.destroyed.len(),
                names.join("\n")
            ));
        }
        match &self.plans {
            Some(ThePlansFate::NoPlan) => {
                lines.push(String::from("No destruction plan stood for this clone."))
            }
            Some(ThePlansFate::Removed {
                path,
            }) => lines.push(format!(
                "The destruction plan at {} witnessed nothing and left, so the removal's records are gone.",
                path.display()
            )),
            Some(ThePlansFate::Kept {
                path,
                ..
            }) => lines.push(format!(
                "The destruction plan at {} keeps the removal's own outcomes, and lives until this clone's next removal reads it, carries the loss forward and ends it.",
                path.display()
            )),
            Some(ThePlansFate::KeptWithFailure {
                path,
                said,
            }) => lines.push(format!(
                "Still open: the destruction plan at {} witnessed nothing and could not be removed ({said}).",
                path.display()
            )),
            None => lines.push(String::from(
                "The destruction plan was not acted on because the reversing request did not produce a checked answer."
            )),
        }
        lines.push(format!("The clone is {}.", self.mount_state));
        if self.entries_were_checked {
            match &self.entries_set_aside {
                Some(folder) => lines.push(format!(
                    "The entries that lay in the bare slot folder were moved to {}, where every one of them is kept until you remove that folder.",
                    folder.display()
                )),
                None => lines.push(String::from(
                    "No entry lay in the bare slot folder except its `.git` pointer, so nothing was moved aside.",
                )),
            }
        }
        match &self.staged {
            Some(StagedSettlement::NoStagedFolder) => lines.push(String::from("No staging folder, record or claim stood for this clone.")),
            Some(StagedSettlement::Removed { record, claim }) => lines.push(format!(
                "The removal's staging folder is gone, and its record {} and its claim {}.",
                if *record { "left with it" } else { "was not there" },
                if *claim { "was released" } else { "was not there" }
            )),
            Some(StagedSettlement::ReleasedNoFolder) => lines.push(String::from("The staging claim named a folder that was never made, and both left.")),
            Some(StagedSettlement::Retained { step, said }) => lines.push(format!(
                "Still open: the staging folder, its record and its claim are kept ({step}: {said})."
            )),
            None => lines.push(String::from(
                "The staging folder was not settled because the reversing request did not produce a checked answer; any folder, record or claim still stands."
            )),
        }
        if !self.reversal_unanswered {
            match &self.nonce {
                Some(nonce) => lines.push(format!(
                    "The clone's request asks for the mount under nonce `{nonce}`, and the handler observed mount {}.",
                    match self.mount_id {
                        Some(mount) => mount.to_string(),
                        None => String::from("none"),
                    }
                )),
                None => lines.push(String::from("No new request was written, because the clone's own request already asks for the mount.")),
            }
        }
        for open in &self.open {
            lines.push(format!("Still open: {open}"));
        }
        lines.push(String::from(
            "Run `git monochromatic-git-policy-cli doctor` to check the mount and read `zfs: removal-plan:` and `zfs: blocked-removal:` for any remaining removal records.",
        ));
        return lines;
    }

    /// The status the command exits with.
    pub fn exit_code(&self) -> i32 {
        return REVERSED;
    }
}
