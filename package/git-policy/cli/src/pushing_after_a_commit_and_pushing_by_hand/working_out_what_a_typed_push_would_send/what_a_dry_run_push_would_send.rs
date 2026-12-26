//! What:
//!  The authoritative ref updates a `git push` would send,
//! discovered by a dry-run push whose report Git writes itself.
//! Why:
//!  The manual-push policies must scan exactly what Git would publish,
//! so the probe asks Git:
//!  `git push --dry-run --porcelain` reports each destination and ref update (`manual_push_porcelain`),
//! the local objects come from that report or from one `rev-parse`,
//! and `git ls-remote --refs` confirms each destination value.
//!  A remote ref that changed between negotiation and confirmation makes the probe ask again,
//!  a bounded number of times,
//!  because the commit service publishes earlier commits of the same branch while a person types `git push`;
//!  one that never stands still stops the probe.
//!  No program of ours is started for this,
//! and no hook or shell text is written:
//! an earlier version recorded Git's update lines with a shell hook (`doc/planning/cli-git-no-self-invocation.md`).
//!  Every Git child here is bounded by the query deadline,
//! so a remote that never answers cannot hold the push.
//!  What one destination's confirmation holds sits in `manual_push_probe_confirmation.rs`,
//!  and the steps that confirm every destination side by side in `manual_push_probe_destination_blocks.rs`,
//!  so each file fits the package's length limit (`rust/max-lines`);
//!  this file re-exports their faces so no caller changes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const updates = await probeManualPushUpdates({ gitPath, cwd, args });
//! ```

