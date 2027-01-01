//! What:
//! Puts back a running container's missing `userdata/conmon.pid` when Podman's pause process is gone,
//! by finding the container's live `conmon` process and writing its number into the file with no trailing newline.
//! Why:
//! Rootless Podman 6.2.1 reads a running container's conmon pid file when it joins no pause process,
//! and a missing file stops every Podman command of the account with
//! `fatal error, invalid internal status, unable to create a new pause process:
//! open .../userdata/conmon.pid: no such file or directory`
//! (`doc/troubleshooting/rootless-podman-invalid-internal-status-when-pause-process-status-is-read.md`).
//! The repair runs only when the pause process is gone and only after matching the process by its name,
//! its owner and its own `--conmon-pidfile` argument,
//! so no other process number is ever written.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type LostConmonCheck = { procRoot: string; runRoot: string; stateDir: string; ownUid: number };
//! export function repair(check: LostConmonCheck): Repair[] // throws on an unreadable state
//! ```

/// Import the file-system calls that read `/proc` and write the missing file.
use std::fs;
/// Import the input/output write trait.
use std::io::Write;
/// Import the trait that lends a path's exact bytes to the command-line comparison.
use std::os::unix::ffi::OsStrExt;
/// Import the trait that reads a `/proc/<pid>` folder's owner.
use std::os::unix::fs::MetadataExt;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Import the fixed file and folder names.
use crate::constants::{
    CONMON_PID_FILE,
    CONMON_PIDFILE_ARGUMENT,
    CONMON_PROGRAM_NAME,
    NAMESPACE_HANDLES_FILE,
    OVERLAY_CONTAINERS_FOLDER,
    PAUSE_PID_FILE,
};

/// What the repair reads of the computer.
#[derive(Clone, Debug)]
pub struct LostConmonCheck {
    /// The folder holding process folders,
    /// `/proc` on Linux.
    pub proc_root: PathBuf,
    /// Podman's containers run folder (`<runtime>/containers` by default).
    pub run_root: PathBuf,
    /// Podman's rootless state folder,
    /// holding `pause.pid` and `ns_handles`.
    pub state_dir: PathBuf,
    /// The effective user id of this process.
    pub own_uid: u32,
}

/// One conmon pid file this repair wrote.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Repair {
    /// The container whose userdata file was missing.
    pub container_id: String,
    /// The conmon process number written into it.
    pub pid: u32,
}

/// Whether a process folder exists in `/proc`.
fn process_is_alive(
    proc_root: &Path,
    pid: u32,
) -> bool {
    return fs::metadata(proc_root.join(pid.to_string())).is_ok();
}

/// What:
/// `fn pause_process_is_gone(check: &LostConmonCheck) -> Result<bool, String>` answers whether Podman will read
/// running containers' conmon pid files instead of joining a pause process.
/// Why:
/// `TryJoinPauseProcess` returns at once when `ns_handles` exists,
/// joins `pause.pid`'s process when that file names a live process,
/// and returns without joining when the pause pid file is missing or its process is gone.
fn pause_process_is_gone(check: &LostConmonCheck) -> Result<bool, String> {
    let handles: PathBuf = check.state_dir.join(NAMESPACE_HANDLES_FILE);
    if fs::metadata(&handles).is_ok() {
        return Ok(false);
    }
    let pause_file: PathBuf = check.state_dir.join(PAUSE_PID_FILE);
    let text: String = match fs::read_to_string(&pause_file) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(true),
        Err(error) => {
            return Err(format!(
                "{} could not be read: {error}",
                pause_file.display()
            ));
        }
    };
    let pid: u32 = match text.trim().parse::<u32>() {
        Ok(number) => number,
        Err(_) => return Ok(false),
    };
    return Ok(!process_is_alive(&check.proc_root, pid));
}

/// Whether a process's command line names `pid_file` right after `--conmon-pidfile`.
fn command_line_names_pidfile(
    command_line: &[u8],
    pid_file: &Path,
) -> bool {
    let parts: Vec<&[u8]> = command_line.split(|byte| return *byte == 0).collect();
    let wanted: &[u8] = pid_file.as_os_str().as_bytes();
    for pair in parts.windows(2) {
        if pair[0] == CONMON_PIDFILE_ARGUMENT.as_bytes() && pair[1] == wanted {
            return true;
        }
    }
    return false;
}

