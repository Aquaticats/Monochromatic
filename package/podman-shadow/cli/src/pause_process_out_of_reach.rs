//! What:
//! Decides whether starting the real Podman from this user namespace would make it delete the account's
//! `pause.pid` because it cannot open or read the pause process that file names.
//! Why:
//! Podman 6.2.1's rootless shortcut opens `/proc/<pid>/ns/user` and `/proc/<pid>/ns/mnt` of the process in
//! `pause.pid` and calls `check_stale_pause_pid` when that fails (`pkg/rootless/rootless_linux.c`).
//! `is_pause_process` reads `/proc/<pid>/environ` and treats every error as "not a pause process",
//! so a process in a user namespace of its own unlinks a pause process it may not see and then fails with 125.
//! A call that needs a pause process is refused there,
//! help and version calls go on without `XDG_RUNTIME_DIR` so Podman's shortcut cannot open the note,
//! and every doubt starts the real program unchanged.
//!
//! The files of this folder,
//! each using only the ones before it:
//! what a call asks of Podman (`which_calls_need_the_pause_process.rs`),
//! and whether Podman can reach the pause process (`reaching_the_pause_process.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type PauseNoteCheck = { procRoot: string; stateDir: string; ownUid: number };
//! export type PauseNoteDecision = { kind: 'start' } | { kind: 'startWithoutRuntimeDir' } | { kind: 'refuse'; message: string };
//! export function decisionForCall(check: PauseNoteCheck, words: string[]): PauseNoteDecision
//! ```

/// Import the file-system calls for `/proc` and Podman's state folder.
use std::fs;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Import the fixed state file names.
use crate::constants::{
    NAMESPACE_HANDLES_FILE,
    PAUSE_PID_FILE,
};

/// Whether Podman can enter or open the pause process named by `pause.pid`.
mod reaching_the_pause_process;
/// Which calls of Podman 6.2.1 touch its pause process or print help and the version.
mod which_calls_need_the_pause_process;

/// What:
/// `PauseNoteDecision` is what the shadow does with one call from a user namespace that cannot reach the pause
/// process named by `pause.pid`.
/// Why:
/// The three cases differ in whether the real Podman starts and with what environment:
/// a call that needs a pause process is refused with Podman's own 125,
/// a call that only prints help or the version goes on without `XDG_RUNTIME_DIR` so Podman's C shortcut cannot
/// open the note,
/// and every other call goes on unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PauseNoteDecision =
///   | { kind: 'start' }
///   | { kind: 'startWithoutRuntimeDir' }
///   | { kind: 'refuse'; message: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PauseNoteDecision {
    /// Start the real Podman with the environment as it stands.
    Start,
    /// Start the real Podman with `XDG_RUNTIME_DIR` removed.
    StartWithoutRuntimeDir,
    /// Do not start the real Podman;
    /// print this one line and answer Podman's own status 125.
    Refuse(String),
}

/// What:
/// `PauseNoteCheck` is everything this decision reads of the computer.
/// Why:
/// A unit test can hand in a fixture folder instead of `/proc`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PauseNoteCheck = { procRoot: string; stateDir: string; ownUid: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PauseNoteCheck {
    /// The folder holding process folders,
    /// `/proc` on Linux.
    pub proc_root: PathBuf,
    /// Podman's rootless state folder,
    /// holding `pause.pid` and `ns_handles`.
    pub state_dir: PathBuf,
    /// The effective user id of this process.
    pub own_uid: u32,
}

/// What:
/// `fn pid_of_a_pause_file(text: &str) -> Option<u32>` reads the process number one `pause.pid` holds.
/// Why:
/// `Option<u32>` is the present-or-absent wrapper of Rust,
/// where TS would write `number | undefined`;
/// a file that cannot be read as a number is no number this shadow may act on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pidOfPauseFile = (text: string): number | undefined => {
///   const n = Number(text.trim()); return Number.isInteger(n) && n > 0 ? n : undefined;
/// }
/// ```
fn pid_of_a_pause_file(text: &str) -> Option<u32> {
    return match text.trim().parse::<u32>() {
        Ok(number) if number > 0 => Some(number),
        _ => None,
    };
}

/// What:
/// `fn uid_map_is_the_initial_user_namespace(text: &str) -> bool` says whether a `/proc/self/uid_map` text is the
/// kernel's one mapping of the first user namespace.
/// Why:
/// The first user namespace maps id 0 to id 0 for the full 32-bit range;
/// `u32::MAX` is that range's length without spelling a magic number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isInitial = (text: string): boolean => {
///   const lines = text.trim().split('\n');
///   return lines.length === 1 && lines[0].trim() === `0 0 ${0xffffffff}`;
/// }
/// ```
fn uid_map_is_the_initial_user_namespace(text: &str) -> bool {
    let mut lines = text.lines().filter(|line| return !line.trim().is_empty());
    let Some(line) = lines.next() else {
        return false;
    };
    if lines.next().is_some() {
        return false;
    }
    let fields: Vec<&str> = line.split_whitespace().collect();
    if fields.len() != 3 {
        return false;
    }
    let Ok(inside) = fields[0].parse::<u32>() else {
        return false;
    };
    let Ok(outside) = fields[1].parse::<u32>() else {
        return false;
    };
    let Ok(count) = fields[2].parse::<u32>() else {
        return false;
    };
    return inside == 0 && outside == 0 && count == u32::MAX;
}

