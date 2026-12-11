//! What:
//!  The batches an earlier service left open:
//!  which of them this instance finishes,
//!  or drops,
//!  or holds,
//!  the word each decision is logged with,
//!  and the owed index records of the served worktree whose index file is gone,
//!  which the same sweep settles.
//! Why:
//!   An open batch means an earlier service stopped between its text and its end,
//!  and a batch whose branch moved but whose index update gave up left its intent open;
//!  settling them first puts the index right before anything else changes it.
//!  A record no open batch names is one a checkout that moved or a worktree that disappeared left behind,
//!  and one whose named index file is gone and whose landing the branch already holds protects nothing:
//!  the service settles it here rather than leaving `git monochromatic-git-policy-cli doctor` to name it
//!  forever (`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`,
//!  "Delivered orphaned owed index records (issue 6657)").
//!  The sweep is the one place the service reads the records of its own worktree,
//!  so the rule that one program settles a record,
//!  and that `doctor` changes nothing,
//!  both hold.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const reports = instance ? recoverInstance(context, instance) : recover(context);
//! const settled = ownGitDir ? settleDeliveredOrphanedRecords(context.git, ownGitDir) : [];
//! ```

use crate::the_background_commit_helper::landing_commits::service_land_context::LandContext;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::service_land_finish::{
    recover,
    recover_instance,
};
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_words_of_one_entry::Priority;
use crate::the_background_commit_helper::landing_commits::service_journal::Recovery;
use crate::the_background_commit_helper::landing_commits::owed_index_update::DeliveredRecord;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log_entry;
/// Finishes the open batches this instance owns:
/// those of its worktree when it serves one,
/// all of them in a development run,
/// and settles the owed index records of the worktree it serves whose index file is gone.
/// `own_git_dir` is that worktree's Git directory,
/// which nothing names in a development run that serves any worktree,
/// and records are then left to the instance that serves their worktree.
pub(crate) fn settle_open_batches(
    context: &LandContext,
    instance: Option<&str>,
    own_git_dir: Option<&std::path::Path>,
) -> Vec<crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::service_land_finish::RecoveryReport>{
    let reports: Vec<crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::service_land_finish::RecoveryReport> = match instance {
        Some(mine) => recover_instance(context, mine),
        None => recover(context),
    };
    // An open batch means an earlier service stopped between its intent and its end; each one settled is said, with the
    //  repository whose batch it is, because one journal can be read across a whole machine.
    for report in &reports {
        let repository: String = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::in_the_repository_at(
            report.repository.as_path(),
        );
        log_entry(
            Priority::Warning,
            format!(
                "settled the batch an earlier service left open {repository} batch={} decision={}",
                report.seq,
                decision_word(report.decision)
            )
            .as_str(),
            &[("CLI_GIT_BATCH", report.seq.to_string())],
        );
    }
    // What: The records of the worktree this instance serves whose named index file is gone are settled here, and each is said.
    // Why:  A settlement renames the record away, so this line is the only place the batch, the branch and the index it owed are
    //       written down after it: what removing the record forgot is exactly what the line says.
    if let Some(git_dir) = own_git_dir {
        let settled: Vec<DeliveredRecord> =
            crate::the_background_commit_helper::landing_commits::owed_index_update::settle_delivered_orphaned_records(
                &context.git,
                git_dir,
            );
        for record in &settled {
            log_entry(
                Priority::Warning,
                format!(
                    "settled the owed index record of a delivered landing {} batch={} reference={} landed={} index={} record={}",
                    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::in_the_repository_at(
                        record.repository.as_path()
                    ),
                    record.seq,
                    record.reference,
                    record.landed,
                    record.index.display(),
                    record.record.display()
                )
                .as_str(),
                &[("CLI_GIT_BATCH", record.seq.to_string())],
            );
        }
    }
    return reports;
}

/// The word a settled batch is logged with,
/// so the record says which decision was made and not only that one was.
pub(crate) fn decision_word(decision: Recovery) -> &'static str {
    return match decision {
        Recovery::Finish => "finish",
        Recovery::Drop => "drop",
        Recovery::Hold => "hold",
    };
}

/// The sweep's own controls stay out of the release executable.
#[cfg(test)]
#[path = "service_server_land_group_the_batches_left_open_tests.rs"]
mod tests;
