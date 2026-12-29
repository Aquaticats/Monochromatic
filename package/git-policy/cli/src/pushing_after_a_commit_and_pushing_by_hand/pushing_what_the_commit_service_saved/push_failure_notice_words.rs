//! What:
//!  The words a found record becomes:
//! the text of a failed backup push,
//! of a push that did not finish,
//! of a push the server refused while the retry plan keeps trying it,
//! of a push the service did not make,
//! and of a push lost with its worktree,
//! with Git's own words indented under them.
//!  What the push came to is a fact of the push's own outcome and never of the text Git or a remote hook printed,
//! so the framing of the notice follows it.
//! Why:
//!   The reading and the claiming of a record and the words it is shown as are different concerns,
//! and apart neither file outgrows the line limit;
//! the wording keeps what a person is told in one place,
//! where the rules about naming the commit make sense together.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const text = worded(branchRef, shortName(commit), cleanReason(gitSaid));
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_messages_what_a_failure_gives_a_person::STOP_THE_SERVICE_COMMAND;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::pushing_a_landed_commit::PUSH_FAILED_NOTE;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_record_text::{
    NO_REASON,
    RecordKind,
    clean_reason,
};

/// What:
///  What a push that left a record came to.
/// Why:
///   A refusal proves nothing was delivered;
/// a stop or a failure that can pass proves nothing about the remote,
/// and the retry plan decides what the person is told next;
/// the wording follows this,
/// never the text of Git's or a remote hook's output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PushOutcome = 'refused' | 'refused-with-retry' | 'unfinished' | 'unfinished-with-no-retry';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PushOutcome {
    /// Git refused the push,
    /// so the commit did not reach the remote,
    /// and nothing tries it again by itself.
    Refused,
    /// The server refused the push,
    /// so the commit did not reach the remote,
    /// and the retry plan keeps it.
    RefusedWithRetry,
    /// The push was stopped or failed for a reason that can pass,
    /// so whether the remote took the commit is not known,
    /// and the service keeps it in its retry plan.
    Unfinished,
    /// The push did not finish and no retry is planned,
    /// so nothing tries it again by itself.
    UnfinishedWithNoRetry,
}

/// The words every notice of a push that did not finish carries,
/// and no notice of a push Git or the server refused:
/// a stop or a failure that can pass proves nothing about the remote,
/// so the person is told that and what happens next instead of being told the push failed for good.
pub const PUSH_UNFINISHED_NOTE: &str = "did not finish, so the remote may or may not have taken that commit. The commit is saved in this repository and nothing was lost";

/// What:
///  The text shown for a failed backup push,
/// with the commit named as given and Git's words already cleaned.
/// Why:
///   It names the branch and the commit,
/// gives Git's own reason,
/// says the commit is safe on this computer,
/// and says what to do;
/// the service runs with its own settings,
/// which is the first thing to check when a push that works in a terminal fails here.
/// The command that shows it may be anyone's,
/// so it never calls the commit the reader's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// worded({ branchRef, shown, reason })
/// ```
pub(crate) fn worded(
    branch_ref: &str,
    shown: &str,
    outcome: PushOutcome,
    reason: &str,
) -> String {
    let branch: &str = branch_ref.strip_prefix("refs/heads/").unwrap_or(branch_ref);
    if matches!(
        outcome,
        PushOutcome::Unfinished | PushOutcome::UnfinishedWithNoRetry
    ) {
        return worded_unfinished(branch, shown, outcome, reason);
    }
    if outcome == PushOutcome::RefusedWithRetry {
        return worded_refused_with_retry(branch, shown, reason);
    }
    let detail: String = if reason.is_empty() {
        NO_REASON.to_string()
    } else {
        format!("Git said:\n{}", indented(reason))
    };
    return format!(
        "The backup push of branch {branch} failed for commit {shown}, so that commit exists only on this computer for now. \
         It is saved in this repository and nothing was lost.\n{detail}\n\
         Fix what Git names, then run `git push`. If it says the remote has commits you do not have, run `git pull` first. \
         The commit service keeps the environment of the command that started it, so a variable set in your terminal after \
         that command never reaches it, and a push that works in your terminal can fail here when it needs such a variable; \
         stop the service with \
         `{STOP_THE_SERVICE_COMMAND}`, set that variable for the command that starts the service, and the next commit \
         starts a service that has it.\n{PUSH_FAILED_NOTE}"
    );
}

