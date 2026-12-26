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
///  not the main one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// worksInThisGitDir(cwd, args, gitDir) // nearest .git of cwd, -C, --work-tree, or --git-dir equals gitDir
/// ```
fn works_in_this_git_dir(
    cwd: Option<&Path>,
    arguments: &[u8],
    git_dir: &Path,
) -> bool {
    if let Some(directory) = cwd
        && nearest_git_dir(directory) == Some(git_dir.to_path_buf())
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
                && nearest_git_dir(path.as_path()) == Some(git_dir.to_path_buf())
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
                && canonical_or_self(path.as_path()) == git_dir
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
                && nearest_git_dir(path.as_path()) == Some(git_dir.to_path_buf())
            {
                return true;
            }
            index += 1;
            continue;
        }
        if let Some(value) = argument.strip_prefix(b"--work-tree=") {
            if let Some(path) = resolve_option_path(cwd, value)
                && nearest_git_dir(path.as_path()) == Some(git_dir.to_path_buf())
            {
                return true;
            }
            index += 1;
            continue;
        }
        if let Some(value) = argument.strip_prefix(b"--git-dir=") {
            if let Some(path) = resolve_option_path(cwd, value)
                && canonical_or_self(path.as_path()) == git_dir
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
///  path options or an open file directly in this Git directory tie it to this index;
///  a process whose start cannot be read or whose command line cannot be read is no evidence that it wrote the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gitUsesThisIndexAndStartedBefore(pid, gitDir, lockCtimeMs)
/// ```
fn git_uses_this_index_and_started_before(
    pid: i64,
    git_dir: &Path,
    lock_ctime_ms: i64,
) -> bool {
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
    let process: PathBuf = PathBuf::from(format!("/proc/{pid}"));
    let cwd: Option<PathBuf> = std::fs::read_link(process.join("cwd"))
        .ok()
        .map(|path| return canonical_or_self(path.as_path()));
    let Ok(arguments) = read_plain_file(process.join("cmdline").as_path(), GIT_FILE_LIMIT) else {
        return false;
    };
    if works_in_this_git_dir(cwd.as_deref(), arguments.as_slice(), git_dir) {
        return true;
    }
    let Ok(descriptors) = std::fs::read_dir(process.join("fd")) else {
        return false;
    };
    for entry in descriptors.flatten() {
        let number: std::ffi::OsString = entry.file_name();
        let Ok(target) = std::fs::read_link(entry.path()) else {
            continue;
        };
        let mut text: String = target.to_string_lossy().into_owned();
        if let Some(stripped) = text.strip_suffix(" (deleted)") {
            text = stripped.to_owned();
        }
        let resolved: PathBuf = canonical_or_self(Path::new(text.as_str()));
        if resolved.parent().map(canonical_or_self).as_deref() != Some(git_dir) {
            continue;
        }
        // Only a descriptor opened for writing is a holder of a lock or of a file directly in this Git directory;
        //  a reader is no holder, and a record that cannot be read keeps nothing.
        let record_path: PathBuf = process.join("fdinfo").join(number);
        let Ok(record) = read_plain_text_at(record_path.as_path(), GIT_FILE_LIMIT) else {
            continue;
        };
        if monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::descriptor_record::descriptor_is_open_for_writing(
            record.as_str(),
        ) {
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
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::note("live-git-writer-scan");
    let git_dir: PathBuf = canonical_or_self(index.parent().unwrap_or(Path::new(".")));
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return None;
    };
    for entry in entries.flatten() {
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
        let comm_path: PathBuf = PathBuf::from(format!("/proc/{pid}/comm"));
        let comm: String = match read_plain_text_at(comm_path.as_path(), GIT_FILE_LIMIT) {
            Ok(found) => found.trim().to_owned(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => continue,
        };
        if !names_git_command(comm.as_str()) {
            continue;
        }
        let cmdline: PathBuf = PathBuf::from(format!("/proc/{pid}/cmdline"));
        if let Ok(arguments) = read_plain_file(cmdline.as_path(), GIT_FILE_LIMIT)
            && is_commit_service(arguments.as_slice())
        {
            continue;
        }
        if git_uses_this_index_and_started_before(pid, git_dir.as_path(), lock_ctime_ms) {
            return Some(pid);
        }
    }
    return None;
}

/// Controls of this look stay out of the release executable.
#[cfg(test)]
#[path = "service_git_writer_look_tests.rs"]
mod tests;
