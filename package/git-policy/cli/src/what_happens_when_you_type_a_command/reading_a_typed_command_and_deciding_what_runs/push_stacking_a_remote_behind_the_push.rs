//! What:
//!  The repeat of a typed push whose destinations moved behind it.
//! Why:
//!  Another process can advance a branch between the push's reading of the remote and its update,
//! so the remote refuses the update for its lock (`cannot lock ref ... is at ... but expected ...`).
//!  A push declined on purpose leaves the remote's value where it was,
//! so only a reference whose remote value moved since the push began,
//!  and moved again since the look before each further repeat,
//!  and is an ancestor of what the push sends,
//!  is sent again within the shared bound for a question put to a remote.
//!  Before the push the values of the remote-tracking references are noted in one local read,
//!  so a decline whose remote did not move is answered at once as it always was.
//!  When the remote's value is no ancestor,
//! the answer stays the one the wrapper gives today,
//! without force.
//!  A push of several references repeats only the refused references,
//! which after the accepted references are up to date are the ones the dry run still reports.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const noted = noteRemoteTrackingValues(git);
//! const repeat = repeatOfRefusedUpdates(git, prefix, region, updates, noted, code);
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
    NotedRemoteTracking,
    already_holds_its_object,
    the_push_again_with_arguments,
};
/// The upstream settings recorded for the branches the push published,
/// and where their update mappings come from.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::push_stacking_the_upstream_record::{
    UpstreamTarget,
    record_upstreams,
    target_for,
    targets_of_updates,
};
/// What the typed push asked Git to record as upstream.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::UpstreamRequest;
/// The plan of the merge an integration publishes.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_reconcile_plan::Reconcile;
/// The person's standard error,
/// which the line about an upstream write that failed goes to.
use std::io::Write;
/// The plan of the push the person typed.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::PushForward;
/// The seam a removal carrying two forces hands its holders over through.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds;
/// `run_on_runtime` awaits the wait between two tries.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
/// Values of remote-tracking references by full reference name.
use std::collections::BTreeMap;
/// Owned OS strings for Git arguments.
use std::ffi::OsString;

/// Tag used for diagnostics from this module.
const TAG: &str = "monochromatic-git-policy-cli";

/// What:
///  The remote-tracking reference of one update's destination branch.
/// Why:
///   A push names its destination under `refs/heads/`,
///  and its local remote-tracking reference stands under `refs/remotes/<remote>/`.
fn tracking_ref_of(update: &PushUpdate) -> Option<String> {
    let branch: &str = update.remote_ref.strip_prefix("refs/heads/")?;
    return Some(format!("refs/remotes/{}/{branch}", update.remote_name));
}

/// What:
///  The words and Git of a push that is made again because its destinations moved behind it.
/// Why:
///   The repeated push names only the references that moved behind it,
///  keeps the caller's options that a repeat can preserve,
///  and reads its next look from the same repository.
pub(crate) struct RefusedUpdatesRepeat {
    /// The coordinator's Git,
    /// for the dry run that reads the remote after another refusal.
    git: PushGit,
    /// The option tokens of the push,
    /// without its remote and reference arguments.
    options: Vec<OsString>,
    /// The destination remote name.
    remote: String,
    /// One `local-object:destination-ref` argument per reference still to send.
    refspecs: Vec<OsString>,
    /// The remote values the look before the next repeat saw,
    /// by remote-tracking reference name.
    last_seen: NotedRemoteTracking,
    /// The status the first failed push ended in,
    /// which stands when no further repeat is allowed.
    ended_code: i32,
    /// The local branches and destinations whose upstream settings this repeat publishes.
    upstream_targets: Vec<UpstreamTarget>,
}

impl RefusedUpdatesRepeat {
    /// What:
    ///  The Git and upstream targets to keep before this repeat runs.
    /// Why:
    ///  The repeat consumes this state,
    ///  and the settings are written with the same Git once its push published them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// repeat.recordingParts()
    /// ```
    pub(crate) fn recording_parts(&self) -> (PushGit, Vec<UpstreamTarget>) {
        return (self.git.clone(), self.upstream_targets.clone());
    }
}

/// What:
///  The remote name,
///  reference arguments,
///  and seen values of updates whose remote moved and is an ancestor.
/// Why:
///   An up-to-date reference already has what the push sends and is left out;
///  a reference whose remote value equals the value noted for it did not move,
///  which is every push declined on purpose;
///  a reference whose value moved but is no ancestor keeps the failure as it is today;
///  and a value whose ancestry Git cannot tell is not proved to be behind.
fn refspecs_of_moved_updates(
    git: &PushGit,
    updates: &[PushUpdate],
    previous: &NotedRemoteTracking,
) -> Option<(String, Vec<OsString>, NotedRemoteTracking)> {
    let mut remote: Option<String> = None;
    let mut refspecs: Vec<OsString> = Vec::new();
    let mut seen: NotedRemoteTracking = BTreeMap::new();
    for update in updates {
        if already_holds_its_object(update) {
            continue;
        }
        let local: &str = update.local_oid.as_deref()?;
        let remote_oid: &str = update.remote_oid.as_deref()?;
        if !update.remote_ref.starts_with("refs/heads/") {
            return None;
        }
        let tracking: String = tracking_ref_of(update)?;
        let before: &String = previous.get(tracking.as_str())?;
        if before == remote_oid {
            return None;
        }
        if !matches!(is_ancestor(git, remote_oid, local), Ok(Some(true))) {
            return None;
        }
        match remote.as_deref() {
            Some(known) if known != update.remote_name.as_str() => return None,
            Some(_) => {}
            None => remote = Some(update.remote_name.clone()),
        }
        seen.insert(tracking, remote_oid.to_owned());
        refspecs.push(OsString::from(format!("{local}:{}", update.remote_ref)));
    }
    if refspecs.is_empty() {
        return None;
    }
    let remote_name: String = remote?;
    return Some((remote_name, refspecs, seen));
}

