//! What:
//!  Where a worktree removal's old full report is written down,
//!  the switch that shows it on the terminal again,
//!  and the plain words a stop uses instead of the wrapper's record words.
//! Why:
//!  A person who removes a worktree needs one plain line,
//!  and the proof,
//!  the records and the stop's technical detail are still kept in the removal log
//!  (`monochromatic-git-policy-cli-worktree-removal.log` in the common Git directory).
//!  `MONOCHROMATIC_VERBOSE=true` prints the whole kept text on the terminal,
//!  so no new flag is needed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! appendFile(join(commonDir, WORKTREE_REMOVAL_LOG), text);
//! const plain = text.replace(/slot/g, 'worktree');
//! ```

// What: `append_line` appends one block to a log without a lock and rotates a full file.
// Why:  the removal log sits beside the wrapper's other logs and keeps the same rotation and bound.
//
// In TS you'd write (pseudocode):
// ```ts
// import { appendLine } from '../log_lines_appended_without_a_lock';
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::log_lines_appended_without_a_lock::append_line;
// What: `UNPINNED_LOG` is the shared rotation bound of every log whose lines pin nothing.
// Why:  the removal log names no saved copy that must keep its generation.
//
// In TS you'd write (pseudocode):
// ```ts
// import { UNPINNED_LOG } from '../log_generations_kept_to_a_bound';
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::log_generations_kept_to_a_bound::UNPINNED_LOG;
// What: `verbose_enabled` is the existing `MONOCHROMATIC_VERBOSE=true` switch.
// Why:  it is the one existing switch that shows all of the kept removal text without a new flag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { verboseEnabled } from '../the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote';
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::verbose_enabled;
// What: `debug` reports a log write that failed without failing the removal.
// Why:  a failed log write must not change what the person's removal did.
//
// In TS you'd write (pseudocode):
// ```ts
// import { debug } from '../debug_and_warning_lines_on_standard_error';
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
// What: the shared name of the worktree removal log.
// Why:  every place that names or reads the log takes the one spelled name.
//
// In TS you'd write (pseudocode):
// ```ts
// import { WORKTREE_REMOVAL_LOG } from '../wrapper_names_old_and_new';
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::WORKTREE_REMOVAL_LOG;
// What: `Path`/`PathBuf` are borrowed/owned filesystem paths.
// Why:  the log lives in the common Git directory the caller hands in.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path } from '../paths';
// ```
use std::path::{
    Path,
    PathBuf,
};

/// Module tag for diagnostics.
const TAG: &str = "plainRemovalAnswer";

/// What:
///  The path of the removal log inside the common Git directory.
/// Why:
///  a reader or a control names the same file the writer appends to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const removalLogPath = (commonDir) => join(commonDir, WORKTREE_REMOVAL_LOG);
/// ```
pub(crate) fn the_removal_log_path(common_dir: &Path) -> PathBuf {
    return common_dir.join(WORKTREE_REMOVAL_LOG);
}

/// What:
///  Append one block of text to the removal log,
///  best effort.
/// Why:
///  everything the removal used to print is still written down,
///  and a log that cannot be written never changes the removal's result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { appendLine(removalLogPath(commonDir), text); } catch (error) { debug(TAG, String(error)); }
/// ```
pub(crate) fn keep_the_full_removal_text(
    common_dir: &Path,
    text: &str,
) {
    let target: PathBuf = the_removal_log_path(common_dir);
    let mut block: String = String::from(text);
    if !block.ends_with('\n') {
        block.push('\n');
    }
    if let Err(error) = append_line(target.as_path(), block.as_bytes(), &UNPINNED_LOG) {
        debug(
            TAG,
            format!("the removal log could not be written: {error}").as_str(),
        );
    }
}

/// What:
///  Whether the person asked to see the whole kept text on the terminal.
/// Why:
///  the existing `MONOCHROMATIC_VERBOSE=true` switch shows all of it at once without a new flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const showTheFullRemovalText = () => verboseEnabled();
/// ```
pub(crate) fn show_the_full_removal_text() -> bool {
    return verbose_enabled();
}

// What: `plain_removal_words` is the one replacement of record words by plain ones.
// Why:  a refusal logged here and printed on the terminal shares that wording with the stop path.
//
// In TS you'd write (pseudocode):
// ```ts
// import { plainRemovalWords } from '../plain_removal_words';
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::plain_removal_words::plain_removal_words;

