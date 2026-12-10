//! What:
//!  The durable record of the process that took one stage claim:
//!  the container it claimed,
//!  its process id,
//!  and its identity in the spelling the commit service's lock marker uses.
//! Why:
//!  A claim names its owner by a process id,
//! a start tick and a PID namespace,
//! and those three decide nothing after a reboot:
//! a start tick counts from a boot,
//! so another boot's process can carry the same number and the same tick as the one that died.
//! The identity written here ends in the boot,
//! the PID namespace and the machine,
//! in the spelling and the order every holder this wrapper knows is named in
//! (`lock_holder_records.rs`,
//! `service_index_identity.rs`,
//! `holder_identity_parts_and_the_readers_own_facts.rs`),
//! so one rule can judge the process that made a stage
//! (`what_a_reader_makes_of_a_holders_identity.rs`):
//! a process of another boot of this machine is gone,
//! one of another PID namespace,
//! of another machine,
//! or one no part of the record places on this machine is unknown and is never taken for dead,
//! and only a record of this machine's own boot,
//! namespace and machine lets its number and start decide
//! (`worktree_copy_stage_maker_standing.rs`).
//! Sibling files rather than a line of the claim:
//! the release installed today reads a claim's lines with a grammar it refuses anything else in
//! (`worktree_copy_stage_claim_record.rs`),
//! and a line it does not know makes it move the claim aside and settle an add that still runs,
//! while a file beside the claim is one it never opens.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await recordStageMaker({ claim, container, owner }); // stage=… pid=… identity=birth#boot#scope#machine
//! const made = await stageMakerBeside(claim); // absent, unreadable, or the record
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::{
    hex_of_path,
    path_of_hex,
};
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::{
    current_boot_id,
    current_machine_id,
    non_empty,
};
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::is_birth_identity;

use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_atomic_write::write_atomic_unsynced;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::WorktreeCopyError;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal_removal::remove_file_if_present;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::CopyOwner;
use std::path::{
    Path,
    PathBuf,
};

/// The suffix of the record of the process that took a stage claim.
/// Why:
///   A claim ends in `.stage`,
/// a destination record in `.add` and the object a creation made in `.made`;
/// a different suffix keeps this record from ever being read as one of those.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAKER_SUFFIX = '.maker';
/// ```
pub(crate) const MAKER_SUFFIX: &str = ".maker";

/// What separates the parts of the identity this record writes,
/// which is the separator the commit service's lock marker uses.
/// Why it is named here:
///  it is written once,
///  in the module this record and that marker both reach
///  (`holder_identity_parts_and_the_readers_own_facts.rs`),
///  so a release that widens one widens both.
pub(crate) const BOOT_SEPARATOR: char =
    monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::BOOT_SEPARATOR;

/// The line that holds the container's bytes.
const STAGE_LINE_PREFIX: &str = "stage=";

/// The line that holds the process id.
const PID_LINE_PREFIX: &str = "pid=";

/// The line that holds the identity.
const IDENTITY_LINE_PREFIX: &str = "identity=";

/// What:
///  The process that made one stage,
/// as the record holds it.
/// Why:
///   The reaping asks one question of it:
/// is the process it names gone?
/// The identity is the one spelling every holder of this wrapper carries,
/// so one rule answers for all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StageMaker = { pid: number; identity: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct StageMaker {
    /// The stage container the record names,
    /// which must be the one the claim beside it names.
    pub(crate) container: PathBuf,
    /// The process that took the claim.
    pub(crate) pid: i64,
    /// Its identity:
    /// the birth identity,
    /// the boot,
    /// the PID namespace and the machine,
    /// each part after the first where the writer could read it.
    pub(crate) identity: String,
}

/// What:
///  What stands at the name of a claim's record of its maker.
/// Why:
///   The words a person reads tell an absent record from a damaged one:
/// the first is a release that wrote none,
/// the second is a write a kill cut short,
/// and the two ask for different things of the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MakerRecord =
///   | { kind: 'absent' }
///   | { kind: 'unreadable'; reason: string }
///   | { kind: 'recorded'; maker: StageMaker };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum MakerRecord {
    /// No record stands beside the claim.
    Absent,
    /// A record stands there and does not read as this release writes it,
    /// with the reason the read gave.
    Unreadable(String),
    /// A record this release reads.
    Recorded(StageMaker),
}

/// What:
///  The record's path for a claim file,
/// which keeps the claim's own name and changes only its suffix.
/// Why:
///   The claim and this record are one stage's two names,
/// so a reader that starts from either finds the other
/// without a second rule about which stage names are reserved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const makerOfAClaim = (claim: string) => claim.replace(/\.stage$/, MAKER_SUFFIX);
/// ```
pub(crate) fn maker_record_beside_claim(claim: &Path) -> PathBuf {
    return claim.with_extension(&MAKER_SUFFIX[1..]);
}

/// What:
///  The identity of a process as this release writes it:
/// its birth identity,
/// the boot it was read in,
/// the PID namespace,
/// and the machine.
/// Why:
///   A part that cannot be read is left out rather than written empty,
/// because an empty part reads as another value of that part;
/// the machine comes last and only after the namespace,
/// so a reader of a release that knows no machine part sees a part it does not know
/// and answers unknown,
/// which keeps the stage.
/// A record that cannot name its boot or its namespace is written not at all:
/// a claim's owner line then decides,
/// as it does for the records of every release before this one.
/// Nothing of this is guessed at,
/// so a record this function answers with is one a reader can judge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identity = makerIdentity(birth); // `${birth}#${boot}#${scope}#${machine}`
/// ```
fn maker_identity(
    birth: &str,
    namespace: &str,
) -> Option<String> {
    let boot: &str = non_empty(current_boot_id())?;
    let mut identity: String = format!("{birth}{BOOT_SEPARATOR}{boot}{BOOT_SEPARATOR}{namespace}");
    if let Some(machine) = non_empty(current_machine_id()) {
        identity.push(BOOT_SEPARATOR);
        identity.push_str(machine);
    }
    return Some(identity);
}

