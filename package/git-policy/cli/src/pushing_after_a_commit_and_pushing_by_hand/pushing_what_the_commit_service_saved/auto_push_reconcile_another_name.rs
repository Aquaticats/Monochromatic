//! What:
//!  Whether an automatic push of a branch to a name it does not follow may reconcile with that remote branch,
//!  and the notice when it may not.
//! Why:
//!  A branch made from `origin/main` is pushed under its own name,
//!  and a remote branch of that name may belong to someone else or be left from earlier work;
//!  merging it would publish another person's commits into this branch,
//!  so only a remote branch this branch is known to have had is reconciled.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Standing = 'follows-destination' | 'known-to-have-had' | 'foreign';
//! const standing = await standingAwaiting(git, branchRef, destination, local);
//! ```

/// Import the destination type and the settings read that names where the branch follows.
use super::auto_push_destination_settings::{
    Destination,
    names_a_remote,
    read_push_settings_awaiting,
};
/// Import the test whether a remote is a configured remote's name rather than an address.
use super::auto_push_destination_by_push_default::is_a_remote_name;
/// Import the awaited ancestor question and the argument builder of the reconcile.
use super::words_and_limits_of_a_reconcile::{
    argv,
    is_ancestor_awaiting,
};
/// Import the probe's Git runner and its awaited query.
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::{
    PushGit,
    run_query_awaiting,
};
/// Import the error a stopped query answers with.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::SingleFlightError;

/// What:
///  What this branch's push to `destination` may reconcile with.
/// Why:
///  A branch that follows the remote branch it is pushed to is reconciled exactly as before;
///  a branch pushed to another name is reconciled only when its own history proves it had that remote branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReconcileStanding = 'follows-destination' | 'known-to-have-had' | 'foreign';
/// ```
pub(crate) enum ReconcileStanding {
    /// The branch is pushed to the remote branch it follows.
    FollowsDestination,
    /// The branch is pushed to another name and is known to have had that remote branch.
    KnownToHaveHad,
    /// The branch is pushed to another name and nothing shows it ever had that remote branch.
    Foreign,
}

/// What:
///  The full remote-tracking ref for `short` on `remote`,
///  or nothing when `remote` is not a configured remote name.
/// Why:
///  A ref name a URL cannot form holds no reflog and proves nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trackingRef = (remote: string, short: string) => isRemoteName(remote) ? `refs/remotes/${remote}/${short}` : undefined;
/// ```
fn tracking_ref(
    remote: &str,
    short: &str,
) -> Option<String> {
    if !is_a_remote_name(remote) {
        return None;
    }
    return Some(format!("refs/remotes/{remote}/{short}"));
}

/// What:
///  Every commit value the reflog of `reference` records,
///  newest first.
/// Why:
///  The present value of a shared remote-tracking ref is no proof either way after a fetch in another worktree;
///  its reflog records the values the branch had,
///  whether from a push of this clone or from an earlier fetch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reflogValues = async (git, reference) => (await query(git, ['reflog', 'show', '--format=%H', reference])).lines().map(trim).filter(Boolean);
/// ```
async fn reflog_values_awaiting(
    git: &PushGit,
    reference: &str,
) -> Result<Vec<String>, SingleFlightError> {
    let asked =
        run_query_awaiting(git, &argv(&["reflog", "show", "--format=%H", reference])).await?;
    if asked.code != Some(0) {
        return Ok(Vec::new());
    }
    let mut values: Vec<String> = Vec::new();
    for line in String::from_utf8_lossy(asked.stdout.as_slice()).lines() {
        let trimmed: &str = line.trim();
        if !trimmed.is_empty() {
            values.push(trimmed.to_owned());
        }
    }
    return Ok(values);
}

