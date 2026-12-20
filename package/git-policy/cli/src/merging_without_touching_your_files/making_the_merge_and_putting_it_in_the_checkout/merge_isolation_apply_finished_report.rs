//! What:
//!  The report an applied isolated merge ends with:
//!  what Git wrote about its own step kept in the journal,
//!  the summary native Git prints,
//!  and the lines the carry wrote on standard error.
//! Why:
//!  The fast-forward carries no `--quiet`,
//!  so what Git says of its own step must not reach the person,
//!  while what it wrote to standard error still does;
//!  the report is a file of its own so `merge_isolation_apply.rs` stays inside the code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const result = finishedReport({ session, plan, shape, moved, reportStderr });
//! ```

/// The questions an isolated merge asks Git.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
/// The values an isolated merge passes between its steps.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::{
    IsolatedMerge,
    Plan,
};
/// The command-line reading.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_options::MergeShape;
/// Real Git.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitOutput;
/// Where Git's words about the wrapper's own fast-forward go now that the run carries no `--quiet`.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::inner_git_words::record_streams;

/// What:
///  The finished report of an isolated merge whose update of the checkout succeeded:
///  the summary line and diffstat native Git prints,
///  and the carry's lines on standard error.
/// Why:
///  The person's streams carry what native Git's merge prints and not the wrapper's own fast-forward step,
///  and the carry's report belongs after what Git wrote to standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishedReport({ session, plan, shape, moved, reportStderr }): IsolatedMerge {
///   recordStreams(['merge', '--ff-only', '--no-edit', plan.newOid], moved.stdout, []);
///   const stdout = shape.quiet ? '' : (plan.fastForward ? 'Fast-forward\n' : "Merge made by the 'ort' strategy.\n") + diffstat;
///   return { kind: 'Finished', code: 0, stdout, stderr: moved.stderr + reportStderr };
/// }
/// ```
pub(crate) fn finished_report(
    session: &Session,
    plan: &Plan<'_>,
    shape: &MergeShape,
    moved: &GitOutput,
    report_stderr: &str,
) -> IsolatedMerge {
    // The fast-forward carries no `--quiet`, and what Git says of it ("Updating a..b", "Fast-forward", its diffstat) is about
    //  the wrapper's own step, not about the merge the person asked for. The person's streams carry exactly what native Git's
    //  merge prints (the wrapper's lines below), so what Git wrote to standard output about the step is kept in the journal. What
    //  it wrote to standard error (a warning) still reaches the person, as it did before the option was dropped.
    record_streams(
        &["merge", "--ff-only", "--no-edit", plan.new_oid],
        &moved.stdout,
        &[],
    );
    let mut stdout: String = String::new();
    if !shape.quiet {
        // What: the summary native Git prints, `Fast-forward` for a saved fast-forward and the merge strategy's line otherwise.
        // Why:  a fast-forward saved while the daily update ran is applied here without a merge commit, and its line must say so.
        if plan.fast_forward {
            stdout.push_str("Fast-forward\n");
        } else {
            stdout.push_str("Merge made by the 'ort' strategy.\n");
        }
        if shape.stat.unwrap_or(plan.config.stat)
            && let Ok(stat) =
                session.run(&["diff", "--stat", "--summary", plan.old_oid, plan.new_oid])
        {
            stdout.push_str(String::from_utf8_lossy(&stat.stdout).as_ref());
        }
    }
    let mut stderr: String = String::from_utf8_lossy(&moved.stderr).into_owned();
    stderr.push_str(report_stderr);
    return IsolatedMerge::Finished {
        code: 0,
        stdout,
        stderr,
    };
}