/// What:
///  The text of a record:
/// the container's bytes,
/// the process id,
/// and the identity.
/// Why:
///   A path is written as its bytes,
/// so a container whose name is not text is recorded whole,
/// and each line is read by its own key rather than by its position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${STAGE_LINE}${hex(container)}\n${PID_LINE}${pid}\n${IDENTITY_LINE}${identity}\n`
/// ```
fn maker_text(
    container: &Path,
    pid: i64,
    identity: &str,
) -> String {
    return format!(
        "{STAGE_LINE_PREFIX}{}\n{PID_LINE_PREFIX}{pid}\n{IDENTITY_LINE_PREFIX}{identity}\n",
        hex_of_path(container)
    );
}

/// What:
///  The record read as text,
/// or nothing when it is not a record this release writes.
/// Why:
///   A record that does not read proves nothing,
/// so anything unexpected is answered as "nothing proved"
/// instead of failing a command that was only looking,
/// and no line may repeat or go unread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const maker = readMakerText(text); // undefined unless every line is a known key and every one is there
/// ```
fn read_maker_text(text: &str) -> Option<StageMaker> {
    let mut stage: Option<PathBuf> = None;
    let mut pid: Option<i64> = None;
    let mut identity: Option<String> = None;
    for line in text.lines() {
        if let Some(value) = line.strip_prefix(STAGE_LINE_PREFIX) {
            if stage.is_some() {
                return None;
            }
            stage = Some(path_of_hex(value)?);
            continue;
        }
        if let Some(value) = line.strip_prefix(PID_LINE_PREFIX) {
            if pid.is_some() {
                return None;
            }
            pid = Some(
                value
                    .parse()
                    .ok()
                    .filter(|number: &i64| return *number > 0)?,
            );
            continue;
        }
        if let Some(value) = line.strip_prefix(IDENTITY_LINE_PREFIX) {
            if identity.is_some() {
                return None;
            }
            identity = Some(String::from(value));
            continue;
        }
        // A line a reader does not know could be another field, and this record has none.
        return None;
    }
    let read: String = identity?;
    let birth: &str = read.split(BOOT_SEPARATOR).next().unwrap_or(read.as_str());
    if !is_birth_identity(birth) {
        return None;
    }
    return Some(StageMaker {
        container: stage?,
        pid: pid?,
        identity: read,
    });
}

/// What:
///  The record of the process that took a claim,
/// or what stands at its name when it does not read.
/// Why:
///   The reaping keeps a stage whose maker it cannot judge,
/// and the person needs to know whether a file of theirs is damaged or nothing was ever written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = await stageMakerBeside(claim); // absent, unreadable or the maker
/// ```
pub(crate) fn maker_record_beside(claim: &Path) -> MakerRecord {
    let path: PathBuf = maker_record_beside_claim(claim);
    let text: String = match read_plain_text(path.as_path()) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return MakerRecord::Absent,
        Err(error) => {
            return MakerRecord::Unreadable(format!(
                "the record of the process that made it cannot be read ({error})"
            ));
        }
    };
    return match read_maker_text(text.as_str()) {
        Some(maker) => MakerRecord::Recorded(maker),
        None => MakerRecord::Unreadable(String::from(
            "the record of the process that made it does not read as this release writes it",
        )),
    };
}

/// What:
///  Records the process that took a claim beside the claim,
/// published whole by a rename and flushed by nobody.
/// Why:
///   The record decides only whether a stage a kill left can be removed once that process is gone,
/// and a machine crash that loses it only makes a later command report the stage instead of removing it,
/// which is the safe direction;
/// a flush on this path is the one thing the add's own records avoid
/// (`worktree_copy_stage_claim.rs`).
/// A process whose boot or PID namespace cannot be read is not recorded at all:
/// a record that left the boot out would be read as another boot or another namespace,
/// and the claim's own owner line decides instead.
/// The machine is the last part and may be left off,
/// because a record of a host that cannot name its machine says nothing about which machine it is,
/// and a reader that has a machine of its own answers unknown for another boot there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recordStageMaker({ claim, container, owner }); // no write when the identity cannot be spelled
/// ```
pub(crate) fn record_stage_maker(
    claim: &Path,
    container: &Path,
    owner: &CopyOwner,
) -> Result<(), WorktreeCopyError> {
    // The claim's own token carries the namespace as the kernel's link spells it, `pid:[4026531836]`, because a release
    // before this one reads it there; the identity this record writes carries the number alone, which is the text a
    // reader compares, so one number is not written two ways.
    let Some(namespace) = owner
        .pid_namespace
        .as_deref()
        .and_then(monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::scope_of_link)
    else {
        return Ok(());
    };
    let Some(identity) = maker_identity(owner.birth_identity.as_str(), namespace.as_str()) else {
        return Ok(());
    };
    return write_atomic_unsynced(
        maker_record_beside_claim(claim).as_path(),
        maker_text(container, owner.pid, identity.as_str()).as_bytes(),
        "stage maker record",
    );
}

/// What:
///  Removes the record of the process that took a claim,
/// accepting a record that is already gone.
/// Why:
///   A record is worth keeping only while the claim beside it stands,
/// so every removal of the claim removes it too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await removeStageMaker(claim);
/// ```
pub(crate) fn remove_maker(claim: &Path) -> Result<(), WorktreeCopyError> {
    return remove_file_if_present(maker_record_beside_claim(claim).as_path());
}
