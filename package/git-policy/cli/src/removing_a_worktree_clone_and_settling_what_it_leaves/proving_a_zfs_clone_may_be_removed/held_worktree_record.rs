//! What:
//!  The record of a worktree whose removal found its clone held by other mount namespaces:
//!  the worktree,
//!  and each holder's process number,
//!  process birth identity,
//!  namespace,
//!  mount point and words.
//! Why:
//!  An automatic removal that a holder stopped must not be tried again by every command,
//!  and it is tried again once every process that held it,
//!  by process number and start,
//!  is gone.
//!  The record lives beside the other wrapper records in the common Git directory,
//!  keyed by the slot's name,
//!  and `doctor` reads the same record to name the holders.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! recordHeldWorktree(commonDir, slot, worktree, holders);
//! const held = holdOf(commonDir, slot); // { worktree, holders }
//! if (held !== undefined && holdersAlive(held)) skip();
//! ```

use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::wrapper_folder;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
/// The reader of a whole plain file and the limit of a mount table,
/// for the question whether an overlay still stands.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    MOUNT_TABLE_LIMIT,
    read_plain_file,
};
/// The reader of a mount table's rows.
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::parse_mount_table;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file_unsynced;
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity;
use std::path::{
    Path,
    PathBuf,
};

/// The folder under the wrapper's own folder that holds the held-worktree records.
const HELD_DIRECTORY: &str = "held-worktrees";

/// The end of a held record's name.
const HELD_SUFFIX: &str = ".held";

/// The first line of every record,
/// so another file is never read as this program's.
const MAGIC: &str = "monochromatic-git-policy-cli held worktree 1";

/// The line that names the worktree.
const WORKTREE_FIELD: &str = "worktree: ";

/// The line that names the slot.
const SLOT_FIELD: &str = "slot: ";

/// The line that names one holder,
/// tab-separated after the field.
const HOLDER_FIELD: &str = "holder: ";

/// What a holder's birth identity says when the process table gave none.
const NO_BIRTH: &str = "none";

/// What:
///  What a holder's namespace field begins with when the holder is an overlay of that namespace,
///  whose `mount_point` is where the overlay is mounted.
/// Why:
///  The process that owns such a namespace can live as long as the machine,
///  so the hold ends when the overlay is gone,
///  and not only when the process ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LAYER_HOLDER_MARK = 'overlay-layer ';
/// ```
pub(crate) const LAYER_HOLDER_MARK: &str = "overlay-layer ";

/// Whether an overlay is still mounted at `at` in the mount namespace of process `pid`.
/// A table that cannot be read proves nothing,
/// so it answers that the overlay stands.
fn an_overlay_stands(
    pid: u32,
    at: &str,
) -> bool {
    // What: the process's own mount table, or `true` when the read is refused.
    // Why:  an unread table must not release a hold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = tryRead(`/proc/${pid}/mountinfo`); if (table === undefined) return true;
    // ```
    let Ok(table) = read_plain_file(
        Path::new(&format!("/proc/{pid}/mountinfo")),
        MOUNT_TABLE_LIMIT,
    ) else {
        return true;
    };
    // What: a `for` loop over the rows, which answers at the first that fits.
    // Why:  one overlay at that place keeps the hold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parseMountTable(table).some(row => row.type === 'overlay' && row.mountPoint === at);
    // ```
    for row in parse_mount_table(table.as_slice()) {
        if row.filesystem_type == "overlay" && row.mount_point == Path::new(at) {
            return true;
        }
    }
    return false;
}

/// What:
///  One holder as a scan found it,
///  before its process birth identity is read.
/// Why:
///  The scan names the process,
///  the namespace,
///  the mount point and the words a person reads,
///  and the record adds the birth identity that tells a reused process number apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AHolderOfAHeldWorktree = { pid; namespace; mountPoint; processWords };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct AHolderOfAHeldWorktree {
    /// The process number the scan's task path names.
    pub pid: u32,
    /// The mount namespace's own identity.
    pub namespace: String,
    /// Where the mount stands in that namespace.
    pub mount_point: String,
    /// The program,
    /// process number and start time words of the process.
    pub process_words: String,
}

