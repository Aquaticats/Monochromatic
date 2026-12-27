//! What:
//! Decides whether starting the real Podman from this user namespace would make it delete the account's
//! `pause.pid` because it cannot open or read the pause process that file names.
//! Why:
//! Podman 6.2.1's rootless shortcut opens `/proc/<pid>/ns/user` and `/proc/<pid>/ns/mnt` of the process in
//! `pause.pid` and calls `check_stale_pause_pid` when that fails (`pkg/rootless/rootless_linux.c`).
//! `is_pause_process` reads `/proc/<pid>/environ` and treats every error as "not a pause process",
//! so a process in a user namespace of its own unlinks a pause process it may not see and then fails with 125.
//! Only a call that would take that shortcut and actually names a pause process is refused;
//! every doubt starts the real program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type PauseNoteCheck = { procRoot: string; stateDir: string; ownUid: number };
//! export function refusalIfCallWouldLosePauseNote(check: PauseNoteCheck, words: string[]): string | undefined
//! ```

/// Import the file-system calls for `/proc` and Podman's state folder.
use std::fs;
/// Import the open file type used to walk a user namespace upward.
use std::fs::File;
/// Import the descriptor traits the namespace parent call needs.
use std::os::fd::{
    AsRawFd,
    FromRawFd,
    OwnedFd,
};
/// Import the owner and file-identity fields of `/proc` entries.
use std::os::unix::fs::MetadataExt;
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
/// Import the option family of `run` and `create`.
use crate::options::CommandFamily;
/// Import the `run`,
/// `create` and `build` option scans that find a help or version request.
use crate::podman_option_scans::{
    scan_build,
    scan_run_like,
};
/// Import the command reader and its command kinds.
use crate::podman_words::{
    CommandKind,
    ScannedCommand,
    read_command,
};

/// What:
/// `MOST_NESTED_USER_NAMESPACES: usize` is the kernel's own limit on how deeply user namespaces may nest
/// (`user_namespaces(7)`).
/// Why:
/// `usize` matches the standard library's container lengths and loop counters;
/// `u32` and `i32` are the sibling integer types for stored values rather than lengths.
/// Bounding the walk keeps a broken kernel answer from looping forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_NESTED_USER_NAMESPACES = 32
/// ```
const MOST_NESTED_USER_NAMESPACES: usize = 32;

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
/// `fn pids_of_a_pause_file(text: &str) -> Option<u32>` reads the process number one `pause.pid` holds.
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
/// `fn asks_for_help(words: &[&str], start: usize) -> bool` says whether the words after `start` ask for help
/// before a literal `--`.
/// Why:
/// Podman answers help before it joins any pause process;
/// the call must go on unchanged and must not be refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asksForHelp = (words: string[], start: number): boolean =>
///   words.slice(start).some(w => w === '--help' || w === '-h')
/// ```
fn asks_for_help(
    words: &[&str],
    start: usize,
) -> bool {
    for word in words.iter().skip(start) {
        if *word == "--" {
            return false;
        }
        if *word == "--help" || *word == "-h" {
            return true;
        }
    }
    return false;
}

/// What:
/// `fn call_needs_a_pause_process(words: &[&str]) -> bool` says whether the words after `podman` name a call that
/// Podman's own code sends through its pause process.
/// Why:
/// Help,
/// version,
/// `mount`,
/// `machine`,
/// `context`,
/// `search`,
/// `compose`,
/// `container` and `image` mount or scp,
/// `volume mount` and shell completion need no pause process
/// (`can_use_shortcut` and the `ParentNSRequired` annotations of Podman 6.2.1);
/// a call the shadow cannot read answers false so the real program starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const needsPause = (words: string[]): boolean => { /* command and option checks */ }
/// ```
fn call_needs_a_pause_process(words: &[&str]) -> bool {
    let Some(found) = read_command(words) else {
        return false;
    };
    if matches!(
        found.kind,
        CommandKind::Build | CommandKind::Run | CommandKind::Create
    ) {
        let help_in_options: bool = match found.kind {
            CommandKind::Build => {
                scan_build(words, found.options_start).is_some_and(|scan| return scan.saw_help)
            }
            CommandKind::Run => scan_run_like(words, found.options_start, CommandFamily::Run)
                .is_some_and(|scan| return scan.saw_help),
            CommandKind::Create => scan_run_like(words, found.options_start, CommandFamily::Create)
                .is_some_and(|scan| return scan.saw_help),
            _ => false,
        };
        return !help_in_options;
    }
    if asks_for_help(words, found.options_start) {
        return false;
    }
    if matches!(
        found.kind,
        CommandKind::SystemMigrate | CommandKind::SystemReset
    ) {
        return true;
    }
    return command_path_needs_a_pause_process(words, &found);
}

