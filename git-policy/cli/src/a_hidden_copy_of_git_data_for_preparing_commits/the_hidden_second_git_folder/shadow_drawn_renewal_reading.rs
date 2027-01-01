//! What:
//!  The reading of the clocks a renewal of a drawn shadow tree writes beside the tree,
//!  and the rule that judges a tree by it.
//! Why:
//!  The service writes the first reading as it draws the tree.
//!  That reading covers the offer until a command takes it or the unused offer expires.
//!  A tree is held while the command that took it lives,
//!  and the command renews it every `SCRATCH_REFRESH_EVERY`
//!  (`service_scratch_renewal.rs`):
//!  a tree that is renewed is somebody's,
//!  and a tree whose renewal stopped is nobody's.
//!  The sweep that collects them runs in another process
//!  (`shadow_drawn.rs`,
//!  `sweep_drawn`),
//!  so the whole of what says a tree is somebody's has to be on disk.
//!  A modification time alone is not enough:
//!  the wall clock steps forward when a machine resumes from a suspend,
//!  by more than the margin one renewal span leaves under the tree's bound,
//!  and a live tree then reads as one nothing renewed.
//!  So the renewal writes a reading of the clocks that a time sync cannot step
//!  (`claim_time.rs`:
//!  the monotonic clock within one boot,
//!  and the boot the reading was taken in),
//!  and the sweep judges the tree by that reading.
//!  No lock is written,
//!  so no lock can be left held,
//!  and the two ends of the question stay a command that renews
//!  and one that stopped.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const renewedAt = (tree) => ClaimTime.decode(readText(`${tree}.renewed`));
//! const markAHeldTree = (tree) => { renew(tree); replaceFile(`${tree}.renewed`, ClaimTime.read().encode()); };
//! ```

/// The age a tree nothing renewed is removed at.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_private_scratch_folder_and_the_stale_entries_a_sweep_removes::SCRATCH_TREE_ABANDONED_AFTER;
/// The one rename that publishes a record whole.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file_unsynced;
/// The call that sets an entry's modification time to now,
/// which every release before this reading reads.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::scratch_location_renewal::renew;
/// The reading of the clocks a renewal writes.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
/// Paths,
/// and the span a tree is judged against.
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// What:
///  What the name of the file that holds a drawn tree's last renewal ends with,
///  beside the tree inside its worktree's folder.
/// Why:
///   The reading sits beside the tree and never inside it:
///  a drawn tree is a Git directory whose every top-level entry
///  the claim's own question already asks about (`shadow_pool_member.rs`,
///  `refusal`),
///  so a file of the wrapper's own inside it would be refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DRAWN_RENEWED_SUFFIX = '.renewed';
/// ```
pub(crate) const DRAWN_RENEWED_SUFFIX: &str = ".renewed";

/// What:
///  Writes the reading of a renewal of `drawn` beside it,
///  and sets the tree's own modification time.
/// Why:
///   This is the whole mark a command that holds a tree makes,
///  once when it takes the tree,
///  and once every `SCRATCH_REFRESH_EVERY`,
///  so the sweep tells a live tree from one whose command stopped,
///  without a lock and without asking any process.
///  The modification time stays beside the reading
///  because it is what an earlier release's sweep reads,
///  so a tree this program holds must be fresh to that sweep too.
///  A reading that cannot be written leaves the tree judged by its modification time,
///  which is what the sweep read before this reading existed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const markAHeldTree = (tree) => { renew(tree); replaceFile(`${tree}.renewed`, ClaimTime.read().encode()); };
/// ```
pub(crate) fn mark_a_held_tree(drawn: &Path) {
    renew(drawn);
    let at: ClaimTime = ClaimTime::read();
    if let Err(error) =
        replace_private_file_unsynced(renewed_record_of(drawn).as_path(), at.encode().as_bytes())
    {
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
            "shadowDrawn",
            format!(
                "the renewal of the drawn shadow {} was not written: {error}",
                drawn.display()
            )
            .as_str(),
        );
    }
}

/// What:
///  The reading of the last renewal of `drawn`,
///  or nothing where no renewal wrote one.
/// Why:
///   A tree the service drew and no command took yet has no reading,
///  and neither has one a release before this reading drew,
///  so the two of them are judged by the modification time they always had.
///  A reading that cannot be read,
///  or that does not parse,
///  is the same state:
///  the modification time beside it is the mark that was written with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const renewedAt = (tree) => { try { return ClaimTime.decode(readPlainText(`${tree}.renewed`)); } catch { return undefined; } };
/// ```
pub(crate) fn renewed_at(drawn: &Path) -> Option<ClaimTime> {
    let Ok(text) =
        crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(renewed_record_of(drawn).as_path())
    else {
        return None;
    };
    return ClaimTime::decode(text.as_str());
}

