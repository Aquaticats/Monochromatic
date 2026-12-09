//! What:
//!  The parts an owner's identity is spelled in,
//! and the facts a reader compares them with:
//!  this boot's identifier,
//!  this machine's identifier,
//!  this process's PID namespace,
//!  and whether this process's `/proc` numbers it as the operating system does.
//! Why:
//!  A process number and a start tick mean something only in one boot,
//! in one PID namespace and on one machine,
//! so every record that names an owner carries those three,
//! and every reader has to say the same things about its own host before it compares them.
//! One spelling and one reading stand here,
//! so a lock's marker and a stage's maker record cannot drift apart:
//! two spellings of one boot read as two boots,
//! and the answer that follows loses a lock or a folder.
//! The holders are judged in `what_a_reader_makes_of_a_holders_identity.rs`,
//! which reads every fact this file gives.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const parts = splitIdentity('linux:8423337#5b86b6ae…#4026531836#0123abcd…');
//! const view = currentReaderView(); // { boot, scope, machine, procfsAgrees }
//! ```

use crate::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::{
    ProcessIdentityError,
    is_birth_identity,
};
use std::path::Path;
use std::sync::OnceLock;

/// What separates the parts of an identity in a marker or a stage's maker record:
/// the birth identity,
/// the boot ID,
/// the PID namespace,
/// and the machine ID.
/// Why:
///  Every holder this wrapper knows is judged by one reading of this one text,
/// so the character is written once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BOOT_SEPARATOR = '#';
/// ```
pub const BOOT_SEPARATOR: char = '#';

/// The length of a boot ID without its dashes,
/// and of a machine ID.
pub const BOOT_ID_LENGTH: usize = 32;

/// Where a machine ID is kept,
/// in the order they are tried (`/var/lib/dbus/machine-id` is the older place and often a link to the first).
const MACHINE_ID_PATHS: &[&str] = &["/etc/machine-id", "/var/lib/dbus/machine-id"];

/// What:
///  Whether a byte is a lowercase hexadecimal digit:
/// `0` to `9` or `a` to `f`.
/// Why:
///  A boot ID and a machine ID are compared as text in one spelling,
/// so an uppercase text is no evidence of either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isLowercaseHexDigit = (byte: number) => /[0-9a-f]/.test(String.fromCharCode(byte));
/// ```
fn is_lowercase_hex_digit(byte: &u8) -> bool {
    return byte.is_ascii_digit() || (b'a'..=b'f').contains(byte);
}

/// What:
///  Whether `text` is a boot ID in the one spelling the kernel and this wrapper write it:
///  32 lowercase hexadecimal digits.
/// Why:
///  An identity's boot part is compared with this host's as text,
/// and a comparison of two spellings of one boot reads as another boot,
/// which is proof that the holder is gone.
/// So the part must be in the spelling `read_boot_id` stores and `current_boot_id` answers,
/// and a part in any other spelling (capitals,
///  say) is no boot this reader can compare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /^[0-9a-f]{32}$/.test(text)
/// ```
pub fn is_boot_id(text: &str) -> bool {
    return text.len() == BOOT_ID_LENGTH && text.as_bytes().iter().all(is_lowercase_hex_digit);
}

/// Whether `text` is a machine ID:
/// 32 lowercase hexadecimal digits that are not all zero.
/// An uppercase text,
/// an all-zero one and a fresh image's `uninitialized` are no evidence of a machine,
/// and reading one as an ID would make hosts look like one machine.
pub fn is_machine_id(text: &str) -> bool {
    return text.len() == BOOT_ID_LENGTH
        && text.as_bytes().iter().all(is_lowercase_hex_digit)
        && !text.trim_start_matches('0').is_empty();
}

/// What:
///  Whether `text` is a PID namespace number:
///  digits and nothing else,
///  which is what `/proc/self/ns/pid` writes inside `pid:[...]`
///  and what an identity carries after its boot.
/// Why:
///   A part of an identity is compared only when it is the kind of text it stands for,
///  and the namespace is the one part a writer can name without a boot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /^\d+$/.test(text)
/// ```
pub(crate) fn is_pid_scope(text: &str) -> bool {
    return !text.is_empty() && text.as_bytes().iter().all(u8::is_ascii_digit);
}

/// What:
///  The boot ID of the current boot as the kernel states it,
/// lowercase and without dashes;
/// empty when it cannot be read or is not 32 hexadecimal digits.
/// Why:
///   `current_boot_id` reads it once and keeps it,
///  and every identity written from it carries one spelling,
///  so this lowers the kernel's text instead of keeping whatever case it printed:
///  a reader compares two boot parts as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readBootId = () => { try { return readFileSync('/proc/sys/kernel/random/boot_id', 'utf8').trim().replaceAll('-', '').toLowerCase(); } catch { return ''; } }
/// ```
fn read_boot_id() -> String {
    let Ok(text) = std::fs::read_to_string("/proc/sys/kernel/random/boot_id") else {
        return String::new();
    };
    let compact: String = text.trim().replace('-', "").to_ascii_lowercase();
    return if is_boot_id(compact.as_str()) {
        compact
    } else {
        String::new()
    };
}

