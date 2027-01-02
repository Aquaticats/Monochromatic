//! What:
//!  Who a marker's holder is:
//! the identity this process writes into a marker,
//! and the three answers a reader gives about a holder named in one:
//! gone,
//! running,
//! or unknown.
//! Why:
//!  A marker names a process by its PID and start tick,
//! which mean something only in the boot and the PID namespace they were read in.
//! The identity therefore ends in the boot ID and the PID namespace,
//! a writer whose `/proc` numbers processes differently from the process itself writes none,
//! and a reader that cannot compare like with like answers unknown,
//! which keeps the lock and proves nothing,
//! instead of reading a number of another namespace as a local process and calling a live service gone.
//! Each part after the birth stands in its own place and in one spelling,
//! so a part that is not the kind of text it stands for,
//! or that is that text written another way,
//! is unknown too:
//! a writer that cannot read the boot ID of its host leaves that part out,
//! a boot copied as the kernel prints it carries dashes,
//! a machine part with nothing in it names no machine,
//! and two spellings of one boot or one start tick are not two boots or two processes;
//! read as a part of this reader's own,
//! each would name a boot that has ended,
//! and the lock of a holder that runs would go.
//! The module is split from `service_index_marker.rs`,
//! which re-exports the public items here under their old names,
//! and holds the 128-bit FNV-1a digest of bytes that names an instance and a lock-holder record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const identity = ownIdentity(); const state = holderState(holder, readerView); // 'gone' | 'running' | 'unknown'
//! ```

/// The marker size bound and the parser that reads a lock marker.
use crate::the_proof_that_says_which_process_holds_a_lock::service_index_marker::{
    MARKER_LIMIT,
    Marked,
    parse_marker,
};
/// A boot ID without its dashes and in its one spelling,
/// a PID namespace number and a machine ID,
/// the kinds of text the parts after the birth stand for,
/// and the reading of this host's own facts those parts are compared with.
/// The rule itself lives where a stage's maker record may reach it too
/// (`what_a_reader_makes_of_a_holders_identity.rs`),
/// and this module keeps the paths its callers already use.
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::{
    ReaderView as TheReadersOwnFacts,
    current_boot_id,
    current_machine_id,
    current_reader_view,
    is_machine_id,
    non_empty,
    pid_of_stat,
    split_identity,
};
/// The identity error and the readers of this process's or another process's birth identity.
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::{
    ProcessIdentityError,
    current_birth_identity,
    process_birth_identity,
};
/// The shared holder verdict and the two functions that judge it.
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::what_a_reader_makes_of_a_holders_identity::{
    HolderState as Verdict,
    holder_is_elsewhere_in as a_holder_is_elsewhere_in,
    holder_state_in as a_holders_state_in,
};
/// Reads the marker file up to its bound.
use std::io::Read;
/// Borrowed path of the marker file to read.
use std::path::Path;

/// The marker of the file at `path`,
/// when it holds one.
///
/// The lock is opened by `open_plain_file`,
/// which opens without blocking and refuses everything that is not a plain file,
/// so a named pipe at the lock's name is answered at once instead of waiting for a writer that may never come
/// (`doc/troubleshooting/a-fifo-where-a-file-is-expected-ends-no-command.md`).
pub fn marker_of(path: &Path) -> Option<Marked> {
    let mut text: String = String::new();
    crate::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::open_plain_file(path)
        .ok()?
        .take(MARKER_LIMIT)
        .read_to_string(&mut text)
        .ok()?;
    return parse_marker(text.as_str());
}

/// Whether the lock at `lock` is the service's and its holder is gone,
/// so it may be removed.
pub fn is_reclaimable(lock: &Path) -> bool {
    return matches!(marker_of(lock), Some(marked) if holder_is_gone(marked.holder.as_ref()));
}

/// What separates the parts of the identity in a marker:
/// the birth identity,
/// the boot ID,
/// the PID namespace and the machine ID.
/// It is written once,
/// where a stage's maker record reads it too,
/// in `holder_identity_parts_and_the_readers_own_facts.rs`.
pub const BOOT_SEPARATOR: char =
    monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::BOOT_SEPARATOR;

/// What a reader makes of the holder a marker names.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HolderState {
    /// No such process,
    /// a process born since,
    /// or a boot that has ended.
    Gone,
    /// The process runs now,
    /// in the same boot,
    /// on the same machine and in the same PID namespace.
    Running,
    /// The reader cannot compare:
    /// another machine,
    /// another PID namespace,
    /// a `/proc` that does not agree with the reader's own PID,
    /// no boot ID to compare,
    /// or a record that cannot be read.
    Unknown,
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