/// What:
/// `fn own_user_namespace_is_the_first(proc_root: &Path) -> Option<bool>` answers whether this process stands in
/// the first user namespace,
/// the one the ordinary account's shell runs in.
/// Why:
/// The ordinary call pays only this one read and then goes straight to the real Podman;
/// `None` means the answer could not be read and the real program starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ownUsernsIsFirst = (procRoot: string): boolean | undefined => {
///   try { return uidMapIsTheInitial(fs.readFileSync(`${procRoot}/self/uid_map`, 'utf8')); }
///   catch { return undefined; }
/// }
/// ```
fn own_user_namespace_is_the_first(proc_root: &Path) -> Option<bool> {
    let map_file: PathBuf = proc_root.join("self").join("uid_map");
    let text: String = fs::read_to_string(map_file).ok()?;
    return Some(uid_map_is_the_initial_user_namespace(&text));
}

/// What:
/// `pub fn decision_for_call(check: &PauseNoteCheck, words: &[&str]) -> PauseNoteDecision` decides what the shadow
/// does with one call from a user namespace that may not see Podman's pause process.
/// Why:
/// The ordinary call from the first user namespace pays only the one `uid_map` read and starts Podman unchanged;
/// every doubtful read answers `Start`,
/// so the real program is left to its own judgement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function decisionForCall(check: PauseNoteCheck, words: string[]): PauseNoteDecision
/// ```
pub fn decision_for_call(
    check: &PauseNoteCheck,
    words: &[&str],
) -> PauseNoteDecision {
    let uses_shortcut: bool = which_calls_need_the_pause_process::can_use_shortcut(words);
    let help_or_version: bool =
        which_calls_need_the_pause_process::call_asks_for_help_or_version(words);
    let needs_pause: bool =
        !help_or_version && which_calls_need_the_pause_process::call_needs_a_pause_process(words);
    if !needs_pause && !uses_shortcut {
        return PauseNoteDecision::Start;
    }
    let Some(is_first) = own_user_namespace_is_the_first(&check.proc_root) else {
        return PauseNoteDecision::Start;
    };
    if is_first || check.own_uid == 0 {
        return PauseNoteDecision::Start;
    }
    let handles: PathBuf = check.state_dir.join(NAMESPACE_HANDLES_FILE);
    if fs::metadata(handles).is_ok() {
        return PauseNoteDecision::Start;
    }
    let pause_file: PathBuf = check.state_dir.join(PAUSE_PID_FILE);
    let Ok(text) = fs::read_to_string(&pause_file) else {
        return PauseNoteDecision::Start;
    };
    let Some(pid) = pid_of_a_pause_file(&text) else {
        return PauseNoteDecision::Start;
    };
    let proc_folder: PathBuf = check.proc_root.join(pid.to_string());
    if fs::metadata(&proc_folder).is_err() {
        return PauseNoteDecision::Start;
    }
    if reaching_the_pause_process::podman_can_reach_the_pause_process(check, &proc_folder) {
        return PauseNoteDecision::Start;
    }
    if !reaching_the_pause_process::is_pause_process(&proc_folder, check.own_uid) {
        return PauseNoteDecision::Start;
    }
    if help_or_version {
        return PauseNoteDecision::StartWithoutRuntimeDir;
    }
    return PauseNoteDecision::Refuse(format!(
        "this call runs in a user namespace of its own, where Podman cannot reach the pause process {pid} named by {}; starting Podman here would make it delete that file and then fail, so nothing was started; call the same command from outside this namespace through your user manager: systemd-run --user --pipe --wait podman ...",
        pause_file.display()
    ));
}

/// The unit tests of the user namespace map reading.
#[cfg(test)]
mod tests {
    /// Import the decision under test.
    use super::{
        pid_of_a_pause_file,
        uid_map_is_the_initial_user_namespace,
    };

    #[test]
    fn the_first_user_namespace_map_is_recognized() {
        let text: String = format!("0 0 {}\n", u32::MAX);
        assert!(uid_map_is_the_initial_user_namespace(&text));
    }

    #[test]
    fn a_user_namespace_of_its_own_is_not_the_first() {
        let uid: u32 = unsafe { libc::geteuid() };
        let text: String = format!("{uid} {uid} 1\n");
        assert!(!uid_map_is_the_initial_user_namespace(&text));
    }

    #[test]
    fn a_pause_file_without_a_positive_number_names_nothing() {
        assert_eq!(pid_of_a_pause_file(""), None);
        assert_eq!(pid_of_a_pause_file("0"), None);
        assert_eq!(pid_of_a_pause_file("not a number"), None);
        assert_eq!(pid_of_a_pause_file(" 42\n"), Some(42));
    }
}
