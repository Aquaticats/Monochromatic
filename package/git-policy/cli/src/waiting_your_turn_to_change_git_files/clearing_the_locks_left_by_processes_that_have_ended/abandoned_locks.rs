//! What:
//!  The pass a command makes over its repository's lock files:
//!  every lock file of the worktree's Git directory,
//!  of the common Git directory and of every linked worktree,
//!  judged by one proof,
//!  with the ones whose holder is proven gone removed.
//! Why:
//!  A killed command can leave any of Git's locks behind:
//!  the index lock,
//!  the lock of `HEAD`,
//!  the shallow file,
//!  a reference or the list of the reftable backend's tables.
//!  The command that meets one of them must not wait a minute for a process that will never let go,
//!  and must not fail for something the wrapper can prove.
//!  So the pass is one walk and one proof,
//! and it names every lock it removed;
//!  a lock it cannot prove keeps the bounded wait and the report it always had.
//!  The walk reads directory entries by their own file type,
//!  so a symbolic link is never followed,
//!  and it skips the folders that hold no lock of the worktree's state:
//!  the object store,
//!  whose files are a pack writer's own,
//!  the logs,
//!  Git's rerere cache,
//!  which keeps the images of a conflict's recorded resolution,
//!  this repository's own folder of records and its queue of work,
//!  and the common Git directory's copies of displaced Cargo locks.
//!  The pass runs from the wrapper's own process before the command reaches Git,
//!  and from the commit service before its landing waits for an index lock,
//!  so the next command of any kind meets a clear repository.
//!  The records of the processes this repository's commands started are read once for the whole
//!  pass (`RecordedHolders`),
//!  and every lock and every standing line is judged against that one picture,
//!  so a start costs what one reading of that folder lists and not once per lock file a repository keeps.
//!  That reading is a bounded window of the folder's names,
//!  and the sweep at the end of the pass removes the records of gone holders the window listed,
//!  so successive passes walk the whole folder and a folder a broken command filled shrinks one window per pass
//!  (issue 6923).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = clearAbandonedLocks(roots); stderr.write(outcome.notice());
//! ```

/// The common Git directory that holds the records of the processes started here.
use crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::common_directory_of_a_git_directory::common_directory_of;
/// The proof and the removal of one lock.
use crate::waiting_your_turn_to_change_git_files::clearing_the_locks_left_by_processes_that_have_ended::abandoned_lock_proving as proving;
/// The words for what a clearance proved and what a standing lock is.
use crate::waiting_your_turn_to_change_git_files::clearing_the_locks_left_by_processes_that_have_ended::abandoned_lock_words::{
    clearance_line,
    standing_lock_line_against,
};
/// The read of the records,
/// for the judgement of every lock and the sweep that keeps only the ones that explain a lock.
use crate::waiting_your_turn_to_change_git_files::clearing_the_locks_left_by_processes_that_have_ended::lock_holder_record_reads::RecordedHolders;
/// The records themselves:
/// the repository this command works in,
/// and the account of this process.
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::{
    record_this_process,
    remember_repository,
    the_self_record_is_this_processs,
};
/// The names a lock and its PID file have,
/// the number a PID file names,
/// and where that file sits.
use crate::running_the_real_git_program::clearing_leftover_reference_locks::stale_ref_lock_names::{
    is_a_lock_name,
    pid_file_beside,
    pid_named_by,
};
/// The Git directory a working directory belongs to.
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::git_folder_roots::git_directory_of;
/// `Path` and `PathBuf` are borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// How deep below a Git directory the walk looks,
/// which reaches every reference and every linked worktree's own directory.
const MOST_DEPTH: usize = 8;

/// How many directory entries one walk reads,
/// so a Git directory a program filled cannot hold a command.
const MOST_ENTRIES: usize = 8192;

