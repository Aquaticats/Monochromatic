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
//!  The path matching of a Git process lives beside this file in `service_git_writer_look_paths_of_a_git_process.rs`.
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
use super::service_git_writer_look_paths_of_a_git_process::canonical_or_self;
use super::service_git_writer_look_paths_of_a_git_process::works_in_this_git_dir;
use super::service_git_writer_look_paths_of_a_git_process::worktree_root_of_git_dir;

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
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::note("live-git-writer-scan");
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

/// What:
///  Whether a command line is `git update-ref ... --stdin`.
/// Why:
///  Only that child can move the branch of an open batch after the service that started it died.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isUpdateRefStdin(['git', 'update-ref', '-m', 'message', '--stdin'])
/// ```
fn is_update_ref_stdin(arguments: &[u8]) -> bool {
    let parts: Vec<&[u8]> = arguments
        .split(|byte| return *byte == 0)
        .filter(|part| return !part.is_empty())
        .collect();
    let mut index: usize = 1;
    while index < parts.len() {
        let argument: &[u8] = parts[index];
        if argument == b"-C"
            || argument == b"-c"
            || argument == b"--git-dir"
            || argument == b"--work-tree"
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
    if parts.get(index).copied() != Some(b"update-ref".as_slice()) {
        return false;
    }
    return parts[index + 1..]
        .iter()
        .any(|part| return *part == b"--stdin");
}

/// What:
///  The live `git update-ref ... --stdin` process working in this Git directory,
///  when there is one.
/// Why:
///  A killed service does not stop the Git child that moves its branch.
///  Its recovery waits for that child rather than dropping the intent of a commit it is about to land.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// branchMoveChildInRepository(gitDir, deadline) // pid | undefined
/// ```
fn branch_move_child_within(
    proc_root: &Path,
    git_dir: &Path,
    deadline: std::time::Instant,
) -> Option<i64> {
    let resolved_git_dir: PathBuf = canonical_or_self(git_dir);
    let worktree_root: Option<PathBuf> = worktree_root_of_git_dir(resolved_git_dir.as_path());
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
        let comm: String = match read_plain_text_at(process.join("comm").as_path(), GIT_FILE_LIMIT)
        {
            Ok(found) => found.trim().to_owned(),
            Err(_) => continue,
        };
        if !names_git_command(comm.as_str()) {
            continue;
        }
        let Ok(arguments) = read_plain_file(process.join("cmdline").as_path(), GIT_FILE_LIMIT)
        else {
            continue;
        };
        if !is_update_ref_stdin(arguments.as_slice()) {
            continue;
        }
        let cwd: Option<PathBuf> = std::fs::read_link(process.join("cwd")).ok();
        if works_in_this_git_dir(
            cwd.as_deref(),
            arguments.as_slice(),
            worktree_root.as_deref(),
            resolved_git_dir.as_path(),
        ) {
            return Some(pid);
        }
    }
    return None;
}

/// What:
///  The live branch-moving Git child of this repository,
///  looked for within `deadline`.
/// Why:
///  A call with the host's process table is the one the recovery makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// branchMoveChildInRepository(gitDir, deadline) // pid | undefined
/// ```
pub(crate) fn branch_move_child_in_repository(
    git_dir: &Path,
    deadline: std::time::Instant,
) -> Option<i64> {
    return branch_move_child_within(Path::new("/proc"), git_dir, deadline);
}

/// What:
///  Whether the process ended within the remaining time before `deadline`.
/// Why:
///  A pidfd says when the process ends without polling its process entry or pausing a thread;
///  the recovery waits on it while the service's landing thread is between batches and the runtime's workers stay free.
///  A process already gone before its pidfd opens ended;
///  a pidfd that cannot be opened leaves the caller holding the intent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitForProcessToEnd(pid, deadline) // poll(pidfd, remaining) > 0
/// ```
pub(crate) fn wait_for_process_to_end(
    waited_pid: i64,
    deadline: std::time::Instant,
) -> bool {
    let Ok(raw) = i32::try_from(waited_pid) else {
        return true;
    };
    let Some(process) = rustix::process::Pid::from_raw(raw) else {
        return true;
    };
    let descriptor =
        match rustix::process::pidfd_open(process, rustix::process::PidfdFlags::empty()) {
            Ok(opened) => opened,
            Err(error) if error == rustix::io::Errno::SRCH => return true,
            Err(_) => return false,
        };
    loop {
        let remaining: std::time::Duration =
            deadline.saturating_duration_since(std::time::Instant::now());
        let milliseconds: libc::c_int =
            libc::c_int::try_from(remaining.as_millis().min(i32::MAX as u128)).unwrap_or(i32::MAX);
        let mut asked: libc::pollfd = libc::pollfd {
            fd: std::os::fd::AsRawFd::as_raw_fd(&descriptor),
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: `asked` is one pollfd owned here, and the descriptor stays open until this function returns.
        let ready: libc::c_int = unsafe { libc::poll(&raw mut asked, 1, milliseconds) };
        if ready > 0 {
            return true;
        }
        if ready == 0 {
            return false;
        }
        if std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted {
            return false;
        }
    }
}

/// Controls of this look stay out of the release executable.
#[cfg(test)]
#[path = "service_git_writer_look_tests.rs"]
mod tests;