/// What:
///  Keep one refusal's own sentence in the removal log and hand its plain words back for the terminal.
/// Why:
///  every refusal a bound removal makes is still written down,
///  and its terminal line names the file,
///  program or commit in the way without the wrapper's record words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const logged = (commonDir, stderr, code) => { keepTheFullRemovalText(commonDir, stderr); return { stderr: plainRemovalWords(stderr), code }; };
/// ```
pub(super) fn logged_refusal(
    common_dir: &Path,
    stderr: String,
    code: i32,
) -> (String, i32) {
    keep_the_full_removal_text(common_dir, stderr.as_str());
    return (plain_removal_words(stderr.as_str()), code);
}
// What: the bound removal's answer shape and request.
// Why:  the terminal answer names the request and the slot it removes.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { BoundSlotRemovalAnswer, TheSlotRemoval, RemovalReads } from './worktree_removal_of_a_bound_clone_types';
// ```
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_removal_of_a_bound_clone_types::{
    BoundSlotRemovalAnswer,
    RemovalReads,
    TheSlotRemoval,
};
// What: the opening line builder the terminal prints.
// Why:  a live removal says the one plain line before it runs.
//
// In TS you'd write (pseudocode):
// ```ts
// import { theOpeningLine, sayThenRunTheRemoval, TheOpeningLinesArm, type TheRemovalsOpeningLine } from './worktree_removal_said_before_it_runs';
// ```
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_removal_said_before_it_runs::{
    TheOpeningLinesArm,
    TheRemovalSaidBeforeItRuns,
    TheRemovalsOpeningLine,
    say_then_run_the_removal,
    the_opening_line,
};
// What: the scripted reading and the bound removal that runs after the line.
// Why:  a control's reading goes into the log while the live path runs the real removal.
//
// In TS you'd write (pseudocode):
// ```ts
// import { theRemovalsReading } from './worktree_removal_of_a_bound_clone_proof';
// import { CompleteTheBoundClonesRemoval } from './worktree_removal_checking_under_the_claim';
// ```
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_removal_of_a_bound_clone_proof::the_removals_reading;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_removal_checking_under_the_claim::CompleteTheBoundClonesRemoval;
// What: the removal answer's status constants.
// Why:  a finished removal prints no second line while any stop prints its plain sentence.
//
// In TS you'd write (pseudocode):
// ```ts
// import { REMOVED_EXIT_CODE, type TheRemovalAnswer } from '../removal_command_path';
// ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_command_path::{
    REMOVED_EXIT_CODE,
    TheRemovalAnswer,
};
// What: the reference-counted status of a refusal.
// Why:  a control's reading and an unresolved refusal both end with the same status.
//
// In TS you'd write (pseudocode):
// ```ts
// import { REFUSED_EXIT_CODE } from '../../converting_the_main_checkout/subvolume_command';
// ```
use crate::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE;

/// What:
///  The answer one bound removal prints on the terminal and keeps in its log.
/// Why:
///  a live removal prints one plain line before it runs and the old full report only in the log,
///  a stop adds its plain sentence,
///  and `MONOCHROMATIC_VERBOSE=true` returns the whole kept page and report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = theTerminalAnswer(request, slot, opening, page, readings);
/// ```
pub(super) fn the_terminal_answer(
    request: &TheSlotRemoval<'_>,
    slot: &str,
    opening: &TheRemovalsOpeningLine<'_>,
    page: String,
    reads: &RemovalReads<'_>,
    mounts: &dyn crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::MountedDatasets,
) -> BoundSlotRemovalAnswer {
    return match reads {
        RemovalReads::Live => {
            // The full proof and old opening line are written down before the work starts, so a kill keeps them.
            keep_the_full_removal_text(request.common_dir, page.as_str());
            let plain_opening: String = the_opening_line(opening);
            // What: The crate's own stream of this process's standard error, which writes a line on a thread of its own
            //       and gives up at its ceiling rather than hold this call.
            // Why:  A terminal whose reader stopped draining must cost the person the line and never the removal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const notices = new StandardErrorOffTheCallingThread();
            // ```
            let mut notices: crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::standard_error_off_the_calling_thread::StandardErrorOffTheCallingThread<
                crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::standard_error_off_the_calling_thread::StandardErrorHand,
            > = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::standard_error_off_the_calling_thread::StandardErrorOffTheCallingThread::new();
            let answer: TheRemovalAnswer = say_then_run_the_removal(TheRemovalSaidBeforeItRuns {
                said: plain_opening.as_str(),
                said_to: &mut notices,
                the_removal: &CompleteTheBoundClonesRemoval {
                    request,
                    slot: String::from(slot),
                    mounts,
                },
            });
            keep_the_full_removal_text(request.common_dir, answer.report.as_str());
            if show_the_full_removal_text() {
                return BoundSlotRemovalAnswer {
                    stderr: format!("{page}{}\n", answer.report),
                    code: answer.code,
                };
            }
            // The one plain line before the removal is the success line; a stop adds its plain sentence.
            let tail: String = if answer.code == REMOVED_EXIT_CODE {
                String::new()
            } else {
                format!("{}\n", answer.lines)
            };
            return BoundSlotRemovalAnswer {
                stderr: tail,
                code: answer.code,
            };
        }
        scripted => {
            // A control answers the pool itself, and the whole removal needs this machine's device, so a control reads
            //  what a removal would prove and lose rather than removing anything.
            let reading: String = the_removals_reading(request.common_dir, slot, scripted);
            let mut logged: String = page;
            logged.push_str(reading.as_str());
            keep_the_full_removal_text(request.common_dir, logged.as_str());
            if show_the_full_removal_text() {
                return BoundSlotRemovalAnswer {
                    stderr: logged,
                    code: REFUSED_EXIT_CODE,
                };
            }
            return BoundSlotRemovalAnswer {
                stderr: format!(
                    "Nothing was removed and Git did not run.\n{}\n",
                    plain_removal_words(reading.as_str())
                ),
                code: REFUSED_EXIT_CODE,
            };
        }
    };
}
