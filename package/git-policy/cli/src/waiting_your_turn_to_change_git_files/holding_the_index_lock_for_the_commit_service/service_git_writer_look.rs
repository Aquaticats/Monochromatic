//! What:
//!  The look at the living processes that asks whether a Git working in this repository
//!  started at or before a lock and may still be writing it.
//! Why:
//!  Any Git on the computer is not evidence that a lock in this repository is in use:
//!  another repository's Git runs on the same computer all the time.
//!  Only a live Git whose working directory or arguments name this worktree or Git directory,
//!  or that holds a file of this Git directory open,
//!  and that started no later than the lock counts as its possible writer.
//!  What cannot be read about a process is no evidence that it uses the lock,
//!  so it keeps nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! noLiveGitWriterInRepository(index, lockCtimeMs) // true when no older live Git works in this repository
//! ```

/// What:
///  The one reader of a Git directory's `commondir` file.
/// Why:
///  A linked worktree's own Git directory and its common Git directory are both files of this repository.
use crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::common_directory_of_a_git_directory::common_directory_of;
/// What:
///  The reader of a `.git` pointer file that never waits on a pipe.
/// Why:
///  A linked worktree's `gitdir` file names its worktree,
///  and a named pipe at that name must not hold a removal.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    GIT_FILE_LIMIT,
    read_plain_file,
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
///  The worktree root of a Git directory when one can be read.
/// Why:
///  A Git whose working directory is inside this worktree works in this repository;
///  a linked worktree's `gitdir` file names its worktree,
///  and a plain `.git` directory sits in its worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// worktreeRootOf(gitDir) // parent of the .git pointer target, or parent of gitDir when named .git
/// ```
fn worktree_root_of(git_dir: &Path) -> Option<PathBuf> {
    let pointer: PathBuf = git_dir.join("gitdir");
    if let Ok(bytes) = read_plain_file(pointer.as_path(), GIT_FILE_LIMIT) {
        let mut end: usize = bytes.len();
        while end > 0 && (bytes[end - 1] == b'\r' || bytes[end - 1] == b'\n') {
            end -= 1;
        }
        let line: &[u8] = &bytes[..end];
        if let Some(named) = line.strip_prefix(b"gitdir: ") {
            let destination: PathBuf = git_dir.join(std::ffi::OsStr::from_bytes(named));
            if destination
                .file_name()
                .and_then(|name| return name.to_str())
                == Some(".git")
            {
                return destination.parent().map(Path::to_path_buf);
            }
        }
    }
    if git_dir.file_name().and_then(|name| return name.to_str()) == Some(".git") {
        return git_dir.parent().map(Path::to_path_buf);
    }
    return None;
}

/// What:
///  Whether a command argument names a given path,
///  as the argument itself,
///  a path below it,
///  or the value of an option.
/// Why:
///  Git may be started with `-C`,
///  `--git-dir` or `--work-tree`,
///  and a path only name a repository when it matches whole path components.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// argumentNamesPath(arg, path) // arg === path || arg.startsWith(path + '/') || arg.endsWith('=' + path) || ...
/// ```
fn argument_names_path(
    argument: &[u8],
    path: &[u8],
) -> bool {
    if path.is_empty() {
        return false;
    }
    let mut index: usize = 0;
    while index + path.len() <= argument.len() {
        if &argument[index..index + path.len()] == path {
            let starts_clean: bool =
                index == 0 || matches!(argument[index - 1], b'=' | b' ' | b'"' | b'\'');
            let end: usize = index + path.len();
            let ends_clean: bool = end == argument.len()
                || argument[end] == b'/'
                || matches!(argument[end], b' ' | b'"' | b'\'');
            if starts_clean && ends_clean {
                return true;
            }
        }
        index += 1;
    }
    return false;
}

/// What:
///  Whether one live Git process may be writing a lock made at `lock_ctime_ms`
///  and works in this repository.
/// Why:
///  A process's working directory,
///  arguments or open files of the Git directory tie it to this repository;
///  a process whose start cannot be read is no evidence that it wrote the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gitWorksHereAndStartedBefore(pid, paths, lockCtimeMs)
/// ```
fn git_works_here_and_started_before(
    pid: i64,
    git_dir: &Path,
    common_dir: &Path,
    worktree: Option<&Path>,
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
    if let Ok(cwd) = std::fs::read_link(process.join("cwd")) {
        let resolved: PathBuf = canonical_or_self(cwd.as_path());
        for inside in [Some(git_dir), Some(common_dir), worktree] {
            if let Some(root) = inside
                && resolved.starts_with(canonical_or_self(root).as_path())
            {
                return true;
            }
        }
    }
    if let Ok(arguments) = std::fs::read(process.join("cmdline")) {
        for argument in arguments
            .split(|byte| return *byte == 0)
            .filter(|part| return !part.is_empty())
        {
            for named in [Some(git_dir), Some(common_dir), worktree] {
                if let Some(root) = named
                    && argument_names_path(argument, root.as_os_str().as_bytes())
                {
                    return true;
                }
            }
        }
    }
    if let Ok(descriptors) = std::fs::read_dir(process.join("fd")) {
        let git_root: PathBuf = canonical_or_self(git_dir);
        let common_root: PathBuf = canonical_or_self(common_dir);
        for entry in descriptors.flatten() {
            let Ok(target) = std::fs::read_link(entry.path()) else {
                continue;
            };
            let resolved: PathBuf = canonical_or_self(target.as_path());
            if resolved.starts_with(git_root.as_path())
                || resolved.starts_with(common_root.as_path())
            {
                return true;
            }
        }
    }
    return false;
}

/// What:
///  Whether no live Git process works in the repository of `index` and started at or before the lock.
/// Why:
///  This is the process look the unowned removal takes from outside,
///  so the release and its controls run the same code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// noLiveGitWriterInRepository(index, lockCtimeMs)
/// ```
pub fn no_live_git_writer_in_repository(
    index: &Path,
    lock_ctime_ms: i64,
) -> bool {
    let git_dir: &Path = index.parent().unwrap_or(Path::new("."));
    let common: PathBuf = common_directory_of(git_dir);
    let worktree: Option<PathBuf> = worktree_root_of(git_dir);
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return true;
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
        let comm: String = match std::fs::read_to_string(format!("/proc/{pid}/comm")) {
            Ok(found) => found.trim().to_owned(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => continue,
        };
        if !names_git_command(comm.as_str()) {
            continue;
        }
        if git_works_here_and_started_before(
            pid,
            git_dir,
            common.as_path(),
            worktree.as_deref(),
            lock_ctime_ms,
        ) {
            return false;
        }
    }
    return true;
}

/// Controls of this look stay out of the release executable.
#[cfg(test)]
#[path = "service_git_writer_look_tests.rs"]
mod tests;
