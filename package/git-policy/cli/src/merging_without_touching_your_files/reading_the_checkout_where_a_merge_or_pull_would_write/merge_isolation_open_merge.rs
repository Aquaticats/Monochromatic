//! What:
//!  The bounded wait for the merge another command left open in this checkout:
//!  what came of it,
//!  the ceiling it runs on,
//!  and the loop that watches the Git directory until that merge concludes.
//! Why:
//!  A merge that is open may conclude by itself,
//!  and then the merge that waited runs on the head that merge moved the branch to,
//!  which is the one thing a merge built on the head it found could never do afterwards.
//!  A merge that outlasts the wait leaves the waiting merge to be finished beside the checkout,
//!  as a merge that meets a lock another program holds is
//!  (`SPEC.md`,
//!  "Merges and commits never fail"),
//!  so nothing here ends a command with a nonzero status.
//!  The bound and the notices are the index lock's own,
//!  because the two waits hold a merge for the same kind of thing:
//!  another process's unfinished change to this checkout.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const waited = waitWhileAMergeIsOpen({ reference, session, gitDir, stderr });
//! ```

// Whether one byte is the NUL that ends each field of Git's `-z` output.
// `&u8` borrows the byte,
// as `split` hands it over.
// The answer is the shared one: `is_nul_byte`.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_nul_byte;

/// Diagnostics for the log.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::watching_the_lock_folder::POLL_PAUSE;
/// The watch on the Git directory and how long a wait without one sleeps between looks.
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::watching_the_lock_folder::Watch;
/// The state the wait watches,
/// and the look at it that starts no Git.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_a_merge_that_is_open::{
    AnOpenMerge,
    MERGE_HEAD,
    a_merge_is_open_in,
    the_heads_of_the_open_merge,
};
/// The questions an isolated merge asks Git.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
/// The sentences this wait is reported in,
/// and what becomes of the command that waits.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_open_merge_words::{
    WhatTheWaitIsFor,
    the_open_merge_outlasted_the_wait,
    the_paths_the_open_merge_holds,
    waits_for_the_open_merge,
};
/// The tag this module's log lines carry.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::TAG;
/// When a wait's notices are due,
/// and the ticker that decides it from elapsed time alone.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_notice_clock::{
    Cadence,
    Ticker,
};
/// The longest a merge's wait lasts,
/// whose measurement and reason are `wait_ceilings.rs`.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::MERGE_LOCK_CEILING;
/// Writing the lines a person reads.
use std::io::Write;
/// `Path` is a borrowed filesystem path.
use std::path::Path;
/// Time spans and the monotonic clock.
use std::time::{
    Duration,
    Instant,
};

/// What:
///  The variable a control sets to shorten this wait,
///  in whole milliseconds.
/// Why:
///  A control of the save that a merge held behind an open one takes must reach that bound,
///  and waiting the shipping minute for each of them would add a minute to every run of them.
///  Production reads `MERGE_LOCK_CEILING`;
///  a build without the `test-only-switches` feature answers nothing here,
///  so no release holds the read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPEN_MERGE_CEILING_VARIABLE = 'CLI_GIT_TEST_ONLY_OPEN_MERGE_CEILING_MS';
/// ```
#[cfg(feature = "test-only-switches")]
const OPEN_MERGE_CEILING_VARIABLE: &str = "CLI_GIT_TEST_ONLY_OPEN_MERGE_CEILING_MS";

/// What came of the wait for the merge another command left open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpenMergeWait = { kind: 'none' } | { kind: 'concluded'; waited: Duration } | { kind: 'still-open'; open: AnOpenMerge; waited: Duration };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum OpenMergeWait {
    /// No merge was open in this checkout when the command looked.
    None,
    /// The merge that was open concluded within the wait.
    Concluded(
        /// How long the wait lasted.
        Duration,
    ),
    /// The wait reached its bound with the merge still open.
    StillOpen {
        /// The merge as it stood at the bound.
        open: AnOpenMerge,
        /// How long the wait lasted.
        waited: Duration,
    },
}