/// One holder as the record holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HeldHolder = { pid; birth?: string; namespace; mountPoint; processWords };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct HeldHolder {
    /// The process number the holder ran under.
    pub pid: u32,
    /// The process birth identity,
    /// or nothing when the process table gave none when the record was written.
    pub birth: Option<String>,
    /// The mount namespace's own identity.
    pub namespace: String,
    /// Where the mount stands in that namespace.
    pub mount_point: String,
    /// The program,
    /// process number and start time words of the process.
    pub process_words: String,
}

/// One held worktree and the holders the removal found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HeldWorktree = { slot; worktree; holders };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct HeldWorktree {
    /// The slot the removal was about.
    pub slot: String,
    /// The worktree's path.
    pub worktree: PathBuf,
    /// Every holder the scan named.
    pub holders: Vec<HeldHolder>,
}

/// The folder that holds the records of one repository.
pub(crate) fn held_directory(common_dir: &Path) -> PathBuf {
    return wrapper_folder(common_dir).join(HELD_DIRECTORY);
}

/// The record's own file for one slot.
fn held_path(
    common_dir: &Path,
    slot: &str,
) -> PathBuf {
    return held_directory(common_dir).join(format!("{slot}{HELD_SUFFIX}"));
}

/// One field's text with the separators a record line cannot hold turned into spaces.
fn one_line(text: &str) -> String {
    return text.replace(&['\n', '\r', '\t'][..], " ");
}

/// What:
///  Write the record of one worktree whose removal found its clone held.
/// Why:
///  A later automatic removal reads it and skips while a recorded holder still runs,
///  and `doctor` reads it to name the holders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordHeldWorktree(commonDir, slot, worktree, holders);
/// ```
///
/// # Errors
///
/// The words for a path that is not text or a record that could not be written.
pub(crate) fn record_held_worktree(
    common_dir: &Path,
    slot: &str,
    worktree: &Path,
    holders: &[AHolderOfAHeldWorktree],
) -> Result<(), String> {
    let Some(worktree_text) = worktree.to_str() else {
        return Err(format!(
            "the held worktree {} is not named by text",
            worktree.display()
        ));
    };
    let mut text: String = format!(
        "{MAGIC}\n{WORKTREE_FIELD}{}\n{SLOT_FIELD}{}\n",
        one_line(worktree_text),
        one_line(slot)
    );
    for holder in holders {
        let birth: String = match process_birth_identity(i64::from(holder.pid)) {
            Ok(Some(found)) => found,
            _ => String::from(NO_BIRTH),
        };
        text.push_str(
            format!(
                "{HOLDER_FIELD}{}\t{birth}\t{}\t{}\t{}\n",
                holder.pid,
                one_line(holder.namespace.as_str()),
                one_line(holder.mount_point.as_str()),
                one_line(holder.process_words.as_str())
            )
            .as_str(),
        );
    }
    let directory: PathBuf = held_directory(common_dir);
    if let Err(error) = create_private_directory_all(directory.as_path()) {
        return Err(format!(
            "the held-worktree folder {} could not be made ({error})",
            directory.display()
        ));
    }
    let path: PathBuf = held_path(common_dir, slot);
    match std::fs::remove_file(path.as_path()) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(format!(
                "the earlier held record {} could not be replaced ({error})",
                path.display()
            ));
        }
    }
    return match write_private_file_unsynced(path.as_path(), text.as_bytes()) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!(
            "the held record {} could not be written ({error})",
            path.display()
        )),
    };
}

/// What:
///  Read the held record of one slot,
///  or nothing when none stands or it is not a record this program wrote.
/// Why:
///  The gate and `doctor` read the same record,
///  and a file another writer put there names no holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = holdOf(commonDir, slot); // HeldWorktree | undefined
/// ```
pub(crate) fn hold_of(
    common_dir: &Path,
    slot: &str,
) -> Option<HeldWorktree> {
    let text: String = read_plain_text(held_path(common_dir, slot).as_path()).ok()?;
    let held: HeldWorktree = parse_record(text.as_str())?;
    if held.slot != slot {
        return None;
    }
    return Some(held);
}

