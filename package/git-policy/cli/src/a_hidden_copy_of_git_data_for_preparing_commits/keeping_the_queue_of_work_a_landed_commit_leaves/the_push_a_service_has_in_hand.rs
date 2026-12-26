//! What:
//!  Which queued push of this worktree a commit service has in hand right now,
//!  read from the claims in the queue and the claimant records beside them.
//! Why:
//!  A queued push that waits behind a running one is a different state from one nothing looks at,
//!  and the claim is what a service writes before it pushes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const found: InHand = pushInHand(workDir, waitingId);
//! ```

/// Import the judgement of a claim's holder.
/// What:
///     `holder_of_a_push` says whether the process that took a claim of a push still runs.
/// Why:
///     A claim left by a killed service stays in the queue and must not read as a push being made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holderOfAPush } from './workItemRecoveryOfAGoneClaimant';
/// ```
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_recovery_of_a_gone_claimant::holder_of_a_push;
/// Import the four answers of that judgement.
/// What:
///     `Claimant` is running,
/// gone,
/// gone with its push program running,
/// or unjudged.
/// Why:
///     Only the first one is a service at work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Claimant } from './claimantRecord';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::who_claimed_a_queued_push_and_whether_it_still_runs::claimant_record_and_its_push_programs::Claimant;
/// Import the reader of the object a record name carries.
/// What:
///     `object_of_a_record_name` takes the commit out of a record's id.
/// Why:
///     The line names the commit being pushed without opening its record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { objectOfARecordName } from './workItemIdsAndNames';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_ids_and_names::object_of_a_record_name;
/// Import the names of the queue's folders and the listing of one.
/// What:
///     `CLAIMED` and `RECOVERING` are the folders a claimed record is in,
///     `entries_oldest_first` lists one,
///     `id_of_entry` cuts the claim's own suffix off a name,
///     and `state_directory` names the path of one folder.
/// Why:
///     A claim stands in one of the two from the moment a service takes it,
///     and its record is read from the folder it stands in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CLAIMED, RECOVERING, entriesOldestFirst, idOfEntry, stateDirectory } from './workItemStateDirectories';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    RECOVERING,
    entries_oldest_first,
    id_of_entry,
    state_directory,
};
/// Import the kinds of queued work.
/// What:
///     `WorkKind::Push` names the records of pushes.
/// Why:
///     Claims of other work say nothing about a push.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WorkKind } from './workItemKinds';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
/// Import the record shape a claim holds.
/// What:
///     `WorkItem` is the durable record whose branch reference names the branch a claimed push sends.
/// Why:
///     The line about a waiting push names the branch of the push ahead of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WorkItem } from './work_item_record';
/// ```
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
/// Import the reader of a bounded plain file.
/// What:
///     `read_plain_text` reads a small plain file and refuses a pipe or a device.
/// Why:
///     A claimed record is read without ever waiting on a pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile } from 'node:fs/promises';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
/// Import the borrowed path type.
/// What:
///     `Path` is a file path that is only looked at.
/// Why:
///     The queue is a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::Path;

/// What:
///  What the claims of a queue show about pushes.
///  An `enum` is one of these cases,
///  like a TypeScript discriminated union;
///  `String` owns its text (`&str` would borrow it).
/// Why:
///   The caller words each case differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InHand = { kind: 'none' | 'this-record' } | { kind: 'running' | 'unjudged'; commit: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum InHand {
    /// No push is claimed by a process that may still run.
    Nothing,
    /// The waiting record itself was claimed since it was listed,
    /// by a process that runs.
    ThisRecord,
    /// A running service holds the push of `commit`.
    Running {
        /// The commit that push sends.
        commit: String,
        /// The branch that push sends.
        branch: String,
        /// When the service last renewed its claim on that push.
        last_sign: std::time::SystemTime,
    },
    /// The push of `commit` is claimed and nothing tells whether its holder runs.
    Unjudged {
        /// The commit that push sends.
        commit: String,
    },
}

/// What:
///  Looks at the claimed pushes of `work_dir`,
///  where `waiting` is the id of the record the line is about.
/// Why:
///   A running holder is the one proof that a service is at work here;
///  a gone one,
///  also one whose `git push` outlived it,
///  is no service pushing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pushInHand(workDir: string, waiting: string): InHand
/// ```
pub(crate) fn push_in_hand(
    work_dir: &Path,
    waiting: &str,
) -> InHand {
    let prefix: String = format!("{}-", WorkKind::Push.name());
    let mut found: InHand = InHand::Nothing;
    // What: `for state in [..]` walks the two folders; `&` lends a value without giving it away.
    // Why:  A claim being taken or recovered stands in the second one.
    for state in [CLAIMED, RECOVERING] {
        for (name, modified) in entries_oldest_first(work_dir, state) {
            if !name.starts_with(prefix.as_str()) {
                continue;
            }
            let id: &str = id_of_entry(name.as_str());
            // What: `match` picks by the answer; `continue` goes to the next claim.
            // Why:  A gone holder proves nothing.
            let holder: Claimant = holder_of_a_push(work_dir, name.as_str());
            match holder {
                Claimant::Runs => {}
                Claimant::Unjudged => {}
                Claimant::Gone | Claimant::PushRuns => continue,
            }
            if id == waiting {
                return InHand::ThisRecord;
            }
            // What: `let Some(..) = .. else` takes the present value or skips this claim.
            // Why:  A name with no commit in it names nothing to say.
            let Some(commit) = object_of_a_record_name(id) else {
                continue;
            };
            if holder == Claimant::Runs {
                let path: std::path::PathBuf = state_directory(work_dir, state).join(name.as_str());
                let branch: String = read_plain_text(path.as_path())
                    .ok()
                    .and_then(|text| {
                        return WorkItem::decode(text.as_str()).ok();
                    })
                    .map_or_else(String::new, |item| return item.branch_ref);
                return InHand::Running {
                    commit: commit.to_string(),
                    branch,
                    last_sign: modified,
                };
            }
            found = InHand::Unjudged {
                commit: commit.to_string(),
            };
        }
    }
    return found;
}
