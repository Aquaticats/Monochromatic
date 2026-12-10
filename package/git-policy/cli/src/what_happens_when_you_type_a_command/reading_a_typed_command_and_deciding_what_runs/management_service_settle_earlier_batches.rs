//! What:
//!  `git monochromatic-git-policy-cli service settle-earlier-batches`:
//! finishes,
//! when the person asks,
//! the batches that the
//!  commit service of an earlier release left open for the worktree,
//! and the note `doctor` adds about them.
//! Why:
//!  The owner's rule is "never discard user data",
//! and the owner picked "Off,
//! settle on request" (2026-11-07):
//! the service
//!  never settles those batches by itself,
//! because nothing excludes an earlier-release wrapper that starts the earlier helper
//!  meanwhile (`earlier_service_journal_adopted.rs`).
//! This command is the one way in.
//! It acts only on the worktree it runs in
//!  (its instance's journal and the shared earlier journal's batches of that worktree),
//! checks that no earlier socket listens
//!  and no earlier helper runs,
//! says the condition it is safe under before it acts,
//! and runs the finish-only recovery.
//! It is
//!  not on the commit path,
//! so a commit never waits for it or fails for it.
//! It lives under `service` and not under `fix`
//!  because `fix` applies policies over files and demands a file scope,
//! while this works on the commit service's journals;
//!  and not under `doctor`,
//! which only reports.
//! `doctor` adds a read-only note that names this command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await settleEarlierBatches({ selection, stateDir, git, procRoot }, conditionOut)
//! ```

/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::Action;
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::{
    child_environment_overlay,
    environment_value,
};
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::management_service_repository_selection::{
    Selection,
    status_git_dir,
};
/// Import the settlement the recovery answers with,
///  and the reads that lead to it.
use crate::the_background_commit_helper::settling_the_batches_an_earlier_service_left_open::earlier_service_journal_adopted::{
    RequestedSettlement,
    earlier_journals_in_state,
    hold_on_earlier_helper,
    open_batch_count,
    settle_on_request,
};
/// Import the sentences this decision says,
///  and the command word they name.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::management_service_settle_earlier_batches_the_sentences::{
    COMMAND,
    batches,
    held_back,
    is_still_open,
    line_of,
    say_condition,
    unanswered_line,
};
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::SETTLE_LOCK_CEILING;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// What a settling needs to know.
pub(crate) struct SettleRequest<'a> {
    /// The worktree the command runs in.
    pub selection: Selection,
    /// The state folder the earlier release's journals are in,
    /// when one is known.
    pub state_dir: Option<&'a Path>,
    /// Real Git for the recovery,
    /// when one was found.
    pub git: Option<GitContext>,
    /// The process table to look at.
    pub proc_root: &'a Path,
}

/// What:
///  The state folder of the user:
/// `XDG_STATE_HOME` when set and not empty,
/// else `$HOME/.local/state`.
/// Why:
///   The earlier unit's `StateDirectory=cli-git/service/%i` puts the journal there for a user manager (`systemd.exec(5)`,
///  `StateDirectory=`),
/// and the command runs as the same user.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stateDir = env.XDG_STATE_HOME || (env.HOME && join(env.HOME, '.local/state'))
/// ```
pub(crate) fn state_dir_of(environment: &[(OsString, OsString)]) -> Option<PathBuf> {
    if let Some(named) = environment_value(environment, "XDG_STATE_HOME")
        && !named.is_empty()
    {
        return Some(PathBuf::from(named));
    }
    return match environment_value(environment, "HOME") {
        Some(home) if !home.is_empty() => Some(PathBuf::from(home).join(".local").join("state")),
        _ => None,
    };
}

/// An exit that settled nothing,
/// with the reason on standard error.
fn refused(reason: &str) -> Action {
    return Action::Exit {
        code: 1,
        stdout: String::new(),
        stderr: format!("{COMMAND}: {reason}\n"),
    };
}

/// The Git facts of the real Git the invocation found,
/// or nothing when none was found.
fn git_context_of(
    environment: &[(OsString, OsString)],
    real_git: Option<&Path>,
) -> Option<GitContext> {
    let found: &Path = real_git?;
    return Some(GitContext {
        real_git: found.to_path_buf(),
        overlay: child_environment_overlay(environment, found),
        global_prefix: Vec::new(),
        common_dir: None,
        step_record: CurrentStepRecord::nothing(),
    });
}

