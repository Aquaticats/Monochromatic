//! What:
//!  Where the add's claim and binding records live,
//!  the four name forms that folder holds,
//!  and the plan folder the add reads to refuse.
//! Why:
//!  The record's home is the wrapper's own folder in the Git common directory,
//!  under one folder per family and a version the grammar compares
//!  (`doc/planning/cli-git-zfs-add-binding-record-design.md`,
//!  "The home" and "The route's record convention");
//!  the design's choice 1 of 2026-11-23 keeps that home.
//!  The name is keyed by the slot,
//!  the destination's last path component,
//!  because every reader knows the slot first,
//!  and the clone's GUID is a value and never part of a name.
//!  The folder is the account's,
//!  mode `0700`,
//!  and each record mode `0600`,
//!  because a record whose owner is another account is not this account's to act on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const home = join(commonDir, 'monochromatic-git-policy-cli', 'worktree-clones', 'v1');
//! const record = join(home, `${slot}.binding`);
//! ```

use super::the_worktrees_folder_under_the_checkout::{
    WORKTREES_FOLDER,
    WRAPPER_FOLDER_BELOW_THE_CHECKOUT,
};
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::DATA_FOLDER;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// The folder under the wrapper's own Git-directory folder that holds this record family.
pub const WORKTREE_CLONES_FOLDER: &str = "worktree-clones";

/// The grammar's version,
/// a segment of its own so a later grammar cannot be read as this one.
pub const GRAMMAR_VERSION_FOLDER: &str = "v1";

/// The suffix of the record itself.
pub const BINDING_SUFFIX: &str = ".binding";

/// A completed mount receipt survives the live binding and is never a live slot.
pub(crate) const RETIRED_MOUNT_SUFFIX: &str = ".retired";

/// What:
///  Removes the mark the cut-off add sweep leaves at a slot when a new worktree takes that slot name
///  under the wrapper's own worktrees folder.
/// Why:
///  An old mark describes an old add's folder,
///  not the worktree now registered under that name;
///  a later worktree that is deleted by hand must not be explained away by it.
///  A folder elsewhere with the same last name owns no slot and leaves the mark,
///  and a folder whose name is no slot has no mark and is no error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// clearSweptMark(commonDir, destination); // unlink `${slotOf(destination)}.swept` only below `${main}/.claude/worktrees`
/// ```
pub(crate) fn clear_swept_mark(
    common_dir: &Path,
    destination: &Path,
) -> Result<(), String> {
    let Some(main_checkout) = common_dir.parent() else {
        return Ok(());
    };
    let worktrees_parent: PathBuf = main_checkout
        .join(WRAPPER_FOLDER_BELOW_THE_CHECKOUT)
        .join(WORKTREES_FOLDER);
    if destination.parent() != Some(worktrees_parent.as_path()) {
        return Ok(());
    }
    let Ok(slot) = slot_of(destination) else {
        return Ok(());
    };
    let mark: PathBuf = home_folder(common_dir).join(format!("{slot}{SWEPT_CUT_OFF_ADD_SUFFIX}"));
    return match std::fs::remove_file(mark.as_path()) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!(
            "the swept mark {} cannot be removed ({error})",
            mark.display()
        )),
    };
}

/// What:
///  The mark the cut-off add sweep leaves in place of the records it removes.
/// Why:
///  Doctor reads it to say the recorded folder is missing because a cut-off add left no clone,
///  no snapshot,
///  no registration,
///  no mount and no folder,
///  rather than reporting a folder a person may have deleted by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SWEPT_CUT_OFF_ADD_SUFFIX = '.swept';
/// ```
pub(crate) const SWEPT_CUT_OFF_ADD_SUFFIX: &str = ".swept";

/// The suffix of the origin-side inventory.
pub const ORIGIN_INVENTORY_SUFFIX: &str = ".origin-inventory";

/// The suffix of the clone's initial inventory.
pub const CLONE_INVENTORY_SUFFIX: &str = ".clone-inventory";

/// The generation file's prefix inside the folder,
/// joined to its number by a dot;
/// `take_claim` completes it with `<slot>.claim.<n>`.
pub const CLAIM_PREFIX_SEPARATOR: char = '.';