use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_push::push_shape;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::{
    BudgetRequest,
    HostResources,
    worker_budget,
};
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::running_jobs_side_by_side::{
    OrderedRun,
    run_ordered,
};
/// The shared bound on how often one question is put to a remote.
use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::a_connection_git_lost_before_data_moved::wait_after_failed_connection;
/// The debug line that says why the remote is asked again.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// The branches a destination reported,
/// which the upload plan reads without a connection of its own.
use crate::uploading_large_files::reading_what_a_push_would_upload::lfs_destination_confirms_tracking_refs::DestinationHeads;
/// Removes userinfo from text that may name a remote.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_about_worktrees_and_large_files::hiding_passwords_in_urls::mask_url_secrets_text;
/// The destination Git would pick for a bare push,
/// and the questions the remote resolver asks through it.
use crate::uploading_large_files::reading_what_a_push_would_upload::settings_the_upload_plan_reads::{
    GitQuery,
    resolve_push_remote,
};
/// The probe's Git runner,
/// its bounded queries and its environment.
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::{
    PushGit,
    run_query,
};
use crate::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::why_a_push_scope_is_unknown::ManualPushCause;
/// The porcelain report's parser,
/// and the block Git printed for one destination.
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::reading_dry_run_push_output::{
    PorcelainBlock,
    parse_porcelain,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::manual_push_probe_confirmation::ConfirmedDestination;
/// The work one destination's block is given,
/// and the events that keep the confirmations in block order.
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::manual_push_probe_destination_blocks::{
    ConfirmEachDestination,
    KeepConfirmedUntilTheFirstFailure,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::manual_push_probe_error::GitRefusal;
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::manual_push_probe_error::ManualPushProbeError;
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::manual_push_probe_error::{
    cause_of_query,
    probe_error,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::one_pushed_ref_and_query_limits::MEASURED_WHOLE_HISTORY_QUERY;
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::one_pushed_ref_and_query_limits::MOST_CONCURRENT_REMOTE_QUERIES;
/// A remote query tried again when Git lost its connection before any data moved.
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::query_retried_after_a_lost_connection::run_query_retrying_a_lost_connection;
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::one_pushed_ref_and_query_limits::PushUpdate;
/// Owned OS strings for the probe's Git arguments.
use std::ffi::OsString;

/// The bytes one query holds at its peak:
/// `MEASURED_WHOLE_HISTORY_QUERY` rounded up to a power of two.
/// The coordinator's pick under the owner's delegation,
/// open to the owner's veto (`doc/planning/cli-git-shipped-limits-audit.md`,
/// "Parallelism caps
///  and memory estimates").
/// A history that grows past a few tens of thousands more commits needs a larger figure.
pub const QUERY_MEMORY: u64 = MEASURED_WHOLE_HISTORY_QUERY.next_power_of_two();

/// The probe's Git arguments and the destination locations it confirms.
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::manual_push_probe_arguments::{
    locations_of,
    looks_like_location,
    probe_arguments,
};

/// What:
///  One manual-push discovery:
///  the updates the destination confirmed,
///  and the destination's branches when the push went to exactly one destination.
/// Why:
///   The manual-push policies read the updates,
/// and the Git LFS upload plan reads the branches,
/// and both come from the one connection the confirmation makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProbedPush = { updates: PushUpdate[]; destination?: DestinationHeads };
/// ```
#[derive(Clone, Debug)]
pub struct ProbedPush {
    /// The confirmed updates,
    /// in the order Git printed the destinations.
    pub updates: Vec<PushUpdate>,
    /// Every destination ref Git named,
    /// including up-to-date and rejected ones,
    /// in report order.
    pub(crate) targets: Vec<String>,
    /// The branches the destination reported,
    /// so the upload plan asks the destination nothing.
    pub destination: Option<DestinationHeads>,
}

/// What:
///  Discover the exact updates the push would send,
/// confirmed against each destination,
/// and the destination's branches.
/// Why:
///   A typed push already asks the destination for its refs once;
/// carrying those answers to the upload plan is what keeps a typed push at `main`'s connection count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function probeManualPushAndDestination({ gitPath, cwd, args }): Promise<ProbedPush>;
/// ```
pub fn probe_manual_push_and_destination(
    git: &PushGit,
    global_prefix: &[OsString],
    post_subcommand: &[OsString],
) -> Result<ProbedPush, ManualPushProbeError> {
    return probe_manual_push_and_destination_on(
        &HostResources::read(),
        git,
        global_prefix,
        post_subcommand,
    );
}

/// What:
///  Discover the exact updates the push would send,
/// confirmed against each destination.
/// Why:
///   The lifecycle's candidates and published-set reads both start from these updates;
/// a caller that also plans an upload takes `probe_manual_push_and_destination`,
/// which reads the same connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function probeManualPushUpdates({ gitPath, cwd, args }): Promise<PushUpdate[]>;
/// ```
pub fn probe_manual_push_updates(
    git: &PushGit,
    global_prefix: &[OsString],
    post_subcommand: &[OsString],
) -> Result<Vec<PushUpdate>, ManualPushProbeError> {
    return match probe_manual_push_and_destination(git, global_prefix, post_subcommand) {
        Ok(probed) => Ok(probed.updates),
        Err(error) => Err(error),
    };
}

/// `probe_manual_push_updates` with the host's resources chosen by the caller,
/// so a control states a host of any size.
pub fn probe_manual_push_updates_on(
    host: &HostResources,
    git: &PushGit,
    global_prefix: &[OsString],
    post_subcommand: &[OsString],
) -> Result<Vec<PushUpdate>, ManualPushProbeError> {
    return match probe_manual_push_and_destination_on(host, git, global_prefix, post_subcommand) {
        Ok(probed) => Ok(probed.updates),
        Err(error) => Err(error),
    };
}

/// The log tag of the line that says why the remote is asked again.
const TAG: &str = "monochromatic-git-policy-cli";

/// What:
///  `probe_manual_push_and_destination` with the host's resources chosen by the caller,
///  asking again while the remote moves between Git's dry run and the confirmation.
/// Why:
///  A control states a host of any size.
///  Three merges made one after another are published by the commit service one after another,
///  so on 2026-12-25 a push typed right after them met the remote at the second of its own three commits
///  and was refused with the advice to run the same push again,
///  which this function now does itself.
///  Nothing was sent yet,
///  so asking again is safe,
///  and Git's own answer to a remote that moved elsewhere stays the answer.
///  The bound is the one for a lost connection:
///  a remote that moves at every look must not hold the push for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (let asked = 1; ; asked += 1) {
///   try { return probeOnce({ host, git, args }); } catch (error) { if (error.cause !== 'remote-moved' || waitAfterFailedConnection(asked) === undefined) throw error; }
/// }
/// ```
pub fn probe_manual_push_and_destination_on(
    host: &HostResources,
    git: &PushGit,
    global_prefix: &[OsString],
    post_subcommand: &[OsString],
) -> Result<ProbedPush, ManualPushProbeError> {
    // Count the look that is about to run, starting at the first.
    // Why: The shared bound numbers its tries from one.
    let mut asked: u32 = 1;
    loop {
        // Look once, and hand back every answer but a remote that moved meanwhile.
        // Why: `Err(error)` with this one cause is the only failure a second look can answer differently;
        //      the shared schedule says `None` when no further look is allowed.
        let error: ManualPushProbeError =
            match probe_once(host, git, global_prefix, post_subcommand) {
                Err(moved) if moved.cause == ManualPushCause::RemoteMoved => moved,
                answer => return answer,
            };
        if wait_after_failed_connection(asked).is_none() {
            return Err(error);
        }
        debug(TAG, &format!("{error}; asking the remote again"));
        asked = asked.saturating_add(1);
    }
}

/// What:
///  One look at what the push would send:
///  Git's dry run and the confirmation of each destination.
/// Why:
///  The caller repeats it when the remote moved between the two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function probeOnce({ host, git, args }): ProbedPush;
/// ```
fn probe_once(
    host: &HostResources,
    git: &PushGit,
    global_prefix: &[OsString],
    post_subcommand: &[OsString],
) -> Result<ProbedPush, ManualPushProbeError> {
    let arguments: Vec<OsString> = probe_arguments(global_prefix, post_subcommand);
    let output = match run_query_retrying_a_lost_connection(git, arguments.as_slice()) {
        Ok(found) => found,
        Err(error) => {
            return Err(probe_error(
                cause_of_query(&error),
                format!("probe push could not run: {error}"),
            ));
        }
    };
    let report: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let blocks = match parse_porcelain(report.as_str()) {
        Ok(found) => found,
        Err(message) => return Err(probe_error(ManualPushCause::UnexpectedOutput, message)),
    };
    if blocks.is_empty() {
        if output.code == Some(0) {
            return Ok(ProbedPush {
                updates: Vec::new(),
                targets: Vec::new(),
                destination: None,
            });
        }
        let said: String = String::from_utf8_lossy(&output.stderr).into_owned();
        let message: String = mask_url_secrets_text(
            format!("Git could not determine push updates: {}", said.trim_end()).as_str(),
        );
        // Git ends `push --dry-run --porcelain` before any destination is reported only when it refuses the push itself
        //  (`transport_push` returns before it prints a block, and `die` and usage errors end the process); a status
        //  from a signal, or a refusal without a word, is not Git saying no.
        return Err(match output.code {
            Some(code) if !said.trim().is_empty() => ManualPushProbeError {
                message,
                refusal: Some(GitRefusal {
                    code,
                    stderr: said,
                }),
                cause: ManualPushCause::SelfExplained,
            },
            Some(_) | None => probe_error(ManualPushCause::GitSilent, message),
        });
    }
    let mut named = None;
    if let Some(shape) = push_shape(post_subcommand) {
        named = shape.repository;
    }
    let mut typed_location: Option<String> = None;
    if let Some(typed) = named.as_ref() {
        typed_location = Some(typed.to_string_lossy().into_owned());
    }
    // The remote resolver asks its questions through a query that carries the Git context and the global options.
    let mut asking: RemoteResolverQuery<'_> = RemoteResolverQuery {
        git,
        global_prefix,
    };
    let resolved_remote = match resolve_push_remote(named, &mut asking) {
        Ok(found) => found,
        Err(error) => {
            return Err(probe_error(
                ManualPushCause::SelfExplained,
                format!(
                    "Git could not tell which remote this push goes to: {}",
                    error.0
                ),
            ));
        }
    };
    let remote_name: String = resolved_remote.to_string_lossy().into_owned();
    // A destination the caller typed as an URL or a path is its own location, with its credentials; Git's printed `To`
    //  line has them removed, so it is never used as an address. A remote name costs one query for its push URLs.
    let locations: Vec<String> = match typed_location {
        Some(typed) if looks_like_location(typed.as_str()) => vec![typed],
        _ => locations_of(git, global_prefix, remote_name.as_str()),
    };
    if locations.len() != blocks.len() {
        return Err(probe_error(
            ManualPushCause::SelfExplained,
            mask_url_secrets_text(
                format!(
                    "Git reported {} destinations but {remote_name} has {} push locations",
                    blocks.len(),
                    locations.len()
                )
                .as_str(),
            ),
        ));
    }
    // Each destination is its own `To` block with its own `ls-remote`, so the confirmations are independent reads and run side by
    //  side, at most `MOST_CONCURRENT_REMOTE_QUERIES` at once; the updates come back in the order Git printed the blocks, and the
    //  first block that fails decides the error.
    let destinations: Vec<(&PorcelainBlock, &String)> =
        blocks.iter().zip(locations.iter()).collect();
    let mut lanes: Vec<Vec<usize>> = Vec::new();
    for index in 0..destinations.len() {
        lanes.push(vec![index]);
    }
    let workers: usize = worker_budget(&BudgetRequest {
        items: destinations.len(),
        per_item_memory: QUERY_MEMORY,
        ceiling: Some(MOST_CONCURRENT_REMOTE_QUERIES),
        cap: None,
        host,
    });
    let mut confirmed: Vec<ConfirmedDestination> = Vec::new();
    let mut failure: Option<ManualPushProbeError> = None;
    run_ordered(OrderedRun {
        items: destinations.as_slice(),
        lanes: lanes.as_slice(),
        workers,
        work: &ConfirmEachDestination {
            git,
            global_prefix,
            remote_name: remote_name.as_str(),
        },
        on_event: &mut KeepConfirmedUntilTheFirstFailure {
            confirmed: &mut confirmed,
            failure: &mut failure,
        },
    });
    if let Some(error) = failure {
        return Err(error);
    }
    // One destination's answer is the upload plan's question;
    // with several destinations no single answer names the place the upload
    //  stops, and the plan does not ask such a remote's tracking refs anyway.
    let destination: Option<DestinationHeads> = match confirmed.as_slice() {
        [only] => DestinationHeads::from_listing(remote_name.as_str(), only.listing.as_str()),
        _ => None,
    };
    let mut updates: Vec<PushUpdate> = Vec::new();
    for one in confirmed {
        updates.extend(one.updates);
    }
    let mut targets: Vec<String> = Vec::new();
    for block in &blocks {
        targets.extend(block.targets.iter().cloned());
    }
    return Ok(ProbedPush {
        updates,
        targets,
        destination,
    });
}

/// What:
///  The questions the remote resolver asks Git,
/// each as a bounded query run with the global options in front.
/// Why:
///   The resolver asks through the `GitQuery` trait;
/// the Git context and the global options a question needs are two borrowed values,
/// so a struct stands where a closure that captured them stood.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RemoteResolverQuery implements GitQuery { ask(args: string[]): string {} }
/// ```
struct RemoteResolverQuery<'a> {
    /// The coordinator's Git,
    /// whose queries are bounded.
    git: &'a PushGit,
    /// The global options that go before every question.
    global_prefix: &'a [OsString],
}

impl GitQuery for RemoteResolverQuery<'_> {
    fn ask(
        &mut self,
        query: &[&str],
    ) -> Result<String, String> {
        let mut owned: Vec<OsString> = self.global_prefix.to_vec();
        for part in query {
            owned.push(OsString::from(part));
        }
        let answered = match run_query(self.git, owned.as_slice()) {
            Ok(found) => found,
            Err(error) => return Err(error.to_string()),
        };
        let text: String = String::from_utf8_lossy(answered.stdout.as_slice())
            .trim()
            .to_owned();
        return match answered.code {
            Some(0) => Ok(text),
            Some(1) if text.is_empty() => Ok(text),
            code => Err(format!("exited with {code:?}")),
        };
    }
}

/// The probe's arguments and its confirmation rules are controlled in the test module.
#[cfg(test)]
#[path = "what_a_dry_run_push_would_send_tests.rs"]
mod tests;