/// What:
/// `fn conmon_pid_for(check: &LostConmonCheck, pid_file: &Path) -> Result<Option<u32>, String>` looks through
/// `/proc` for the one live process of this account that is named `conmon` and whose command line names `pid_file`.
/// Why:
/// A pid file is written only when one process matches all three facts;
/// zero or several matches leave the file missing rather than naming a process that may not be conmon.
fn conmon_pid_for(
    check: &LostConmonCheck,
    pid_file: &Path,
) -> Result<Option<u32>, String> {
    let entries = fs::read_dir(&check.proc_root).map_err(|error| {
        return format!("{} could not be read: {error}", check.proc_root.display());
    })?;
    let mut matches: Vec<u32> = Vec::new();
    for entry_result in entries {
        let entry = match entry_result {
            Ok(found) => found,
            Err(_) => continue,
        };
        let name: String = entry.file_name().to_string_lossy().to_string();
        let pid: u32 = match name.parse::<u32>() {
            Ok(number) => number,
            Err(_) => continue,
        };
        let process_folder: PathBuf = entry.path();
        let metadata = match fs::metadata(&process_folder) {
            Ok(found) => found,
            Err(_) => continue,
        };
        if metadata.uid() != check.own_uid {
            continue;
        }
        let comm: String = match fs::read_to_string(process_folder.join("comm")) {
            Ok(found) => found.trim().to_string(),
            Err(_) => continue,
        };
        if comm != CONMON_PROGRAM_NAME {
            continue;
        }
        let command_line: Vec<u8> = match fs::read(process_folder.join("cmdline")) {
            Ok(found) => found,
            Err(_) => continue,
        };
        if command_line_names_pidfile(&command_line, pid_file) {
            matches.push(pid);
        }
    }
    if matches.len() == 1 {
        return Ok(Some(matches[0]));
    }
    return Ok(None);
}

/// What:
/// `fn write_pid_file(path: &Path, pid: u32) -> Result<bool, String>` creates the missing file with the number and no
/// trailing newline,
/// and answers whether this call created it.
/// Why:
/// Creating with `create_new` never overwrites a file Podman or another command wrote in between;
/// an existing file is left as it stands.
fn write_pid_file(
    path: &Path,
    pid: u32,
) -> Result<bool, String> {
    let mut file = match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
    {
        Ok(opened) => opened,
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => return Ok(false),
        Err(error) => {
            return Err(format!("{} could not be created: {error}", path.display()));
        }
    };
    file.write_all(pid.to_string().as_bytes())
        .map_err(|error| return format!("{} could not be written: {error}", path.display()))?;
    return Ok(true);
}

/// What:
/// `pub fn repair(check: &LostConmonCheck) -> Result<Vec<Repair>, String>` repairs every running container whose
/// conmon pid file is missing,
/// when Podman's pause process is gone.
/// Why:
/// The returned list lets the caller print one line naming what it put back;
/// a check that cannot be made answers `Err` and the caller reports it without stopping podman.
pub fn repair(check: &LostConmonCheck) -> Result<Vec<Repair>, String> {
    if !pause_process_is_gone(check)? {
        return Ok(Vec::new());
    }
    let overlay: PathBuf = check.run_root.join(OVERLAY_CONTAINERS_FOLDER);
    let entries = match fs::read_dir(&overlay) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("{} could not be read: {error}", overlay.display())),
    };
    let mut repairs: Vec<Repair> = Vec::new();
    for entry_result in entries {
        let entry = match entry_result {
            Ok(found) => found,
            Err(_) => continue,
        };
        let container_id: String = entry.file_name().to_string_lossy().to_string();
        let pid_file: PathBuf = entry.path().join("userdata").join(CONMON_PID_FILE);
        match fs::metadata(&pid_file) {
            Ok(_) => continue,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => continue,
        }
        let pid: Option<u32> = conmon_pid_for(check, &pid_file)?;
        if let Some(found) = pid
            && write_pid_file(&pid_file, found)?
        {
            repairs.push(Repair {
                container_id,
                pid: found,
            });
        }
    }
    repairs.sort_by(|left, right| return left.container_id.cmp(&right.container_id));
    return Ok(repairs);
}
