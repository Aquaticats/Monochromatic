//! What:
//!  The look at the living processes that asks whether a Git using this index
//!  started at or before a lock and may still be writing it.
//! Why:
//!  Any Git on the computer is not evidence that a lock in this repository is in use:
//!  another repository's Git runs on the same computer all the time,
//!  and every Git of a linked worktree holds packs below the common Git directory open.
//!  Only a live Git whose own worktree or Git directory resolves to this index's Git directory,
//!  or that holds the lock or a file directly in this Git directory open,
//!  and that started no later than the lock counts as its possible writer.
//!  The commit service itself does not count.
//!  What cannot be read about a process is no evidence that it uses the lock,
//!  so it keeps nothing.
//!  The walk is bounded like the holder scan and never walks a path outside this worktree:
//!  a foreign working directory or descriptor target is compared by the text `/proc` reports,
//!  and a descriptor's record is read through the bounded descriptor reader.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! noLiveGitWriterInRepository(index, lockCtimeMs) // true when no older live Git uses this index
//! ```

/// What:
///  The reader of a `.git` pointer file that never waits on a pipe.
/// Why:
///  A linked worktree's `.git` file names its Git directory,
///  and a named pipe at that name must not hold a removal.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    GIT_FILE_LIMIT,
    read_plain_file,
    read_plain_text_at,
};
/// What:
///  The bound one walk of the process table may take.
/// Why:
///  The look walks every process named like Git on the machine,
///  and the holder scan carries the same bound for the same measurement.
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::programs_holding_a_file_open::HOLDER_SCAN_TIME_BUDGET;
/// What:
///  The bounded record of one descriptor and whether it was opened for writing.
/// Why:
///  A descriptor's link is read without walking the foreign file system it names,
///  and only a write descriptor is a holder of a Git lock.
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::descriptor_record::{
    Record,
    Targeted,
    descriptor_is_open_for_writing,
    descriptor_record,
};
/// What:
///  Whether a command name is Git's.
/// Why:
///  Only a process named like Git can have written a Git lock.
use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::git_command_name::names_git_command;
/// What:
///  Whether a process runs,
///  and when it started.
/// Why:
///  A Git started after the lock cannot have made it.
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::when_a_process_started::{
    ProcessStart,
    resolve_process_start,
};
/// What:
///  A borrowed filesystem path and its owned sibling.
/// Why:
///  The repository's paths are built here and kept while the walk runs.
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  The Unix byte view of an OS string.
/// Why:
///  A command argument and a path are matched as bytes,
///  so a name that is not UTF-8 is still compared whole.
use std::os::unix::ffi::OsStrExt;

/// What:
///  A path as the kernel reports it,
///  canonical where the filesystem can resolve it and as written otherwise.
/// Why:
///  A working directory from `/proc` is usually already resolved,
///  while a Git directory built from an index path may hold a symbolic link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// canonicalOrSelf(path) // realpathSync(path) ?? path
/// ```
fn canonical_or_self(path: &Path) -> PathBuf {
    return std::fs::canonicalize(path).unwrap_or_else(|_| return path.to_path_buf());
}

/// What:
///  The worktree root whose Git directory is `git_dir`,
///  when it can be read from the Git directory itself.
/// Why:
///  A linked worktree's Git directory is not named `.git` below the worktree;
///  its `gitdir` file names the worktree's `.git` file,
///  whose parent is the root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// worktreeRootOfGitDir(gitDir) // readFileSync(gitDir + '/gitdir').trim() -> dirname, else gitDir endsWith '.git' ? dirname : undefined
/// ```
fn worktree_root_of_git_dir(git_dir: &Path) -> Option<PathBuf> {
    let pointer: PathBuf = git_dir.join("gitdir");
    if let Ok(bytes) = read_plain_file(pointer.as_path(), GIT_FILE_LIMIT) {
        let text: String = String::from_utf8_lossy(bytes.as_slice()).trim().to_owned();
        let dotgit: PathBuf = PathBuf::from(text);
        return dotgit
            .parent()
            .map(|parent| return canonical_or_self(parent));
    }
    if git_dir.file_name() == Some(std::ffi::OsStr::new(".git")) {
        return git_dir.parent().map(|parent| return parent.to_path_buf());
    }
    return None;
}