/// Reads this process's own numbering of processes once for the whole process.
impl ReaderView<'static> {
    /// What this process can say now,
    /// read once for the whole process and named here in the shape this module publishes.
    pub fn current() -> ReaderView<'static> {
        let facts: TheReadersOwnFacts<'static> = current_reader_view();
        return ReaderView {
            boot: facts.boot,
            scope: facts.scope,
            machine: facts.machine,
            procfs_agrees: facts.procfs_agrees,
        };
    }
}

/// The PID namespace of this process as `/proc/self/ns/pid` names it (the number inside `pid:[...]`),
/// once.
/// Why:
///  The reading stands where a stage's maker record may reach it too,
/// and this path stays the one its callers use.
pub fn current_pid_scope() -> Option<&'static str> {
    return monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::current_pid_scope();
}

/// What:
///  The PID that a `/proc/<pid>/stat` record names,
/// when it is one.
/// Why:
///   The record is the first thing a process reads of itself in `/proc`;
/// its first field is the PID as the mounted `/proc` numbers it,
/// and the one reader of that field stands where a stage's maker record may reach it too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number(stat.split(' ')[0])
/// ```
pub fn pid_of_self_stat(stat: &[u8]) -> Option<i64> {
    return pid_of_stat(stat);
}

/// What:
///  This process's birth identity as a marker names it:
/// the identity,
/// the boot it was read in,
/// and the PID namespace.
/// Why:
///   A PID and a start tick since boot recur after a reboot and mean another process in another PID namespace,
/// so a marker is told by the boot ID and the namespace.
/// A `/proc` that belongs to another PID namespace numbers processes differently from the process itself,
/// and an identity read there names another process,
/// so a process whose `/proc` does not agree with its own PID takes no lock.
/// On Linux a process that cannot name its boot or its namespace takes no lock either:
/// a marker without them cannot be told from a reboot's collision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${await birthIdentity(process.pid)}#${bootId}#${pidNamespace}`
/// ```
///
/// # Errors
///
/// The identity error when `/proc` is another namespace's,
/// the boot or the namespace is unknown,
/// or the identity cannot be read.
pub fn own_identity() -> Result<String, ProcessIdentityError> {
    let own: u32 = std::process::id();
    #[cfg(target_os = "linux")]
    let stat: Vec<u8> = match std::fs::read("/proc/self/stat") {
        Ok(bytes) => bytes,
        Err(error) => {
            return Err(ProcessIdentityError::Io {
                pid: i64::from(own),
                error,
            });
        }
    };
    #[cfg(not(target_os = "linux"))]
    let stat: Vec<u8> = format!("{own} ").into_bytes();
    return identity_in_view_on(
        stat.as_slice(),
        own,
        current_boot_id(),
        current_pid_scope(),
        non_empty(current_machine_id()),
    );
}

/// `own_identity` for the process `own`,
/// whose `/proc/self/stat` reads `stat`,
/// on a host whose boot is `boot` and in the PID namespace `scope`.
///
/// # Errors
///
/// As `own_identity`;
/// `ProcMismatch` when `stat` names another PID than `own`,
/// `BootUnavailable` and `ScopeUnavailable` on Linux when the boot or the namespace is not known.
pub fn identity_in_view(
    stat: &[u8],
    own: u32,
    boot: &str,
    scope: Option<&str>,
) -> Result<String, ProcessIdentityError> {
    return identity_in_view_on(stat, own, boot, scope, None);
}

/// `identity_in_view` on the machine `machine`.
///
/// # Errors
///
/// As `identity_in_view`.
pub fn identity_in_view_on(
    stat: &[u8],
    own: u32,
    boot: &str,
    scope: Option<&str>,
    machine: Option<&str>,
) -> Result<String, ProcessIdentityError> {
    check_procfs_view(stat, own)?;
    let birth: String = current_birth_identity()?;
    #[cfg(target_os = "linux")]
    {
        if boot.is_empty() {
            return Err(ProcessIdentityError::BootUnavailable);
        }
        if scope.is_none() {
            return Err(ProcessIdentityError::ScopeUnavailable);
        }
    }
    let mut identity: String = birth;
    // The machine comes last and only after the namespace, so a reader of a release before machine IDs sees a namespace it does
    //  not know and answers unknown, which keeps the lock.
    let machine_part: Option<&str> = match scope.and(machine) {
        Some(id) if is_machine_id(id) => Some(id),
        _ => None,
    };
    for part in [non_empty(boot), scope, machine_part] {
        if let Some(text) = part {
            identity.push(BOOT_SEPARATOR);
            identity.push_str(text);
        }
    }
    return Ok(identity);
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
    return monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::check_procfs_view(
        stat, own,
    );
}

/// Whether the record `read` returned from `/proc/self/stat` numbers the process `own` as the operating system does:
/// a record that could not be read,
/// one that names no PID and one that names another PID do not.
pub fn procfs_agrees_with(
    read: std::io::Result<Vec<u8>>,
    own: u32,
) -> bool {
    return monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::procfs_agrees_with(
        read, own,
    );
}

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
    return monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::scope_of_link(text);
}

