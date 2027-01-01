//! What:
//!  The real Git processes that are working in one fixture repository,
//!  read from the kernel's process table,
//!  and the wait until none is left at work before a verdict on the repository is taken.
//! Why:
//!  Git's own automatic maintenance writes temporary pack,
//!  index and reverse-index files,
//!  and takes the multi-pack-index lock,
//!  while it runs after a commit;
//!  `git count-objects -v` counts those files as garbage,
//!  so a verdict taken while that Git is still at work reports Git's own unfinished work as a leftover.
//!  A fixed wait cannot show that the writer ended:
//!  the wait here reads `/proc` until no real Git process has this repository as its working tree,
//!  and fails with the processes it saw if one is still there at its bound,
//!  so no verdict is taken while such a process is alive.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! settleGitProcessesOfRepository(repo); // returns only when /proc shows no Git process working in repo
//! ```

use crate::support_program_names_and_time_bound::REAL_GIT;
/// What:
///  `RefCell` allows the one hook a control installs for its thread to be set and read through a shared reference.
/// Why:
///  The hook lives in a thread-local and changes between looks of the same wait;
///  `RefCell` checks at run time that no look still reads it while it is replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no import: TypeScript holds a mutable thread-local variable directly
/// ```
use std::cell::RefCell;
/// What:
///  `Path` and `PathBuf` are borrowed and owned filesystem paths.
/// Why:
///  The repository and the entries of `/proc` are paths;
///  `PathBuf` is owned because a canonicalized path or a `/proc` path outlives the borrow it came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string; type PathBuf = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  `Duration` is a span of time and `Instant` is a clock reading.
/// Why:
///  The wait's poll interval and the bound at which a still-running Git is reported are durations,
///  and the bound is counted from the instant the wait began.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; type Instant = number;
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///  How long the wait looks at the process table again before it finds no Git process.
/// Why:
///  A Git's temporary file exists for a few milliseconds to seconds;
///  a poll this often ends the wait as soon as the process goes,
///  and costs one `/proc` read every ten milliseconds until then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aGitIsLookedForEvery = 10; // ms
/// ```
const A_GIT_IS_LOOKED_FOR_EVERY: Duration = Duration::from_millis(10);

/// What:
///  How long the wait lets a Git process stay at work before it fails and names it.
/// Why:
///  This bound stops a hang and never decides the verdict:
///  a Git still at work when it passes fails the control with the process table's own listing,
///  and no count over the repository is taken;
///  sixty seconds is far past one maintenance of a fixture this size under this host's load.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aGitAtWorkIsReportedAfter = 60_000; // ms
/// ```
const A_GIT_AT_WORK_IS_REPORTED_AFTER: Duration = Duration::from_secs(60);

/// What:
///  One real Git process working in the repository,
///  with the number,
///  command line and working directory a failure prints.
/// Why:
///  A red that says only that a Git process was alive sends its reader nowhere;
///  this is the evidence the wait read from `/proc` when it did not finish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GitProcessAtWork = { pid: number; commandLine: string; directory: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GitProcessAtWork {
    /// What:
    ///  The process ID `/proc` lists the process under.
    /// Why:
    ///  A failure names the process by the number the kernel gave it.
    pub pid: i32,
    /// What:
    ///  The process's command line as words joined by spaces.
    /// Why:
    ///  The command says whether it is a maintenance run,
    ///  a repack or a query.
    pub command_line: String,
    /// What:
    ///  The process's working directory,
    ///  or a marker when `/proc` cannot read it.
    /// Why:
    ///  The directory is what tied the process to the repository.
    pub directory: String,
}

/// What:
///  The shape of the hook a control installs before one look at the Git processes of a repository.
/// Why:
///  A control of the wait has to act while the planted Git is still seen alive,
///  so the hook is the event its own thread waits on rather than a clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BeforeALook = (found: GitProcessAtWork[]) => void;
/// ```
type BeforeALook = Box<dyn Fn(&[GitProcessAtWork])>;

thread_local! {
    /// What:
    ///  The hook installed by the control on this thread,
    ///  and nothing in an ordinary run.
    /// Why:
    ///  Threads run tests side by side,
    ///  so a hook belongs to the control's own thread only.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// let beforeALook: BeforeALook | undefined = undefined;
    /// ```
    static BEFORE_A_LOOK: RefCell<Option<BeforeALook>> = RefCell::new(None);
}