/// The claim generation's word in a generation file's name.
pub const CLAIM_WORD: &str = "claim";

/// The suffix of a record a killed writer left beside its record name.
pub const STAGING_SUFFIX: &str = ".partial";

/// The folder of the removal's destruction plans,
/// which the add reads to refuse while a plan names its clone.
///
/// Why:
///  The plan design's own home is under the wrapper's folder,
///  and step 10 builds only the read:
///  no plan can stand before step 14,
///  so the read finds nothing until then (the project's choice 18 and its "Build it in step 10").
pub const CLONE_DESTRUCTION_PLANS_FOLDER: &str = "clone-destruction-plans";

/// The bytes of a staging name's random part,
/// written as lowercase hexadecimal,
/// which is the same width the slot store's staging names hold.
const STAGING_RANDOM_BYTES: usize = 16;

/// Whether a byte is an ASCII decimal digit.
fn is_decimal_byte(byte: u8) -> bool {
    return byte.is_ascii_digit();
}

/// Whether a byte is an ASCII digit or a lowercase hexadecimal letter.
fn is_lowercase_hex_byte(byte: u8) -> bool {
    return byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
}

/// The wrapper's own folder inside a Git common directory.
pub fn wrapper_folder(common_dir: &Path) -> PathBuf {
    return common_dir.join(DATA_FOLDER.current);
}

/// The folder this record family lives in.
pub fn home_folder(common_dir: &Path) -> PathBuf {
    return wrapper_folder(common_dir)
        .join(WORKTREE_CLONES_FOLDER)
        .join(GRAMMAR_VERSION_FOLDER);
}

/// The folder of the removal's destruction plans.
pub fn plans_folder(common_dir: &Path) -> PathBuf {
    return wrapper_folder(common_dir).join(CLONE_DESTRUCTION_PLANS_FOLDER);
}

/// What:
///  The slot one destination names:
///  its last path component,
///  refused when it is no plain folder name.
/// Why:
///  The record's key is the slot from its first byte to its last,
///  and the route fixes the destination at `.claude/worktrees/<name>`,
///  so one rule reads a path as a key.
///
/// # Errors
/// The path has no final component,
/// the component is not UTF-8,
/// or `slot_name_refusal` refuses it.
pub fn slot_of(destination: &Path) -> Result<String, String> {
    let Some(file_name) = destination.file_name() else {
        return Err(String::from(
            "the destination names no folder, so no slot name can key its record",
        ));
    };
    let name: OsString = file_name.to_os_string();
    let slot: String = match name.into_string() {
        Ok(slot) => slot,
        Err(_error) => {
            return Err(String::from(
                "the destination's last path component is not UTF-8, and the record's key is a name a person types",
            ));
        }
    };
    if let Some(reason) =
        crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::slot_name_refusal(
            &slot,
        )
    {
        return Err(format!("`{slot}` is not a plain slot name ({reason})"));
    }
    return Ok(slot);
}

/// The record's own name for one slot.
pub fn binding_name(slot: &str) -> String {
    return format!("{slot}{BINDING_SUFFIX}");
}

/// What:
///  The record's own file for one slot,
///  under one Git common directory,
///  for the controls that read or plant a binding.
/// Why:
///  The writer and the controls spell the same two names,
///  so a control that plants a record writes the file the reader finds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// bindingPath('/repo/.git', 'topic'); // '/repo/.git/monochromatic-git-policy-cli/worktree-clones/v1/topic.binding'
/// ```
#[cfg(test)]
pub(crate) fn binding_path(
    common_dir: &Path,
    slot: &str,
) -> PathBuf {
    return home_folder(common_dir).join(binding_name(slot));
}

/// The origin inventory's name for one slot.
pub fn origin_inventory_name(slot: &str) -> String {
    return format!("{slot}{ORIGIN_INVENTORY_SUFFIX}");
}

/// The clone inventory's name for one slot.
pub fn clone_inventory_name(slot: &str) -> String {
    return format!("{slot}{CLONE_INVENTORY_SUFFIX}");
}

