//! What:
//!  Whether a branch made its tip itself,
//!  took it from another branch or remote-tracking branch,
//!  or cannot be told.
//! Why:
//!  The maker is the branch whose own first reflog move onto the tip is not preceded
//!  by a destination or remote-tracking witness that held the tip before that second.
//!  A fetch names a fetched tip on the destination's remote-tracking branch before a fresh worktree moves onto it,
//!  while a commit made here is named there only afterwards by a push.

use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_tip_witness::{
    HoldCache,
    WitnessQuery,
    WitnessVerdict,
    witness_verdict,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_reflog_tip_move::{
    MergeMove,
    TipMove,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_tips_merged_into_a_destination::Landing;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_which_was_made_from_which::Lineage;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
use std::ffi::OsString;
use std::path::Path;

/// What:
///  The merge that just ran,
///  as much of it as says which reflog line the merge itself wrote.
/// Why:
///  A fast-forward or merge writes one line in the branch the merge ran in that names the landed tip or merge commit.
///  Skipping that one line needs the branch,
///  the commit it held before the merge and the one it holds now.
#[derive(Clone, Copy)]
pub(crate) struct ThisMerge<'a> {
    /// The commit that branch held before the merge.
    pub(crate) before: &'a str,
    /// The commit it holds now.
    pub(crate) now: &'a str,
}

/// What:
///  The remote-tracking branches of one destination branch.
/// Why:
///  A fetch names a commit on `refs/remotes/<remote>/<destination>` before a fresh worktree moves onto it,
///  while a commit made here is named there only by a push afterwards.
pub(crate) fn remote_tracking_branches(
    context: &GitContext,
    cwd: &Path,
    destination_short: &str,
) -> Result<Vec<Landing>, String> {
    let arguments: Vec<OsString> = [
        "for-each-ref",
        "--format=%(refname)%09%(objectname)",
        "refs/remotes",
    ]
    .map(OsString::from)
    .to_vec();
    let output: GitOutput = match run_git(context, &GitRequest::new(cwd, arguments.as_slice())) {
        Ok(finished) => finished,
        Err(error) => {
            return Err(format!(
                "Git cannot list the remote-tracking branches ({error})"
            ));
        }
    };
    if output.code != Some(0) {
        return Err(format!(
            "Git cannot list the remote-tracking branches: {}",
            String::from_utf8_lossy(output.stderr.as_slice()).trim()
        ));
    }
    let mut found: Vec<Landing> = Vec::new();
    for line in String::from_utf8_lossy(output.stdout.as_slice()).lines() {
        let (reference, tip) = line.split_once('\t').unwrap_or((line, ""));
        let Some(rest) = reference.strip_prefix("refs/remotes/") else {
            continue;
        };
        let Some((_remote, branch)) = rest.split_once('/') else {
            continue;
        };
        if branch != destination_short {
            continue;
        }
        found.push(Landing {
            reference: reference.to_owned(),
            tip: tip.to_owned(),
        });
    }
    return Ok(found);
}

/// What:
///  Everything one maker question needs:
///  the branches' reflogs and the destination's remote-tracking reflogs.
/// Why:
///  Keeping these facts in one struct lets the question stand as one call under the argument limit.
pub(crate) struct TipOriginQuery<'a> {
    /// How to start Git.
    pub(crate) context: &'a GitContext,
    /// Where to start Git.
    pub(crate) cwd: &'a Path,
    /// Every branch the merge landed,
    /// with its tip.
    pub(crate) landed: &'a [Landing],
    /// The remote-tracking branches of the destination branch.
    pub(crate) remote_tracking: &'a [Landing],
    /// The reflog judgment of this sweep.
    pub(crate) lineage: &'a Lineage<'a>,
    /// The candidate branch whose origin is asked.
    pub(crate) reference: &'a str,
    /// The destination branch whose own reflog is a witness.
    pub(crate) destination_reference: &'a str,
    /// The destination branch's tip now.
    pub(crate) destination_tip: &'a str,
    /// The tip whose maker is asked.
    pub(crate) tip: &'a str,
    /// The merge that just ran.
    pub(crate) this_merge: ThisMerge<'a>,
}