/// What:
///  Whether a tree renewed at the reading `renewed` has gone a bound without another renewal.
/// Why:
///   Within one boot the monotonic clock says how long a tree went unrenewed,
///  whatever the wall clock did,
///  so a clock stepped forward by a time sync cannot make a live tree read as abandoned.
///  A reading of an earlier boot of this same machine is a host that restarted,
///  which ended every command that could have held the tree.
///  Where neither reading names the boot,
///  the wall clock is all that is left to compare (`claim_time.rs`).
///  A host that reads no machine identity cannot say the boot was this machine's,
///  so the renewal alone decides whether the tree goes.
///  The comparison is strict,
///  so a tree goes once it is past the bound and never at it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nothingHoldsTheReading = (renewed, at) => at.isPastTheBootOf(renewed) || at.elapsedSince(renewed) > TWO_HOURS;
/// ```
pub(crate) fn nothing_holds_the_reading(
    renewed: &ClaimTime,
    at: &ClaimTime,
) -> bool {
    // A restart of this machine is the end of every command that could have held the tree.
    if at.is_past_the_boot_of(renewed) {
        return true;
    }
    return at.elapsed_since(renewed) > nothing_holds_after();
}

/// What:
///  How long a drawn tree may stand un renewed.
/// Why:
///  It is the scratch tree's own age,
///  named once so the sweep and its controls read the same rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nothingHoldsAfter = () => SCRATCH_TREE_ABANDONED_AFTER;
/// ```
pub(crate) fn nothing_holds_after() -> Duration {
    return SCRATCH_TREE_ABANDONED_AFTER;
}

/// What:
///  Where the reading of a drawn tree's last renewal is kept:
///  one file beside the tree,
///  named after it.
/// Why:
///   The sweep finds a tree and its reading by the same name,
///  so a folder of drawn trees is read once and nothing else has to be remembered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const renewedRecordOf = (tree) => tree + '.renewed';
/// ```
pub(crate) fn renewed_record_of(drawn: &Path) -> PathBuf {
    let mut path: std::ffi::OsString = drawn.as_os_str().to_os_string();
    path.push(DRAWN_RENEWED_SUFFIX);
    return PathBuf::from(path);
}

/// What:
///  The readings kept in one drawn folder,
///  which stand beside the trees they name.
/// Why:
///   A reading outlives its tree when the service removes the tree after a landing
///  or the command that held it removes it on the way out,
///  so the sweep has to find the readings by themselves to take them with their trees.
///  A name that is not text,
///  or that does not end as a reading's name does,
///  is no reading this program wrote and is left alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const renewalReadings = (folder) => readdirSync(folder).filter((name) => name.endsWith('.renewed'));
/// ```
pub(crate) fn renewal_readings(folder: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut found: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(DRAWN_RENEWED_SUFFIX) {
            found.push(entry.path());
        }
    }
    return found;
}

/// What:
///  The tree a renewal reading stands beside.
/// Why:
///   The sweep takes a reading with its own tree,
///  and a reading whose tree is gone is taken on its own,
///  so both questions need the tree a reading's name is made from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theTreeAReadingNames = (record) => record.slice(0, -'.renewed'.length);
/// ```
pub(crate) fn the_tree_a_reading_names(record: &Path) -> PathBuf {
    let name: String = match record.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => String::new(),
    };
    let tree: &str = name
        .strip_suffix(DRAWN_RENEWED_SUFFIX)
        .unwrap_or(name.as_str());
    return record.with_file_name(tree);
}

/// What:
///  Removes one renewal reading,
///  saying so when it stays.
/// Why:
///   A reading whose tree is gone is the wrapper's own,
///  and it must not be left in a folder the sweep answers for,
///  and a reading that is already gone is the answer the caller wanted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const removeARenewalReading = (record) => { try { unlinkSync(record); } catch (e) { if (e.code !== 'ENOENT') warn(e); } };
/// ```
pub(crate) fn remove_a_renewal_reading(record: &Path) {
    let Err(error) = std::fs::remove_file(record) else {
        return;
    };
    if error.kind() == std::io::ErrorKind::NotFound {
        return;
    }
    crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn(
        "shadowDrawn",
        format!(
            "the reading {} of a drawn shadow was not removed: {error}",
            record.display()
        )
        .as_str(),
    );
}
