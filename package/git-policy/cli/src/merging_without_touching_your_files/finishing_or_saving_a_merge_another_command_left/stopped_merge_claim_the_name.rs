//! What:
//!  The one name a worktree has for a merge being stopped beside staged files:
//! how a prepared private directory claims it,
//! and how the directories that never did are removed.
//! Why:
//!  The claim comes before the index lock,
//! so a lock a killed merge leaves always stands beside a directory that says whose it is.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! removeUnclaimedLeftovers(gitDir); await claim(place, preparing, claimed);
//! ```

/// Whether the process that made a leftover directory still runs.
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::{
    OwnerLiveness,
    classify_transaction_owner_record,
    parse_transaction_owner,
};
/// A record read without waiting on a pipe.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
};
/// The wait for another merge to give up the claimed name.
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::watching_the_lock_folder::{
    POLL_PAUSE,
    Watch,
};
/// The longest a merge waits for another one.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::MERGE_LOCK_CEILING;
/// What a dead process left of a stopped merge.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::stopped_merge_left_by_a_dead_process::finish_a_stopped_merge;
/// Real Git run on the worktree,
/// whose directories the claim is made among.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::stopped_merge_git_runs::Place;
/// The claimed name and the removal of a private directory.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::stopped_merge_put_in_place::{
    PRIVATE_DIRECTORY,
    remove_private,
};
/// Owned and borrowed operating-system text.
use std::ffi::{
    OsStr,
    OsString,
};
/// A borrowed and an owned filesystem path.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Give the prepared directory the one name a worktree has for a merge being stopped,
/// waiting while another merge of this worktree has it.
/// Why:
///  A rename onto a directory that holds files fails,
/// so the rename is the claim and needs no lock of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function claim(place, preparing, claimed): Promise<void>; // throws the reason
/// ```
pub(crate) fn claim(
    place: &Place,
    preparing: &Path,
    claimed: &Path,
) -> Result<(), String> {
    let watch: Option<Watch> = Watch::on(place.git_dir.as_path());
    let began: std::time::Instant = std::time::Instant::now();
    loop {
        let Err(error) = std::fs::rename(preparing, claimed) else {
            return Ok(());
        };
        if !claimed.is_dir() {
            return Err(format!(
                "{} could not be claimed: {error}",
                claimed.display()
            ));
        }
        // A claim a dead process left is finished or discarded here.
        finish_a_stopped_merge(
            &place.context,
            place.git_dir.as_path(),
            &mut std::io::stderr(),
        )?;
        let Some(active) = watch.as_ref() else {
            break;
        };
        if began.elapsed() >= MERGE_LOCK_CEILING {
            break;
        }
        let _woken: bool = active.wait(POLL_PAUSE, OsStr::new(PRIVATE_DIRECTORY));
    }
    return Err(String::from(
        "another merge is still being made in this worktree; run this merge again once it has stopped",
    ));
}

/// What:
///  Remove the prepared directories dead processes left without claiming the name.
/// Why:
///  A kill before the claim leaves one,
/// which holds no lock and stops nothing,
/// and the next stopped merge is when anyone looks.
pub(crate) fn remove_unclaimed_leftovers(git_dir: &Path) {
    let prefix: String = format!("{PRIVATE_DIRECTORY}.");
    let Ok(listed) = std::fs::read_dir(git_dir) else {
        return;
    };
    for found in listed.flatten() {
        let name: OsString = found.file_name();
        let Some(text) = name.to_str() else {
            continue;
        };
        if let Some(rest) = text.strip_prefix(prefix.as_str())
            && is_left_by_a_dead_process(found.path().as_path(), rest)
        {
            remove_private(found.path().as_path());
        }
    }
}

/// Whether the process that made a prepared directory is gone:
/// its record says,
/// or,
/// where it was killed before the record was written,
/// no process has the number the name starts with.
fn is_left_by_a_dead_process(
    directory: &Path,
    rest: &str,
) -> bool {
    let record: PathBuf = directory.join("owner.json");
    let recorded = match read_plain_file(record.as_path(), SMALL_FILE_LIMIT) {
        Ok(bytes) => parse_transaction_owner(bytes.as_slice()),
        Err(_) => None,
    };
    if let Some(owner) = recorded {
        let judged = classify_transaction_owner_record(&owner, record.as_path());
        return matches!(judged, Ok(OwnerLiveness::Dead));
    }
    let number: &str = rest.split('-').next().unwrap_or_default();
    return number.parse::<u32>().is_ok() && !Path::new("/proc").join(number).exists();
}
