//! What:
//!  What a command says to the person about the pushes this worktree queued and no service has claimed:
//! the look over the waiting records that settles what Git already holds,
//! the look at who makes the oldest one,
//! and the line for it,
//! said once to one command line.
//! Why:
//!  The record is the only place a queued push exists,
//! so the line is read from the records and from what was looked at when it is said.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! queuedPushNotices(gitDir, now, record, wake, saidBefore);
//! ```

use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::service_handoff_queued_push_words::{
    Found,
    queued_push_line,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::the_push_a_service_has_in_hand::{
    InHand,
    push_in_hand,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::what_one_command_was_told_about_a_queued_push::{
    this_command_line,
    told_already,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::held_push_release_wakes_the_service::{
    WakeAnswer,
    WakeTheService,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::held_push_commit_on_the_remote::{
    OnTheRemote,
    RemoteRecord,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_push_notices::{
    settle_where_a_push_that_was_made_is_kept,
    work_item_of,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::state_directory;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  How long a push record must have waited in `pending` before a command names it as queued.
/// Why:
///   A record a service has not taken yet is a queued push,
/// and the state is the same whether the wrapper was killed between promoting the record and waking the service
/// or the service went away before it looked;
/// the bound only keeps the line from naming a push that is merely in flight.
/// Measured on this host at 2026-11-09T16:40-05:00 (`measure-claim-stamp.ts` and `measure-landing-to-claim.ts`
/// in `${HOME}/temp/agent/pi-runs/push-delivery-fix/repro`,
/// debug build,
/// local bare remote):
/// the time from a landing to the claim of its push record was between 15 ms and 3.9 s with the service idle
///  for 8 s between commits,
/// and between 14 ms and 10.7 s when 12 commits were made back to back.
/// The bound is above every in-flight window measured,
/// so a record it names has outlasted any service that was merely busy.
/// Exempt from a citation under `LQM` (class:
/// notice pacing):
/// it times a line the person reads and nothing waits on it.
/// Classed once in `doc/planning/cli-git-shipped-limits-audit.md`,
/// "Exempt limits".
pub const PUSH_QUEUED_AFTER: std::time::Duration = std::time::Duration::from_secs(15);

/// What:
///  What this command's lines about queued pushes have to be told about lines already said.
///  `&'a` borrows:
///  the struct only looks at values its maker keeps,
///  for as long as `'a`.
/// Why:
///   One command of a person runs several Git commands,
///  and each would say the same line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SaidBefore = { released: string[]; command: () => string | undefined };
/// ```
pub(crate) struct SaidBefore<'a> {
    /// The records this very process has just said a queued line about,
    /// when it released them from their hold.
    pub(crate) released: &'a [String],
    /// Names the command line the person ran,
    /// or answers nothing when it cannot be told.
    /// `&dyn Fn` is a borrowed function value:
    /// it is called only when a line is about to be said.
    pub(crate) command: &'a dyn Fn() -> Option<String>,
}

impl<'a> SaidBefore<'a> {
    /// What:
    ///  What a command of a person has already said:
    ///  the records it just released,
    ///  and the command line it is part of.
    /// Why:
    ///   The wrapper has no other words to give.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// SaidBefore.ofThisCommand(released)
    /// ```
    pub(crate) fn of_this_command(released: &'a [String]) -> SaidBefore<'a> {
        return SaidBefore {
            released,
            command: &this_command_line,
        };
    }

    /// Nothing was said before,
    /// and no command line is named,
    /// so every line is said.
    #[cfg(test)]
    pub(crate) fn nothing() -> SaidBefore<'static> {
        return SaidBefore {
            released: &[],
            command: &no_command_line,
        };
    }
}

/// The command line of a caller that names none.
#[cfg(test)]
fn no_command_line() -> Option<String> {
    return None;
}

/// What:
///  The one line a command says about the pushes this worktree has queued and no service has taken,
/// and how many more wait the same way.
/// Why:
///   A push record in `pending` is a push that has not been made and that a running service takes without any further
/// commit
/// (`LOOK_AGAIN_AFTER` in `service_claim_watch.rs`).
/// A wrapper killed between promoting the record and waking the service leaves one,
/// and a service that went away before it looked leaves one;
/// the command that would have said "the push is queued" died,
/// so the record is the only place the statement can come from,
/// and every later command reads it from there.
///   A record whose commit Git already holds in the branch's upstream ref is a push that was made,
/// by the service or by the person's own `git push`,
/// and nothing waits on it:
/// the same proof that settles a held record settles it
///  (`held_push_commit_on_the_remote.rs`),
/// so the line and `git status` agree instead of the line outliving the push.
/// The records that still wait wake the service,
/// as a released held record does,
/// so the command that says a push is queued is also the command that has the service look at it now.
///   One push is named and the rest are counted,
/// because the person acts on the oldest and the list of a container's unserved commits has no end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// queuedPushNotices(gitDir, now, record, wake) // settle what Git already holds; the oldest waiting push, then a count; wake
/// ```
pub(crate) fn queued_push_notices(
    git_dir: &Path,
    now: std::time::SystemTime,
    record: &dyn RemoteRecord,
    wake: &dyn WakeTheService,
    said: &SaidBefore<'_>,
) -> Vec<String> {
    let work_dir: PathBuf = work_directory(git_dir);
    // What: A push record that a command reads as waiting for the programs of a command that still lives is named as waiting
    //  for them.
    // Why:  A round of the service looks at it and leaves it while that command may still hand its programs over
    //  (`push_record_waiting_for_its_programs.rs`); the line that says no service looked would be false, and a running service
    //  looks at this repository's records by itself within `LOOK_AGAIN_AFTER`, so a wake here would ask for a look that is
    //  coming anyway; the record is named here and left out of the line and the wake below.
    let waiting_for_programs: Vec<crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::Reading> =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::waiting_records(work_dir.as_path());
    let mut lines: Vec<String> =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::waiting_lines(
            waiting_for_programs.as_slice(),
        );
    let mut waiting: Vec<(std::time::SystemTime, String, String, String)> = Vec::new();
    // The pending push records this command settles here, by the id the service holds their values against.
    let mut forgotten: Vec<String> = Vec::new();
    for (name, queued) in
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::entries_oldest_first(
            work_dir.as_path(),
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PENDING,
        )
    {
        if !name.starts_with(format!("{}-", WorkKind::Push.name()).as_str()) {
            continue;
        }
        let mut named = false;
        for waiting_item in &waiting_for_programs {
            if waiting_item.item.id() == name {
                named = true;
                break;
            }
        }
        if named {
            continue;
        }
        // This command has just said this record is queued, when it released it from its hold.
        if said.released.contains(&name) {
            continue;
        }
        if now
            .duration_since(queued)
            .unwrap_or(std::time::Duration::ZERO)
            < PUSH_QUEUED_AFTER
        {
            continue;
        }
        // The record names its own commit and branch; one that cannot be read still names its commit through its file name, and
        //  a record with no branch has no upstream to ask about.
        let path: PathBuf = state_directory(
            work_dir.as_path(),
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PENDING,
        )
        .join(name.as_str());
        let (commit, reference): (String, String) =
            match crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(&path)
                .ok()
                .and_then(work_item_of)
            {
                Some(item) => (item.oid, item.branch_ref),
                None => match crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_ids_and_names::object_of_a_record_name(
                    name.as_str(),
                ) {
                    Some(commit) => (commit.to_string(), String::new()),
                    None => continue,
                },
            };
        if !reference.is_empty()
            && record.on_the_remote(reference.as_str(), commit.as_str()) == OnTheRemote::There
        {
            settle_where_a_push_that_was_made_is_kept(
                work_dir.as_path(),
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PENDING,
                name.as_str(),
            );
            forgotten.push(name.clone());
            continue;
        }
        waiting.push((queued, commit, reference, name));
    }
    // A record this command settled keeps no value: nothing runs it any more, and the service learns nothing else about it.
    wake.forget_programs(git_dir, forgotten.as_slice());
    let Some((queued, oldest_commit, oldest_reference, oldest_name)) = waiting.first() else {
        return lines;
    };
    // The claims are read before the wake, so a claim the wake itself brings about is not read as an earlier push.
    let in_hand: InHand = push_in_hand(work_dir.as_path(), oldest_name.as_str());
    // The service is told now, so the record that waits is taken without waiting for the next commit either.
    let answer: WakeAnswer = wake.wake(git_dir);
    let (found, unjudged): (Found, Option<String>) = match in_hand {
        // A service took the record while this command looked: the push is being made, and nothing is left to say.
        InHand::ThisRecord => return lines,
        InHand::Running {
            commit,
            branch,
            last_sign,
        } => (
            Found::Behind {
                commit,
                branch,
                last_sign,
            },
            None,
        ),
        InHand::Unjudged {
            commit,
        } => (found_by_the_wake(answer), Some(commit)),
        InHand::Nothing => (found_by_the_wake(answer), None),
    };
    // One command line is told once: the record and what was found of it are what it was told.
    if let Some(command) = (said.command)()
        && told_already(
            work_dir.as_path(),
            command.as_str(),
            format!("{oldest_name} {found:?} {unjudged:?}").as_str(),
        )
    {
        return lines;
    }
    let waited: std::time::Duration = now
        .duration_since(*queued)
        .unwrap_or(std::time::Duration::ZERO);
    lines.push(queued_push_line(
        oldest_reference.as_str(),
        oldest_commit.as_str(),
        waited,
        &found,
        unjudged.as_deref(),
    ));
    let more: usize = waiting.len() - 1;
    if more > 0 {
        let (subject, possessive): (&str, &str) = if more == 1 {
            ("commit is", "its")
        } else {
            ("commits are", "their")
        };
        lines.push(format!(
            "{more} more {subject} queued for {possessive} push the same way"
        ));
    }
    return lines;
}

/// What:
///  The lines `doctor` prints about the pushes this worktree queued and no service has claimed,
///  read without waking a service,
///  settling no record and changing nothing.
/// Why:
///   `doctor` reports the same truth as a command's queued-push line,
///  so it reuses the same queue claims and the same sentence,
///  and asks whether a service process of this worktree runs through the process table rather than by connecting,
///  which would start a socket-activated service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = doctorQueuedPushLines(gitDir, now); // no wake, no settlement, only reads
/// ```
pub(crate) fn doctor_queued_push_lines(
    git_dir: &Path,
    now: std::time::SystemTime,
) -> Vec<String> {
    let work_dir: PathBuf = work_directory(git_dir);
    let waiting_for_programs: Vec<crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::Reading> =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::waiting_records(work_dir.as_path());
    let mut lines: Vec<String> =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::waiting_lines(
            waiting_for_programs.as_slice(),
        );
    let mut waiting: Vec<(std::time::SystemTime, String, String, String)> = Vec::new();
    for (name, queued) in
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::entries_oldest_first(
            work_dir.as_path(),
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PENDING,
        )
    {
        if !name.starts_with(format!("{}-", WorkKind::Push.name()).as_str()) {
            continue;
        }
        if waiting_for_programs.iter().any(|reading| return reading.item.id() == name) {
            continue;
        }
        if now
            .duration_since(queued)
            .unwrap_or(std::time::Duration::ZERO)
            < PUSH_QUEUED_AFTER
        {
            continue;
        }
        let path: PathBuf = state_directory(
            work_dir.as_path(),
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PENDING,
        )
        .join(name.as_str());
        let (commit, reference): (String, String) = match crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(path.as_path())
            .ok()
            .and_then(work_item_of)
        {
            Some(item) => (item.oid, item.branch_ref),
            None => match crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_ids_and_names::object_of_a_record_name(name.as_str()) {
                Some(commit) => (commit.to_string(), String::new()),
                None => continue,
            },
        };
        waiting.push((queued, commit, reference, name));
    }
    let Some((queued, oldest_commit, oldest_reference, oldest_name)) = waiting.first() else {
        return lines;
    };
    let in_hand: InHand = push_in_hand(work_dir.as_path(), oldest_name.as_str());
    let (found, unjudged): (Found, Option<String>) = match in_hand {
        InHand::ThisRecord => return lines,
        InHand::Running {
            commit,
            branch,
            last_sign,
        } => (
            Found::Behind {
                commit,
                branch,
                last_sign,
            },
            None,
        ),
        InHand::Unjudged {
            commit,
        } => (a_service_of_this_worktree_runs(git_dir), Some(commit)),
        InHand::Nothing => (a_service_of_this_worktree_runs(git_dir), None),
    };
    let waited: std::time::Duration = now
        .duration_since(*queued)
        .unwrap_or(std::time::Duration::ZERO);
    lines.push(queued_push_line(
        oldest_reference.as_str(),
        oldest_commit.as_str(),
        waited,
        &found,
        unjudged.as_deref(),
    ));
    let more: usize = waiting.len() - 1;
    if more > 0 {
        let (subject, possessive): (&str, &str) = if more == 1 {
            ("commit is", "its")
        } else {
            ("commits are", "their")
        };
        lines.push(format!(
            "{more} more {subject} queued for {possessive} push the same way"
        ));
    }
    return lines;
}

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
fn a_service_of_this_worktree_runs(git_dir: &Path) -> Found {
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
fn found_by_the_wake(answer: WakeAnswer) -> Found {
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

/// Controls of what a queued push is said to wait for stay out of the release executable.
#[cfg(test)]
#[path = "what_a_queued_push_is_said_to_wait_for_tests.rs"]
mod tests;