/// The folders of a Git directory that hold no lock of the worktree's state:
/// the object store,
/// whose `*.lock` files are a pack writer's own temporary names,
/// the logs,
/// which hold no lock at all,
/// Git's rerere cache,
/// whose files are the recorded `preimage`,
/// `postimage` and `thisimage` of a conflict and never a lock,
/// and the wrapper's own folder of records,
/// which holds the records of the processes started here and no lock.
const SKIPPED_FOLDERS: &[&str] = &["objects", "logs", "rr-cache", crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::HOLDER_FOLDER];

// Discarded files, ignored-file copy records and jobs are the wrapper's private data.
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::where_discarded_copies_live::SAVED_DIRECTORY;
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::{
    DATA_FOLDER,
    WORKTREE_COPY_RECORD_FOLDER,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::WORK_DIRECTORY;

/// The package repair keeps copies directly under the common Git directory.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_lock_names::DISPLACED_DIRECTORY;

/// The folder of the common Git directory that holds each linked worktree's own administrative directory.
const LINKED_WORKTREES_FOLDER: &str = "worktrees";

/// The name Git gives the index lock that a status asks for only when optional locks are enabled.
const INDEX_LOCK_FILE: &str = "index.lock";

/// Match a data path with either name of this program's folder.
/// Both can exist at once.
/// Looking at the spelling avoids opening either folder.
fn is_data_path(
    relative: &Path,
    current: &str,
) -> bool {
    let path = Path::new(current);
    if relative == path {
        return true;
    }
    let (Ok(earlier), Ok(now)) = (
        relative.strip_prefix(DATA_FOLDER.earlier),
        path.strip_prefix(DATA_FOLDER.current),
    ) else {
        return false;
    };
    return earlier == now;
}

/// A saved file can end in `.lock` and even have a matching PID file beside it.
/// Only the exact copy and queue roots are private.
/// When the common directory leads through `worktrees/<id>`,
/// the worktree's queue lives below its own Git directory.
fn is_copy_storage_or_job_queue(relative: &Path) -> bool {
    if relative == Path::new(WORKTREE_COPY_RECORD_FOLDER.current)
        || relative == Path::new(WORKTREE_COPY_RECORD_FOLDER.earlier)
        || is_data_path(relative, SAVED_DIRECTORY)
    {
        return true;
    }
    if let Ok(linked) = relative.strip_prefix(LINKED_WORKTREES_FOLDER) {
        let mut components = linked.components();
        let _worktree = components.next();
        return is_data_path(components.as_path(), WORK_DIRECTORY);
    }
    return is_data_path(relative, WORK_DIRECTORY);
}

/// What:
///  What one pass removed.
/// Why:
///  The caller writes one line per removal,
///  and the records are swept against the numbers that still stand beside a lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Outcome = { cleared: Clearance[]; standing: string[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Outcome {
    /// Every lock the pass removed.
    pub cleared: Vec<proving::Clearance>,
    /// Every lock file that stood when the pass ended,
    ///  which is what the records of the processes started here are swept against.
    pub standing: Vec<PathBuf>,
    /// One line per standing lock that cannot release itself,
    ///  that no record explains,
    ///  and whose PID file does not name a live process called like Git.
    pub unexplained: Vec<String>,
}

impl Outcome {
    /// What:
    ///  The lines the person reads,
    ///  one per lock that was removed,
    ///  and nothing when none was.
    /// Why:
    ///  A command that removed nothing says nothing,
    ///  so a healthy command prints no line about locks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// outcome.cleared.map(clearanceLine).join('')
    /// ```
    pub fn notice(&self) -> String {
        let mut lines: String = String::new();
        for clearance in &self.cleared {
            lines.push_str(clearance_line(clearance).as_str());
        }
        for line in &self.unexplained {
            lines.push_str(line.as_str());
        }
        return lines;
    }

    /// Whether any lock was removed.
    pub fn cleared_any(&self) -> bool {
        return !self.cleared.is_empty();
    }
}