/// Every held record this repository keeps,
/// oldest slot name first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const all = heldWorktrees(commonDir); // HeldWorktree[]
/// ```
pub(crate) fn held_worktrees(common_dir: &Path) -> Vec<HeldWorktree> {
    let Ok(listing) = std::fs::read_dir(held_directory(common_dir)) else {
        return Vec::new();
    };
    let mut names: Vec<String> = Vec::new();
    for entry in listing.flatten() {
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if let Some(slot) = name.strip_suffix(HELD_SUFFIX) {
            names.push(String::from(slot));
        }
    }
    names.sort();
    let mut records: Vec<HeldWorktree> = Vec::new();
    for slot in names {
        if let Some(held) = hold_of(common_dir, slot.as_str()) {
            records.push(held);
        }
    }
    return records;
}

/// What:
///  Whether any recorded holder still runs with the identity the record names.
/// Why:
///  A process that ended,
///  or a number now naming another start,
///  is no holder of this worktree,
///  and a process table that cannot be read proves nothing gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdersAlive(held) // boolean
/// ```
pub(crate) fn holders_alive(held: &HeldWorktree) -> bool {
    for holder in &held.holders {
        if holder.pid == 0 {
            return true;
        }
        let found = match process_birth_identity(i64::from(holder.pid)) {
            Ok(found) => found,
            Err(_unreadable) => return true,
        };
        let Some(current) = found else {
            continue;
        };
        match &holder.birth {
            Some(recorded) if recorded == &current => {
                // What: `starts_with` tests the mark an overlay's hold carries.
                // Why:  an unmounted overlay holds nothing, though its process still runs.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (holder.namespace.startsWith(MARK) && !anOverlayStands(holder.pid, holder.mountPoint)) continue;
                // ```
                if holder.namespace.starts_with(LAYER_HOLDER_MARK)
                    && !an_overlay_stands(holder.pid, holder.mount_point.as_str())
                {
                    continue;
                }
                return true;
            }
            Some(_other_start) => continue,
            None => return true,
        }
    }
    return false;
}

/// Remove the held record of one slot,
/// ignoring one that is already gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// clearHeldWorktree(commonDir, slot);
/// ```
pub(crate) fn clear_held_worktree(
    common_dir: &Path,
    slot: &str,
) {
    let _removed = std::fs::remove_file(held_path(common_dir, slot).as_path());
}

/// The record's parts,
/// or nothing when the text is not one this program wrote.
fn parse_record(text: &str) -> Option<HeldWorktree> {
    let mut lines = text.lines();
    if lines.next()? != MAGIC {
        return None;
    }
    let worktree: PathBuf = PathBuf::from(lines.next()?.strip_prefix(WORKTREE_FIELD)?);
    if !worktree.is_absolute() {
        return None;
    }
    let slot: String = String::from(lines.next()?.strip_prefix(SLOT_FIELD)?);
    if slot.is_empty() {
        return None;
    }
    let mut holders: Vec<HeldHolder> = Vec::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let holder: HeldHolder = parse_holder(line)?;
        holders.push(holder);
    }
    return Some(HeldWorktree {
        slot,
        worktree,
        holders,
    });
}

/// One holder line's parts,
/// or nothing when the line is malformed.
fn parse_holder(line: &str) -> Option<HeldHolder> {
    let body: &str = line.strip_prefix(HOLDER_FIELD)?;
    let mut fields = body.splitn(5, '\t');
    let pid: u32 = fields.next()?.parse().ok()?;
    let birth: Option<String> = match fields.next()? {
        NO_BIRTH => None,
        found if found.is_empty() => None,
        found => Some(String::from(found)),
    };
    return Some(HeldHolder {
        pid,
        birth,
        namespace: String::from(fields.next()?),
        mount_point: String::from(fields.next()?),
        process_words: String::from(fields.next()?),
    });
}
