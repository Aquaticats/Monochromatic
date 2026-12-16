//! What:
//!  The one mark of a merge installing in a worktree:
//!  the file a merge holds from before it writes its record until its checkout update is whole,
//!  the bounded wait a second merge makes for it,
//!  and the clearing of a mark a killed merge left.
//! Why:
//!  Two merges in one worktree each move the index with `git merge --ff-only`,
//!  and two such updates at once can leave the index holding one merge's tree while `HEAD` names the other's
//!  (issue 6983).
//!  A lock is the smallest answer for the one step that cannot be shared,
//!  so it covers one worktree's install and nothing else,
//!  and it is taken with `O_EXCL`,
//!  which is atomic on every filesystem this program runs on.
//!  Its owner is the same owner record a merge's intent record carries,
//!  so recovery's own liveness rule tells a mark whose merge died from one whose merge still runs;
//!  a dead owner's mark is cleared by the next command,
//!  and a merge that still meets a live mark at its bound saves itself on a side ref
//!  (`SPEC.md`,
//!  "Merges and commits never fail").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const guard = await takeInstallGuard({ gitDir, owner }); // O_EXCL of <gitDir>/<merge folder>/.installing
//! ```

/// Diagnostics for the log.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// The intent record's directory,
/// which holds the mark beside the records it belongs to.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::intent_directory;
/// Whether the owner record of a mark still names a live process,
/// by the same rule recovery applies to a merge record.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::owner_liveness_of;
/// Exclusive,
/// synced,
/// private files and directories.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file_unsynced;
/// The fail-closed recovery failure.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::{
    RecoveryError,
    io_failure,
};
/// The plain-file reader,
/// so a named pipe at the mark's name cannot hold a command.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
};
/// The owner of one merge,
/// its record text,
/// and the liveness rule that decides whether a later command may touch its work.
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::{
    OwnerLiveness,
    TransactionOwner,
    encode_transaction_owner,
    parse_transaction_owner,
};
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

/// The name of the file inside the intent directory that says a merge is installing here.
///  It does not end in `.json`,
/// so no reader of records takes it for one.
pub(crate) const INSTALL_GUARD_FILE_NAME: &str = ".installing";

/// How many times a take tries after it found a mark whose owner is gone and removed it.
const TAKE_ATTEMPTS: usize = 8;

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

/// The path of a worktree's install mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(intentDirectory(gitDir), '.installing')
/// ```
pub(crate) fn install_guard_path(git_dir: &Path) -> PathBuf {
    return intent_directory(git_dir).join(INSTALL_GUARD_FILE_NAME);
}

/// What:
///  The mark of the install this command holds,
/// which goes when the command's install ends,
/// however it ends.
/// Why:
///   A drop runs on every return and on an unwound panic,
/// so a failure of the install does not leave the worktree's mark behind;
///  a process killed outright is the one case drop cannot cover,
/// and its owner is provably gone then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class InstallGuard { dispose() { removeSync(this.path, { force: true }); } }
/// ```
#[derive(Debug)]
pub(crate) struct InstallGuard {
    /// The file this command created.
    path: PathBuf,
}

impl Drop for InstallGuard {
    /// Remove the mark this command created.
    ///  A mark that cannot be removed is left with its dead owner,
    /// which the next command clears.
    fn drop(&mut self) {
        match std::fs::remove_file(self.path.as_path()) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => debug(
                "mergeInstallGuard",
                format!(
                    "the install mark {} could not be removed: {error}",
                    self.path.display()
                )
                .as_str(),
            ),
        }
    }
}

/// What a take came of.
///  A caller must tell "the install is mine" from "another merge holds it":
/// the first goes on,
/// and the second saves its merge beside the checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TakeOutcome = { took: InstallGuard } | { heldBy: number };
/// ```
pub(crate) enum TakeOutcome {
    /// This command holds the mark.
    Took(InstallGuard),
    /// Another merge holds it,
    /// and its owner is alive.
    HeldBy(i64),
}

/// What a wait for the worktree's mark came of.
///  A wait that ended with the mark gone is not the same as one that ended at its ceiling:
/// the first means another merge installed,
/// so this round is computed again on the branch it left,
/// and the second means this merge saves itself for the next command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuardWait = 'free' | { releasedAfterMs: number } | { stillHeldAfterMs: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GuardWait {
    /// No merge was installing here.
    Free,
    /// Another merge installed and released the worktree.
    Released(
        /// How long the wait lasted.
        Duration,
    ),
    /// A merge still held the worktree at the ceiling.
    StillHeld(
        /// How long the wait lasted.
        Duration,
    ),
}

