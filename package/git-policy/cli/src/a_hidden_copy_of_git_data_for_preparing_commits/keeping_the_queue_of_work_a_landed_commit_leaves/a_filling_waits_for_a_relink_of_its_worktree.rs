//! What:
//!  Whether a filling record must stay pending because a relink of its worktree can still run.
//! Why:
//!  A filling writes inside its worktree,
//!  and the relink of that worktree runs its tool installs there too,
//!  so the filling never runs before or beside that relink;
//!  it waits until the relink is done or given up,
//!  and a failed relink is in `failed`,
//!  none of the three states looked at here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const waits = (id, workDir) => isPrewarm(id) && relinkStandsFor(workDir, repositoryOf(workDir, id));
//! ```

use super::claim_expiry_and_temporary_names::TEMPORARY_SUFFIX;
use super::work_item_record::WorkItem;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    PENDING,
    RECOVERING,
    entries_oldest_first,
    state_directory,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Whether the pending record `id` is a filling that must stay pending because a relink record of its worktree is pending,
///  claimed or being recovered.
/// Why:
///  A filling writes inside its worktree,
///  and the relink of that worktree runs its tool installs there too,
///  so the filling never runs before or beside that relink.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const waits = (id, workDir) => {
///   if (!id.startsWith('prewarm-')) return false;
///   const item = decode(read(join(workDir, 'pending', id)));
///   return ['pending', 'claimed', 'recovering'].some((state) => readdir(join(workDir, state)).some((name) => name.startsWith('relink-') && decode(read(join(workDir, state, name))).repository === item.repository));
/// };
/// ```
pub(crate) fn filling_waits_for_relink(
    id: &str,
    work_dir: &Path,
) -> bool {
    let Some(repository) = repository_of_a_pending_filling(id, work_dir) else {
        return false;
    };
    return relink_record_stands_for_states(
        work_dir,
        repository.as_path(),
        &[PENDING, CLAIMED, RECOVERING],
    );
}

/// What:
///  Whether the pending filling `id` waits behind a relink record of its worktree that is claimed
///  or being recovered.
/// Why:
///  The hand-over of a Cargo look tells that wait apart from a service that took nothing,
///  and a relink record merely pending is no claim a live service holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const waitsBehindClaim = (id, workDir) => { const repository = repositoryOf(id, workDir); return repository !== undefined && relinkRecordStands(workDir, repository, ['claimed', 'recovering']); };
/// ```
pub(crate) fn filling_waits_behind_a_claimed_relink(
    id: &str,
    work_dir: &Path,
) -> bool {
    let Some(repository) = repository_of_a_pending_filling(id, work_dir) else {
        return false;
    };
    return relink_record_stands_for_states(work_dir, repository.as_path(), &[CLAIMED, RECOVERING]);
}

/// What:
///  The worktree a pending filling record names,
///  or nothing for another kind or an unreadable record.
/// Why:
///  Both answers about a relink of the same worktree start from the repository the filling names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repositoryOf = (id, workDir) => { if (!id.startsWith('prewarm-')) return undefined; const item = decode(read(join(workDir, 'pending', id))); return item?.repository; };
/// ```
fn repository_of_a_pending_filling(
    id: &str,
    work_dir: &Path,
) -> Option<PathBuf> {
    if !id.starts_with(format!("{}-", WorkKind::Prewarm.name()).as_str()) {
        return None;
    }
    let text: String = match crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(state_directory(work_dir, PENDING).join(id).as_path()) {
        Ok(text) => text,
        Err(_unreadable) => return None,
    };
    let item: WorkItem = match WorkItem::decode(text.as_str()) {
        Ok(decoded) => decoded,
        Err(_refused) => return None,
    };
    return Some(item.repository);
}

/// What:
///  Whether any relink record of `repository` stands in one of `states`.
/// Why:
///  A filling leaves its record where it is while a relink of the same worktree can still run;
///  the caller states which states count as a relink still ahead of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const relinkStands = (workDir, repository, states) => states.some((state) => entriesOf(workDir, state).some((name) => name.startsWith('relink-') && decode(read(join(workDir, state, name))).repository === repository));
/// ```
fn relink_record_stands_for_states(
    work_dir: &Path,
    repository: &Path,
    states: &[&str],
) -> bool {
    for &state in states {
        for (name, _modified) in entries_oldest_first(work_dir, state) {
            // The temporary file of a cut-off recovery is no record of a relink.
            if !name.starts_with(format!("{}-", WorkKind::Relink.name()).as_str())
                || name.ends_with(TEMPORARY_SUFFIX)
            {
                continue;
            }
            let path: PathBuf = state_directory(work_dir, state).join(name.as_str());
            let text: String = match crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(path.as_path()) {
                Ok(text) => text,
                // A renewal renamed the claim after it was listed, so a relink still runs; whose it is, the next look says.
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => return true,
                Err(_unreadable) => continue,
            };
            if let Ok(item) = WorkItem::decode(text.as_str())
                && item.repository.as_path() == repository
            {
                return true;
            }
        }
    }
    return false;
}