/// What:
///  The lock files one walk found,
///  and whether the walk saw every file of the Git directories it searched.
/// Why:
///  A pass reads the locks the walk found,
///  and this answer says how much of the Git directory that is:
///  a directory at the depth bound,
///  one whose entries ran past the entry bound,
///  one this account may not read and one entry whose own type cannot be read each leave it false.
///  The sweep of the records no longer asks it:
///  a walk that stopped at `MOST_ENTRIES` entries kept every record standing in a Git directory of this checkout's
///  size,
///  so the folder grew without bound (issue 6923),
///  and the sweep now decides from the records and the locks that still stand alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Walked = { locks: string[]; complete: boolean };
/// ```
pub struct Walked {
    /// Every lock file the walk found,
    ///  in path order.
    pub locks: Vec<PathBuf>,
    /// Whether every directory the walk reached was searched to its end.
    pub complete: bool,
}

/// What:
///  Search the Git directories `roots` for lock files,
///  and say whether the search was whole.
/// Why:
///  A directory at the depth bound,
///  one whose entries ran past the entry bound,
///  and one that could not be read are three ways to miss a lock,
///  and each leaves `complete` false.
///  Outside `refs`,
///  the storage folders of `SKIPPED_FOLDERS` hold no lock of the worktree's state,
///  and a walk that descends into them pays for what a start costs.
///  The rerere cache holds one folder per recorded conflict,
///  and the wrapper's record folder holds a record per process a command started,
///  so a start listed 4,094 entries under `.git/rr-cache`
///  and 3,432 of a folder of 1,756,015 records (issue 6923).
///  Git takes the rerere lock beside `MERGE_RR` at the top of the Git directory,
///  which this walk reaches,
///  and the record folder is the wrapper's and holds no lock ever.
///  The common Git directory's `worktrees` folder holds every linked worktree's registration,
///  and a command of the main checkout or of one linked worktree needs none of another worktree's state,
///  so the walk skips that folder whole;
///  a command in a linked worktree passes its own administrative directory as its own root,
///  where its own locks are found and no sibling's (issue 7028).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function walked(roots: string[]): Walked;
/// ```
pub fn walked(roots: &[PathBuf]) -> Walked {
    let mut found: Vec<PathBuf> = Vec::new();
    let mut complete: bool = true;
    let mut seen: usize = 0;
    for root in roots {
        let mut pending = vec![(root.clone(), 0_usize, false)];
        while let Some((directory, depth, in_refs)) = pending.pop() {
            let Ok(entries) = std::fs::read_dir(directory.as_path()) else {
                // A directory this account may not read may hold a lock.
                complete = false;
                continue;
            };
            for entry in entries.flatten() {
                seen += 1;
                if seen > MOST_ENTRIES {
                    complete = false;
                    break;
                }
                let Ok(kind) = entry.file_type() else {
                    complete = false;
                    continue;
                };
                if kind.is_dir() {
                    let name = entry.file_name();
                    let child = entry.path();
                    // A branch or tag may contain any of these folder names.
                    // A worktree registration under the common Git directory is another worktree's state,
                    // which its own command meets and this walk reads none of (issue 7028).
                    if !in_refs
                        && (SKIPPED_FOLDERS.contains(&name.to_string_lossy().as_ref())
                            || (depth == 0 && name == LINKED_WORKTREES_FOLDER)
                            || child
                                .strip_prefix(root)
                                .is_ok_and(is_copy_storage_or_job_queue)
                            || (depth == 0 && name == DISPLACED_DIRECTORY))
                    {
                        continue;
                    }
                    if depth < MOST_DEPTH {
                        pending.push((child, depth + 1, in_refs || name == "refs"));
                    } else {
                        // Deeper than this walk goes: what it holds is a lock no sweep may call litter.
                        complete = false;
                    }
                    continue;
                }
                if kind.is_file() && is_a_lock_name(entry.file_name().to_string_lossy().as_ref()) {
                    found.push(entry.path());
                }
            }
        }
    }
    found.sort();
    found.dedup();
    return Walked {
        locks: found,
        complete,
    };
}