/// What:
///  Install the step a wait runs at each look with the processes it found,
///  or take the step away with `None`.
/// Why:
///  A control that plants a Git maintenance still running when the verdict would be taken
///  is told at the first look that sees it,
///  and only then lets its planted process end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runBeforeEachLook(step?: BeforeALook): void { beforeALook = step; }
/// ```
pub fn run_before_each_look_at_git_processes(step: Option<BeforeALook>) {
    BEFORE_A_LOOK.with(|installed| {
        *installed.borrow_mut() = step;
    });
}

/// What:
///  The path of the real Git binary this repository's tests start,
///  canonicalized so a symlink and its target compare equal.
/// Why:
///  `/proc/<pid>/exe` names the resolved executable;
///  comparing it with the canonical real Git tells a Git process from the wrapper's own processes,
///  which have the wrapper's executable and not Git's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function realGitBinary(): string { return canonicalize(REAL_GIT) ?? REAL_GIT; }
/// ```
fn real_git_binary() -> PathBuf {
    let canonical: std::io::Result<PathBuf> = std::fs::canonicalize(REAL_GIT);
    // What: `unwrap_or_else` takes the canonical path on success and builds one from the name otherwise.
    // Why:  a path that cannot be canonicalized is still the name the tests start.
    return canonical.unwrap_or_else(|_error| {
        return PathBuf::from(REAL_GIT);
    });
}

/// What:
///  The state letter and the name `/proc/<pid>/stat` prints for the process `pid`.
/// Why:
///  The state skips a zombie,
///  and the name skips every process that is not named like Git before its executable is read,
///  so a look costs one read of `stat` for most processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stateAndNameOf(pid: number): { state: string; name: string } | undefined { const s = read(`/proc/${pid}/stat`); return { state: s[s.lastIndexOf(')') + 2], name: s.slice(s.indexOf('(') + 1, s.lastIndexOf(')')) }; }
/// ```
fn state_and_name_of(pid: i32) -> Option<(char, String)> {
    let stat: String = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let open: usize = stat.find('(')?;
    let close: usize = stat.rfind(')')?;
    let name: String = String::from(stat.get(open + 1..close)?);
    let state: char = stat
        .get(close + 1..)?
        .split_whitespace()
        .next()?
        .chars()
        .next()?;
    // `Some` here is `Option`'s present variant: the kernel's state letter and process name.
    return Some((state, name));
}

/// What:
///  Whether the process `pid` is the real Git binary,
///  or nothing when `/proc` refuses to name its executable.
/// Why:
///  The wrapper is a different executable even when it is reached through a link named `git`,
///  so its service and command processes are not Git work on the repository;
///  a refusal keeps the caller's name check as its answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isRealGit(pid: number): boolean | undefined { const exe = readlink(`/proc/${pid}/exe`); return exe === undefined ? undefined : canonicalize(exe) === canonicalize(REAL_GIT); }
/// ```
fn is_real_git(
    pid: i32,
    git_binary: &Path,
) -> Option<bool> {
    let executable: PathBuf = std::fs::read_link(format!("/proc/{pid}/exe")).ok()?;
    let resolved: PathBuf = std::fs::canonicalize(executable.as_path()).unwrap_or(executable);
    // `Some` here is `Option`'s present variant: whether the executable is the real Git binary.
    return Some(resolved == git_binary);
}

/// What:
///  Whether a command line word names a path at or below `repository`.
/// Why:
///  Git finds its repository from its working directory or from an argument such as `-C`,
///  `--git-dir` or `--work-tree`.
///  The working directory is checked separately;
///  this catches a process started in another directory whose arguments name the repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namesTheRepository(word: string, repository: string): boolean { const p = canonicalize(word); return p === repository || p.startsWith(repository + '/'); }
/// ```
fn names_the_repository(
    word: &str,
    working_directory: Option<&Path>,
    repository: &Path,
) -> bool {
    if word.is_empty() {
        return false;
    }
    // What: split `--option=value` at its first `=`, taking the value as the candidate path.
    // Why:  `--git-dir=/path/...` and `--work-tree=/path/...` wrap the path in an option word.
    let candidate: &str = match word.split_once('=') {
        Some((_option, value)) => value,
        None => word,
    };
    let candidate_path: &Path = Path::new(candidate);
    let joined: PathBuf = if candidate_path.is_absolute() {
        candidate_path.to_path_buf()
    } else {
        let Some(directory) = working_directory else {
            return false;
        };
        directory.join(candidate_path)
    };
    let resolved: PathBuf = std::fs::canonicalize(joined.as_path()).unwrap_or(joined);
    return resolved == repository || resolved.starts_with(repository);
}