/// The boot ID of this host's current boot,
/// without dashes,
/// or nothing when it cannot be read.
pub fn current_boot_id() -> &'static str {
    static BOOT_ID: OnceLock<String> = OnceLock::new();
    return BOOT_ID.get_or_init(read_boot_id).as_str();
}

/// What:
///  The machine ID of this host from the first of the usual files that holds one;
/// empty when none does.
/// Why:
///  `current_machine_id` reads it once and keeps it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readMachineId = () => machineIdFrom(MACHINE_ID_PATHS);
/// ```
fn read_machine_id() -> String {
    let mut paths: Vec<&Path> = Vec::new();
    for path in MACHINE_ID_PATHS {
        paths.push(Path::new(path));
    }
    return machine_id_from(paths.as_slice());
}

/// What:
///  The first machine ID that `paths` hold,
/// or nothing when none holds one.
/// Why:
///   A file that is missing,
/// empty or not 32 hexadecimal digits is no evidence of a machine,
/// a fresh image holds the text `uninitialized` and a container may hold no file,
/// and the next place may still hold one.
/// Taking the text as an ID would make every such host look like one machine.
pub(crate) fn machine_id_from(paths: &[&Path]) -> String {
    for path in paths {
        let Ok(text) = std::fs::read_to_string(path) else {
            continue;
        };
        if is_machine_id(text.trim()) {
            return text.trim().to_owned();
        }
    }
    return String::new();
}

/// The machine ID of this host,
/// read once,
/// or nothing when it cannot be read.
pub fn current_machine_id() -> &'static str {
    #[cfg(any(
        any(test, feature = "test-only-switches"),
        feature = "test-only-switches"
    ))]
    if let Some(injected) = test_machine::injected() {
        return injected;
    }
    static MACHINE_ID: OnceLock<String> = OnceLock::new();
    return MACHINE_ID.get_or_init(read_machine_id).as_str();
}

/// A machine ID a control gives this thread in place of the host's,
/// so that a control does not depend on the host having one.
#[cfg(any(
    any(test, feature = "test-only-switches"),
    feature = "test-only-switches"
))]
#[path = "holder_identity_parts_machine_id_test_support.rs"]
pub(crate) mod test_machine;

/// The number inside the `pid:[...]` a `/proc/self/ns/pid` link reads,
/// when the text is exactly that with digits only.
/// Why:
///   The scope is written into every marker and compared by readers,
/// so a text that is not a namespace number is no scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /^pid:\[(\d+)\]$/.exec(text)?.[1]
/// ```
pub fn scope_of_link(text: &str) -> Option<String> {
    let number: &str = text.strip_prefix("pid:[")?.strip_suffix(']')?;
    return is_pid_scope(number).then_some(number.to_string());
}

/// What:
///  The PID namespace this process is in,
/// as the scope text a marker carries;
/// nothing when the link cannot be read.
/// Why:
///  `current_pid_scope` reads it once and keeps it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readPidScope = () => { try { return scopeOfLink(readlinkSync('/proc/self/ns/pid')); } catch { return undefined; } };
/// ```
fn read_pid_scope() -> Option<String> {
    let target = std::fs::read_link("/proc/self/ns/pid").ok()?;
    return scope_of_link(target.to_string_lossy().as_ref());
}

/// The PID namespace of this process as `/proc/self/ns/pid` names it (the number inside `pid:[...]`),
/// once.
pub fn current_pid_scope() -> Option<&'static str> {
    static SCOPE: OnceLock<Option<String>> = OnceLock::new();
    return SCOPE.get_or_init(read_pid_scope).as_deref();
}

/// What:
///  Whether a byte is the space that separates the fields of `/proc/self/stat`.
/// Why:
///  `pid_of_stat` splits the record at spaces and takes the first field,
///  and this file belongs to a library the plan lifts out of the program crate,
///  so it asks its own question rather than naming a file of the program
///  (`doc/planning/cli-git-source-layout-target-tree.md`,
///  section "Round 8,
///  the byte tests:
///  three decisions taken ahead of its brief",
///  second decision).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isSpace = (byte: number) => byte === 0x20;
/// ```
fn is_space(byte: &u8) -> bool {
    return *byte == b' ';
}

/// What:
///  The PID that a `/proc/<pid>/stat` record names,
/// when it is one.
/// Why:
///   The record is the first thing a process reads of itself in `/proc`;
/// its first field is the PID as the mounted `/proc` numbers it.
/// The name of the process in the record may hold any byte,
/// so the record is read as bytes and only the leading digits are looked at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number(stat.split(' ')[0])
/// ```
pub fn pid_of_stat(stat: &[u8]) -> Option<i64> {
    let digits: &[u8] = stat.split(is_space).next()?;
    return std::str::from_utf8(digits).ok()?.parse::<i64>().ok();
}