/// What:
///  Whether `path` names this index's Git directory,
///  without walking a path outside this worktree.
/// Why:
///  A path from another repository may sit on a stopped mount,
///  so only its text is compared until it proves to be inside this worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namesThisGitDir(path, root, gitDir) // path === gitDir || (path.startsWith(root) && realpath(path) === gitDir)
/// ```
fn names_this_git_dir(
    path: &Path,
    worktree_root: Option<&Path>,
    git_dir: &Path,
) -> bool {
    if path == git_dir {
        return true;
    }
    let Some(root) = worktree_root else {
        return false;
    };
    if !path.starts_with(root) {
        return false;
    }
    return canonical_or_self(path) == git_dir;
}

/// What:
///  Whether `start` lies in this worktree and its nearest `.git` entry resolves to `git_dir`.
/// Why:
///  A linked worktree below this root has its own `.git` entry and its own Git directory;
///  only paths inside this root are walked,
///  so a foreign path never reaches the file system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// nearestIsThisGitDir(start, root, gitDir) // walk ancestors from start to root for .git, compare realpath
/// ```
fn nearest_is_this_git_dir(
    start: &Path,
    worktree_root: Option<&Path>,
    git_dir: &Path,
) -> bool {
    let Some(root) = worktree_root else {
        return start == git_dir;
    };
    if !start.starts_with(root) {
        return false;
    }
    for ancestor in start.ancestors() {
        if let Some(found) = git_dir_of_worktree_root(ancestor) {
            return found == git_dir;
        }
        if ancestor == root {
            break;
        }
    }
    return false;
}

/// What:
///  The Git directory a worktree root names in its `.git` entry.
/// Why:
///  A linked worktree's `.git` file points at its own Git directory below the common one,
///  and only that directory is the identity of its index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gitDirOfWorktreeRoot(root) // realpathSync(root/.git) or gitdir pointer resolved
/// ```
fn git_dir_of_worktree_root(root: &Path) -> Option<PathBuf> {
    let dotgit: PathBuf = root.join(".git");
    let metadata: std::fs::Metadata = std::fs::symlink_metadata(dotgit.as_path()).ok()?;
    if metadata.is_dir() {
        return Some(canonical_or_self(dotgit.as_path()));
    }
    if !metadata.is_file() {
        return None;
    }
    let bytes: Vec<u8> = read_plain_file(dotgit.as_path(), GIT_FILE_LIMIT).ok()?;
    let mut end: usize = bytes.len();
    while end > 0 && (bytes[end - 1] == b'\r' || bytes[end - 1] == b'\n') {
        end -= 1;
    }
    let line: &[u8] = &bytes[..end];
    let named: &[u8] = line.strip_prefix(b"gitdir: ")?;
    let destination: PathBuf = root.join(std::ffi::OsStr::from_bytes(named));
    return Some(canonical_or_self(destination.as_path()));
}

/// What:
///  The Git directory of the nearest worktree whose `.git` entry lies at or above `start`.
/// Why:
///  A Git process whose working directory or `-C` path lies inside a worktree uses that worktree's Git directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// nearestGitDir(start) // walk parent folders for a .git directory or gitdir pointer
/// ```
fn nearest_git_dir(start: &Path) -> Option<PathBuf> {
    for ancestor in start.ancestors() {
        if let Some(found) = git_dir_of_worktree_root(ancestor) {
            return Some(found);
        }
    }
    return None;
}

/// What:
///  The path a command option value names,
///  resolved against the process's working directory.
/// Why:
///  Git accepts relative paths in `-C`,
///  `--git-dir` and `--work-tree`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolveOptionPath(cwd, bytes) // path.resolve(cwd, bytes)
/// ```
fn resolve_option_path(
    cwd: Option<&Path>,
    bytes: &[u8],
) -> Option<PathBuf> {
    let value: &Path = Path::new(std::ffi::OsStr::from_bytes(bytes));
    if value.is_absolute() {
        return Some(value.to_path_buf());
    }
    let base: &Path = cwd?;
    return Some(base.join(value));
}