/// What:
///  What a reader with the view `view` makes of `holder`,
/// asking `ask` about the process.
/// Why:
///   A lock's marker and a stage's maker record name their holder the same way,
/// so one rule answers for both,
/// and this module keeps the answer and the view its callers already use
/// (`what_a_reader_makes_of_a_holders_identity.rs`).
/// A boot that has ended ends every process in it;
/// beyond that the reader compares like with like or says unknown,
/// and the person reads the same three answers as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holderStateIn(holder, view, ask) // 'gone' | 'running' | 'unknown'
/// ```
pub fn holder_state_in(
    holder: Option<&(i64, String)>,
    view: &ReaderView,
    ask: &dyn Fn(i64) -> Result<Option<String>, ProcessIdentityError>,
) -> HolderState {
    // A marker that names no process (an earlier release's) is no evidence of anything: it could be a dead instance's or a live
    //  service's on another machine, so it is never read as gone.
    let Some((pid, birth)) = holder else {
        return HolderState::Unknown;
    };
    let named: Option<(
        i64,
        monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::HolderParts<'_>,
    )> = Some((*pid, split_identity(birth.as_str())));
    let facts: TheReadersOwnFacts<'_> = TheReadersOwnFacts {
        boot: view.boot,
        scope: view.scope,
        machine: view.machine,
        procfs_agrees: view.procfs_agrees,
    };
    // `match` on the verdict: this module publishes the three answers and no reason, because a lock is kept or taken on
    // them alone.
    match a_holders_state_in(named, &facts, ask) {
        Verdict::Gone => return HolderState::Gone,
        Verdict::Running => return HolderState::Running,
        Verdict::Unknown(_why) => return HolderState::Unknown,
    }
}

/// Whether the marker's holder cannot be proven to be on this machine,
/// so that no boot ID can say it is gone:
/// it names a machine ID
///  that is not this reader's (or none is valid),
/// or it names none and a boot other than this one,
/// or it names no process at all.
pub fn holder_is_elsewhere_in(
    holder: Option<&(i64, String)>,
    view: &ReaderView,
) -> bool {
    let Some((pid, birth)) = holder else {
        return true;
    };
    let facts: TheReadersOwnFacts<'_> = TheReadersOwnFacts {
        boot: view.boot,
        scope: view.scope,
        machine: view.machine,
        procfs_agrees: view.procfs_agrees,
    };
    return a_holder_is_elsewhere_in(Some((*pid, split_identity(birth.as_str()))), &facts);
}

/// `holder_is_elsewhere_in` for this process's view.
pub fn holder_is_elsewhere(holder: Option<&(i64, String)>) -> bool {
    return holder_is_elsewhere_in(holder, &ReaderView::current());
}

/// What this process makes of `holder` now.
pub fn holder_state(holder: Option<&(i64, String)>) -> HolderState {
    return holder_state_in(holder, &ReaderView::current(), &process_birth_identity);
}

/// Whether the process a marker names is gone;
/// a question that cannot be answered keeps the lock,
/// which is the safe side.
pub fn holder_is_gone(holder: Option<&(i64, String)>) -> bool {
    return holder_state(holder) == HolderState::Gone;
}

/// Whether the process a marker names is proven to run now.
pub fn holder_is_running(holder: Option<&(i64, String)>) -> bool {
    return holder_state(holder) == HolderState::Running;
}

/// Whether the lock at `lock` carries the service's mark naming a holder that is gone:
/// a dead instance's leftover,
/// which the next landing removes.
/// A mark that names no holder (one an earlier release wrote) is not claimed here,
/// because its age is the only evidence a reader has of it.
pub fn mark_names_a_gone_holder(lock: &Path) -> bool {
    return matches!(marker_of(lock), Some(marked) if marked.holder.is_some() && holder_is_gone(marked.holder.as_ref()));
}

/// The 128-bit FNV-1a offset basis.
const FNV_OFFSET: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;

/// The 128-bit FNV-1a prime.
const FNV_PRIME: u128 = 0x0000_0000_0100_0000_0000_0000_0000_013b;

/// What:
///  The 32 hexadecimal digits of the 128-bit FNV-1a hash of these bytes.
/// Why:
///   Two texts the program writes and later compares are one call of this function,
/// so the instance name of a worktree
///  and the record of what the service manager was told never hash differently.
/// A digest compares whole texts by their bytes,
/// so a change of any character anywhere in either is a different digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// digestOfBytes(Buffer.from(text)) // '3f9a...' (32 digits)
/// ```
pub fn digest_of_bytes(bytes: &[u8]) -> String {
    let mut hash: u128 = FNV_OFFSET;
    for byte in bytes {
        hash ^= u128::from(*byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    return format!("{hash:032x}");
}