/// What:
///  Settles on request:
/// counts,
/// looks,
/// says the condition,
/// then runs the finish-only recovery.
///  `condition_out` is where the condition is said before anything is changed.
/// Why:
///   Every refusal changes nothing and says what to do.
/// The condition is written before the recovery starts,
/// and only when
///  the look passed,
/// so a held-back run does not claim to be acting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const action = settleEarlierBatchesAction(request, process.stderr)
/// ```
pub(crate) fn settle_earlier_batches_action(
    request: &SettleRequest<'_>,
    condition_out: &mut dyn std::io::Write,
) -> Action {
    let git_dir: &Path = match &request.selection {
        Selection::Found(found) => found.as_path(),
        Selection::Outside => return refused("this is not inside a repository, so there is no worktree whose leftover batches could be settled."),
        Selection::Unresolved(reason) => return refused(format!("it is not known which worktree this invocation selects ({reason}), so nothing was settled.").as_str()),
    };
    let Some(state) = request.state_dir else {
        return refused(
            "neither XDG_STATE_HOME nor HOME is set, so the state folder that holds the earlier release's journals is not known, and nothing was settled.",
        );
    };
    let instance: String = instance_of(git_dir);
    let earlier = earlier_journals_in_state(state, instance.as_str());
    let open: usize = open_batch_count(&earlier, instance.as_str());
    if open == 0 {
        return Action::Exit {
            code: 0,
            stdout: String::from(
                "No batch of the earlier release is left open for this worktree. Nothing to settle.\n",
            ),
            stderr: String::new(),
        };
    }
    if let Some(because) = hold_on_earlier_helper(&earlier, instance.as_str(), request.proc_root) {
        return held_back(open, instance.as_str(), because);
    }
    let Some(git) = request.git.as_ref() else {
        return refused(
            "no real Git was found to finish the batches with, so nothing was settled.",
        );
    };
    // The condition reaches the person before anything is changed; when it cannot be delivered, nothing is.
    if let Err(error) = say_condition(condition_out) {
        return refused(format!("the safety condition could not be written to standard error ({error}), so nothing was settled.").as_str());
    }
    let (settled, unanswered) = match settle_on_request(
        git,
        &earlier,
        instance.as_str(),
        request.proc_root,
        SETTLE_LOCK_CEILING,
    ) {
        RequestedSettlement::Settled {
            batches,
            unanswered,
        } => (batches, unanswered),
        RequestedSettlement::Held {
            because,
            ..
        } => return held_back(open, instance.as_str(), because),
        RequestedSettlement::NothingOpen => {
            return Action::Exit {
                code: 0,
                stdout: String::from(
                    "No batch of the earlier release is left open for this worktree. Nothing to settle.\n",
                ),
                stderr: String::new(),
            };
        }
    };
    let mut lines: String = settled.iter().map(line_of).collect();
    for batch in &unanswered {
        lines.push_str(unanswered_line(batch).as_str());
    }
    let still_open: bool = settled.iter().any(is_still_open);
    let problems: bool = still_open || !unanswered.is_empty();
    return Action::Exit {
        code: i32::from(problems),
        stdout: lines,
        stderr: if problems {
            format!(
                "Some batches were not settled and stay on disk; nothing was discarded. Run `{COMMAND}` again.\n"
            )
        } else {
            String::new()
        },
    };
}

/// What:
///  The note `doctor` adds:
/// how many batches the earlier release's service left open for this worktree,
/// and the command that
///  settles them.
/// Empty when none are left,
/// or when the worktree or the state folder is not known.
/// Why:
///   The person learns about leftover batches without reading journals.
/// The count is read without changing a file,
/// and it may
///  include a batch that is finished already (its intent is still on disk until the recovery sees it).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// earlierBatchesNote(selection, stateDir) // '' or one line
/// ```
pub(crate) fn earlier_batches_note(
    selection: &Selection,
    state_dir: Option<&Path>,
) -> String {
    let (Selection::Found(git_dir), Some(state)) = (selection, state_dir) else {
        return String::new();
    };
    let instance: String = instance_of(git_dir.as_path());
    let open: usize = open_batch_count(
        &earlier_journals_in_state(state, instance.as_str()),
        instance.as_str(),
    );
    if open == 0 {
        return String::new();
    }
    return format!(
        "git monochromatic-git-policy-cli doctor: {} the earlier release's commit service left open for this worktree (the count includes any that landed and only lack their record); nothing was changed. `{COMMAND}` finishes them when no wrapper of the earlier release is in use in this worktree.\n",
        batches(open)
    );
}

/// What:
///  Plans the command from the invocation's facts:
/// the worktree Git selects,
/// the state folder,
/// real Git,
/// the live `/proc`.
/// Why:
///   The condition is said on standard error before anything is changed;
/// the result comes back as the action.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// planSettleEarlierBatches(globalArguments, environment, realGit)
/// ```
pub(crate) fn plan_settle_earlier_batches(
    global_arguments: &[OsString],
    environment: &[(OsString, OsString)],
    real_git: Option<&Path>,
) -> Action {
    let state: Option<PathBuf> = state_dir_of(environment);
    let git: Option<GitContext> = git_context_of(environment, real_git);
    let request: SettleRequest<'_> = SettleRequest {
        selection: status_git_dir(global_arguments, environment, real_git),
        state_dir: state.as_deref(),
        git,
        proc_root: Path::new("/proc"),
    };
    return settle_earlier_batches_action(&request, &mut std::io::stderr());
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "management_service_settle_earlier_batches_tests.rs"]
mod tests;