/// What:
///  Whether a lock file stands where the command that made this pass will meet it.
/// Why:
///  A command meets the locks of the Git directory of the worktree it runs in and of the shared common directory;
///  a linked worktree's own administrative directory is that worktree's state,
///  which its own commands meet and no other worktree's command waits for.
///  A lock in another worktree's registration is read by no walk of this command at all (issue 7028),
///  and a lock path of another worktree that reaches this judgement is named only to the commands that run there:
///  an add printed a standing line about another add's `index.lock` in the gate on `0.6.1-alpha.34`,
///  where its own worktree's command had nothing to do with that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// standsInTheWay('/r/.git/worktrees/held/index.lock', '/r/.git', '/r/.git'); // false
/// ```
fn stands_in_the_way(
    lock: &Path,
    git_dir: &Path,
    common_dir: &Path,
) -> bool {
    if !lock.starts_with(common_dir.join(LINKED_WORKTREES_FOLDER).as_path()) {
        return true;
    }
    // A linked worktree's own administrative directory is its own state: this command meets it only when it runs there.
    return git_dir.as_os_str() != common_dir.as_os_str() && lock.starts_with(git_dir);
}

/// What:
///  Judge the lock files `candidates` of the Git directory `first`,
///  remove the ones whose holder is proven gone,
///  and sweep the one window of records this pass read when `sweep_records` is true.
/// Why:
///  A full walk and a pass over one command's own optional index lock share the same proof
///  and the same standing lines,
///  so both call this one loop and cannot diverge.
///  Only a full pass knows every standing lock of the Git directories and may sweep the record folder;
///  a pass that saw one index lock alone must leave every record in place,
///  because a record naming a dead holder can still be the proof a standing lock of another name needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearLocksAgainstRecords(first: string, commonDir: string, candidates: string[], sweepRecords: boolean): Outcome;
/// ```
fn clear_locks_against_records(
    first: &Path,
    common_dir: &Path,
    candidates: Vec<PathBuf>,
    sweep_records: bool,
) -> Outcome {
    let mut outcome: Outcome = Outcome::default();
    // One read of the records serves every lock of this pass, so a Git start costs what one window of the folder of
    //  records lists and not once per lock file a repository keeps.
    let records: RecordedHolders = if candidates.is_empty() {
        RecordedHolders::for_cleanup_only(common_dir)
    } else {
        RecordedHolders::read(common_dir)
    };
    for lock in &candidates {
        match proving::clear_one_against(lock.as_path(), &records) {
            Some(clearance) => outcome.cleared.push(clearance),
            None => {
                // A lock whose holder looks gone and whose number no record explains is the one a person must hear about:
                //  it cannot release itself, and nothing here may remove it.
                //  Words stay where the person is: a lock of another linked worktree's own state is that worktree's,
                //  and a command of this one neither waits for it nor reports it.
                if stands_in_the_way(lock.as_path(), first, common_dir)
                    && let Some(line) = standing_lock_line_against(lock.as_path(), &records)
                {
                    outcome.unexplained.push(line);
                }
                outcome.standing.push(lock.clone());
            }
        }
    }
    // The records are swept against the locks that still stand, so a record that can still explain a lock stays and the
    //  litter of finished commands goes.
    //  The sweep asks two questions and no third: does a standing lock of this pass name the number, and is the holder gone
    //  from this boot, this PID namespace and this machine. It asked a third until this round, whether the walk reached its
    //  last folder, so a walk that stopped at `MOST_ENTRIES` entries swept nothing at all: this checkout's record folder
    //  held 1,756,015 files and no start in it ever swept (issue 6923).
    //  What that question bought is a lock the pass never saw, because the walk stopped at its depth or entry bound, could not
    //  read a folder or could not read one entry's own type: the record that could explain such a lock can now go before any
    //  pass reads it, and that lock keeps the bounded wait and the report it always had, which is what `SPEC.md`
    //  says happens for a lock no record explains ("What cannot be proven, and is therefore kept"). A lock made after this
    //  walk cannot be explained by a record naming a dead number either, because a Git that takes a lock writes its own
    //  number into the PID file, and a PID file left over from an earlier holder (the one case a record would be read for)
    //  is a lock no pass may remove.
    if sweep_records {
        // A full pass saw every lock of the Git directories, so only its standing list decides what records stay.
        records.sweep(standing_lock_pids(outcome.standing.as_slice()).as_slice());
    }
    // The whole answer of this pass, with every removed lock and every standing line in order.
    return outcome;
}

