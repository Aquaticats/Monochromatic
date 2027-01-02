//! What:
//!  The record a process keeps about itself while it holds claims of queued pushes,
//!  and the judgement a later process makes from it.
//!  The record is a folder `claimants/<tag>/` in the queue's work directory:
//!  the file `process` names the process,
//!  and one `push-<number>` file stands for each program it started to send a push.
//!  `<tag>` also begins the generation in the name of every claim the process takes.
//! Why:
//!  A claim's lease is two minutes,
//!  and a service that was killed would leave its commit unpushed for that long.
//!  A process that is provably gone,
//!  with every program of its push gone too,
//!  holds nothing,
//!  so the next service takes the push up at once.
//!  Anything that cannot be judged keeps the lease.
//! Gotcha:
//!  Nothing here is synced to the disk:
//!  the record matters only while the machine that wrote it is still up,
//!  and a claim of an earlier boot is already known dead from the time in its name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! announceClaimant(workDir); const program = pushProgramStarting(); spawned(program, pid); claimantOf(workDir, generation);
//! ```

/// Import the check for the folder of an account's private records.
/// What:
///     `create_private_directory_all` is `mkdir -p` that leaves the folders readable by this account alone.
/// Why:
///     The record stands beside the queue's records and is as private as they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir } from 'node:fs/promises'; // mkdir(path, { recursive: true, mode: 0o700 })
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
/// Import the writer that replaces a private file in one step.
/// What:
///     `replace_private_file_unsynced` writes beside the file and renames over it,
///     without asking the disk to keep it.
/// Why:
///     A reader sees the whole record or the one before it,
///     never half of one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFile, rename } from 'node:fs/promises';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file_unsynced;
/// Import the maker of random identifiers.
/// What:
///     `random_uuid` answers a random identifier as text.
/// Why:
///     The tag of a process must not repeat one of an earlier process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { randomUUID } from 'node:crypto';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
/// Import the reader of a small plain file.
/// What:
///     `read_plain_text` reads a file as text and refuses a named pipe or a device at its name.
/// Why:
///     A judgement must never wait on a pipe nobody writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile } from 'node:fs/promises';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
/// Import the name of a process that survives the reuse of its number.
/// What:
///     `CopyOwner` is a process number,
///     the time the process started and the numbering (PID namespace) the number belongs to.
///     `current_copy_owner` names this process and `copy_owner_of_process` names another.
/// Why:
///     The package already proves this way that the owner of a half-made copy is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProcessName = { pid: number; startedAt: string; namespace?: string };
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::{
    CopyOwner,
    copy_owner_of_process,
    current_copy_owner,
};
/// Import the reader of this process's own numbering.
/// What:
///     `current_pid_namespace` says which PID namespace this process counts processes in.
/// Why:
///     A process number of another namespace means another process here,
///     so such a record is not judged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readlink } from 'node:fs/promises'; // readlink('/proc/self/ns/pid')
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::process_numbers_in_other_containers::current_pid_namespace;
/// Import the printer of warnings.
/// What:
///     `warn` writes a tagged warning to standard error.
/// Why:
///     A record that cannot be written only costs a wait,
///     and the journal says why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.warn(message);
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
/// Import the reader of when a process started.
/// What:
///     `process_birth_identity` answers the start time of a process,
///     or `None` when no live process has the number.
/// Why:
///     A number alone can name a new process after the old one ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile } from 'node:fs/promises'; // the start field of /proc/<pid>/stat
/// ```
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity;
/// Import the path types.
/// What:
///     `Path` is a borrowed file path and `PathBuf` an owned one.
/// Why:
///     Every record is a file under a work directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the counter that threads may share.
/// What:
///     `AtomicUsize` is a number that several threads may add to without a lock.
/// Why:
///     Pushes of several branches run side by side and each needs a file name of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let next = 0; // one thread, so a plain number
/// ```
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
/// Import the lock and the set-once cell.
/// What:
///     `Mutex` lets one thread at a time use a value;
///     `OnceLock` holds a value that is set once.
/// Why:
///     The tag is made once per process,
///     and the list of work directories is added to by several threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let tag: string | undefined; const announced: string[] = [];
/// ```
use std::sync::{
    Mutex,
    MutexGuard,
    OnceLock,
};

/// How many characters of a claim's generation name the process that took it.
pub(crate) const TAG_LENGTH: usize = 16;

/// How many characters the random part of a claim's generation has:
/// a random identifier without its dashes.
const RANDOM_LENGTH: usize = 32;

