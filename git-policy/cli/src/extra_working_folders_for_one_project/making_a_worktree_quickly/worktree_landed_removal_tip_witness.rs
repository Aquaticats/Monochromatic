//! What:
//!  The held-before question for one witness of a candidate tip.
//! Why:
//!  A destination or remote-tracking branch is asked whether it held the tip before the branch moved onto it,
//!  and a witness that does not hold the tip now costs no reflog read.

use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_reflog_tip_move::MergeMove;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_reflog_witness::{
    WitnessBefore,
    WitnessReflog,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_which_was_made_from_which::Lineage;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
use std::collections::HashSet;
use std::ffi::OsString;
use std::path::Path;

/// What:
///  What one witness says about the candidate's tip.
/// Why:
///  Had first proves the branch took the tip;
///  a tie or an unanswerable witness keeps the worktree named;
///  no evidence leaves the branch a maker.
pub(crate) enum WitnessVerdict {
    /// The witness held the tip before the branch moved onto it.
    HadFirst,
    /// A line in the same second names the tip as well.
    Tie,
    /// The witness cannot answer,
    /// with why a person can read.
    CannotTell(String),
    /// The witness says nothing against the branch.
    NoEvidence,
}

/// The refs that hold `tip` now,
/// read once per candidate.
pub(crate) struct HoldCache<'a> {
    /// How to start Git.
    context: &'a GitContext,
    /// Where to start Git.
    cwd: &'a Path,
    /// The tip the question asks about.
    tip: &'a str,
    /// The refs that hold the tip now,
    /// read when a witness needs them.
    holding: Option<HashSet<String>>,
}

impl<'a> HoldCache<'a> {
    /// A cache for the witness questions of one candidate tip.
    pub(crate) fn new(
        context: &'a GitContext,
        cwd: &'a Path,
        tip: &'a str,
    ) -> HoldCache<'a> {
        return HoldCache {
            context,
            cwd,
            tip,
            holding: None,
        };
    }

    /// Whether `reference` holds `tip` now.
    pub(crate) fn holds(
        &mut self,
        reference: &str,
        witness_tip: &str,
    ) -> Result<bool, String> {
        if witness_tip == self.tip {
            return Ok(true);
        }
        if self.holding.is_none() {
            self.holding = Some(refs_holding(self.context, self.cwd, self.tip)?);
        }
        return Ok(match self.holding.as_ref() {
            Some(refs) => refs.contains(reference),
            None => false,
        });
    }
}

/// All local and remote-tracking refs that contain `tip`.
fn refs_holding(
    context: &GitContext,
    cwd: &Path,
    tip: &str,
) -> Result<HashSet<String>, String> {
    let arguments: Vec<OsString> = [
        "for-each-ref",
        "--contains",
        tip,
        "--format=%(refname)",
        "refs/heads",
        "refs/remotes",
    ]
    .map(OsString::from)
    .to_vec();
    let output: GitOutput = match run_git(context, &GitRequest::new(cwd, arguments.as_slice())) {
        Ok(finished) => finished,
        Err(error) => {
            return Err(format!(
                "Git cannot list the refs that contain {tip} ({error})"
            ));
        }
    };
    if output.code != Some(0) {
        return Err(format!(
            "Git cannot list the refs that contain {tip}: {}",
            String::from_utf8_lossy(output.stderr.as_slice()).trim()
        ));
    }
    let mut found: HashSet<String> = HashSet::new();
    for line in String::from_utf8_lossy(output.stdout.as_slice()).lines() {
        found.insert(line.to_owned());
    }
    return Ok(found);
}

/// The facts one witness question reads.
pub(crate) struct WitnessQuery<'a, 'b> {
    /// How to start Git.
    pub(crate) context: &'a GitContext,
    /// Where to start Git.
    pub(crate) cwd: &'a Path,
    /// The reflog judgment of this sweep.
    pub(crate) lineage: &'a Lineage<'a>,
    /// The witness branch whose reflog is read.
    pub(crate) reference: &'b str,
    /// The tip the witness holds now.
    pub(crate) witness_tip: &'b str,
    /// The candidate tip whose maker is asked.
    pub(crate) tip: &'b str,
    /// The second the candidate branch moved onto the tip.
    pub(crate) own_second: Option<i64>,
    /// Whether a `update by push` message is no evidence,
    /// as it is for a remote-tracking branch.
    pub(crate) skip_push: bool,
    /// The landing's own move,
    /// skipped in the same second.
    pub(crate) landing_move: Option<MergeMove<'b>>,
    /// The cache of refs holding the tip now.
    pub(crate) holds: &'b mut HoldCache<'a>,
    /// Whether the caller already knows this witness holds the tip now.
    pub(crate) known_holding: bool,
}