/// Whether one byte is the tab between an `ls-files` record's fields and its path.
fn is_a_tab(byte: &u8) -> bool {
    return *byte == b'\t';
}

/// What:
///  The paths the index holds unmerged,
///  each once,
///  in Git's own order.
/// Why:
///   `git ls-files --unmerged -z` writes one record per conflict stage,
///  so one path stands in it two or three times and a person reads each path once;
///  each record is `mode object stage<TAB>path`.
///  A Git that cannot answer leaves the list empty rather than failing the wait:
///  the merge's own refusal reports an unreadable index in Git's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theUnmergedPaths(session): Uint8Array[] { return unique(session.run(['ls-files','--unmerged','-z']).stdout.split(NUL).map(afterTab)); }
/// ```
fn the_unmerged_paths(session: &Session) -> Vec<Vec<u8>> {
    let Ok(output) = session.run(&["ls-files", "--unmerged", "-z"]) else {
        return Vec::new();
    };
    if !output.succeeded() {
        return Vec::new();
    }
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for field in output.stdout.split(is_nul_byte) {
        let Some(tab) = field.iter().position(is_a_tab) else {
            continue;
        };
        let path: &[u8] = &field[tab + 1..];
        let mut held = false;
        for known in &paths {
            if known.as_slice() == path {
                held = true;
                break;
            }
        }
        if path.is_empty() || held {
            continue;
        }
        paths.push(path.to_vec());
    }
    return paths;
}

/// What:
///  The merge that is open in this checkout,
///  with the object names its `MERGE_HEAD` holds and the paths it left unmerged,
///  or nothing when no merge is open.
/// Why:
///   The names and the paths are what the lines a person reads are built from,
///  and they are read once per look,
///  so a wait that looks again every notice interval reads nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anOpenMerge({ session, gitDir }): AnOpenMerge | undefined;
/// ```
pub(crate) fn an_open_merge(
    session: &Session,
    git_dir: &Path,
) -> Option<AnOpenMerge> {
    if !a_merge_is_open_in(git_dir) {
        return None;
    }
    return Some(AnOpenMerge {
        merge_head: the_heads_of_the_open_merge(git_dir),
        unmerged_paths: the_unmerged_paths(session),
    });
}