/// The folder of a work directory that holds the records.
pub(crate) const CLAIMANTS: &str = "claimants";

/// The file of a record that names the process.
const PROCESS_FILE: &str = "process";

/// How the file name of a push program's record begins.
const PROGRAM_PREFIX: &str = "push-";

/// What a push program's record says before the program has a number.
const STARTING: &str = "starting";

/// What:
///  The work directories this process announced itself in.
///  The lock is held only to add or copy a path,
///  because a claim on one thread and a push on another both read the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const announced: string[] = [];
/// ```
static ANNOUNCED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// What:
///  The tag of this process,
///  or nothing when no random identifier could be made.
/// Why:
///   Every claim this process takes begins its generation with it,
///  so the claim names its holder from the instant it exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const processTag = (): string | undefined => (tag ??= randomUUID().replaceAll('-', '').slice(0, 16));
/// ```
pub(crate) fn process_tag() -> Option<&'static str> {
    // What: `OnceLock<Option<String>>` is set on the first call and read by every later one.
    // Why:  One process must keep one tag.
    static TAG: OnceLock<Option<String>> = OnceLock::new();
    // What: `get_or_init` runs `new_tag` only the first time; `.as_deref()` lends the text out as `&str`.
    // Why:  Without a tag the claims are only judged by their lease.
    return TAG.get_or_init(new_tag).as_deref();
}

/// What:
///  A new tag,
///  or nothing when the system gave no random bytes.
/// Why:
///   `process_tag` calls this once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const newTag = (): string | undefined => randomUUID().replaceAll('-', '').slice(0, 16);
/// ```
fn new_tag() -> Option<String> {
    // What: `match` on a `Result`; `.chars().take(n).collect()` is `slice(0, n)` of a text.
    // Why:  A failure is said once, and leaves the lease to decide.
    return match random_uuid() {
        Ok(uuid) => Some(
            uuid.replace('-', "")
                .chars()
                .take(TAG_LENGTH)
                .collect::<String>(),
        ),
        Err(error) => {
            warn(
                "claimant-record",
                format!(
                    "no tag could be made for this process, so a push it claims is taken up again only when its claim runs out: {}",
                    error.0
                )
                .as_str(),
            );
            None
        }
    };
}

/// What:
///  The list of announced work directories,
///  held until the value is dropped.
///  `MutexGuard` is the held lock:
///  the list is reached through it.
/// Why:
///   Another thread's panic leaves a list of paths whole,
///  so a poisoned lock is used as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theAnnounced = () => announced;
/// ```
fn the_announced() -> MutexGuard<'static, Vec<PathBuf>> {
    return match ANNOUNCED.lock() {
        Ok(held) => held,
        Err(poisoned) => poisoned.into_inner(),
    };
}

/// The record folder of `tag` in `work_dir`.
fn folder_of(
    work_dir: &Path,
    tag: &str,
) -> PathBuf {
    return work_dir.join(CLAIMANTS).join(tag);
}

/// What:
///  Writes down in `work_dir` which process holds the claims whose generation begins with this process's tag.
/// Why:
///   It is called before a push is claimed,
///  so a claim with no record is one that can only be judged by its lease,
///  never one that looks abandoned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function announceClaimant(workDir: string): void
/// ```
pub(crate) fn announce_claimant(work_dir: &Path) {
    // What: `let Some(tag) = ... else { return }` takes the present value or leaves the function.
    // Why:  A process without a tag has nothing to record.
    let Some(tag) = process_tag() else {
        return;
    };
    let folder: PathBuf = folder_of(work_dir, tag);
    let record: PathBuf = folder.join(PROCESS_FILE);
    let mut announced: MutexGuard<'static, Vec<PathBuf>> = the_announced();
    // What: `.contains(&...)` is `includes(...)`; the `&` lends the path to compare.
    // Why:  A push program is recorded once in each directory.
    let directory: PathBuf = work_dir.to_path_buf();
    if !announced.contains(&directory) {
        announced.push(directory);
    }
    // What: The lock is given back early by dropping it.
    // Why:  The writes below need no list.
    drop(announced);
    if record.exists() {
        return;
    }
    // What: A block that answers `Result`, so each step's failure can be passed on with `?`.
    // Why:  One warning covers all three steps.
    let written: Result<(), String> = write_the_process_record(folder.as_path(), record.as_path());
    if let Err(reason) = written {
        warn(
            "claimant-record",
            format!(
                "which process claims the pushes of {} could not be written down, so a push it claims is taken up again only when its claim runs out: {reason}",
                work_dir.display()
            )
            .as_str(),
        );
    }
}