/// What:
///  Whether the process `pid` works in `repository`:
///  its working directory is at or below the repository,
///  or its command line names a path there.
/// Why:
///  The tests start Git in the fixture repository or with a path to it,
///  and a maintenance child inherits the repository as its working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function worksInRepository(pid: number, repository: string): boolean { const cwd = readlink(`/proc/${pid}/cwd`); if (cwd.startsWith(repository)) return true; return cmdline(pid).some((w) => namesTheRepository(w, cwd, repository)); }
/// ```
fn works_in_repository(
    pid: i32,
    repository: &Path,
) -> bool {
    let working_directory: Option<PathBuf> = std::fs::read_link(format!("/proc/{pid}/cwd"))
        .ok()
        .map(|path| {
            return std::fs::canonicalize(path.as_path()).unwrap_or(path);
        });
    if let Some(directory) = working_directory.as_deref()
        && (directory == repository || directory.starts_with(repository))
    {
        return true;
    }
    let Ok(bytes) = std::fs::read(format!("/proc/{pid}/cmdline")) else {
        return false;
    };
    for word in bytes.split(|byte| return *byte == 0) {
        if word.is_empty() {
            continue;
        }
        let text: String = String::from_utf8_lossy(word).into_owned();
        if names_the_repository(text.as_str(), working_directory.as_deref(), repository) {
            return true;
        }
    }
    return false;
}

/// What:
///  The command line of the process `pid` as one line for a failure message.
/// Why:
///  `/proc/<pid>/cmdline` separates arguments with NUL bytes,
///  which need words to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commandLineOf(pid: number): string { return read(`/proc/${pid}/cmdline`).split('\0').filter(Boolean).join(' '); }
/// ```
fn command_line_of(pid: i32) -> String {
    let Ok(bytes) = std::fs::read(format!("/proc/{pid}/cmdline")) else {
        return String::from("?");
    };
    return bytes
        .split(|byte| return *byte == 0)
        .filter(|word| return !word.is_empty())
        .map(|word| return String::from_utf8_lossy(word).into_owned())
        .collect::<Vec<String>>()
        .join(" ");
}

/// What:
///  Every real Git process at work in `repository`,
///  sorted by process ID.
/// Why:
///  The verdict waits until this list is empty and shows it when a process does not end;
///  the control of that wait also reads it to prove its planted maintenance task is running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gitProcessesAtWorkIn(repo: string): GitProcessAtWork[] { return procTable().filter(isRealGit).filter(worksIn(repo)); }
/// ```
pub fn git_processes_at_work_in(repository: &Path) -> Vec<GitProcessAtWork> {
    let canonical_repository: PathBuf =
        std::fs::canonicalize(repository).unwrap_or_else(|_error| return repository.to_path_buf());
    let git_binary: PathBuf = real_git_binary();
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return Vec::new();
    };
    let mut found: Vec<GitProcessAtWork> = Vec::new();
    for entry in entries.flatten() {
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name.is_empty()
            || !name.bytes().all(|byte| {
                return byte.is_ascii_digit();
            })
        {
            continue;
        }
        let Ok(pid) = name.parse::<i32>() else {
            continue;
        };
        let Some((state, process_name)) = state_and_name_of(pid) else {
            continue;
        };
        if matches!(state, 'Z' | 'X') {
            continue;
        }
        if process_name != "git" && !process_name.starts_with("git-") {
            continue;
        }
        let is_git: bool = match is_real_git(pid, git_binary.as_path()) {
            Some(known) => known,
            None => {
                process_name == "git"
                    || (process_name.starts_with("git-") && process_name != "git-lfs")
            }
        };
        if !is_git || !works_in_repository(pid, canonical_repository.as_path()) {
            continue;
        }
        let directory: String = std::fs::read_link(format!("/proc/{pid}/cwd"))
            .map(|path| return path.display().to_string())
            .unwrap_or_else(|_error| return String::from("?"));
        found.push(GitProcessAtWork {
            pid,
            command_line: command_line_of(pid),
            directory,
        });
    }
    found.sort_by_key(|process| return process.pid);
    return found;
}

