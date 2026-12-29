//! What:
//!  The `simple` push rule for a branch that follows another name on a remote
//!  that is neither `origin` nor a push remote the person chose,
//!  its skip note,
//!  and the reader every destination question shares.
//! Why:
//!   The automatic push sends a branch of another name under its own name only to `origin`
//!   or to a push remote the person set;
//!   every other such branch is skipped with a note that says what was not sent and where it may go instead.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! simpleSettingWords(mode): string;
//! skippedFollowedBranch(settings): string | undefined;
//! leftOutForFollowingAnotherBranchElsewhere(branchRef, settings): boolean;
//! followedBranchElsewhereNote(settings, merge): string;
//! ```

/// Import the settings one branch is pushed by,
/// and whether a push remote names a remote that can receive a push.
use super::auto_push_destination_settings::{
    PushSettings,
    names_a_remote,
};

///  The words that say which setting refused the branch,
/// for a person who has to choose between the two commands.
/// Why:
///   `simple` reaches the same rule whether it is written down or is Git's default,
/// and the person reads which of the two it is.
pub(super) fn simple_setting_words(mode: &str) -> &'static str {
    return match mode.is_empty() {
        true => "`push.default` is unset, so Git uses `simple`",
        false => "`push.default` is `simple`",
    };
}

///  The followed branch a `simple` push leaves out,
///  or nothing when its settings send it somewhere.
/// Why:
///   The push and every reader of its destination must agree on the one state where `simple` skips a branch following another name:
///   the push remote was not chosen by the person and the followed remote is not `origin`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const skipped = (settings) => (settings.mode === '' || settings.mode === 'simple') && settings.namesAnUpstream() && namesARemote(settings.pushRemote) && !settings.mirror && settings.refspecs.length === 0 && settings.pushRemote === settings.trackedRemote && !settings.pushRemoteSetByPerson && settings.trackedRemote !== 'origin' && singleMerge(settings) && singleMerge(settings) !== `refs/heads/${settings.branch}` ? singleMerge(settings) : undefined;
/// ```
pub(super) fn skipped_followed_branch(settings: &PushSettings) -> Option<&str> {
    if !matches!(settings.mode.as_str(), "" | "simple")
        || !settings.names_an_upstream()
        || !names_a_remote(settings.push_remote.as_str())
        || settings.mirror
        || !settings.refspecs.is_empty()
        || settings.push_remote != settings.tracked_remote
        || settings.push_remote_set_by_person
        || settings.tracked_remote == "origin"
    {
        return None;
    }
    let [merge] = settings.merges.as_slice() else {
        return None;
    };
    if !merge.starts_with("refs/heads/") || merge == "refs/heads/" {
        return None;
    }
    let own: String = format!("refs/heads/{}", settings.branch);
    return (merge != &own).then_some(merge.as_str());
}

///  Whether a `simple` push of this branch is skipped because it follows another name on a remote
///  that is not `origin` and was not chosen as its push remote.
/// Why:
///   The question whether a commit is published,
///   held pushes and blocked-commit lines read this,
///   so they name no destination the push does not use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const leftOut = (branchRef, settings) => branchOf(settings) === short(branchRef) && skippedFollowedBranch(settings) !== undefined;
/// ```
pub(crate) fn left_out_for_following_another_branch_elsewhere(
    branch_ref: &str,
    settings: &PushSettings,
) -> bool {
    let Some(short) = branch_ref.strip_prefix("refs/heads/") else {
        return false;
    };
    return short == settings.branch && skipped_followed_branch(settings).is_some();
}

///  The skip of a branch following another name on a remote that is not `origin`
///  and was not chosen as its push remote.
/// Why:
///   The push sends nothing to a remote the person did not choose for a branch of another name;
///  the note names the remote,
///  says the commit was not sent,
///  gives the command to `origin` when there is one,
///  and names the setting that makes a choice permanent.
pub(super) fn followed_branch_elsewhere_note(
    settings: &PushSettings,
    merge: &str,
) -> String {
    let tracked: &str = merge.strip_prefix("refs/heads/").unwrap_or(merge);
    let remote: &str = settings.push_remote.as_str();
    let branch: &str = settings.branch.as_str();
    let quoted_branch: String =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(branch.as_bytes());
    let origin_advice: String = match settings.holds_origin {
        true => format!(
            " Push it to `origin` with `git push {operand_origin} {quoted_branch}` and set `branch.{branch}.pushRemote` to `origin` to make that choice permanent, or set `push.default` to `current` to push it under its own name on `{remote}` instead; `git help config` describes both.",
            operand_origin = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(b"origin"),
        ),
        false => format!(
            " Set `branch.{branch}.pushRemote` to the remote you want to make that choice permanent, or set `push.default` to `current` to push it under its own name on `{remote}` instead; `git help config` describes both."
        ),
    };
    return format!(
        "it tracks `{tracked}` on `{remote}`, and {}, but its push remote was not chosen with `branch.{branch}.pushRemote` or `remote.pushDefault`, and a branch that follows another name goes only to `origin` or to a chosen push remote. The commit was not sent to `{remote}`.{origin_advice}",
        simple_setting_words(settings.mode.as_str()),
    );
}