/// Makes the record folder and writes the name of this process into it.
fn write_the_process_record(
    folder: &Path,
    record: &Path,
) -> Result<(), String> {
    // What: Each `match` leaves the function with the error's words when a step fails.
    // Why:  The caller prints one sentence.
    if let Err(error) = create_private_directory_all(folder) {
        return Err(error.to_string());
    }
    let owner: CopyOwner = match current_copy_owner() {
        Ok(owner) => owner,
        Err(error) => return Err(error.0),
    };
    if let Err(error) = replace_private_file_unsynced(record, owner.token().as_bytes()) {
        return Err(error.to_string());
    }
    return Ok(());
}

/// What:
///  The records of one program about to be started to send a push,
///  one per announced work directory.
///  Dropping the value removes them,
///  which is when the program has ended.
/// Why:
///   The record stands before the program starts,
///  so a service killed between the two leaves a record that cannot be judged,
///  and the push keeps its lease.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PushProgram { files: string[]; [Symbol.dispose]() { for (const f of this.files) rmSync(f); } }
/// ```
#[derive(Debug)]
pub(crate) struct PushProgram {
    /// The record files,
    /// one per work directory.
    files: Vec<PathBuf>,
}

/// What:
///  Says that a program that sends a push is about to start.
/// Why:
///   A service that is killed does not take its `git push` with it,
///  and a second push must not run beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pushProgramStarting(): PushProgram
/// ```
pub(crate) fn push_program_starting() -> PushProgram {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let mut files: Vec<PathBuf> = Vec::new();
    // What: A command's own push announced nothing, so this loop does nothing there.
    // Why:  Only a process that claimed a push has a record.
    let announced: Vec<PathBuf> = the_announced().clone();
    let Some(tag) = process_tag() else {
        return PushProgram {
            files,
        };
    };
    // What: `fetch_add` answers the number and adds one to it in one step.
    // Why:  Two pushes side by side get two files.
    let number: usize = NEXT.fetch_add(1, Ordering::Relaxed);
    for work_dir in announced {
        let folder: PathBuf = folder_of(work_dir.as_path(), tag);
        let file: PathBuf = folder.join(format!("{PROGRAM_PREFIX}{number}"));
        if replace_private_file_unsynced(file.as_path(), STARTING.as_bytes()).is_ok() {
            files.push(file);
        } else {
            // What: The process record is taken away when a program cannot be recorded.
            // Why:  A record that does not list every program would call this push gone while it runs.
            let _removed = std::fs::remove_file(folder.join(PROCESS_FILE));
        }
    }
    return PushProgram {
        files,
    };
}

impl PushProgram {
    /// What:
    ///  Writes the number of the started program into its records.
    /// Why:
    ///   With a number,
    ///  a later service can see the program end.
    ///  A program whose name cannot be read keeps the record that cannot be judged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// started(pid: number): void
    /// ```
    pub(crate) fn started(
        &self,
        pid: u32,
    ) {
        let Some(program) = copy_owner_of_process(pid) else {
            return;
        };
        for file in &self.files {
            // What: `let _written = ...` drops a failure on purpose.
            // Why:  The record then still says `starting`, which keeps the lease.
            let _written =
                replace_private_file_unsynced(file.as_path(), program.token().as_bytes());
        }
    }
}

impl Drop for PushProgram {
    fn drop(&mut self) {
        for file in &self.files {
            let _removed = std::fs::remove_file(file.as_path());
        }
    }
}

/// What:
///  What a later process can tell about the holder of a claim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Claimant = 'runs' | 'gone' | 'push-runs' | 'unjudged';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Claimant {
    /// The process that took the claim still runs.
    Runs,
    /// It ended,
    /// and so did every program it started to send a push.
    Gone,
    /// It ended,
    /// and a program it started to send a push still runs.
    PushRuns,
    /// Nothing can be told,
    /// so the lease decides.
    Unjudged,
}

/// What:
///  Whether the process named by the text of a record still runs,
///  or nothing when that cannot be told.
/// Why:
///   A number of another PID namespace,
///  an unreadable `/proc` and a record that is not a process name prove nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stillRuns(record: string): boolean | undefined
/// ```
fn still_runs(record: &str) -> Option<bool> {
    // What: `?` on an `Option` returns `None` from this function when there is no value.
    // Why:  Text that is no process name is not judged.
    let owner: CopyOwner = CopyOwner::from_token(record)?;
    let own: String = current_pid_namespace()?;
    if owner.pid_namespace.as_deref() != Some(own.as_str()) {
        return None;
    }
    // What: `match` on a `Result` that holds an `Option`: read and alive, read and no such process, not read.
    // Why:  Only the first two prove anything.
    return match process_birth_identity(owner.pid) {
        Ok(Some(started)) => Some(started == owner.birth_identity),
        Ok(None) => Some(false),
        Err(_unread) => None,
    };
}