/// What:
///  The text shown for a failed backup push,
/// from Git's raw words.
/// Why:
///   The commit is named as the caller gives it,
/// so a caller that has the repository passes Git's own abbreviation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pushFailureText({ branchRef, commit, said })
/// ```
pub fn push_failure_text(
    branch_ref: &str,
    commit: &str,
    outcome: PushOutcome,
    said: &str,
) -> String {
    return worded(branch_ref, commit, outcome, clean_reason(said).as_str());
}

/// What:
///  The text shown for a push the server refused while the retry plan keeps trying it.
/// Why:
///   The remote provably took nothing,
/// so the words say the server refused the push and nothing of it was delivered,
/// and they say it in the voice every other notice of a failed push uses;
/// the commit is saved here,
/// and the retry the plan keeps is named as what happens next,
/// with the promise left to the plan's own words,
///  which follow with the server's lines.
///  It promises no stop of its own:
/// this refusal is tried until the push lands or the branch moves,
/// which is what the plan's sentence says and all this notice may repeat.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// wordedRefusedWithRetry(branch, shown, reason)
/// ```
pub(crate) fn worded_refused_with_retry(
    branch: &str,
    shown: &str,
    reason: &str,
) -> String {
    let detail: String = if reason.is_empty() {
        NO_REASON.to_string()
    } else {
        format!(
            "monochromatic-git-policy-cli and the server said:\n{}",
            indented(reason)
        )
    };
    return format!(
        "The backup push of branch {branch} for commit {shown} was refused by the server, so that commit exists only on this computer for now. \
         It is saved in this repository and nothing was lost, and the commit service keeps trying this push by itself.\n{detail}\n\
         That account is what monochromatic-git-policy-cli found and what the server said when it refused the push; if it does not show the commit on the remote, run `git push`."
    );
}

/// What:
///  The text shown for a push whose address holds no repository,
///  naming the address,
///  saying that a name below the clone's own directory is the one shape this release ends a plan for,
///  that auto-push is off for the clone while that address stands,
///  and naming every way on.
/// Why:
///   This is the one failure a person cannot wait out,
/// so the notice must not promise a retry the way every other failure's does;
/// it names the address as the repository's configuration gives it,
/// says what the service will and will not do,
/// and gives the two commands that carry the commit to a remote.
///  It claims nothing about a wait changing what Git found:
/// the reading asks the shape of the address's text and follows no link,
/// so a repository at what a link below the clone's directory points at can still take a later push,
/// and this notice promises no retry for that either.
///  It says that a commit made later is tried once more,
/// because that is exactly what happens:
/// the plan ends and the next commit asks for a push again.
/// The command that shows it may be anyone's,
/// so it never calls the commit the reader's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// wordedNoRemoteAddress({ branch, shown, address, reason })
/// ```
pub(crate) fn worded_no_remote_address(
    branch_ref: &str,
    shown: &str,
    address: &str,
    reason: &str,
) -> String {
    let branch: &str = branch_ref.strip_prefix("refs/heads/").unwrap_or(branch_ref);
    let detail: String = if reason.is_empty() {
        NO_REASON.to_string()
    } else {
        format!("Git said:\n{}", indented(reason))
    };
    return format!(
        "The backup push of branch {branch} for commit {shown} was not made: the push address of this clone is `{address}`, which is a name below the clone's own directory, not an address of a computer and not a path from the root of the filesystem, and Git found no repository at it. A name below the clone's own directory is the one shape this release ends a plan for, so the commit service has stopped trying this commit and will not try it again by itself: auto-push is off for this clone while that address stands. \
         The commit is saved in this repository and nothing was lost.\n{detail}\n\
         Give this clone an address that can take a push, which is the address of the repository you back up to, with `git remote set-url --push <remote> <address>`; or push this commit yourself with `git push <remote> {operand_branch}`. A commit made in this clone after the address changes is pushed by the service as any other, and a commit made while it still stands is tried once and then reported here again.",
        operand_branch =
            monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(branch.as_bytes())
    );
}

