//! What:
//!  The fingerprint of a held commit's branch and locks,
//!  the watch directories of its locks and branch,
//!  and the push each landed commit owes.
//! Why:
//!  The service's settling compares the fingerprint so a conflict is tried again only when the branch or a lock changed,
//!  watches the directories and names it reports,
//!  and promotes the held push of each commit it lands.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Fingerprint = { branch: string | undefined; locks: string[] };
//! watchDirectories(records); promotePushOf(held, commit); fingerprintOf(context, held);
//! ```

use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
use crate::the_background_commit_helper::landing_commits::service_journal_file_names::OPEN_EXTENSION;
use crate::the_background_commit_helper::landing_commits::service_journal_records_read_from_the_journal::list_intents;
use crate::the_background_commit_helper::landing_commits::held_commit_settle_the_intent_of_a_batch::{
    finished_of,
    intent_of,
};
use crate::the_background_commit_helper::landing_commits::service_land_context::LandContext;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle::branch_value_now;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle_what_stands_in_the_way::{
    HolderIdentity,
    WaitingState,
};
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle_what_stands_in_the_way::locks_now;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::held_commit_lock_watch::{
    HeldWatch,
    WatchDirectory,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::promote;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::{
    list,
};

use std::collections::HashMap;
use std::os::unix::ffi::OsStrExt;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// The first pause between looks at a held commit's lock where no watch can be set.
/// Why this number:
///  it is the inner lock wait's own fallback pace (`POLL_PAUSE`,
///  `watching_the_lock_folder.rs`),
///  whose 50 ms follows the measured holds of Git's own short commands in this repository,
///  15 to 100 ms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELD_LOCK_POLL_FIRST = 50;
/// ```
pub(crate) const HELD_LOCK_POLL_FIRST: Duration = Duration::from_millis(50);

/// The longest pause between looks at a waiting held commit while a watch works.
/// Why this number:
///  the watch sees every lock removal at once,
///  so the pause is only for a Git that ended without touching its lock;
///  thirty seconds keeps such an end noticed while a long-lived held commit costs one look every
///  thirty seconds and no more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELD_LOCK_POLL_LARGEST_WITH_WATCH = 30000;
/// ```
pub(crate) const HELD_LOCK_POLL_LARGEST_WITH_WATCH: Duration = Duration::from_secs(30);

/// The longest pause between looks at a waiting held commit where no watch can be set.
/// Why this number:
///  two seconds keeps a release noticed soon while the looks cost little.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELD_LOCK_POLL_LARGEST_WITHOUT_WATCH = 2000;
/// ```
pub(crate) const HELD_LOCK_POLL_LARGEST_WITHOUT_WATCH: Duration = Duration::from_secs(2);

/// What a held commit's branch and locks looked like at one look.
/// Why:
///  A conflict or a state the settlement cannot move is tried again only when one of these changed,
///  so one unchanged conflict is not retried and not said again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Fingerprint = { branch: string | undefined; locks: PathBuf[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Fingerprint {
    /// The branch value at the look.
    pub(super) branch: Option<String>,
    /// The locks of the held commit that stand at the look.
    pub(super) locks: Vec<PathBuf>,
}

/// What:
///  The branch value and locks of `held` now.
/// Why:
///  The service compares two of these so one unchanged state is left alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fingerprintOf(context, held)
/// ```
pub(super) fn fingerprint_of(
    context: &LandContext,
    held: &Held,
) -> Fingerprint {
    return Fingerprint {
        branch: branch_value_now(&context.git, held),
        locks: locks_now(held),
    };
}

/// What:
///  The directories and names the watch of `records` reports.
/// Why:
///  A lock's removal and a branch's move are events naming those files,
///  so the watch reports the names of the locks,
///  the branch and the packed refs of the held commits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// watchDirectories(records) // [{ directory, names }]
/// ```
pub(super) fn watch_directories(records: &[Held]) -> Vec<WatchDirectory> {
    let mut by_directory: HashMap<PathBuf, Vec<Vec<u8>>> = HashMap::new();
    for held in records {
        let common_names: &mut Vec<Vec<u8>> =
            by_directory.entry(held.common_dir.clone()).or_default();
        common_names.push(b"packed-refs".to_vec());
        common_names.push(b"tables.list".to_vec());
        by_directory.entry(held.git_dir.clone()).or_default();
        let index_lock: PathBuf = crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_names_of_the_index_lock::lock_path_of(held.index.as_path());
        for lock in locks_now(held)
            .into_iter()
            .chain(std::iter::once(index_lock))
            .chain(held.locks.iter().cloned())
        {
            if let (Some(parent), Some(name)) = (lock.parent(), lock.file_name()) {
                by_directory
                    .entry(parent.to_path_buf())
                    .or_default()
                    .push(name.as_bytes().to_vec());
            }
        }
        if let Some(reference) = held.reference.text() {
            let ref_path: PathBuf = if reference == "HEAD" {
                held.git_dir.join("HEAD")
            } else {
                held.common_dir.join(reference)
            };
            if let (Some(parent), Some(name)) = (ref_path.parent(), ref_path.file_name()) {
                by_directory
                    .entry(parent.to_path_buf())
                    .or_default()
                    .push(name.as_bytes().to_vec());
            }
        }
    }
    let mut directories: Vec<WatchDirectory> = Vec::new();
    for (directory, names) in by_directory {
        directories.push(WatchDirectory {
            directory,
            names,
        });
    }
    return directories;
}