/// Whether the `/proc/self/stat` record `stat` numbers the process `own` the way the process itself is numbered.
///
/// # Errors
///
/// `ProcMismatch` naming both numbers when `/proc` belongs to another PID namespace,
/// and `MalformedStat` when the record names no PID.
pub fn check_procfs_view(
    stat: &[u8],
    own: u32,
) -> Result<(), ProcessIdentityError> {
    let procfs: i64 = pid_of_stat(stat).ok_or(ProcessIdentityError::MalformedStat {
        pid: i64::from(own),
    })?;
    if procfs != i64::from(own) {
        return Err(ProcessIdentityError::ProcMismatch {
            procfs,
            own,
        });
    }
    return Ok(());
}

/// Whether the record `read` returned from `/proc/self/stat` numbers the process `own` as the operating system does:
/// a record that could not be read,
/// one that names no PID and one that names another PID do not.
pub fn procfs_agrees_with(
    read: std::io::Result<Vec<u8>>,
    own: u32,
) -> bool {
    let Ok(stat) = read else { return false };
    return check_procfs_view(stat.as_slice(), own).is_ok();
}

/// Whether this process's `/proc` numbers it as the operating system does,
/// once.
pub(crate) fn current_procfs_agrees() -> bool {
    static AGREES: OnceLock<bool> = OnceLock::new();
    return *AGREES.get_or_init(read_procfs_agreement);
}

/// What the first call of `current_procfs_agrees` remembers:
/// this process's own record,
/// read now.
fn read_procfs_agreement() -> bool {
    return procfs_agrees_with(std::fs::read("/proc/self/stat"), std::process::id());
}

/// What:
///  The parts of an identity as their text,
/// in the order every writer spells them.
/// Why:
///   The parts are read from their order alone,
///   so a reader and a writer cannot disagree about which part is which,
///   and a part a writer could not read is absent rather than empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HolderParts = { birth: string; boot?: string; scope?: string; machine?: string };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HolderParts<'a> {
    /// The birth identity,
    /// which is the platform's own spelling of a start tick.
    pub birth: &'a str,
    /// The boot the identity was read in,
    /// when its writer could name one.
    pub boot: Option<&'a str>,
    /// The PID namespace the identity was read in,
    /// when its writer could name one.
    pub scope: Option<&'a str>,
    /// The machine the identity was read on,
    /// when its writer could name one.
    pub machine: Option<&'a str>,
}

/// What:
///  The parts of an identity text,
/// split where `BOOT_SEPARATOR` stands.
/// Why:
///  A reader that found only the birth part would read a record of another boot as this one's;
/// so the absence of the later parts is an answer of its own,
/// and an empty part is kept as the empty text its writer left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [birth, boot, scope, machine] = identity.split('#');
/// ```
pub fn split_identity(identity: &str) -> HolderParts<'_> {
    let mut parts = identity.splitn(4, BOOT_SEPARATOR);
    let birth: &str = parts.next().unwrap_or(identity);
    return HolderParts {
        birth,
        boot: parts.next(),
        scope: parts.next(),
        machine: parts.next(),
    };
}

/// What:
///  Whether `birth` is the platform's own spelling of a start:
///  the text `process_identity` writes and reads.
/// Why:
///   A part of another shape is no start this reader can compare with a process,
///   so the answer is the rule's own and not a guess beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isBirthIdentity(parts.birth)
/// ```
pub(crate) fn has_a_birth_of_this_platform(parts: &HolderParts<'_>) -> bool {
    return is_birth_identity(parts.birth);
}

/// What a reader can say about its own numbering of processes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReaderView<'a> {
    /// The boot ID of the host now,
    /// empty where it cannot be read.
    pub boot: &'a str,
    /// The PID namespace of the reader,
    /// where it can be read.
    pub scope: Option<&'a str>,
    /// The machine ID of the reader's host (32 lowercase hexadecimal digits,
    /// not all zero),
    /// where it can be read.
    pub machine: Option<&'a str>,
    /// Whether the reader's `/proc` numbers the reader as the operating system does.
    pub procfs_agrees: bool,
}

/// What this process can say now,
/// read once per process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// currentReaderView() // { boot: currentBootId(), scope: currentPidScope(), machine, procfsAgrees }
/// ```
pub fn current_reader_view() -> ReaderView<'static> {
    return ReaderView {
        boot: current_boot_id(),
        scope: current_pid_scope(),
        machine: non_empty(current_machine_id()),
        procfs_agrees: current_procfs_agrees(),
    };
}

/// What:
///  The text when it is not empty,
/// nothing when it is.
/// Why:
///  An empty boot ID or machine ID is no evidence,
/// so a marker and a view leave it out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nonEmpty = (text: string) => text === '' ? undefined : text;
/// ```
pub fn non_empty(text: &str) -> Option<&str> {
    return if text.is_empty() { None } else { Some(text) };
}

#[cfg(any(
    any(test, feature = "test-only-switches"),
    feature = "test-only-switches"
))]
#[path = "holder_identity_parts_and_the_readers_own_facts_tests.rs"]
mod tests;