/// What:
///  The text shown for a backup push that did not finish,
/// so whether the remote took the commit is not known.
/// Why:
///   A stop or a failure that can pass proves nothing here,
/// so the text says what is known and no more,
/// and it says what happens next from the retry plan that still exists:
/// a plan kept is a retry the person can wait
///  for,
/// and no plan at all sends them to push by hand.
///  It carries no advice about the service's settings either:
/// nothing about them was refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// wordedUnfinished(branch, shown, outcome, reason)
/// ```
pub(crate) fn worded_unfinished(
    branch: &str,
    shown: &str,
    outcome: PushOutcome,
    reason: &str,
) -> String {
    let detail: String = if reason.is_empty() {
        NO_REASON.to_string()
    } else {
        format!(
            "monochromatic-git-policy-cli and Git said:\n{}",
            indented(reason)
        )
    };
    let (next, closing): (&str, &str) = match outcome {
        PushOutcome::UnfinishedWithNoRetry => (
            "and the commit service is not trying this push again by itself",
            "run `git push` when you can",
        ),
        _ => (
            "and the commit service keeps the push in its retry plan, so it tries again on its own",
            "if it does not show the commit on the remote, run `git push`",
        ),
    };
    return format!(
        "The backup push of branch {branch} for commit {shown} {PUSH_UNFINISHED_NOTE}, {next}.\n{detail}\n\
         That account is what monochromatic-git-policy-cli found and what Git said when the push ended; {closing}."
    );
}

/// What:
///  The text shown for what a push that succeeded did,
/// with the commit named as given and the words the push chose to show already cleaned.
/// Why:
///   Nothing failed,
/// so the text is the account of what the push did and says nothing about a backup
///  that did not happen.
/// The account is the server's own `remote:` lines,
/// which open with whatever the server wrote,
///  and the lines the reconcile added,
/// which begin with the tool's name.
/// The command that ran the push has returned,
/// so this is the only way those words reach the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// wordedReport(branchRef, shown, reason) // the words the push chose to show, as they are
/// ```
pub(crate) fn worded_report(
    branch_ref: &str,
    shown: &str,
    reason: &str,
) -> String {
    let branch: &str = branch_ref.strip_prefix("refs/heads/").unwrap_or(branch_ref);
    if reason.is_empty() {
        return format!(
            "The backup push of branch {branch} for commit {shown} was made, and the commit service gave no account of it."
        );
    }
    return format!(
        "The backup push of branch {branch} for commit {shown} was made, and the commit service said:\n{}",
        indented(reason)
    );
}

/// What:
///  The text shown for a push the service did not make,
/// with the commit named as given and the service's words already cleaned.
/// Why:
///   Nothing failed and nothing was sent,
/// so the text says that and not that the push was refused;
/// it names the branch and the commit,
/// gives the service's reason,
/// says the commit is saved here,
/// and names both ways out:
/// a destination the service can name,
/// or a push by hand.
/// The command that shows it may be anyone's,
/// so it never calls the commit the reader's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// wordedSkipped({ branchRef, shown, reason })
/// ```
pub(crate) fn worded_skipped(
    branch_ref: &str,
    shown: &str,
    reason: &str,
) -> String {
    let branch: &str = branch_ref.strip_prefix("refs/heads/").unwrap_or(branch_ref);
    let detail: String = if reason.is_empty() {
        String::from("The commit service gave no reason.")
    } else {
        format!("The commit service said:\n{}", indented(reason))
    };
    return format!(
        "The backup push of branch {branch} for commit {shown} was not made, so that commit exists only on this computer for now. \
         It is saved in this repository and nothing was lost.\n{detail}\n\
         Either give the branch a destination the commit service can name (the `push.default` setting of `git help config` says \
         which values do), or push it yourself with `git push <remote> {operand_branch}`.",
        operand_branch =
            monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(branch.as_bytes())
    );
}

/// What:
///  The text shown for a push that had not finished when the worktree that made the commit was removed.
/// Why:
///   Nothing says whether the push ran,
/// failed or never started,
/// so the text says only what is known:
/// the commit is saved here
///  and the branch may not be on the remote.
pub(crate) fn worded_lost(
    branch_ref: &str,
    shown: &str,
) -> String {
    let branch: &str = branch_ref.strip_prefix("refs/heads/").unwrap_or(branch_ref);
    return format!(
        "The backup push of branch {branch} for commit {shown} had not finished when the worktree that made the commit was \
         removed, so that commit may exist only on this computer for now. It is saved in this repository and nothing was lost. \
         Run `git push` in a worktree that has branch {branch} checked out, or `git push <remote> {operand_branch}` from any worktree.",
        operand_branch =
            monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(branch.as_bytes())
    );
}