/// What:
/// `fn command_path_needs_a_pause_process(words: &[&str], found: &ScannedCommand) -> bool` checks the command words
/// of a call the scanner only calls `other`.
/// Why:
/// Only these commands pass Podman without a pause process;
/// every other command the scanner can read needs one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const otherNeedsPause = (words: string[], found: ScannedCommand): boolean => {
///   const first = words[found.command_word_indices[0]];
///   if (NO_PAUSE_COMMANDS.has(first)) return false;
///   ...
/// }
/// ```
fn command_path_needs_a_pause_process(
    words: &[&str],
    found: &ScannedCommand,
) -> bool {
    let first_index: usize = found.command_word_indices[0];
    let first: &str = words[first_index];
    if matches!(
        first,
        "mount" | "machine" | "version" | "context" | "search" | "compose" | "help" | "completion"
    ) {
        return false;
    }
    if let Some(second_index) = found.command_word_indices.get(1) {
        let second: &str = words[*second_index];
        if matches!(first, "container" | "image") && matches!(second, "mount" | "scp") {
            return false;
        }
    }
    if first == "volume"
        && let Some(second) = words.get(first_index + 1)
        && *second == "mount"
    {
        return false;
    }
    return true;
}

/// What:
/// `fn base_name(bytes: &[u8]) -> &[u8]` is what follows the last slash of a command argument.
/// Why:
/// `/usr/bin/podman` and `podman` are one program;
/// bytes are used because a command line need not be UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const baseName = (a: Buffer) => a.subarray(a.lastIndexOf(47) + 1)
/// ```
fn base_name(bytes: &[u8]) -> &[u8] {
    return bytes
        .rsplit(|byte| return *byte == b'/')
        .next()
        .unwrap_or(bytes);
}

/// What:
/// `fn is_pause_process(proc_folder: &Path, own_uid: u32) -> bool` says whether the process folder belongs to
/// this account and is one of Podman's pause processes by its program and arguments.
/// Why:
/// `/proc/<pid>/environ` is never read here;
/// Podman's pause process is `catatonit -P` or the `podman pause` fallback named in its own source
/// (`pkg/rootless/rootless_linux.c`,
/// `do_pause`).
/// An unrelated live process keeps the real program starting so Podman can clean a stale number itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isPauseProcess = (folder: string, ownUid: number): boolean => { /* comm and cmdline checks */ }
/// ```
fn is_pause_process(
    proc_folder: &Path,
    own_uid: u32,
) -> bool {
    let Ok(metadata) = fs::metadata(proc_folder) else {
        return false;
    };
    if metadata.uid() != own_uid {
        return false;
    }
    let Ok(comm_text) = fs::read_to_string(proc_folder.join("comm")) else {
        return false;
    };
    let comm: &str = comm_text.trim();
    let Ok(raw_command_line) = fs::read(proc_folder.join("cmdline")) else {
        return false;
    };
    let arguments: Vec<&[u8]> = raw_command_line
        .split(|byte| return *byte == 0)
        .filter(|part| return !part.is_empty())
        .collect();
    if comm == "catatonit" {
        return arguments.len() == 2 && arguments[0] == b"catatonit" && arguments[1] == b"-P";
    }
    if comm == "podman pause" {
        return arguments.len() == 1 && base_name(arguments[0]) == b"podman";
    }
    return false;
}

/// What:
/// `fn same_namespace(left: &fs::Metadata, right: &fs::Metadata) -> bool` says whether two namespace handles name
/// the same kernel namespace.
/// Why:
/// A namespace is identified by its device and inode number,
/// which `/proc` puts on its `ns/*` handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sameNamespace = (a: Stats, b: Stats) => a.dev === b.dev && a.ino === b.ino
/// ```
fn same_namespace(
    left: &fs::Metadata,
    right: &fs::Metadata,
) -> bool {
    return left.dev() == right.dev() && left.ino() == right.ino();
}