/// Ask one destination or remote-tracking witness whether it held `tip` before the branch moved onto it.
pub(crate) fn witness_verdict(query: WitnessQuery<'_, '_>) -> Result<WitnessVerdict, String> {
    let WitnessQuery {
        context,
        cwd,
        lineage,
        reference,
        witness_tip,
        tip,
        own_second,
        skip_push,
        landing_move,
        holds,
        known_holding,
    } = query;
    if !known_holding && !holds.holds(reference, witness_tip)? {
        return Ok(WitnessVerdict::NoEvidence);
    }
    let Some(second) = own_second else {
        if !lineage.has_reflog(reference) {
            return Ok(WitnessVerdict::NoEvidence);
        }
        return Ok(WitnessVerdict::CannotTell(String::from(
            "the branch's reflog does not show when it moved onto the tip",
        )));
    };
    let read: WitnessReflog = lineage.witness_before(reference, second, skip_push, landing_move);
    let before: Option<String> = match read.before {
        WitnessBefore::NoReflog => {
            return Ok(WitnessVerdict::CannotTell(String::from(
                "that branch has no reflog",
            )));
        }
        WitnessBefore::UnreadableStart => {
            return Ok(WitnessVerdict::CannotTell(String::from(
                "its reflog starts after the branch's move with no readable start commit",
            )));
        }
        WitnessBefore::NoBefore => None,
        WitnessBefore::Value(held) => Some(held),
    };
    let mut held_before: bool = false;
    if let Some(before_value) = before.as_deref()
        && value_holds_tip(context, cwd, tip, before_value)?
    {
        held_before = true;
    }
    if held_before {
        return Ok(WitnessVerdict::HadFirst);
    }
    let mut same_second_values: Vec<String> = read.same_second_values;
    same_second_values.sort_unstable();
    same_second_values.dedup();
    for same_second in &same_second_values {
        if before.as_deref() == Some(same_second.as_str()) {
            continue;
        }
        if !value_holds_tip(context, cwd, tip, same_second.as_str())? {
            continue;
        }
        // A remote-tracking line in the second the branch moved means the commit came from outside,
        // while a destination line onto the tip in that second cannot tell which branch made it.
        return Ok(match skip_push {
            true => WitnessVerdict::HadFirst,
            false => WitnessVerdict::Tie,
        });
    }
    return Ok(WitnessVerdict::NoEvidence);
}

/// Whether `tip` is `value` itself or an ancestor of it,
/// asking Git only when the two names differ.
fn value_holds_tip(
    context: &GitContext,
    cwd: &Path,
    tip: &str,
    value: &str,
) -> Result<bool, String> {
    if value == tip {
        return Ok(true);
    }
    return is_ancestor(context, cwd, tip, value);
}

/// Whether `ancestor` is an ancestor of `descendant`.
fn is_ancestor(
    context: &GitContext,
    cwd: &Path,
    ancestor: &str,
    descendant: &str,
) -> Result<bool, String> {
    let arguments: Vec<OsString> = ["merge-base", "--is-ancestor", ancestor, descendant]
        .map(OsString::from)
        .to_vec();
    let output: GitOutput = match run_git(context, &GitRequest::new(cwd, arguments.as_slice())) {
        Ok(finished) => finished,
        Err(error) => {
            return Err(format!(
                "Git cannot tell whether {descendant} contains {ancestor} ({error})"
            ));
        }
    };
    return match output.code {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(format!(
            "Git cannot tell whether {descendant} contains {ancestor}: {}",
            String::from_utf8_lossy(output.stderr.as_slice()).trim()
        )),
    };
}