/// What:
///  One record's words,
///  with its commit named as the caller's repository names it.
/// Why:
///   One place decides which kind gets which sentence,
/// so a kind that is added cannot be shown as another one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// wordedRecord(branch, address, shown, kind)
/// ```
pub(crate) fn worded_record(
    branch: &str,
    address: &str,
    shown: &str,
    kind: RecordKind<'_>,
) -> String {
    return match kind {
        RecordKind::Failed(reason) => worded(branch, shown, PushOutcome::Refused, reason),
        RecordKind::RefusedWithRetry(reason) => {
            worded(branch, shown, PushOutcome::RefusedWithRetry, reason)
        }
        RecordKind::Unfinished(reason) => worded(branch, shown, PushOutcome::Unfinished, reason),
        RecordKind::UnfinishedWithNoRetry(reason) => {
            worded(branch, shown, PushOutcome::UnfinishedWithNoRetry, reason)
        }
        RecordKind::NoRemoteAtTheAddress(reason) => {
            worded_no_remote_address(branch, shown, address, reason)
        }
        RecordKind::Skipped(reason) => worded_skipped(branch, shown, reason),
        RecordKind::Reported(reason) => worded_report(branch, shown, reason),
        RecordKind::Lost => worded_lost(branch, shown),
    };
}

/// What:
///  The text shown when only another remote-tracking reference holds a failed push's commit,
///  so the commit is safe but the record's branch was not pushed where it was going.
/// Why:
///   The old words said the commit exists only on this computer,
///   which is false,
///  and dropping the record silently would never tell the person that the branch itself was not published,
///  where it was going,
///  and the one command that publishes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// wordedRecordOnAnotherRemoteBranch(branchRef, destination, remoteBranch, shown, kind)
/// ```
pub(crate) fn worded_record_on_another_remote_branch(
    branch_ref: &str,
    known_destination: Option<&str>,
    remote_branch: &str,
    shown: &str,
    kind: RecordKind<'_>,
) -> String {
    let reason: &str = match kind {
        RecordKind::Failed(reason)
        | RecordKind::RefusedWithRetry(reason)
        | RecordKind::Unfinished(reason)
        | RecordKind::UnfinishedWithNoRetry(reason)
        | RecordKind::Skipped(reason)
        | RecordKind::NoRemoteAtTheAddress(reason)
        | RecordKind::Reported(reason) => reason,
        RecordKind::Lost => "",
    };
    let branch: &str = branch_ref.strip_prefix("refs/heads/").unwrap_or(branch_ref);
    let detail: String = if reason.is_empty() {
        NO_REASON.to_string()
    } else {
        format!("The record said:\n{}", indented(reason))
    };
    // What: `let ... else` words the notice without a destination when the settings name none.
    // Why:  A branch that follows nothing has no reference to name, and the words that the commit is only here would be
    //       false for it as well.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (knownDestination === undefined) return wordsWithoutADestination;
    // ```
    let Some(destination) = known_destination else {
        return format!(
            "The backup push of branch {branch} for commit {shown} did not go through, so the branch {branch} was not published. The commit itself is on the remote branch {remote_branch}, so no work is at risk. It is saved in this repository and nothing was lost.\n{detail}\nTo publish branch {branch}, push it to the remote you want."
        );
    };
    let (remote, destination_branch): (&str, &str) =
        destination.split_once('/').unwrap_or(("", destination));
    let operand: Vec<u8> = if branch == destination_branch {
        branch.as_bytes().to_vec()
    } else {
        format!("{branch}:{destination_branch}").into_bytes()
    };
    let command: String = format!(
        "git push -- {} {}",
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(
            remote.as_bytes()
        ),
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(
            operand.as_slice()
        )
    );
    return format!(
        "The backup push of branch {branch} for commit {shown} was not pushed to {destination}: the branch {branch} was not published there. The commit itself is on the remote branch {remote_branch}, so no work is at risk. It is saved in this repository and nothing was lost.\n{detail}\nPublish branch {branch} with `{command}`."
    );
}

/// The lines of `reason`,
/// each with four spaces in front,
/// joined by newlines.
fn indented(reason: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    for line in reason.lines() {
        lines.push(format!("    {line}"));
    }
    return lines.join("\n");
}