/// What:
///  Whether a branch made its tip itself,
///  took it from another branch or remote-tracking branch,
///  or cannot be told.
/// Why:
///  The branch's own first move onto the tip has a second.
///  A destination or remote-tracking witness is asked whether it held the tip before that second:
///  if it did,
///  the branch took the tip and is passed over in silence;
///  a line left in the same second by a remote-tracking branch is a fetch,
///  while another destination line onto the tip in that second is a tie;
///  other local branches are asked for a line onto exactly the tip before that second.
pub(crate) fn tip_origin(query: TipOriginQuery<'_>) -> Result<TipOrigin, String> {
    let TipOriginQuery {
        context,
        cwd,
        landed,
        remote_tracking,
        lineage,
        reference,
        destination_reference,
        destination_tip,
        tip,
        this_merge,
    } = query;
    let own: TipMove = lineage.moved_onto_when(reference, tip, None);
    let own_second: Option<i64> = match own {
        TipMove::At(second) => Some(second),
        _ => None,
    };
    if own_second.is_none() && !lineage.has_reflog(reference) {
        return Ok(TipOrigin::Made);
    }
    let mut local_others: Vec<(String, TipMove)> = Vec::new();
    for other in landed {
        if other.reference == reference || other.reference == destination_reference {
            continue;
        }
        let moved: TipMove = lineage.moved_onto_when(other.reference.as_str(), tip, None);
        if matches!(moved, TipMove::At(_) | TipMove::Untimed) {
            local_others.push((other.reference.clone(), moved));
        }
    }
    let mut holds: HoldCache<'_> = HoldCache::new(context, cwd, tip);
    let mut had_first: bool = false;
    let mut ties: Vec<String> = Vec::new();
    let mut cannot: Vec<(String, String)> = Vec::new();
    if destination_reference != reference {
        let verdict: WitnessVerdict = witness_verdict(WitnessQuery {
            context,
            cwd,
            lineage,
            reference: destination_reference,
            witness_tip: destination_tip,
            tip,
            own_second,
            skip_push: false,
            landing_move: Some(MergeMove {
                from: this_merge.before,
                to: this_merge.now,
            }),
            holds: &mut holds,
            known_holding: true,
        })?;
        record_verdict(
            verdict,
            destination_reference,
            &mut had_first,
            &mut ties,
            &mut cannot,
        );
    }
    for remote in remote_tracking {
        if remote.reference == reference || remote.reference == destination_reference {
            continue;
        }
        let verdict: WitnessVerdict = witness_verdict(WitnessQuery {
            context,
            cwd,
            lineage,
            reference: remote.reference.as_str(),
            witness_tip: remote.tip.as_str(),
            tip,
            own_second,
            skip_push: true,
            landing_move: None,
            holds: &mut holds,
            known_holding: false,
        })?;
        record_verdict(
            verdict,
            remote.reference.as_str(),
            &mut had_first,
            &mut ties,
            &mut cannot,
        );
    }
    let own_short: &str = short_branch_name(reference);
    if had_first {
        return Ok(TipOrigin::Taken);
    }
    let mut local_earlier: Option<i64> = None;
    let mut local_ties: Vec<String> = Vec::new();
    let mut local_untimed: Option<String> = None;
    for (name, moved) in &local_others {
        let short: String = short_branch_name(name.as_str()).to_owned();
        match moved {
            TipMove::At(second) => match own_second {
                Some(own_at) if *second < own_at => {
                    local_earlier = Some(match local_earlier {
                        Some(found) => found.min(*second),
                        None => *second,
                    });
                }
                Some(own_at) if *second == own_at => local_ties.push(short),
                _ => {}
            },
            TipMove::Untimed => local_untimed = Some(short),
            TipMove::NoMove => {}
        }
    }
    if own_second.is_none() {
        let mut names: Vec<String> = Vec::new();
        names.extend(ties.iter().cloned());
        names.extend(cannot.iter().map(short_name_of_cannot));
        names.extend(local_others.iter().map(short_name_of_local));
        names.sort_unstable();
        names.dedup();
        if names.is_empty() {
            return Ok(TipOrigin::Made);
        }
        return Ok(TipOrigin::Keep(format!(
            "it cannot be told whether {own_short} or {} made this tip, because {own_short}'s reflog does not show when it moved onto it, so the worktree stays",
            names.join(" and ")
        )));
    }
    if local_earlier.is_some() {
        return Ok(TipOrigin::Taken);
    }
    let mut keep_ties: Vec<String> = ties.clone();
    keep_ties.extend(local_ties.iter().cloned());
    if let Some((name, why)) = cannot.first() {
        return Ok(TipOrigin::Keep(format!(
            "it cannot be told whether {own_short} or {} made this tip, because {why}, so the worktree stays",
            short_branch_name(name.as_str())
        )));
    }
    if !keep_ties.is_empty() {
        keep_ties.sort_unstable();
        keep_ties.dedup();
        return Ok(TipOrigin::Keep(format!(
            "it cannot be told whether {own_short} or {} made this tip, because both reflogs name it at the same second, so the worktree stays",
            keep_ties.join(" and ")
        )));
    }
    if let Some(other) = local_untimed {
        return Ok(TipOrigin::Keep(format!(
            "it cannot be told whether {own_short} or {other} made this tip, because that branch's reflog does not show when it moved onto it, so the worktree stays"
        )));
    }
    if matches!(own, TipMove::Untimed) && !local_others.is_empty() {
        let names: Vec<String> = local_others.iter().map(short_name_of_local).collect();
        return Ok(TipOrigin::Keep(format!(
            "it cannot be told whether {own_short} or {} made this tip, because {own_short}'s reflog names it without a readable time, so the worktree stays",
            names.join(" and ")
        )));
    }
    return Ok(TipOrigin::Made);
}