/// What:
///  What can be told about the holder of the claim in `work_dir` whose name carries `generation`.
/// Why:
///   The recovery takes a push back at once only for `Gone`,
///  and not at all for `PushRuns`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function claimantOf(workDir: string, generation: string): Claimant
/// ```
pub(crate) fn claimant_of(
    work_dir: &Path,
    generation: &str,
) -> Claimant {
    let Some(tag) = claimant_tag_of_generation(generation) else {
        return Claimant::Unjudged;
    };
    let folder: PathBuf = folder_of(work_dir, tag);
    return claimant_in(folder.as_path());
}

/// What:
///  The tag in a claim's generation that names its claimant's record folder,
///  or nothing for a generation an earlier release wrote.
/// Why:
///  Both the judgement of a claim and the copy of its claimant's record into a removal snapshot
///  ask for this one part of the generation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// claimantTagOfGeneration(generation) // generation.slice(0, 16) when its length is 48
/// ```
pub(crate) fn claimant_tag_of_generation(generation: &str) -> Option<&str> {
    // What: A generation of another length is one an earlier release made.
    // Why:  It names no process.
    if generation.len() != TAG_LENGTH + RANDOM_LENGTH {
        return None;
    }
    // What: `.get(..n)` is `slice(0, n)` that answers `None` instead of cutting a character in two.
    // Why:  The first part is the tag.
    return generation.get(..TAG_LENGTH);
}

/// The judgement from one record folder.
fn claimant_in(folder: &Path) -> Claimant {
    let Ok(process) = read_plain_text(folder.join(PROCESS_FILE).as_path()) else {
        return Claimant::Unjudged;
    };
    match still_runs(process.as_str()) {
        Some(true) => return Claimant::Runs,
        Some(false) => {}
        None => return Claimant::Unjudged,
    }
    // What: `read_dir` lists a folder; each entry is itself a `Result`.
    // Why:  A listing that fails part way could hide the program that still runs.
    let Ok(listing) = std::fs::read_dir(folder) else {
        return Claimant::Unjudged;
    };
    let mut unjudged: bool = false;
    for entry in listing {
        let Ok(found) = entry else {
            return Claimant::Unjudged;
        };
        // What: `to_string_lossy` reads a file name as text, replacing bytes that are not text.
        // Why:  Only names this module wrote begin with the prefix.
        if !found
            .file_name()
            .to_string_lossy()
            .starts_with(PROGRAM_PREFIX)
        {
            continue;
        }
        let program: Option<bool> = match read_plain_text(found.path().as_path()) {
            Ok(text) => still_runs(text.as_str()),
            // A record removed since the listing is of a program that ended.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Some(false),
            Err(_unread) => None,
        };
        match program {
            Some(true) => return Claimant::PushRuns,
            Some(false) => {}
            None => unjudged = true,
        }
    }
    return if unjudged {
        Claimant::Unjudged
    } else {
        Claimant::Gone
    };
}

/// Whether one of `generations` begins with `tag`.
fn a_claim_names(
    generations: &[String],
    tag: &str,
) -> bool {
    for held in generations {
        // What: `.starts_with` is `startsWith`.
        // Why:  A generation begins with its claimant's tag.
        if held.starts_with(tag) {
            return true;
        }
    }
    return false;
}

/// What:
///  Removes the records of processes that are gone,
///  with their pushes,
///  and that no claim of `generations` names.
/// Why:
///   Every service process leaves one folder in each queue it claimed from,
///  and nothing else would ever remove it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forgetEndedClaimants(workDir: string, generations: string[]): void
/// ```
pub(crate) fn forget_ended_claimants(
    work_dir: &Path,
    generations: &[String],
) {
    let Ok(listing) = std::fs::read_dir(work_dir.join(CLAIMANTS)) else {
        return;
    };
    for found in listing.flatten() {
        let tag: String = found.file_name().to_string_lossy().into_owned();
        if a_claim_names(generations, tag.as_str()) {
            continue;
        }
        if claimant_in(found.path().as_path()) == Claimant::Gone {
            let _removed = std::fs::remove_dir_all(found.path());
        }
    }
}
