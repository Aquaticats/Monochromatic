//! What:
//!  Makes the held push records of a landed held commit runnable,
//!  so its push goes out as after any landing.
//! Why:
//!  The command that made a held commit ended when the commit was held,
//!  so no later wrapper command ran its post-commit gate;
//!  the settlement that moves the branch releases the push it holds.
//!  Every settlement route uses this one function,
//!  so a landing thread,
//!  a command starting and the service's look
//!  release the push the same way.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! promotePushOf(held, commit); // true when a held record was made runnable
//! ```

use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
use crate::the_background_commit_helper::landing_commits::held_commit_settle_the_intent_of_a_batch::{
    finished_of,
    intent_of,
};
use crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::promote;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use std::path::PathBuf;

/// What:
///  Promotes the held push records of a landed commit,
///  so the push goes out as after any landing.
/// Why:
///  The command that made the commit ended when the commit was held,
///  so no later wrapper command runs its post-commit gate;
///  the settlement that lands the commit releases the push it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// promotePushOf(held, commit) // true when a held record was made runnable
/// ```
pub(crate) fn promote_push_of(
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