/// The prefix `take_claim` completes with a generation number.
pub fn claim_prefix(slot: &str) -> OsString {
    return OsString::from(format!("{slot}{CLAIM_PREFIX_SEPARATOR}{CLAIM_WORD}"));
}

/// The name of the pass claim shared by every service that tries unfinished adds of one repository.
pub(crate) const UNFINISHED_ADD_PASS_CLAIM: &str = "unfinished-add-pass.claim";

/// What:
///  Whether a give-way word at `path` names a process that still runs with the identity the word recorded.
/// Why:
///  A process number is given again after its asker dies,
///  so a word of a number alone would hold a try as long as a stranger lives;
///  a word written before identities were recorded is judged by its time against that process's start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aWordAsksALiveProcess(path: string): boolean;
/// ```
pub(crate) fn a_word_asks_a_live_process(path: &Path) -> bool {
    let Ok(text) = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(path) else {
        return false;
    };
    let mut pid: Option<i64> = None;
    let mut birth: Option<String> = None;
    for line in text.lines() {
        if let Some(number) = line.strip_prefix("pid=") {
            pid = number.parse().ok();
        }
        if let Some(identity) = line.strip_prefix("birth=") {
            birth = Some(String::from(identity));
        }
    }
    let Some(recorded_pid) = pid else {
        return false;
    };
    let identity_result = monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity(recorded_pid);
    let Ok(maybe_identity) = identity_result else {
        return false;
    };
    let Some(identity) = maybe_identity else {
        return false;
    };
    if let Some(recorded) = birth {
        return identity == recorded;
    }
    let Some(ticks_text) = identity.strip_prefix("linux:") else {
        return false;
    };
    let Ok(ticks) = ticks_text.parse::<u64>() else {
        return false;
    };
    let Ok(stat) = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(Path::new("/proc/stat")) else {
        return false;
    };
    let mut btime_seconds: Option<u64> = None;
    for line in stat.lines() {
        if let Some(seconds) = line.strip_prefix("btime ")
            && let Ok(value) = seconds.trim().parse::<u64>()
        {
            btime_seconds = Some(value);
        }
    }
    let Some(btime) = btime_seconds else {
        return false;
    };
    // SAFETY: `sysconf` with `_SC_CLK_TCK` reads a constant of the C library and changes nothing.
    let hz = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
    if hz <= 0 {
        return false;
    }
    let started = btime as f64 + (ticks as f64 / hz as f64);
    let Ok(facts) = std::fs::metadata(path) else {
        return false;
    };
    let Ok(modified) = facts.modified() else {
        return false;
    };
    let Ok(since_epoch) = modified.duration_since(std::time::UNIX_EPOCH) else {
        return false;
    };
    return started <= since_epoch.as_secs_f64();
}

/// What:
///  Which record a file in the home folder is,
///  read from its name.
/// Why:
///  One listing serves `doctor` and the finder's ownership exclusion,
///  and a name that is none of the four forms is reported rather than guessed at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordName = { kind: 'binding' | 'originInventory' | 'cloneInventory'; slot: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecordName {
    /// Which of the three record forms the name holds.
    pub kind: RecordKind,
    /// The slot the name is keyed by.
    pub slot: String,
}

/// Which of the family's record forms one name holds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecordKind {
    /// The binding itself.
    Binding,
    /// The origin-side inventory.
    OriginInventory,
    /// The clone's initial inventory.
    CloneInventory,
}

/// The record one name holds,
/// or nothing when the name is none of the bearer forms.
pub fn record_name_of(name: &str) -> Option<RecordName> {
    let forms: [(&str, RecordKind); 3] = [
        (BINDING_SUFFIX, RecordKind::Binding),
        (ORIGIN_INVENTORY_SUFFIX, RecordKind::OriginInventory),
        (CLONE_INVENTORY_SUFFIX, RecordKind::CloneInventory),
    ];
    for (suffix, kind) in forms {
        if let Some(slot) = name.strip_suffix(suffix) {
            if slot.is_empty() {
                return None;
            }
            return Some(RecordName {
                kind,
                slot: String::from(slot),
            });
        }
    }
    return None;
}