/// What:
///  Judge every lock of the Git directories `roots`,
///  remove the ones whose holder is proven gone,
///  and say what was removed.
/// Why:
///  Every command that may meet a lock calls this once,
///  so the proof,
/// the sequence and the words are one rule everywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearAbandonedLocks(roots: string[]): Outcome;
/// ```
pub fn clear_abandoned_locks(roots: &[PathBuf]) -> Outcome {
    let searched: Walked = walked(roots);
    // A root list with no Git directory has no lock to judge and no record to sweep here.
    let Some(first) = roots.first() else {
        return Outcome::default();
    };
    // The common Git directory supplies the records of every worktree of this repository.
    let common_dir: PathBuf = common_directory_of(first.as_path());
    // The walk's candidates go through the same proof and the full pass sweeps records against every standing lock.
    return clear_locks_against_records(
        first.as_path(),
        common_dir.as_path(),
        searched.locks,
        true,
    );
}

/// What:
///  Judge and clear the one lock a command that takes only Git's optional index lock may meet.
/// Why:
///  `git status` asks for `index.lock` only when optional locks are enabled and goes on without it when it cannot take it.
///  It meets no reference lock,
///  no `HEAD` lock and no other worktree's lock,
///  so looking at its own index lock keeps an abandoned one clearable by the command that would meet it
///  without walking every Git directory or reading a record window when no index lock stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearAbandonedLocksOfTheOptionalIndexLock(gitDir: string): Outcome {
///   const lock = join(gitDir, 'index.lock');
///   if (!existsNoFollow(lock)) return emptyOutcome;
///   return clearLocksAgainstRecords(gitDir, commonDirectoryOf(gitDir), [lock]);
/// }
/// ```
pub(crate) fn clear_abandoned_locks_of_the_optional_index_lock(git_dir: &Path) -> Outcome {
    // The only lock an ordinary status can meet is its own worktree's index lock.
    let lock: PathBuf = git_dir.join(INDEX_LOCK_FILE);
    // A missing lock is the state of every ordinary status and costs one lookup, no record reading and no walk.
    if std::fs::symlink_metadata(lock.as_path()).is_err() {
        return Outcome::default();
    }
    // Linked worktrees share the common Git directory's records, so the proof reads that folder.
    let common_dir: PathBuf = common_directory_of(git_dir);
    // The one candidate is judged by the same proof, and no record is swept because no other standing lock was seen.
    return clear_locks_against_records(git_dir, common_dir.as_path(), vec![lock], false);
}

/// What:
///  Write one pass outcome's lines to `out` and return how many locks it removed.
/// Why:
///  Both the full pass and the optional index lock pass tell the person the same way,
///  and a stream whose reader has gone is not a reason to stop the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tellWhatWasCleared(outcome: Outcome, out: Writable): number {
///   const notice = outcome.notice();
///   if (notice.length > 0) out.write(notice);
///   return outcome.cleared.length;
/// }
/// ```
fn tell_what_was_cleared(
    outcome: Outcome,
    out: &mut dyn std::io::Write,
) -> usize {
    // The lines one removal and one unexplained standing lock each contribute.
    let notice: String = outcome.notice();
    if !notice.is_empty() {
        // A failed write leaves the command to go on; the proof already removed what it removed.
        let written: std::io::Result<()> = out.write_all(notice.as_bytes());
        if written.is_ok() {
            // Flushing is best effort because the stream may already be gone.
            let _flushed = out.flush();
        }
    }
    // The caller counts only locks removed, not standing lines.
    return outcome.cleared.len();
}

