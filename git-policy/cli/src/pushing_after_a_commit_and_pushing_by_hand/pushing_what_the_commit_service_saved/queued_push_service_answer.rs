//! What:
//!  The answer a queued push gives when no claim on the record decides it:
//!  whether a commit service process of this worktree runs now,
//!  read from the process table alone,
//!  and the words the wake's own answer names.
//! Why:
//!  `doctor` starts nothing and changes nothing,
//!  so it reads the service's own start arguments rather than connecting to a socket that could start it;
//!  and the words live below the folder that reaches the service,
//!  so their cases are mapped here,
//!  beside the two faces that use them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const aServiceRuns = (gitDir) => { const instance = tryInstanceOf(gitDir); return instance && serviceProcessRuns(instance, '/proc'); };
//! const foundByTheWake = (answer: WakeAnswer): Found => answer;
//! ```

use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::service_handoff_queued_push_words::Found;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::held_push_release_wakes_the_service::WakeAnswer;
use std::path::Path;

/// What:
///  Whether a commit service process of this worktree runs now,
///  from the process table alone.
/// Why:
///   `doctor` starts nothing and changes nothing,
///  so it reads the service's own start arguments rather than connecting to a socket that could start it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aServiceRuns = (gitDir) => { const instance = tryInstanceOf(gitDir); return instance && serviceProcessRuns(instance, '/proc'); };
/// ```
pub(super) fn a_service_of_this_worktree_runs(git_dir: &Path) -> Found {
    let Ok(instance) = crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::try_instance_of(git_dir) else {
        return Found::NoService {
            why: String::from("this worktree's Git directory cannot be named"),
        };
    };
    if crate::names_kept_from_the_earlier_release::talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left::service_warm_request::service_process_runs(
        instance.as_str(),
        Path::new("/proc"),
    ) {
        return Found::RunningService;
    }
    return Found::NoService {
        why: String::from("no commit service of this worktree is running"),
    };
}

/// What:
///  What the words say when no claim decides:
///  the answer of the wake.
/// Why:
///   The words live below the folder that reaches the service,
///  so they have their own cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const foundByTheWake = (answer: WakeAnswer): Found => answer;
/// ```
pub(super) fn found_by_the_wake(answer: WakeAnswer) -> Found {
    return match answer {
        WakeAnswer::Read => Found::Read,
        WakeAnswer::NotRead {
            why,
        } => Found::NotRead {
            why,
        },
        WakeAnswer::NoService {
            why,
        } => Found::NoService {
            why,
        },
        WakeAnswer::NoWayToAsk => Found::NoWayToAsk,
    };
}
