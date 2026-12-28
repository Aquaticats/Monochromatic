//! What:
//!  The bounded wait a merge makes for another merge installing in this worktree:
//!  the holder it reads,
//!  the notices it prints,
//!  its ceiling,
//!  and the switch a control shortens that ceiling with.
//! Why:
//!  `merge_install_guard.rs` holds the mark itself and stays inside the code-line limit;
//!  the wait reads the mark and watches its file,
//!  so it lives in a file of its own that imports the mark and is imported by no one in this folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const waited = await waitForTheInstallingMerge(gitDir, stderr);
//! ```

/// The mark itself,
/// its path and its holder reader.
use super::merge_install_guard::{
    GuardWait,
    install_guard_holder,
    install_guard_path,
};
/// The owner record a waiting command names.
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::TransactionOwner;
/// The inotify watch on the mark's folder,
/// so a release ends the wait at once.
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::watching_the_lock_folder::{
    POLL_PAUSE,
    Watch,
};
/// The furthest a merge waits for the mark,
/// whose measurement and reason are `wait_ceilings.rs`.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::MERGE_LOCK_CEILING;
/// The ending a round takes when another merge released the worktree while it waited.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::{
    Bail,
    refused,
};
/// The fail-closed recovery failure.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::RecoveryError;
/// When a wait's notices are due,
/// and the ticker that decides it from elapsed time alone.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_notice_clock::{
    Cadence,
    Ticker,
};
/// Writing the lines a person reads.
use std::io::Write;
/// `Path` and `PathBuf` are borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};
/// Time spans and the monotonic clock.
use std::time::{
    Duration,
    Instant,
};

/// What:
///  The variable a control sets to shorten this wait,
///  in whole milliseconds.
/// Why:
///  A control of the save that a merge held behind an install takes must reach that bound,
///  and waiting the shipping minute for it would add a minute to every run of it.
///  Production reads `MERGE_LOCK_CEILING`;
///  a build without the `test-only-switches` feature answers nothing here,
///  so no release holds the read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INSTALL_CEILING_VARIABLE = 'CLI_GIT_TEST_ONLY_MERGE_INSTALL_CEILING_MS';
/// ```
#[cfg(feature = "test-only-switches")]
const INSTALL_CEILING_VARIABLE: &str = "CLI_GIT_TEST_ONLY_MERGE_INSTALL_CEILING_MS";

/// What:
///  The ceiling this wait runs on:
///  the merge's own `MERGE_LOCK_CEILING`,
///  or the value a control states.
/// Why:
///  A control of the save that a held merge takes reaches the bound in a moment instead of a minute,
///  and production reads the constant whose measurement and reason are `longest_waits.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theCeiling = () => shortened(INSTALL_CEILING_VARIABLE) ?? MERGE_LOCK_CEILING;
/// ```
pub(crate) fn the_ceiling() -> Duration {
    #[cfg(feature = "test-only-switches")]
    if let Some(text) = crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::text(INSTALL_CEILING_VARIABLE)
        && let Ok(milliseconds) = text.parse::<u64>()
        && milliseconds > 0
    {
        return Duration::from_millis(milliseconds);
    }
    return MERGE_LOCK_CEILING;
}

/// What:
///  Wait,
///  bounded,
/// for the merge that is installing in this worktree,
/// saying what is waited for and who holds it.
/// Why:
///   A second merge cannot install beside the first without leaving an index neither command can explain,
///   so it waits for the first,
///   and the wait is bounded because a merge can stop for good:
///   at the ceiling this command saves its own merge on a side ref,
///   which is the answer the package already gives a merge that cannot install now.
///  The wait is one look when no merge is installing,
/// which is every command that is not contending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await waitForTheInstallingMerge(gitDir, stderr); // 'free' | 'released-after-ms' | 'still-held-after-ms'
/// ```
pub(crate) fn wait_for_the_installing_merge<W: Write + ?Sized>(
    git_dir: &Path,
    out: &mut W,
) -> Result<GuardWait, RecoveryError> {
    return wait_within(
        git_dir,
        the_ceiling(),
        Cadence::from_environment(
            crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::NOTICE_INTERVAL_VARIABLE,
        ),
        out,
    );
}

