//! What:
//!  Starts one draw for the worktree a request names,
//!  unless the stock already holds what it would draw or a draw is already running.
//! Why:
//!  Every answer the service gives is a commit the person waits for,
//!  so the draw is started beside the loop and never inside it.
//!  The two checks cost one lock and one atomic exchange,
//!  and no Git start,
//!  which is what a busy repository does on every landing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! start({ context, request, stock }) // void
//! ```

/// One thread per draw,
/// which the system may refuse.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::starting_a_job_on_a_helper_thread::{
    refused_thread_sentence,
    spawn_named,
};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};

use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_drawn::DRAWN_LIMIT;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::CommitRequest;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitFailure,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;

/// Lock kept:
///  whether this service is already drawing one shadow,
///  which it sets and clears and nothing else touches:
/// one draw at a time is as much as a stock of one ever needs,
/// and a landing never waits for this flag,
/// because a wake that finds it set simply leaves the stock as it is.
static DRAWING: AtomicBool = AtomicBool::new(false);

/// What:
///  The stock a start reads and hands to the draw it starts.
/// Why:
///  Naming only what a start asks of the stock keeps this file from naming the stock's own file,
///  so the stock's file can call this start without a file loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TheStockAStartReads {
///   letGoOfWhatItKeptTooLong(): number;
///   dropWhatIsGone(): number;
///   ready(): number;
/// }
/// ```
pub(super) trait TheStockAStartReads {
    /// Drops trees the stock kept past their keep time.
    fn let_go_of_what_it_kept_too_long(&self) -> usize;
    /// Drops stocked trees that are not there any more.
    fn drop_what_is_gone(&self) -> usize;
    /// How many trees the stock holds now.
    fn ready(&self) -> usize;
}

/// What:
///  Starts one draw for the worktree a request names,
/// unless the stock already holds what it would draw or a draw is already running.
/// Why:
///   Every answer the service gives is a commit the person waits for,
///  so the draw is started beside the loop and never inside it.
///  The two checks cost one lock and one atomic exchange,
///  and no Git start,
///  which is what a busy repository does on every landing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// start({ context, request, stock }) // void
/// ```
pub(super) fn start_draw<Stock>(
    context: &GitContext,
    request: &CommitRequest,
    stock: &Arc<Stock>,
) where
    Stock: TheStockAStartReads
        + super::service_shadow_draw_one::DrawnTreeStock
        + Send
        + Sync
        + 'static,
{
    // What: A tree the stock counted that is not there is no tree to hand a commit, and no reason to skip the draw.
    // Why:  The stock is memory only and the drawn folder is on the volume, where any command of the repository may collect
    //       a tree nothing marked; the landing's own thread asks here, so an answer that comes later reads memory alone.
    let _too_long: usize = stock.let_go_of_what_it_kept_too_long();
    let _gone: usize = stock.drop_what_is_gone();
    if stock.ready() >= DRAWN_LIMIT {
        return;
    }
    if DRAWING.swap(true, Ordering::AcqRel) {
        return;
    }
    let own: GitContext = context.clone();
    let named: String = request.common_dir.display().to_string();
    let common_dir: PathBuf = request.common_dir.clone();
    let git_dir: PathBuf = request.git_dir.clone();
    let repository: PathBuf = request.repository.clone();
    let held: Arc<Stock> = Arc::clone(stock);
    let started = spawn_named("shadow-pool-draw", move || {
        // The flag is cleared however the draw ends, so one refused Git start does not stop every later draw.
        let outcome: Result<(), GitFailure> = super::service_shadow_draw_one::draw_one(
            &own,
            &common_dir,
            &git_dir,
            &repository,
            held.as_ref(),
        );
        DRAWING.store(false, Ordering::Release);
        if let Err(error) = outcome {
            warn(
                format!(
                    "the shadow drawn ahead for {named} was not drawn: {}",
                    error.0
                )
                .as_str(),
            );
        }
    });
    if let Err(error) = started {
        DRAWING.store(false, Ordering::Release);
        warn(format!("{}", refused_thread_sentence("draw a shadow ahead", &error)).as_str());
    }
}
