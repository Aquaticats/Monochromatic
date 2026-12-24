//! What:
//!  Hands a push to the commit service after a command other than `git commit` added commits to the branch:
//! a merge,
//! a pull's merge,
//! a cherry-pick,
//! a revert or an applied patch.
//! Why:
//!  A clean `git merge` used to stay local until the next commit pushed it.
//! The owner chose (2026-11-02) that any command adding commits queues the push as a commit does,
//! when the branch tip moved and the branch is now ahead of its upstream
//!  and not diverged from it,
//! and that a rebase does not,
//! because a rebased branch would need a forced push.
//!  A merge or a pull on a branch with no upstream is handed over too (2026-11-16),
//!  and the service sends it as it sends a landed commit of such a branch.
//!  The check reads the branch,
//! its upstream tracking ref and the commit parents from the files,
//! with no Git process:
//!  the tip is read before and after the forwarded command,
//! and the push is handed over only when the old tip and the upstream tip are both ancestors of the new tip.
//! The old tip being an ancestor is what leaves a rebase (a rewritten branch) out,
//! `pull --rebase` and `pull.rebase` included,
//! without reading the configuration for it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const watch = watchTip(worktree); await runGit(args); if (exitCode === 0) await watch.handOverIfAhead();
//! ```

#![cfg(unix)]
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_record_of_a_moved_branch::{
    hand_over_push,
    write_push_record,
};
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_handoff::ServiceHandoff;
/// Import the rendering of a client's failure.
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_messages::render;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_route::{
    Route,
    route_from_environment,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_trigger_ahead_of_upstream::{
    ToPush,
    tip_to_push_or_why,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_trigger_watched_branch::Declined;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_trigger_watched_branch::TipWatch;
/// Import the push record's shape,
/// how a hand-over ended,
/// and the log it is written to.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::log_of_push_trigger_decisions::{
    Decision,
    Outcome,
    record_decision,
};
/// Import the object store the controls' own walk reads with.
#[cfg(test)]
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_object_database::ObjectDatabase;
/// Import the client a hand-over is made with,
/// and the hand-over of the commit service,
/// which writes the record and wakes the service.
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_settings_and_watches::{
    Activation,
    ClientConfig,
};
/// Import the one step that starts this worktree's service and reports a start that sent no greeting.
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_server_start_by_the_wrapper::start_the_server_of;
/// Import the bound the hand-over's greeting is waited under.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::HAND_OVER_GREETING_WAIT;
/// Import the silence a heartbeat may leave,
/// and the route to the service.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::HEARTBEAT_SILENCE;
/// Import the environment and path types the controls write their own calls in.
#[cfg(test)]
use std::ffi::OsString;
/// Import the stream the words a person reads are written to.
use std::io::Write;
#[cfg(test)]
use std::path::{
    Path,
    PathBuf,
};

/// Record how a hand-over ended,
/// with the reason,
/// for the watched branch and the command that ran.
fn record_ending(
    watch: &TipWatch,
    command: &str,
    outcome: Outcome,
    reason: &str,
    detail: &str,
) {
    record_decision(&Decision {
        common_dir: Some(watch.common_dir()),
        origin: Some(watch.origin()),
        command,
        outcome,
        reason,
        detail,
        branch: Some(watch.branch_ref()),
    });
}

/// What:
///  After a command that succeeded:
/// hand the push over when the branch grew and is ahead of its upstream,
/// or grew with no upstream under a merge or a pull.
/// Why:
///   The person's command already finished;
/// a service that cannot be reached is said plainly and changes nothing.
///   The record is the same push record a commit leaves,
/// so the service pushes the branch by name and coalesces it.
///   Every ending is recorded with its reason (`push_trigger_log.rs`),
/// so a push that did not happen can be explained.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await watch.handOverIfAhead(command, stderr);
/// ```
pub fn hand_over_if_ahead(
    watch: &TipWatch,
    command: &str,
    stderr: &mut dyn Write,
) {
    let branch: &str = watch.branch_ref();
    let ToPush {
        tip,
        reason: why,
    } = match tip_to_push_or_why(watch, command) {
        Ok(found) => found,
        Err(Declined {
            reason,
            detail,
        }) => {
            record_ending(watch, command, Outcome::Declined, reason, detail.as_str());
            return;
        }
    };
    // The record is written before the route is read: a context with no route (a non-systemd session, a container, another
    //  `XDG_RUNTIME_DIR`) then leaves the push on disk for the next wake instead of losing it with the message.
    if let Err(failure) = write_push_record(
        watch.layout().worktree_root.as_path(),
        watch.layout().git_dir.as_path(),
        &crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text(branch),
        tip.as_str(),
        watch.tip_before(),
    ) {
        record_ending(
            watch,
            command,
            Outcome::Declined,
            "handover-failed",
            render(&failure).as_str(),
        );
        // Terminal output error: the message is the only report of a push that was not handed over.
        let _written = writeln!(stderr, "{}", render(&failure));
        return;
    }
    // What: The record is on disk and the programs its push must run with are still this command's.
    // Why:  A control of what a running service does with the record in that window stands at this instant
    //  (`transaction_phase.rs`, `PushRecordWritten`); a release build reads no marker and an unarmed marker costs one
    //  environment lookup.
    let _reached = crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::reach_transaction_phase(
        crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::Phase::PushRecordWritten,
        None,
    );
    // What: The push's hand-over starts this worktree's service where no address answers, and then wakes it.
    // Why:  A hand-over wakes a service for work the command already recorded, and a machine with no service manager is a
    //       machine where a merge's push must still be handed over: the wrapper starts the server itself
    //       (`service_server_start_by_the_wrapper.rs`).
    let Some(Route {
        address,
        host,
    }) = route_from_environment(watch.real_git(), watch.layout().git_dir.as_path())
    else {
        record_ending(
            watch,
            command,
            Outcome::Declined,
            "no-route",
            "no way to reach the commit service",
        );
        // Terminal output error: the message is the only report of a push that waits for a service.
        // This is a merge or a pull that already happened, so the words say what became of its push, never that a commit was not made.
        // The two causes are named and neither is a service manager, because a manager is no condition of a service this
        // wrapper starts itself.
        let _written = writeln!(
            stderr,
            "monochromatic-git-policy-cli: {branch} was queued to be pushed, and no way to reach the commit service was found now: this session has no runtime directory or home directory of its own to keep a socket in, or this wrapper's program is not a file that can be started. The push stays queued: the next command that reaches the service pushes it."
        );
        return;
    };
    // What: The address is made to answer before the hand-over connects to it, once per command.
    // Why:  A wake of a service nothing started waits out its whole greeting bound and then says the push stays queued, which
    //       is the one thing a merge on such a machine must not do; a start that fails says the same in its own words.
    if let Some(starting) = host.as_ref()
        && let Err(failure) = start_the_server_of(starting)
    {
        record_ending(
            watch,
            command,
            Outcome::Declined,
            "handover-failed",
            render(&failure).as_str(),
        );
        // Terminal output error: the message is the only report of a push that was not handed over.
        let _written = writeln!(stderr, "{}", render(&failure));
        return;
    }
    let handoff: ServiceHandoff = ServiceHandoff {
        config: ClientConfig {
            address,
            activation: Activation::for_host(host.as_ref()),
            // The push record is durable, so the wake waits the hand-over's own greeting bound.
            start_wait: HAND_OVER_GREETING_WAIT,
            heartbeat_silence: HEARTBEAT_SILENCE,
            // What: No process of this program is a unit any more, so nothing watches a manager's answer about one.
            // Why:  The start above waited for the service's greeting itself.
            start_watch: None,
            keep_fresh: None,
            answer_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::ANSWER_CEILING,
            withdraw_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::WITHDRAW_CEILING,
            extra_wait: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::SHORT_EXTRA_WAIT,
            start_ceiling: HAND_OVER_GREETING_WAIT,
            waiting_notice_after: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::waiting_notice_after(),
        },
        repository: watch.layout().worktree_root.clone(),
        git_dir: watch.layout().git_dir.clone(),
        reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text(watch.branch_ref()),
        parent: watch.tip_before().to_owned(),
    };
    if let Err(failure) = hand_over_push(&handoff, tip.as_str(), stderr) {
        record_ending(
            watch,
            command,
            Outcome::Declined,
            "handover-failed",
            render(&failure).as_str(),
        );
        // Terminal output error: the message is the only report of a push that was not handed over.
        let _written = writeln!(stderr, "{}", render(&failure));
        return;
    }
    record_ending(
        watch,
        command,
        Outcome::HandedOver,
        why,
        format!("pushed {tip} of {branch}").as_str(),
    );
}

/// The trigger's controls stay out of the release executable.
#[cfg(test)]
#[path = "handing_a_push_to_the_commit_service_tests.rs"]
mod tests;