/// What:
///  Whether an automatic push of `branch_ref` to `destination` may reconcile with the remote branch there,
///  awaited by a caller that is itself a task of the runtime.
/// Why:
///  A branch pushed to a name it does not follow may be reconciled only with a remote branch it is known to have had:
///  one it pushed before,
///  or whose earlier state its history holds,
///  shown by a value in the destination's reflog that is an ancestor of the pushed commit and not part of the followed branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standing = await standingAwaiting(git, branchRef, destination, local);
/// ```
pub(crate) async fn standing_awaiting(
    git: &PushGit,
    branch_ref: &str,
    destination: &Destination,
    local: &str,
) -> Result<ReconcileStanding, SingleFlightError> {
    let Some(settings) = read_push_settings_awaiting(git, branch_ref).await? else {
        return Ok(ReconcileStanding::Foreign);
    };
    let [merge] = settings.merges.as_slice() else {
        return Ok(ReconcileStanding::Foreign);
    };
    if !names_a_remote(settings.tracked_remote.as_str()) {
        return Ok(ReconcileStanding::Foreign);
    }
    if destination.merge_ref == *merge {
        return Ok(ReconcileStanding::FollowsDestination);
    }
    let Some(destination_short) = destination.merge_ref.strip_prefix("refs/heads/") else {
        return Ok(ReconcileStanding::Foreign);
    };
    let Some(followed_short) = merge.strip_prefix("refs/heads/") else {
        return Ok(ReconcileStanding::Foreign);
    };
    let Some(followed_ref) = tracking_ref(settings.tracked_remote.as_str(), followed_short) else {
        return Ok(ReconcileStanding::Foreign);
    };
    let Some(destination_ref) = tracking_ref(destination.remote.as_str(), destination_short) else {
        return Ok(ReconcileStanding::Foreign);
    };
    for value in reflog_values_awaiting(git, destination_ref.as_str()).await? {
        if is_ancestor_awaiting(git, value.as_str(), local).await? != Some(true) {
            continue;
        }
        if is_ancestor_awaiting(git, value.as_str(), followed_ref.as_str()).await? == Some(false) {
            return Ok(ReconcileStanding::KnownToHaveHad);
        }
    }
    return Ok(ReconcileStanding::Foreign);
}

/// What:
///  The notice an automatic push adds when its destination is a foreign branch of the same name,
///  naming the remote branch,
///  the commit's place on this computer,
///  and the commands that carry it elsewhere or follow that branch when it is the person's own.
/// Why:
///  The rejection stays as Git printed it,
///  and the person needs to know why no reconcile happened and what to do next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notice = foreignBranchNotice(branchRef, destination);
/// ```
pub(crate) fn foreign_branch_notice(
    branch_ref: &str,
    destination: &Destination,
) -> String {
    let branch: &str = branch_ref.strip_prefix("refs/heads/").unwrap_or(branch_ref);
    let short: &str = destination
        .merge_ref
        .strip_prefix("refs/heads/")
        .unwrap_or(destination.merge_ref.as_str());
    let remote: &str = destination.remote.as_str();
    let operand_remote: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(remote.as_bytes());
    let quoted_branch: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_under_a_dot_slash(branch.as_bytes());
    let other_name: String = format!("{branch}-local");
    let push_refspec: String = format!("{branch}:refs/heads/{other_name}");
    let quoted_push_refspec: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(push_refspec.as_bytes());
    let quoted_short: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(short.as_bytes());
    let tracking_name: String = format!("{remote}/{short}");
    let quoted_tracking: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_under_a_dot_slash(tracking_name.as_bytes());
    let merge_target: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(tracking_name.as_bytes());
    return format!(
        "a branch named `{short}` with other commits is already on `{remote}`, and this branch does not follow it and is not known to have had it, so nothing was fetched, merged or moved. The commit is saved on this computer and, if no other branch of `{remote}` holds it, exists only here. Push this branch under another name with `git push {operand_remote} {quoted_push_refspec}`; or, if that remote branch is your own, follow it with `git fetch {operand_remote} {quoted_short}` and `git branch --set-upstream-to={quoted_tracking} {quoted_branch}` and merge it with `git merge {merge_target}`."
    );
}