/// What:
///  Write the pass's lines to `out` and return how many locks were removed.
/// Why:
///   The commands that meet a lock write what they did to the person's standard error,
///  and a stream whose reader has gone is not a reason to stop the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearAbandonedLocksTelling(roots, stderr): number;
/// ```
pub fn clear_abandoned_locks_telling(
    roots: &[PathBuf],
    out: &mut dyn std::io::Write,
) -> usize {
    // The full walk's outcome is told to the person the one way.
    let outcome: Outcome = clear_abandoned_locks(roots);
    return tell_what_was_cleared(outcome, out);
}

/// What:
///  The numbers that stand beside the locks of one repository now.
/// Why:
///  The sweep keeps every record that can still explain a lock,
///  and removes the records whose commands are over and whose numbers stand beside nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pids = standingLockPids(locks);
/// ```
fn standing_lock_pids(locks: &[PathBuf]) -> Vec<i64> {
    let mut pids: Vec<i64> = Vec::new();
    for lock in locks {
        if let Some(pid) = pid_named_by(proving_pid_file(lock).as_path()) {
            pids.push(i64::from(pid));
        }
    }
    return pids;
}

/// What:
///  The numbers that stand beside any lock of the repository whose common Git directory is `common_dir`,
///  in every worktree.
/// Why:
///  A sweep of the whole record folder serves all of them.
///  A command's pass reads only its own worktree's locks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pids = standingLockPidsOfTheRepository(commonDir);
/// ```
pub(super) fn standing_lock_pids_of_the_repository(common_dir: &Path) -> Vec<i64> {
    // What: `vec![x]` is a list holding one value; `mut` lets it grow.
    // Why:  The walk of the common directory passes over the linked worktrees, so each is a root of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const roots = [commonDir, ...readdirSync(join(commonDir, 'worktrees'))];
    // ```
    let mut roots: Vec<PathBuf> = vec![common_dir.to_path_buf()];
    // What: `if let Ok(..)` runs only when the folder can be listed; `.flatten()` drops the entries that fail.
    // Why:  A repository without linked worktrees has no such folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of readdirSync(folder)) roots.push(join(folder, entry));
    // ```
    if let Ok(linked) = std::fs::read_dir(common_dir.join(LINKED_WORKTREES_FOLDER)) {
        for entry in linked.flatten() {
            roots.push(entry.path());
        }
    }
    return standing_lock_pids(walked(roots.as_slice()).locks.as_slice());
}

/// The PID file Git writes beside one lock.
fn proving_pid_file(lock: &Path) -> PathBuf {
    return pid_file_beside(lock);
}

/// What:
///  The roots a lock pass needs for the worktree whose Git directory is `git_dir`.
/// Why:
///  A caller that knows only its own Git directory still searches the common one,
///  where a linked worktree's locks and the shared references live.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rootsOfGitDirectory(gitDir: string): string[]; // [gitDir, commonDir] when they differ
/// ```
pub fn roots_of_git_directory(git_dir: &Path) -> Vec<PathBuf> {
    let common: PathBuf = common_directory_of(git_dir);
    let mut roots: Vec<PathBuf> = vec![git_dir.to_path_buf()];
    if common != git_dir {
        roots.push(common);
    }
    return roots;
}

/// What:
///  The Git directory of the worktree this command runs in,
///  or nothing outside a repository.
/// Why:
///  Both the full lock pass and the optional index lock pass find their repository the same way,
///  by reading a few small files and never by starting Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gitDirectoryOfThisCommand(env: Environment, start: StartDirectory): string | undefined {
///   const working = start.path() ?? '';
///   const named = last(env.filter(([name]) => name === 'GIT_DIR')).map(([, value]) => join(working, value));
///   return named ?? gitDirectoryOf(working);
/// }
/// ```
fn git_directory_of_this_command(
    environment: &[(std::ffi::OsString, std::ffi::OsString)],
    start: &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory,
) -> Option<PathBuf> {
    let working: PathBuf = start.path().map_or_else(PathBuf::new, Path::to_path_buf);
    // `GIT_DIR` from the environment wins over the working directory's repository.
    let mut named: Option<PathBuf> = None;
    for (name, value) in environment.iter().rev() {
        if name == std::ffi::OsStr::new("GIT_DIR") {
            named = Some(working.join(value));
            break;
        }
    }
    // The named directory stands alone, and otherwise the working directory's repository supplies one.
    let found: Option<PathBuf> = match named {
        Some(directory) => Some(directory),
        None => git_directory_of(working.as_path()),
    };
    return found;
}