/// What:
///  The wait for `ceiling`,
/// over the mark's file,
/// with the notices of `cadence`.
/// Why:
///   A control reaches the ceiling in a moment with a short one,
/// and production names the shipping ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitWithin(gitDir, ceiling, cadence, stderr)
/// ```
pub(crate) fn wait_within<W: Write + ?Sized>(
    git_dir: &Path,
    ceiling: Duration,
    cadence: Cadence,
    out: &mut W,
) -> Result<GuardWait, RecoveryError> {
    let path: PathBuf = install_guard_path(git_dir);
    let Some(first) = install_guard_holder(git_dir)? else {
        return Ok(GuardWait::Free);
    };
    // The watch is set before the first look at the holder's state, so a release between them is an event and not a
    //  sleep to the next pause.
    let mut watch: Option<Watch> = path.parent().and_then(Watch::on);
    let file_name: std::ffi::OsString = path
        .file_name()
        .map(std::ffi::OsStr::to_os_string)
        .unwrap_or_default();
    let mut holder: TransactionOwner = first;
    let began: Instant = Instant::now();
    let mut ticker: Ticker = Ticker::announced_at_start(cadence);
    let mut announced: bool = false;
    loop {
        // The holder is read again only from the second look on: the first look is the one that found it above, and a
        //  read of a live merge every pause would cost a process-table probe for nothing.
        if announced {
            match install_guard_holder(git_dir)? {
                Some(found) => holder = found,
                None => return Ok(GuardWait::Released(began.elapsed())),
            }
        }
        let elapsed: Duration = began.elapsed();
        let due: bool = !announced || ticker.due(elapsed) || elapsed >= ceiling;
        if due {
            let line: String = match elapsed >= ceiling {
                true => ceiling_line(path.as_path(), holder.owner_pid, elapsed),
                false => notice_line(
                    path.as_path(),
                    holder.owner_pid,
                    elapsed,
                    ceiling,
                    !announced,
                ),
            };
            announced = true;
            // A closed terminal is not a reason to stop the command the person asked for.
            let _noted = out.write_all(line.as_bytes());
            let _flushed = out.flush();
        }
        if elapsed >= ceiling {
            return Ok(GuardWait::StillHeld(elapsed));
        }
        let pause: Duration = ticker
            .next_in(elapsed)
            .min(ceiling.saturating_sub(elapsed))
            .max(Duration::from_millis(1));
        match watch.as_ref() {
            Some(active) => {
                if !active.wait(pause, file_name.as_os_str()) {
                    drop(watch.take());
                    watch = path.parent().and_then(Watch::on);
                }
            }
            None => std::thread::sleep(pause.min(POLL_PAUSE)),
        }
    }
}

/// What:
///  The line that says what this command waits for,
/// who holds it,
/// and how the wait ends.
/// Why:
///   The owner's rule for a bounded wait is one line naming the blocker,
///  and this wait is short in every ordinary case,
///  so the line says the merge it waits for is another command's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: still waiting for the merge installing here (process ${pid}) after ${s} seconds ...`
/// ```
fn notice_line(
    path: &Path,
    holder_pid: i64,
    waited: Duration,
    ceiling: Duration,
    first: bool,
) -> String {
    let spelled: String = match first {
        true => format!(
            "is installing its result in this worktree (process {holder_pid}, {})",
            path.display()
        ),
        false => format!(
            "is still installing its result in this worktree (process {holder_pid}, {})",
            path.display()
        ),
    };
    return format!(
        "monochromatic-git-policy-cli: still waiting for the merge that {spelled} for {} seconds; one merge installs in a worktree at a time, so this merge has changed nothing yet. It waits at most {} seconds and then saves itself on a ref of its own for the next command in this worktree to finish.\n",
        waited.as_secs(),
        ceiling.as_secs()
    );
}

/// What:
///  The line a wait at its ceiling ends with.
/// Why:
///   It says what the command does next,
///  so a merge the person typed learns where its result went.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: the merge installing here (process ${pid}, ${path}) was still running after ${s} seconds, so this merge stops waiting ...`
/// ```
fn ceiling_line(
    path: &Path,
    holder_pid: i64,
    waited: Duration,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: the merge installing here (process {holder_pid}, {}) was still running {} seconds after this merge began to wait for it, so this merge stops waiting and saves itself on a ref of its own for the next command in this worktree to finish; nothing was changed and nothing of yours is lost.\n",
        path.display(),
        waited.as_secs()
    );
}

/// What:
///  Wait for any merge installing in this worktree before a round reads the branch.
/// Why:
///   A merge that waited for another install must compute its merge on the branch that install left,
///   so a mark that was released inside the wait sends the round round again with its reason,
///   and a mark still held at the ceiling lets the round compute its merge,
///   whose own take of the mark then saves it beside the checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function waitForAnInstallBeforeTheRound(gitDir): Promise<void>; // throws Bail.Again when released
/// ```
pub(crate) fn wait_for_an_install_before_the_round(git_dir: &Path) -> Result<(), Bail> {
    return match wait_for_the_installing_merge(git_dir, &mut std::io::stderr()) {
        Err(error) => Err(refused(
            2,
            format!("monochromatic-git-policy-cli: git merge: {error}\n"),
        )),
        Ok(GuardWait::Released(_)) => Err(Bail::Again(String::from(
            "a merge finished its install in this worktree while this merge waited for it",
        ))),
        Ok(GuardWait::Free | GuardWait::StillHeld(_)) => Ok(()),
    };
}
