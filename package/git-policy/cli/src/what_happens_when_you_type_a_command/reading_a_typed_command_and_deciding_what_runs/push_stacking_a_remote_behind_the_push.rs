//! What:
//!  The repeat of a typed push whose destinations still stand behind what the push sends.
//! Why:
//!  Another process can advance a branch between the push's reading of the remote and its update,
//! so the remote refuses the update for its lock (`cannot lock ref ... is at ... but expected ...`).
//!  When the remote's value is an ancestor of what the push sends,
//! nobody else's commit is in the way,
//! and the same update is sent again within the shared bound for a question put to a remote.
//!  When the remote's value is no ancestor,
//! the answer stays the one the wrapper gives today,
//! without force.
//!  A push of several references repeats only the references the dry run still reports,
//! which after the accepted references are up to date are the refused ones.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const repeat = repeatOfRefusedUpdates(git, prefix, region, updates, code);
//! if (repeat) return repeatRefusedUpdates(forward, repeat, forcedArm);
//! ```

/// The bounded answer for ancestry in the local object store.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::words_and_limits_of_a_reconcile::is_ancestor;
/// One confirmed update of the failed push,
/// its local and remote object names and its destination reference.
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::one_pushed_ref_and_query_limits::PushUpdate;
/// The options a repeated push keeps.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_push::stackable_option_tokens;
/// The shared bound on how often one question is put to a remote.
use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::a_connection_git_lost_before_data_moved::wait_after_failed_connection;
/// The coordinator's Git.
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::PushGit;
/// The diagnostic log of the wrapper.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// The dry run that reports what a repeated push still sends.
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::what_a_dry_run_push_would_send::probe_manual_push_and_destination;
/// The failed push's plan and the same push run with other words.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::push_stacking_the_command_itself::{
    already_holds_its_object,
    the_push_again_with_arguments,
};
/// The plan of the push the person typed.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::PushForward;
/// The seam a removal carrying two forces hands its holders over through.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds;
/// Owned OS strings for Git arguments.
use std::ffi::OsString;

/// Tag used for diagnostics from this module.
const TAG: &str = "monochromatic-git-policy-cli";

/// What:
///  The words and Git of a push that is made again because its destinations stand behind it.
/// Why:
///   The repeated push names only the references that are still behind,
///  keeps the caller's options that a repeat can preserve,
///  and reads its next look from the same repository.
pub(crate) struct RefusedUpdatesRepeat {
    /// The coordinator's Git,
    /// for the dry run that reads the remote after another refusal.
    git: PushGit,
    /// The global options before `push`,
    /// which the probe repeats.
    prefix: Vec<OsString>,
    /// The option tokens of the push,
    /// without its remote and reference arguments.
    options: Vec<OsString>,
    /// The destination remote name.
    remote: String,
    /// One `local-object:destination-ref` argument per reference still to send.
    refspecs: Vec<OsString>,
    /// The status the first failed push ended in,
    /// which stands when no further repeat is allowed.
    ended_code: i32,
}

/// What:
///  The remote name and the reference arguments of the updates whose remote value is an ancestor of what they send.
/// Why:
///   An up-to-date reference already has what the push sends and is left out,
///  a reference whose remote value is not an ancestor keeps the failure as it is today,
///  and a value whose ancestry Git cannot tell is not proved to be behind.
fn refspecs_of_updates_behind_the_push(
    git: &PushGit,
    updates: &[PushUpdate],
) -> Option<(String, Vec<OsString>)> {
    let mut remote: Option<String> = None;
    let mut refspecs: Vec<OsString> = Vec::new();
    for update in updates {
        if already_holds_its_object(update) {
            continue;
        }
        let local: &str = update.local_oid.as_deref()?;
        let remote_oid: &str = update.remote_oid.as_deref()?;
        if !update.remote_ref.starts_with("refs/heads/") {
            return None;
        }
        if !matches!(is_ancestor(git, remote_oid, local), Ok(Some(true))) {
            return None;
        }
        match remote.as_deref() {
            Some(seen) if seen != update.remote_name.as_str() => return None,
            Some(_) => {}
            None => remote = Some(update.remote_name.clone()),
        }
        refspecs.push(OsString::from(format!("{local}:{}", update.remote_ref)));
    }
    if refspecs.is_empty() {
        return None;
    }
    let remote_name: String = remote?;
    return Some((remote_name, refspecs));
}

/// What:
///  The repeat a failed push needs when every reference it still sends stands behind it on the remote.
/// Why:
///   A push of a single branch,
///  and a push of several references whose accepted references are now up to date,
///  both reach here with only the refused references still reported.
pub(crate) fn repeat_of_refused_updates(
    git: PushGit,
    prefix: Vec<OsString>,
    region: &[OsString],
    updates: &[PushUpdate],
    ended_code: i32,
) -> Option<RefusedUpdatesRepeat> {
    let options: Vec<OsString> = stackable_option_tokens(region)?;
    let (remote, refspecs): (String, Vec<OsString>) =
        refspecs_of_updates_behind_the_push(&git, updates)?;
    return Some(RefusedUpdatesRepeat {
        git,
        prefix,
        options,
        remote,
        refspecs,
        ended_code,
    });
}

/// What:
///  Make the refused updates of a push again,
///  bounded like the other questions the wrapper puts to a remote.
/// Why:
///   A push refused for a locked reference while the remote's value is its ancestor can land unchanged,
///  and another push can move the remote between two tries,
///  so each try reads the destination afresh and repeats only what still stands behind.
pub(crate) fn repeat_refused_updates(
    forward: &PushForward,
    repeat: RefusedUpdatesRepeat,
    forced_arm: &dyn TheHoldersAForceEnds,
) -> i32 {
    let options: Vec<OsString> = repeat.options;
    let mut remote: String = repeat.remote;
    let mut refspecs: Vec<OsString> = repeat.refspecs;
    let mut failed_try: u32 = 1;
    let mut last_code: i32 = repeat.ended_code;
    loop {
        if wait_after_failed_connection(failed_try).is_none() {
            return last_code;
        }
        let Some(base) = forward.arguments.get(..=forward.subcommand_index) else {
            return last_code;
        };
        let mut arguments: Vec<OsString> = base.to_vec();
        arguments.extend(options.iter().cloned());
        arguments.push(OsString::from(remote.as_str()));
        arguments.extend(refspecs.iter().cloned());
        debug(
            TAG,
            "the remote stands behind the push, so the refused references are sent again",
        );
        let code: i32 = the_push_again_with_arguments(forward, arguments.as_slice(), forced_arm);
        if code == 0 {
            return 0;
        }
        last_code = code;
        let mut region: Vec<OsString> = options.clone();
        region.push(OsString::from(remote.as_str()));
        region.extend(refspecs.iter().cloned());
        let probed = match probe_manual_push_and_destination(
            &repeat.git,
            repeat.prefix.as_slice(),
            region.as_slice(),
        ) {
            Ok(found) => found,
            Err(error) => {
                debug(
                    TAG,
                    &format!(
                        "the failed push's updates could not be read: {}",
                        error.message
                    ),
                );
                return last_code;
            }
        };
        if !probed.targets.is_empty() && probed.updates.iter().all(already_holds_its_object) {
            return 0;
        }
        let Some((next_remote, next_refspecs)) =
            refspecs_of_updates_behind_the_push(&repeat.git, probed.updates.as_slice())
        else {
            return last_code;
        };
        remote = next_remote;
        refspecs = next_refspecs;
        failed_try = failed_try.saturating_add(1);
    }
}