/// What:
///  The owner the worktree's mark names,
///  or nothing when no merge is installing here.
/// Why:
///   The reading is the take's and the wait's;
/// both tell a live merge from a dead one by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function installGuardHolder(gitDir): Promise<TransactionOwner | undefined>;
/// ```
fn install_guard_holder(git_dir: &Path) -> Result<Option<TransactionOwner>, RecoveryError> {
    let path: PathBuf = install_guard_path(git_dir);
    let bytes: Vec<u8> = match read_plain_file(path.as_path(), SMALL_FILE_LIMIT) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(io_failure("reading", path.as_path(), &error)),
    };
    return match parse_transaction_owner(bytes.as_slice()) {
        Some(owner) => Ok(Some(owner)),
        None => Err(RecoveryError(format!(
            "The mark of an installing merge {} is malformed. It was left in place; if no merge is running in this worktree, \
             remove it and run the command again.",
            path.display()
        ))),
    };
}

/// What:
///  Whether the owner of the worktree's mark is alive,
/// as recovery decides it for a record.
/// Why:
///   One rule for both:
/// a mark whose owner runs is never touched,
/// and one whose owner is gone is cleared by the next command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ownerLivenessOf(owner, installGuardPath(gitDir))
/// ```
fn owner_liveness(
    owner: &TransactionOwner,
    git_dir: &Path,
) -> Result<OwnerLiveness, RecoveryError> {
    let path: PathBuf = install_guard_path(git_dir);
    return owner_liveness_of(owner, path.as_path());
}

/// What:
///  Take the worktree's mark for this command,
/// waiting for nothing.
/// Why:
///  The install's own entry point takes the mark where it decides to write,
/// so a command that arrives while another merge installs never begins a second install;
/// it reads what the mark says and saves its merge beside the checkout.
///  The mark is published whole without a sync:
///  a process killed before it is published leaves no mark,
///  a power loss loses a mark whose merge is gone too,
///  and a mark that survives a kill names a dead owner the next command clears.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const taken = await takeInstallGuard({ gitDir, owner });
/// ```
pub(crate) fn take_install_guard(
    git_dir: &Path,
    owner: &TransactionOwner,
) -> Result<TakeOutcome, RecoveryError> {
    let directory: PathBuf = intent_directory(git_dir);
    if let Err(error) = create_private_directory(directory.as_path())
        && error.kind() != std::io::ErrorKind::AlreadyExists
    {
        return Err(io_failure("creating", directory.as_path(), &error));
    }
    let path: PathBuf = install_guard_path(git_dir);
    for _attempt in 0..TAKE_ATTEMPTS {
        match write_private_file_unsynced(
            path.as_path(),
            encode_transaction_owner(owner).as_bytes(),
        ) {
            Ok(()) => {
                return Ok(TakeOutcome::Took(InstallGuard {
                    path,
                }));
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(io_failure("writing", path.as_path(), &error)),
        }
        let Some(holder) = install_guard_holder(git_dir)? else {
            continue;
        };
        match owner_liveness(&holder, git_dir)? {
            OwnerLiveness::Alive => return Ok(TakeOutcome::HeldBy(holder.owner_pid)),
            // A mark a killed merge left holds nothing: the merge that wrote it is found by its own record, and
            //  recovery settles that; the mark is only the name of an install that nothing runs any more.
            OwnerLiveness::Dead => clear_install_guard(git_dir)?,
        }
    }
    return Err(RecoveryError(format!(
        "the mark of an installing merge {} could not be taken: another merge's mark stayed there through {TAKE_ATTEMPTS} looks",
        path.display()
    )));
}

/// What:
///  The process number a live install mark names,
///  or nothing when no mark stands.
/// Why:
///   A waiter that ends at its ceiling names the process that still holds the mark,
///  which may differ from the one it first saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pid = installGuardHolderPid(gitDir);
/// ```
pub(crate) fn install_guard_holder_pid(git_dir: &Path) -> Option<i64> {
    return install_guard_holder(git_dir)
        .ok()
        .flatten()
        .map(|owner| return owner.owner_pid);
}

/// What:
///  Whether a mark stands whose owner is gone.
/// Why:
///  A merge killed between taking the mark and writing its record leaves a mark no record names,
///  so the walk over records would never look at it and every command would wait for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const dead = await installGuardOwnerGone(gitDir);
/// ```
pub(crate) fn a_dead_install_guard(git_dir: &Path) -> Result<bool, RecoveryError> {
    let Some(holder) = install_guard_holder(git_dir)? else {
        return Ok(false);
    };
    return Ok(owner_liveness(&holder, git_dir)? == OwnerLiveness::Dead);
}

/// What:
///  Remove the worktree's mark.
/// Why:
///  A dead merge's mark is the one thing a later command may remove,
///  and it does so on the same proof recovery uses;
///  a successful removal is not synced,
/// because a mark that a power loss brings back is cleared again by the next command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rm(installGuardPath(gitDir), { force: true });
/// ```
pub(crate) fn clear_install_guard(git_dir: &Path) -> Result<(), RecoveryError> {
    let path: PathBuf = install_guard_path(git_dir);
    return match std::fs::remove_file(path.as_path()) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(io_failure("removing", path.as_path(), &error)),
    };
}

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
fn the_ceiling() -> Duration {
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

/// The mark's controls stay out of the release executable.
#[cfg(test)]
#[path = "merge_install_guard_tests.rs"]
mod tests;