/// What:
/// `fn user_namespace_is_ours_or_below(check: &PauseNoteCheck, target: &File) -> bool` says whether `target`
/// names this process's user namespace or a user namespace below it.
/// Why:
/// Podman can enter a namespace of its own or one below it;
/// `NS_GET_PARENT` walks a namespace upward to the first user namespace,
/// where the kernel answers `EPERM` and the walk stops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const usernsIsOursOrBelow = (check: PauseNoteCheck, target: File): boolean => { /* ioctl NS_GET_PARENT */ }
/// ```
fn user_namespace_is_ours_or_below(
    check: &PauseNoteCheck,
    target: &File,
) -> bool {
    let own_path: PathBuf = check.proc_root.join("self").join("ns").join("user");
    let Ok(own_metadata) = fs::metadata(own_path) else {
        return false;
    };
    let Ok(target_metadata) = target.metadata() else {
        return false;
    };
    if same_namespace(&own_metadata, &target_metadata) {
        return true;
    }
    let Ok(mut current) = target.try_clone() else {
        return false;
    };
    for _ in 0..MOST_NESTED_USER_NAMESPACES {
        let parent_fd: libc::c_int =
            unsafe { libc::ioctl(current.as_raw_fd(), libc::NS_GET_PARENT) };
        if parent_fd < 0 {
            return false;
        }
        let parent: File = File::from(unsafe { OwnedFd::from_raw_fd(parent_fd) });
        let Ok(parent_metadata) = parent.metadata() else {
            return false;
        };
        if same_namespace(&own_metadata, &parent_metadata) {
            return true;
        }
        current = parent;
    }
    return false;
}

/// What:
/// `fn podman_can_reach_the_pause_process(check: &PauseNoteCheck, proc_folder: &Path) -> bool` opens the same
/// namespace handles Podman opens and asks whether its user namespace is ours or below ours.
/// Why:
/// Opening `ns/user` and `ns/mnt` is what Podman itself meets before it calls `check_stale_pause_pid`;
/// a pause process it can open and join or enter is not one this shadow may refuse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const podmanCanReach = (check: PauseNoteCheck, folder: string): boolean => {
///   const user = tryOpen(`${folder}/ns/user`); const mnt = tryOpen(`${folder}/ns/mnt`);
///   return user !== undefined && mnt !== undefined && usernsIsOursOrBelow(check, user);
/// }
/// ```
fn podman_can_reach_the_pause_process(
    check: &PauseNoteCheck,
    proc_folder: &Path,
) -> bool {
    let Ok(user_namespace) = File::open(proc_folder.join("ns").join("user")) else {
        return false;
    };
    if File::open(proc_folder.join("ns").join("mnt")).is_err() {
        return false;
    }
    return user_namespace_is_ours_or_below(check, &user_namespace);
}

/// What:
/// `pub fn refusal_if_call_would_lose_pause_note(check: &PauseNoteCheck, words: &[&str]) -> Option<String>`
/// answers the one line that refuses a call that would make Podman delete its pause note.
/// Why:
/// `Option<String>` is Rust's present-or-absent wrapper,
/// where TS would write `string | undefined`;
/// `None` means the real program starts,
/// and every unreadable or doubtful fact answers `None`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function refusalIfCallWouldLosePauseNote(check: PauseNoteCheck, words: string[]): string | undefined
/// ```
pub fn refusal_if_call_would_lose_pause_note(
    check: &PauseNoteCheck,
    words: &[&str],
) -> Option<String> {
    if !call_needs_a_pause_process(words) {
        return None;
    }
    let Some(is_first) = own_user_namespace_is_the_first(&check.proc_root) else {
        return None;
    };
    if is_first || check.own_uid == 0 {
        return None;
    }
    let handles: PathBuf = check.state_dir.join(NAMESPACE_HANDLES_FILE);
    if fs::metadata(handles).is_ok() {
        return None;
    }
    let pause_file: PathBuf = check.state_dir.join(PAUSE_PID_FILE);
    let text: String = fs::read_to_string(&pause_file).ok()?;
    let pid: u32 = pid_of_a_pause_file(&text)?;
    let proc_folder: PathBuf = check.proc_root.join(pid.to_string());
    if fs::metadata(&proc_folder).is_err() {
        return None;
    }
    if podman_can_reach_the_pause_process(check, &proc_folder) {
        return None;
    }
    if !is_pause_process(&proc_folder, check.own_uid) {
        return None;
    }
    return Some(format!(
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