/// What:
///  Remember this command's repository and note this process in its record once.
/// Why:
///  A later start of a Git child or a killed command's lock proof reads the record,
///  and a command that runs the pass twice in one process adds no second line of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteThisCommandInTheRepository(commonDir: string): void {
///   rememberRepository(commonDir);
///   if (recordedSelfOnce()) recordThisProcess(commonDir);
/// }
/// ```
fn note_this_command_in_the_repository(common_dir: &Path) {
    remember_repository(common_dir);
    // One record per process: a command that runs the pass twice adds no second self line.
    if the_self_record_is_this_processs() {
        record_this_process(common_dir);
    }
}

/// What:
///  Meet the locks of the repository the working directory is in,
///  before this command reaches Git:
///  remember the repository,
///  note this process in its record,
///  and clear every lock whose holder is proven gone.
/// Why:
///  This is the one place a command that must take a lock passes,
///  so it meets a clear repository,
///  and an abandoned lock is still found by the command it would stop.
///  The Git directory is found by reading a few small files,
/// never by starting Git,
///  and a directory outside any repository costs one failed look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// meetTheLocks(env, start) // GIT_DIR, else the working directory's repository
/// ```
pub fn meet_the_locks_of_the_working_directory(
    environment: &[(std::ffi::OsString, std::ffi::OsString)],
    start: &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory,
) {
    // Outside any repository there is neither a record to write nor a lock to judge.
    let Some(git_dir) = git_directory_of_this_command(environment, start) else {
        return;
    };
    // The common Git directory holds the records for every worktree of this repository.
    let common: PathBuf = common_directory_of(git_dir.as_path());
    // This process is noted before Git can take a lock, so a later command can prove a killed holder gone.
    note_this_command_in_the_repository(common.as_path());
    // Every lock of this worktree and the shared directory is judged and cleared.
    let _cleared: usize = clear_abandoned_locks_telling(
        roots_of_git_directory(git_dir.as_path()).as_slice(),
        &mut std::io::stderr(),
    );
}

/// What:
///  Meet the one optional index lock of the worktree this command runs in,
///  before Git starts:
///  remember the repository,
///  note this process in its record,
///  and clear the index lock when its holder is proven gone.
/// Why:
///  `git status` asks for the index lock only when optional locks are enabled and goes on when it cannot take it,
///  so its start walks no Git directory and reads no record window when no index lock stands.
///  The process still writes its own record,
///  so a status that is killed while holding its optional index lock
///  leaves a lock a later command that must take it can prove abandoned and clear.
///  The full walk stays for every command that must take a lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// meetTheOptionalLocks(env, start) // own record, then only gitDir/index.lock when it stands
/// ```
pub(crate) fn meet_the_optional_locks_of_the_working_directory(
    environment: &[(std::ffi::OsString, std::ffi::OsString)],
    start: &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory,
) {
    // Outside any repository there is no optional index lock to meet.
    let Some(git_dir) = git_directory_of_this_command(environment, start) else {
        return;
    };
    // The common Git directory holds the records for every worktree of this repository.
    let common: PathBuf = common_directory_of(git_dir.as_path());
    // This process is noted before Git can take its optional lock, so a later command can prove a killed holder gone.
    note_this_command_in_the_repository(common.as_path());
    // Only this worktree's index lock is judged, and no record window is read when it does not stand.
    let outcome: Outcome = clear_abandoned_locks_of_the_optional_index_lock(git_dir.as_path());
    // The lines for a cleared or standing index lock go to the person's standard error.
    let _written: usize = tell_what_was_cleared(outcome, &mut std::io::stderr());
}

/// Controls of the answer that decides which locks are named stay out of the release executable.
#[cfg(test)]
#[path = "abandoned_locks_tests.rs"]
mod tests;