/// What:
///  The repeat a failed push needs when every reference it still sends moved behind it.
/// Why:
///   A push of a single branch,
///  and a push of several references whose accepted references are now up to date,
///  both reach here with only the refused references still reported.
pub(crate) fn repeat_of_refused_updates(
    git: PushGit,
    region: &[OsString],
    updates: &[PushUpdate],
    noted: &NotedRemoteTracking,
    request: &UpstreamRequest,
    ended_code: i32,
) -> Option<RefusedUpdatesRepeat> {
    let options: Vec<OsString> = stackable_option_tokens(region)?;
    let (remote, refspecs, last_seen) = refspecs_of_moved_updates(&git, updates, noted)?;
    let upstream_targets: Vec<UpstreamTarget> = targets_of_updates(&git, updates, request);
    return Some(RefusedUpdatesRepeat {
        git,
        options,
        remote,
        refspecs,
        last_seen,
        ended_code,
        upstream_targets,
    });
}

/// What:
///  Make the refused updates of a push again,
///  bounded like the other questions the wrapper puts to a remote.
/// Why:
///   A push refused for a locked reference while the remote moved to an ancestor can land unchanged,
///  and another push can move the remote between two tries,
///  so each further repeat needs the remote value to have moved again since the look before it.
pub(crate) fn repeat_refused_updates(
    forward: &PushForward,
    repeat: RefusedUpdatesRepeat,
    forced_arm: &dyn TheHoldersAForceEnds,
) -> i32 {
    let options: Vec<OsString> = repeat.options;
    let mut remote: String = repeat.remote;
    let mut refspecs: Vec<OsString> = repeat.refspecs;
    let mut last_seen: NotedRemoteTracking = repeat.last_seen;
    let mut failed_try: u32 = 1;
    let mut last_code: i32 = repeat.ended_code;
    loop {
        let Some(pause): Option<std::time::Duration> = wait_after_failed_connection(failed_try)
        else {
            return last_code;
        };
        // The wait is awaited, so it holds no thread the runtime may need;
        // without a runtime nothing is sent again and the push's own end stands.
        if run_on_runtime(async move { tokio::time::sleep(pause).await }).is_err() {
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
            "the remote moved behind the push, so the refused references are sent again",
        );
        let code: i32 = the_push_again_with_arguments(forward, arguments.as_slice(), forced_arm);
        if code == 0 {
            return 0;
        }
        last_code = code;
        let mut region: Vec<OsString> = options.clone();
        region.push(OsString::from(remote.as_str()));
        region.extend(refspecs.iter().cloned());
        let probed = match probe_manual_push_and_destination(&repeat.git, &[], region.as_slice()) {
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
        let Some((next_remote, next_refspecs, next_seen)) =
            refspecs_of_moved_updates(&repeat.git, probed.updates.as_slice(), &last_seen)
        else {
            return last_code;
        };
        remote = next_remote;
        refspecs = next_refspecs;
        last_seen = next_seen;
        failed_try = failed_try.saturating_add(1);
    }
}

/// What:
///  The typed push's upstream request kept across an integration so its settings can be written after publication.
/// Why:
///   Git records no upstream from a refspec that names a commit,
///  and the merge push names a commit;
///  the wrapper writes the settings Git's successful push would have written once the merge is published.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UpstreamRecording = { request: UpstreamRequest };
/// ```
pub(crate) struct UpstreamRecording {
    /// The upstream settings the typed push asked Git to record.
    request: UpstreamRequest,
}

impl UpstreamRecording {
    /// What:
    ///  Keep what the typed push asked Git to record as upstream.
    /// Why:
    ///   The integration runs later,
    ///  and only the branches the typed push's request covers are recorded.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new UpstreamRecording(forward)
    /// ```
    pub(crate) fn new(forward: &PushForward) -> UpstreamRecording {
        return UpstreamRecording {
            request: forward.upstream.clone(),
        };
    }

    /// What:
    ///  Write the upstream settings for the branch this integration published.
    /// Why:
    ///   The merge push published the branch's commit,
    ///  so the branch receives the settings Git's own successful push would have written,
    ///  even when the branch could not follow the merge.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function afterPublication(recording, git, plan, code, stderr): number
    /// ```
    pub(crate) fn after_publication(
        &self,
        git: &PushGit,
        plan: &Reconcile,
        code: i32,
        stderr: &mut dyn Write,
    ) -> i32 {
        if code != 0 {
            return code;
        }
        let Some(branch_ref) = plan.branch_ref.as_deref() else {
            return code;
        };
        let Some(local_branch) = branch_ref.strip_prefix("refs/heads/") else {
            return code;
        };
        if let Some(target) = target_for(
            &self.request,
            local_branch,
            plan.destination.remote.as_str(),
            plan.destination.merge_ref.as_str(),
        ) {
            record_upstreams(git, &self.request, &[target], stderr);
        }
        return code;
    }
}