/// What:
///  Promotes the held push records of a landed commit,
///  so the push goes out as after any landing.
/// Why:
///  The command that made the commit ended when the commit was held,
///  so no later wrapper command runs its post-commit gate;
///  the service that lands the commit releases the push it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// promotePushOf(held, commit) // true when a held record was made runnable
/// ```
pub(super) fn promote_push_of(
    held: &Held,
    commit: &str,
) -> bool {
    let Some(reference) = held.reference.text() else {
        return false;
    };
    let work_dir: PathBuf = work_directory(held.git_dir.as_path());
    let finished = finished_of(held);
    let commits: Vec<String> = match &finished {
        Some(found) => found.commits.clone(),
        None => match intent_of(held) {
            Ok(Some(open)) => open.commits.clone(),
            _ => vec![commit.to_string()],
        },
    };
    let transports: Vec<bool> = match &finished {
        Some(found) => found.transports.clone(),
        None => Vec::new(),
    };
    let mut promoted: bool = false;
    for (at, one_commit) in commits.into_iter().enumerate() {
        let item: WorkItem = WorkItem {
            kind: WorkKind::Push,
            repository: held.repository.clone(),
            git_dir: held.git_dir.clone(),
            branch_ref: reference.to_string(),
            oid: one_commit,
            parent: held.old.clone(),
            created: crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso(),
            tries: 0,
            transport: transports.get(at).copied().unwrap_or(false),
        };
        for name in [item.id(), item.id_before_the_branch()] {
            if promote(work_dir.as_path(), name.as_str()) {
                promoted = true;
            }
        }
    }
    return promoted;
}

/// What a waiting held commit looked like at its last look.
#[derive(Clone)]
pub(super) struct WaitingSeen {
    /// The branch,
    /// lock files and PID-file holder seen at that look.
    pub(super) state: WaitingState,
    /// The live Git writer found once by a scan,
    /// kept so the next look asks that process instead of the whole table.
    pub(super) live_holder: Option<HolderIdentity>,
}

/// Whether `seen` names the same lock files and PID holder as `state`.
pub(super) fn locks_match(
    seen: Option<&WaitingSeen>,
    state: &WaitingState,
) -> bool {
    let Some(found) = seen else {
        return false;
    };
    return found.state.files == state.files && found.state.pid_holder == state.pid_holder;
}

/// What one look at the held commits found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HeldWait = { hasHeld: boolean; watch?: HeldWatch; fallbackPause: number };
/// ```
pub(crate) struct HeldWait {
    /// Whether a held record still stands after the look.
    pub(crate) has_held: bool,
    /// Whether a held record still waits for its lock to go.
    pub(crate) has_waiting: bool,
    /// The watch to sleep on,
    /// nothing when no record stands or no watch could be set.
    pub(crate) watch: Option<HeldWatch>,
    /// The pause to wait before looking again while a record waits for its lock.
    pub(crate) fallback_pause: Duration,
}

/// What:
///  The held records of the worktree this service serves.
/// Why:
///  A service named for a worktree reads its own Git directory;
///  a development run without one reads the worktrees its open journal batches name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordsOf(context, instance, ownGitDir)
/// ```
pub(super) fn records_of(
    context: &LandContext,
    instance: Option<&str>,
    own_git_dir: Option<&Path>,
) -> Vec<Held> {
    if let Some(git_dir) = own_git_dir {
        return list(git_dir).0;
    }
    let mut directories: Vec<PathBuf> = Vec::new();
    for (_, found) in list_intents(context.journal.as_path(), OPEN_EXTENSION) {
        let Some(intent) = found else {
            continue;
        };
        if let Some(named) = instance
            && crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of(
                intent.git_dir.as_path(),
            ) != named
        {
            continue;
        }
        if !directories.contains(&intent.git_dir) {
            directories.push(intent.git_dir.clone());
        }
    }
    let mut records: Vec<Held> = Vec::new();
    for directory in directories {
        records.extend(list(directory.as_path()).0);
    }
    records.sort_by_key(|held| return held.seq);
    return records;
}