/// Record one witness verdict into the flags the caller combines.
fn record_verdict(
    verdict: WitnessVerdict,
    reference: &str,
    had_first: &mut bool,
    ties: &mut Vec<String>,
    cannot: &mut Vec<(String, String)>,
) {
    match verdict {
        WitnessVerdict::HadFirst => *had_first = true,
        WitnessVerdict::Tie => ties.push(short_branch_name(reference).to_owned()),
        WitnessVerdict::CannotTell(why) => cannot.push((reference.to_owned(), why)),
        WitnessVerdict::NoEvidence => {}
    }
}

/// What:
///  Whether a branch made a tip itself,
///  is proven to have taken it,
///  or cannot be told.
/// Why:
///  A proven taker made no commit of its own and is passed over in silence;
///  an unproven case keeps its worktree with the other branch named.
pub(crate) enum TipOrigin {
    /// The branch made its tip itself and is a candidate like any other.
    Made,
    /// Another branch or remote-tracking branch held this tip first,
    /// so this branch made no commit of its own there.
    Taken,
    /// The worktree stays,
    /// with this reason naming the other branch.
    Keep(String),
}

/// The short name of one witness that cannot tell,
/// for a person to read in a reason.
fn short_name_of_cannot(one: &(String, String)) -> String {
    return short_branch_name(one.0.as_str()).to_owned();
}

/// The short name of one other local branch,
/// for a person to read in a reason.
fn short_name_of_local(one: &(String, TipMove)) -> String {
    return short_branch_name(one.0.as_str()).to_owned();
}

/// The short branch name of a full reference,
/// for a person to read in a reason.
fn short_branch_name(reference: &str) -> &str {
    let Some(local) = reference.strip_prefix("refs/heads/") else {
        let Some(remote) = reference.strip_prefix("refs/remotes/") else {
            return reference;
        };
        return remote;
    };
    return local;
}