/// What:
///  Whether one Git process uses this index's Git directory through its working directory or global path options.
/// Why:
///  A path only names this repository when its nearest `.git` entry resolves to this index's Git directory.
///  A linked worktree below a main checkout resolves to its own Git directory,
///  not the main one,
///  and a foreign path is compared by its text alone so it is never walked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// worksInThisGitDir(cwd, args, worktreeRoot, gitDir) // cwd, -C, --work-tree, or --git-dir matches
/// ```
fn works_in_this_git_dir(
    cwd: Option<&Path>,
    arguments: &[u8],
    worktree_root: Option<&Path>,
    git_dir: &Path,
) -> bool {
    if let Some(directory) = cwd
        && nearest_is_this_git_dir(directory, worktree_root, git_dir)
    {
        return true;
    }
    let parts: Vec<&[u8]> = arguments
        .split(|byte| return *byte == 0)
        .filter(|part| return !part.is_empty())
        .collect();
    let mut index: usize = 1;
    while index < parts.len() {
        let argument: &[u8] = parts[index];
        if argument == b"--" {
            break;
        }
        if argument == b"-C" || argument == b"--work-tree" {
            let Some(value) = parts.get(index + 1) else {
                break;
            };
            if let Some(path) = resolve_option_path(cwd, value)
                && nearest_is_this_git_dir(path.as_path(), worktree_root, git_dir)
            {
                return true;
            }
            index += 2;
            continue;
        }
        if argument == b"--git-dir" {
            let Some(value) = parts.get(index + 1) else {
                break;
            };
            if let Some(path) = resolve_option_path(cwd, value)
                && names_this_git_dir(path.as_path(), worktree_root, git_dir)
            {
                return true;
            }
            index += 2;
            continue;
        }
        if let Some(value) = argument.strip_prefix(b"-C")
            && !value.is_empty()
        {
            if let Some(path) = resolve_option_path(cwd, value)
                && nearest_is_this_git_dir(path.as_path(), worktree_root, git_dir)
            {
                return true;
            }
            index += 1;
            continue;
        }
        if let Some(value) = argument.strip_prefix(b"--work-tree=") {
            if let Some(path) = resolve_option_path(cwd, value)
                && nearest_is_this_git_dir(path.as_path(), worktree_root, git_dir)
            {
                return true;
            }
            index += 1;
            continue;
        }
        if let Some(value) = argument.strip_prefix(b"--git-dir=") {
            if let Some(path) = resolve_option_path(cwd, value)
                && names_this_git_dir(path.as_path(), worktree_root, git_dir)
            {
                return true;
            }
            index += 1;
            continue;
        }
        if argument == b"-c"
            || argument == b"--namespace"
            || argument == b"--config-env"
            || argument == b"--super-prefix"
        {
            index += 2;
            continue;
        }
        if argument.starts_with(b"-") {
            index += 1;
            continue;
        }
        break;
    }
    return false;
}