/// What:
///  The ending the log names when the bound found the merge that is open still open:
///  a merge this wrapper completes is saved for a later command,
///  and a command it passes to Git is passed there as it was typed.
/// Why:
///   The log has to say which of the two happened,
///  because nothing of the second is saved and a reader who took the first for it would look for a side reference
///  that does not exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatTheBoundLeaves(what): string { return what.kind === 'completed merge' ? 'this merge is saved for a later command' : 'this command is passed to Git as it was typed'; }
/// ```
fn what_the_bound_leaves(what: WhatTheWaitIsFor<'_>) -> &'static str {
    return match what {
        WhatTheWaitIsFor::CompletedMerge(_) => "this merge is saved for a later command",
        WhatTheWaitIsFor::ForwardedCommand(_) => "this command is passed to Git as it was typed",
    };
}

/// What:
///  The merge that is open in this checkout,
///  when the wait for it ended with it still open,
///  or nothing when no merge was open or it concluded inside the wait.
/// Why:
///   The round asks this before it reads anything,
///  and the two endings it may answer are worth a line of their own in the log,
///  so the reading of the answer sits beside the wait that gave it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theMergeThatOutlastedItsWait(reference, session, gitDir): AnOpenMerge | undefined;
/// ```
pub(crate) fn the_merge_that_outlasted_its_wait(
    reference: &str,
    session: &Session,
    git_dir: &Path,
) -> Option<AnOpenMerge> {
    return the_answer_to_the_wait(
        WhatTheWaitIsFor::CompletedMerge(reference),
        session,
        git_dir,
    );
}

/// What:
///  What the wait in front of a command the wrapper passes to Git found:
///  the merge that is open,
///  when it was still open at the bound,
///  or nothing when no merge was open or it concluded inside the wait.
/// Why:
///   Such a command is passed to Git unchanged,
///  so nothing of it is saved and the answer is read for the log alone;
///  the wait itself is the person's,
///  because an open merge that ends inside it lets Git run the whole command on the checkout that merge leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theForwardedCommandThatOutlastedItsWait(command, session, gitDir): AnOpenMerge | undefined;
/// ```
pub(crate) fn the_forwarded_command_that_outlasted_its_wait(
    command: &str,
    session: &Session,
    git_dir: &Path,
) -> Option<AnOpenMerge> {
    return the_answer_to_the_wait(
        WhatTheWaitIsFor::ForwardedCommand(command),
        session,
        git_dir,
    );
}

/// What:
///  The wait for the merge that is open,
///  read as the answer the round asks for,
///  with the ending it found written to the log.
/// Why:
///   Both cases wait and both answer the same question,
///  and only the log's ending differs,
///  so the reading of the answer is one function and the case is said once at the entry above.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theAnswerToTheWait(what, session, gitDir): AnOpenMerge | undefined;
/// ```
fn the_answer_to_the_wait(
    what: WhatTheWaitIsFor<'_>,
    session: &Session,
    git_dir: &Path,
) -> Option<AnOpenMerge> {
    return match wait_while_a_merge_is_open(what, session, git_dir, &mut std::io::stderr()) {
        OpenMergeWait::None => None,
        OpenMergeWait::Concluded(waited) => {
            debug(
                TAG,
                format!(
                    "the merge that was open in this checkout concluded after {} ms",
                    waited.as_millis()
                )
                .as_str(),
            );
            None
        }
        OpenMergeWait::StillOpen {
            open,
            waited,
        } => {
            debug(
                TAG,
                format!(
                    "the merge that is open here outlasted a wait of {} ms, so {}",
                    waited.as_millis(),
                    what_the_bound_leaves(what)
                )
                .as_str(),
            );
            Some(open)
        }
    };
}

/// What:
///  The refusal for a merge whose own paths the merge that is open holds unmerged,
///  or nothing when this merge writes none of them.
/// Why:
///   Those bytes are a resolution in progress,
///  which no layer of this command's carry may take and no later command may write over,
///  so the merge stops before the first write with the paths named,
///  and the round asks this once,
///  beside the paths its own tree changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePathsTheOpenMergeHoldsRefusal(reference, open, incoming): string | undefined;
/// ```
pub(crate) fn the_paths_the_open_merge_holds_refusal(
    reference: &str,
    open: &AnOpenMerge,
    incoming: &[Vec<u8>],
) -> Option<String> {
    let mut held: Vec<&[u8]> = Vec::new();
    for path in incoming {
        if open.holds(path.as_slice()) {
            held.push(path.as_slice());
        }
    }
    if held.is_empty() {
        return None;
    }
    return Some(the_paths_the_open_merge_holds(reference, held.as_slice()));
}

/// What:
///  The ceiling this wait runs on:
///  the merge's own `MERGE_LOCK_CEILING`,
///  or the value a control states.
/// Why:
///  A control of the save that a held merge takes must reach the bound,
///  and the shipping minute for each of them is a minute of every run;
///  production reads the constant whose measurement and reason are `waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/longest_waits.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theCeiling = () => shortened(OPEN_MERGE_CEILING_VARIABLE) ?? MERGE_LOCK_CEILING;
/// ```
fn the_ceiling() -> Duration {
    #[cfg(feature = "test-only-switches")]
    if let Some(text) = crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::text(OPEN_MERGE_CEILING_VARIABLE)
        && let Ok(milliseconds) = text.parse::<u64>()
        && milliseconds > 0
    {
        return Duration::from_millis(milliseconds);
    }
    return MERGE_LOCK_CEILING;
}

/// What:
///  Wait while another merge is open in this checkout,
///  telling `out` what is waited for.
/// Why:
///   A merge that is open may conclude by itself,
///  and then this command runs on the checkout that merge leaves.
///  The watch comes before the first look,
///  so a merge that concludes between the look and the wait is seen as an event,
///  and the first line comes at once,
///  because the person typed a merge and has to be able to tell a queued command from a hung one.
///  What the lines say becomes of the command is `what`'s,
///  because nothing of a command the wrapper passes to Git is saved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const waited = waitWhileAMergeIsOpen({ what, session, gitDir, stderr });
/// ```
pub(crate) fn wait_while_a_merge_is_open<W: Write + ?Sized>(
    what: WhatTheWaitIsFor<'_>,
    session: &Session,
    git_dir: &Path,
    out: &mut W,
) -> OpenMergeWait {
    return wait_while_a_merge_is_open_within(
        what,
        session,
        git_dir,
        the_ceiling(),
        Cadence::from_environment(
            crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::NOTICE_INTERVAL_VARIABLE,
        ),
        out,
        &Watch::on,
    );
}

/// `wait_while_a_merge_is_open` over `ceiling`,
/// with the function that sets a watch on the Git directory,
/// so a control can hand it none and state its own bound.
pub(crate) fn wait_while_a_merge_is_open_within<W: Write + ?Sized>(
    what: WhatTheWaitIsFor<'_>,
    session: &Session,
    git_dir: &Path,
    ceiling: Duration,
    cadence: Cadence,
    out: &mut W,
    set_watch: &dyn Fn(&Path) -> Option<Watch>,
) -> OpenMergeWait {
    let mut watch: Option<Watch> = set_watch(git_dir);
    let began: Instant = Instant::now();
    let mut ticker: Ticker = Ticker::announced_at_start(cadence);
    let mut held: bool = false;
    let mut announced: bool = false;
    loop {
        // The look between two notices costs two metadata reads: the names and the paths are read only when a line is due,
        //  so a watch that cannot be set polls without starting Git twice for every pause.
        if !a_merge_is_open_in(git_dir) {
            return if held {
                OpenMergeWait::Concluded(began.elapsed())
            } else {
                OpenMergeWait::None
            };
        }
        held = true;
        let elapsed: Duration = began.elapsed();
        let due: bool = !announced || ticker.due(elapsed);
        if due || elapsed >= ceiling {
            let Some(open) = an_open_merge(session, git_dir) else {
                continue;
            };
            if due {
                // A closed terminal is not a reason to stop the command the person asked for.
                let _noted = out.write_all(
                    waits_for_the_open_merge(what, &open, elapsed, ceiling, !announced).as_bytes(),
                );
                announced = true;
            }
            // The owner, 2026-11-03: "nothing should ever wait forever or indefinitely". At the bound the wait names the
            //  merge that is still open and ends; a merge this wrapper made saves itself instead of failing, and a
            //  command it passes to Git goes there as it was typed.
            if elapsed >= ceiling {
                let _noted = out
                    .write_all(the_open_merge_outlasted_the_wait(what, &open, elapsed).as_bytes());
                return OpenMergeWait::StillOpen {
                    open,
                    waited: elapsed,
                };
            }
        }
        let pause: Duration = ticker
            .next_in(elapsed)
            .min(ceiling.saturating_sub(elapsed))
            .max(Duration::from_millis(1));
        match watch.as_ref() {
            Some(active) => {
                if !active.wait(pause, std::ffi::OsStr::new(MERGE_HEAD)) {
                    // The watch ended with its directory: the ended watch is dropped first, because a new one may need the
                    //  descriptor and the quota it holds, then the state is looked at again with a new watch set.
                    drop(watch.take());
                    watch = set_watch(git_dir);
                }
            }
            None => std::thread::sleep(pause.min(POLL_PAUSE)),
        }
    }
}

/// The controls of this wait stay out of the release executable.
#[cfg(test)]
#[path = "merge_isolation_open_merge_tests.rs"]
mod tests;