/// Whether one name is a staging name this family's writers leave.
///
/// Why:
///  `doctor` removes the known forms only when no live claim stands,
///  so it must tell them from every other entry.
pub fn is_known_staging_name(name: &str) -> bool {
    return is_record_staging_name(name) || is_claim_staging_name(name);
}

/// What:
///  Whether the record's home holds a record this family writes,
///  or a record a writer is still putting there under its staging name.
/// Why:
///  The unknown-global refusal protects a slot that has a record,
///  so a folder the route made on an earlier command and holds nothing endangers no slot,
///  and `SPEC.md` says the refusal applies "while the repository holds slot records".
///  A record being written counts:
///  its staging name is the same home's record mid-write,
/// and the refusal's readers look in that home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdsARecord(commonDir: string): boolean;
/// ```
pub fn holds_a_record(common_dir: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(home_folder(common_dir)) else {
        return false;
    };
    for listed in entries.flatten() {
        let file_name: OsString = listed.file_name();
        let Some(name) = file_name.to_str() else {
            continue;
        };
        if record_name_of(name).is_some() || is_known_staging_name(name) {
            return true;
        }
    }
    return false;
}

/// Whether one name is `take_claim`\x27s private temporary file,
/// `.cli-git-claim.tmp.<pid>.<nanos>.<counter>`,
/// which a kill between its bytes and its link leaves.
pub fn is_claim_staging_name(name: &str) -> bool {
    let Some(rest) = name.strip_prefix(".cli-git-claim.tmp.") else {
        return false;
    };
    let parts: Vec<&str> = rest.split('.').collect();
    if parts.len() != 3 {
        return false;
    }
    for part in &parts {
        if part.is_empty() || part.len() > 20 || !part.bytes().all(is_decimal_byte) {
            return false;
        }
    }
    return true;
}

/// Whether one name is a record's `.partial` staging name.
fn is_record_staging_name(name: &str) -> bool {
    let Some(body) = name.strip_prefix('.') else {
        return false;
    };
    let Some(stem) = body.strip_suffix(STAGING_SUFFIX) else {
        return false;
    };
    let Some((record, random)) = stem.rsplit_once('.') else {
        return false;
    };
    if record.is_empty() || random.len() != STAGING_RANDOM_BYTES * 2 {
        return false;
    }
    return random.bytes().all(is_lowercase_hex_byte);
}

/// The staging name one record write fills before it takes the record's name.
pub fn record_staging_name(
    record_name: &str,
    random: &[u8; STAGING_RANDOM_BYTES],
) -> String {
    let mut random_text: String = String::new();
    for byte in random {
        random_text.push_str(format!("{byte:02x}").as_str());
    }
    return format!(".{record_name}.{random_text}{STAGING_SUFFIX}");
}

/// The claim generation one name holds for `slot`,
/// or nothing when the name is another slot's or another form.
pub fn claim_generation_of(
    name: &str,
    slot: &str,
) -> Option<u64> {
    let prefix: String = format!("{slot}{CLAIM_PREFIX_SEPARATOR}{CLAIM_WORD}.");
    let number: &str = name.strip_prefix(prefix.as_str())?;
    if number.is_empty() || number.len() > 20 || !number.bytes().all(is_decimal_byte) {
        return None;
    }
    let generation: u64 = number.parse().ok()?;
    return if generation == 0 {
        None
    } else {
        Some(generation)
    };
}

/// What:
///  Open the record's home folder,
///  making the wrapper's folder,
///  the family folder and the version folder with mode `0700` when they are absent.
/// Why:
///  The first command that needs the folder makes it,
///  and the two parents are the wrapper's own,
///  so one call gives every reader a descriptor to work from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdir(home, { recursive: true, mode: 0o700 }); const folder = open(home, O_DIRECTORY);
/// ```
///
/// # Errors
/// A parent cannot be made or the home folder cannot be opened.
pub fn open_or_create_home(common_dir: &Path) -> std::io::Result<std::fs::File> {
    let home: PathBuf = home_folder(common_dir);
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all(&home)?;
    return std::fs::File::open(home);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "registration_home_tests.rs"]
mod tests;