/// What:
///  Whether one live Git process may be writing a lock made at `lock_ctime_ms`
///  and uses this index.
/// Why:
///  A process's working directory,
///  path options or an open write descriptor directly in this Git directory tie it to this index;
///  a descriptor is compared by its `/proc` record and its link text,
///  never by walking the foreign path it names;
///  a process whose start cannot be read or whose command line cannot be read is no evidence that it wrote the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gitUsesThisIndexAndStartedBefore(process, gitDir, worktreeRoot, lockCtimeMs, deadline)
/// ```
fn git_uses_this_index_and_started_before(
    process: &Path,
    pid: i64,
    git_dir: &Path,
    worktree_root: Option<&Path>,
    lock_ctime_ms: i64,
    deadline: std::time::Instant,
) -> bool {
    if std::time::Instant::now() >= deadline {
        return false;
    }
    let started: bool = match resolve_process_start(pid) {
        ProcessStart::Running {
            started_at_ms,
            resolution_ms,
        } => started_at_ms <= (lock_ctime_ms + resolution_ms) as f64,
        ProcessStart::Missing | ProcessStart::Unknown(_) => return false,
    };
    if !started {
        return false;
    }
    // The link text of `/proc/<pid>/cwd` is read without walking the directory it names.
    let cwd: Option<PathBuf> = std::fs::read_link(process.join("cwd")).ok();
    let Ok(arguments) = read_plain_file(process.join("cmdline").as_path(), GIT_FILE_LIMIT) else {
        return false;
    };
    if works_in_this_git_dir(cwd.as_deref(), arguments.as_slice(), worktree_root, git_dir) {
        return true;
    }
    let Ok(descriptors) = std::fs::read_dir(process.join("fd")) else {
        return false;
    };
    for entry in descriptors.flatten() {
        if std::time::Instant::now() >= deadline {
            return false;
        }
        let number: std::ffi::OsString = entry.file_name();
        let Ok(target) = std::fs::read_link(entry.path()) else {
            continue;
        };
        let mut text: String = target.to_string_lossy().into_owned();
        if let Some(stripped) = text.strip_suffix(" (deleted)") {
            text = stripped.to_owned();
        }
        // Only a file directly in this Git directory can be a lock or a file the Git holds there;
        //  its parent text is compared without canonicalizing a foreign path.
        if Path::new(text.as_str()).parent() != Some(git_dir) {
            continue;
        }
        // The record is read through the bounded reader that never builds a huge record for a descriptor
        //  that is not a file of a file system.
        let record: Record = descriptor_record(process, number.as_os_str(), Targeted::RealFile);
        let Record::Text(record_text) = record else {
            continue;
        };
        if descriptor_is_open_for_writing(record_text.as_str()) {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether a process is the commit service itself.
/// Why:
///  The service is a program the wrapper starts and must not be taken for a Git that uses the index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isCommitService(args) // the service mode words follow the program name
/// ```
fn is_commit_service(arguments: &[u8]) -> bool {
    let parts: Vec<&[u8]> = arguments
        .split(|byte| return *byte == 0)
        .filter(|part| return !part.is_empty())
        .collect();
    return parts
        .windows(2)
        .any(|pair| return pair[0] == b"service" && pair[1] == b"run");
}

/// What:
///  Whether no live Git using the repository's index started at or before the lock.
/// Why:
///  This is the process look the unowned removal takes from outside,
///  so the release and its controls run the same code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// noLiveGitWriterInRepository(index, lockCtimeMs)
/// ```
pub(crate) fn no_live_git_writer_in_repository(
    index: &Path,
    lock_ctime_ms: i64,
) -> bool {
    return live_git_writer_in_repository(index, lock_ctime_ms).is_none();
}

/// What:
///  The one live Git process using this index that started at or before the lock,
///  when there is one.
/// Why:
///  The service waits for that process instead of asking the whole process table again;
///  a `None` is the same proof `no_live_git_writer_in_repository` answers `true` for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// liveGitWriterInRepository(index, lockCtimeMs) // pid | undefined
/// ```
pub(crate) fn live_git_writer_in_repository(
    index: &Path,
    lock_ctime_ms: i64,
) -> Option<i64> {
    return live_git_writer_within(
        Path::new("/proc"),
        index,
        lock_ctime_ms,
        std::time::Instant::now() + HOLDER_SCAN_TIME_BUDGET,
    );
}

/// What:
///  `live_git_writer_in_repository` over the process table at `proc_root`,
///  stopping at `deadline`.
/// Why:
///  A control can give a process table and a deadline of its own,
///  so the bound is shown without waiting on the host's processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// liveGitWriterWithin(procRoot, index, lockCtimeMs, deadline) // pid | undefined
/// ```
fn live_git_writer_within(
    proc_root: &Path,
    index: &Path,
    lock_ctime_ms: i64,
    deadline: std::time::Instant,
) -> Option<i64> {
    let git_dir: PathBuf = canonical_or_self(index.parent().unwrap_or(Path::new(".")));
    let worktree_root: Option<PathBuf> = worktree_root_of_git_dir(git_dir.as_path());
    let Ok(entries) = std::fs::read_dir(proc_root) else {
        return None;
    };
    for entry in entries.flatten() {
        if std::time::Instant::now() >= deadline {
            return None;
        }
        let name: std::ffi::OsString = entry.file_name();
        let Some(text) = name.to_str() else {
            continue;
        };
        if !text.bytes().all(|byte| return byte.is_ascii_digit()) {
            continue;
        }
        let Ok(pid) = text.parse::<i64>() else {
            continue;
        };
        if pid == i64::from(std::process::id()) {
            continue;
        }
        let process: PathBuf = proc_root.join(text);
        let comm_path: PathBuf = process.join("comm");
        let comm: String = match read_plain_text_at(comm_path.as_path(), GIT_FILE_LIMIT) {
            Ok(found) => found.trim().to_owned(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => continue,
        };
        if !names_git_command(comm.as_str()) {
            continue;
        }
        let cmdline: PathBuf = process.join("cmdline");
        if let Ok(arguments) = read_plain_file(cmdline.as_path(), GIT_FILE_LIMIT)
            && is_commit_service(arguments.as_slice())
        {
            continue;
        }
        if git_uses_this_index_and_started_before(
            process.as_path(),
            pid,
            git_dir.as_path(),
            worktree_root.as_deref(),
            lock_ctime_ms,
            deadline,
        ) {
            return Some(pid);
        }
    }
    return None;
}

/// Controls of this look stay out of the release executable.
#[cfg(test)]
#[path = "service_git_writer_look_tests.rs"]
mod tests;
