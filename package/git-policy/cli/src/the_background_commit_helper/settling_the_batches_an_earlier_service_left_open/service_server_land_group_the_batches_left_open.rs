//! What:
//!  The batches an earlier service left open:
//!  which of them this instance finishes,
//!  or drops,
//!  or holds,
//!  and the word each decision is logged with.
//! Why:
//!   An open batch means an earlier service stopped between its text and its end,
//!  and a batch whose branch moved but whose index update gave up left its intent open;
//!  settling them first puts the index right before anything else changes it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const reports = instance ? recoverInstance(context, instance) : recover(context);
//! ```

use crate::the_background_commit_helper::landing_commits::service_land_context::LandContext;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::service_land_finish::{
    recover,
    recover_instance,
};
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_words_of_one_entry::Priority;
use crate::the_background_commit_helper::landing_commits::service_journal::Recovery;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log_entry;
/// Finishes the open batches this instance owns:
/// those of its worktree when it serves one,
/// all of them in a development run.
pub(crate) fn settle_open_batches(
    context: &LandContext,
    instance: Option<&str>,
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