/// What:
///  Wait until no real Git process of `repository` is at work,
///  and fail with the listing of those still there at the bound.
/// Why:
///  A verdict on the repository must be taken when no Git the repository started is still at work;
///  the wait reads the process table until that is shown,
///  never a fixed sleep,
///  and a process still there at the bound is named rather than judged around.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settleGitProcessesOfRepository(repo: string): void { const start = now(); for (;;) { const left = gitProcessesAtWorkIn(repo); if (left.length === 0) return; assert(now() - start < BOUND, `still at work: ${left}`); sleep(POLL); } }
/// ```
pub fn settle_git_processes_of_repository(repository: &Path) {
    let began: Instant = Instant::now();
    loop {
        let at_work: Vec<GitProcessAtWork> = git_processes_at_work_in(repository);
        BEFORE_A_LOOK.with(|installed| {
            let borrowed = installed.borrow();
            if let Some(step) = borrowed.as_ref() {
                step(at_work.as_slice());
            }
        });
        if at_work.is_empty() {
            return;
        }
        assert!(
            began.elapsed() < A_GIT_AT_WORK_IS_REPORTED_AFTER,
            "a Git process this repository started was still at work after {A_GIT_AT_WORK_IS_REPORTED_AFTER:?}, so no verdict on the repository was taken: {at_work:?}"
        );
        std::thread::sleep(A_GIT_IS_LOOKED_FOR_EVERY);
    }
}

/// What:
///  A child shell that has the repository's `index.lock` open,
///  keyed by the worktree it belongs to.
/// Why:
///  The wrapper removes an empty lock no process holds,
///  so a held lock must be open in a live process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holders = new Map<string, ChildProcess>();
/// ```
static INDEX_LOCK_HOLDERS: std::sync::OnceLock<
    std::sync::Mutex<std::collections::HashMap<PathBuf, std::process::Child>>,
> = std::sync::OnceLock::new();

/// What:
///  Start a child that opens `index.lock` and keeps it open until it ends,
///  and wait until the file stands.
/// Why:
///  The lock must be held by a live process and exist before a wrapped command starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdIndexLock(repo) { spawn('/bin/sh', ['-c', 'exec 3>>"$1"; read line', 'holder', lock], { stdin: 'pipe' }); await exists(lock); }
/// ```
pub fn hold_index_lock(repo: &Path) {
    let lock: PathBuf = repo.join(".git/index.lock");
    let holders = INDEX_LOCK_HOLDERS
        .get_or_init(|| return std::sync::Mutex::new(std::collections::HashMap::new()));
    let mut command: std::process::Command = std::process::Command::new("/bin/sh");
    command
        .arg("-c")
        .arg("exec 3>>\"$1\"; printf 'ready\\n'; read line")
        .arg("holder")
        .arg(lock.as_os_str())
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped());
    let mut child: std::process::Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command)
            .expect("the lock holder starts");
    // The shell writes ready only after it has the lock open, so no command sees a lock no process holds yet.
    let mut ready: String = String::new();
    let mut stdout = std::io::BufReader::new(child.stdout.take().expect("the holder's stdout"));
    let _read =
        std::io::BufRead::read_line(&mut stdout, &mut ready).expect("the holder says ready");
    assert!(
        ready.starts_with("ready"),
        "the lock holder opened the lock: {ready}"
    );
    let previous: Option<std::process::Child> = holders
        .lock()
        .unwrap_or_else(|poisoned| return poisoned.into_inner())
        .insert(repo.to_path_buf(), child);
    assert!(previous.is_none(), "one holder for {}", repo.display());
}

/// What:
///  End the lock holder of one worktree and remove the lock.
/// Why:
///  The other program ends,
///  and the next command may take the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// releaseIndexLock(repo) { holders.get(repo)?.kill(); unlink(lock); }
/// ```
pub fn release_index_lock(repo: &Path) {
    let lock: PathBuf = repo.join(".git/index.lock");
    let holders = INDEX_LOCK_HOLDERS
        .get_or_init(|| return std::sync::Mutex::new(std::collections::HashMap::new()));
    let held: Option<std::process::Child> = holders
        .lock()
        .unwrap_or_else(|poisoned| return poisoned.into_inner())
        .remove(repo);
    if let Some(mut child) = held {
        let _killed = child.kill();
        let _waited = monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(child, A_GIT_AT_WORK_IS_REPORTED_AFTER);
    }
    if lock.exists() {
        std::fs::remove_file(lock.as_path()).expect("the held lock goes");
    }
}
