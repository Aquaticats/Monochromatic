//! What:
//!  The runner that starts real Git as a child for each step the copy route runs:
//!  the person's own command with the checkout options it needs,
//!  and the ladder's own steps under their ceilings.
//! Why:
//!  The copy settles only once real Git has returned,
//!  so the wrapper stays alive and starts Git itself;
//!  every step of one command therefore goes through one value,
//!  which decides the parallel-checkout question once and remembers the signal Git died of.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class ForwardedGit implements GitRunner {
//!   run(step: GitStep): GitStatus { /* start real Git for this step */ }
//! }
//! ```

use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::starting_git_with_the_callers_arguments::{
    GitRunFailure,
    ChildStarted,
    run_real_git_naming,
    run_real_git_until,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::hooks_off::StartOwner;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::how_a_child_program_ended::ChildOutcome;
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::checkout_workers::{
    insert_parallel_checkout,
    is_fallback_checkout,
    parallel_checkout_wanted,
};
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::CopyFacts;
use crate::running_the_real_git_program::what_one_ignored_file_copy_is_handed_and_answers::worktree_copy::{
    GitRunner,
    GitStatus,
    GitStep,
    Invocation,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::WorktreeCopyError;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_outcome::words_of;
/// Import the one reading of the words after `add`,
/// which says where a `--checkout` stands.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::worktree_add_arguments::{
    AddRequest,
    read_add_request,
};
use std::ffi::OsString;
use std::path::Path;

/// What:
///  Decide once whether the checkout gets parallel workers,
/// and say the decision.
/// Why:
///   The first checkout step decides from what the person set,
/// and later steps use that answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parallel ??= parallelCheckoutWanted(context, cwd, arguments); return parallel;
/// ```
fn decided_parallel(
    parallel: &mut Option<bool>,
    invocation: &Invocation,
    arguments: &[OsString],
) -> bool {
    if parallel.is_none() {
        *parallel = Some(parallel_checkout_wanted(
            &invocation.context,
            invocation.effective_cwd.as_path(),
            arguments,
        ));
    }
    return *parallel == Some(true);
}

/// What:
///  Remove every word after `add` that says `--checkout`,
///  in any spelling Git accepts.
///  `&mut Vec<OsString>` lends the list so it can be changed,
///  and `usize` is the index of the first word after `add`.
/// Why:
///  Git keeps the last of `--checkout` and `--no-checkout`,
///  so a person's `--checkout` behind the `--no-checkout` a rung inserts would have Git write every file
///  before the rung could put its clone there.
///  `--checkout` asks for what an add does anyway,
///  so taking it out changes nothing the person asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeOutTheCheckoutWords(words: string[], at: number): void;
/// ```
fn take_out_the_checkout_words(
    arguments: &mut Vec<OsString>,
    at: usize,
) {
    // What: `if let .. = .. {}` runs the block only when the reading answers a creation; the positions are copied out
    //  with `.checkout_words` before the list is changed.
    // Why: the list cannot be changed while the reading still borrows from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const positions = read === 'help' || !read ? [] : read.checkoutWords;
    // ```
    let positions: Vec<usize> = match read_add_request(&arguments[at..]) {
        Some(AddRequest::Create(words)) => words.checkout_words,
        _ => Vec::new(),
    };
    // What: `.rev()` walks the positions from the last to the first.
    // Why: removing a word moves only the words after it, so the positions still to be removed stay right.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const position of positions.toReversed()) words.splice(at + position, 1);
    // ```
    for position in positions.into_iter().rev() {
        arguments.remove(at + position);
    }
}

/// What:
///  The real Git started as a child for each step of the ladder,
/// with the options the step needs.
/// Why:
///   The ladder calls it once per Git step;
/// it carries the invocation,
/// the real Git,
/// the overlay and the parallel-checkout decision that the first checkout step makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ForwardedGit implements GitRunner { parallel?: boolean; run(step) { return runRealGit(realGit, argumentsFor(step), overlayFor(step)); } }
/// ```
pub(super) struct ForwardedGit<'a> {
    /// The variables added to the environment of every step.
    pub(super) overlay: &'a [(OsString, OsString)],
    /// The arguments the person gave.
    pub(super) arguments: &'a [OsString],
    /// What the plan found out about the command.
    pub(super) facts: &'a CopyFacts,
    /// The invocation the ladder runs for.
    pub(super) invocation: &'a Invocation,
    /// The real Git.
    pub(super) real_git: &'a Path,
    /// Whether the checkout may get parallel workers,
    /// decided at the first checkout step from what the person set,
    /// and not again.
    pub(super) parallel: Option<bool>,
    /// The signal the last Git step was ended by,
    /// so a forwarded command's caller sees what Git's caller sees.
    pub(super) signalled: Option<i32>,
}

/// What:
///  The relayed run of one step of the copy route,
///  when the step and its words are a typed network command ssh carries.
/// Why:
///  The copy route starts the person's step itself,
///  so it is the third place a typed network command reaches Git;
///  a step that is not the person's own,
///  or whose remote ssh does not carry,
///  answers nothing and keeps the inherited streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// relayedStep(owner, argv, env, step) { return step.kind === 'person' ? relayWhenSshCarries(git, argv, env, owner) : undefined; }
/// ```
impl ForwardedGit<'_> {
    #[cfg(unix)]
    fn relayed_step(
        &self,
        owner: StartOwner,
        arguments: &[OsString],
        overlay: &[(OsString, OsString)],
        step: &GitStep<'_>,
    ) -> Option<Result<ChildOutcome, GitRunFailure>> {
        // What: `matches!` asks which step this is: only the person's own step is their command.
        // Why:   The ladder's own steps are the wrapper's work and carry no typed command.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (step.kind !== 'person') return undefined;
        // ```
        if !matches!(step, GitStep::Person) {
            return None;
        }
        // What: `Some(..)` carries the ending as a `ChildOutcome`, the way the other starts of this runner report.
        // Why:   The call site already knows how to report an exit code and a death by a signal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const relayed = relayWhenSshCarries(self.realGit, argv, env, owner);
        // return relayed && ('ran' in relayed ? { exited: relayed.ran } : { signaled: relayed.signalled });
        // ```
        return match crate::relaying_what_git_writes_while_a_typed_command_runs::relaying_gits_error_stream_while_a_typed_network_command_runs::relay_when_a_transport_carries(
            self.real_git,
            arguments,
            overlay,
            owner,
        ) {
            Some(Ok(crate::relaying_what_git_writes_while_a_typed_command_runs::relaying_gits_error_stream_while_a_typed_network_command_runs::TypedNetworkCommandEnding::Ran(code))) => {
                Some(Ok(ChildOutcome::Exited(code)))
            }
            Some(Ok(crate::relaying_what_git_writes_while_a_typed_command_runs::relaying_gits_error_stream_while_a_typed_network_command_runs::TypedNetworkCommandEnding::Signalled(
                signal,
            ))) => Some(Ok(ChildOutcome::Signaled(signal))),
            Some(Err(error)) => Some(Err(error)),
            None => None,
        };
    }

    /// What:
    ///  The same for a system with no relay:
    ///  no step is relayed,
    ///  so every step keeps the start it had.
    /// Why:
    ///   Keeps the call site identical on every platform.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// relayedStep(): undefined
    /// ```
    // UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
    #[cfg(not(unix))]
    fn relayed_step(
        &self,
        _owner: StartOwner,
        _arguments: &[OsString],
        _overlay: &[(OsString, OsString)],
        _step: &GitStep<'_>,
    ) -> Option<Result<ChildOutcome, GitRunFailure>> {
        return None;
    }
}

impl GitRunner for ForwardedGit<'_> {
    fn run(
        &mut self,
        step: &GitStep<'_>,
        child_started: &mut dyn ChildStarted,
    ) -> Result<GitStatus, WorktreeCopyError> {
        let mut child_overlay: Vec<(OsString, OsString)> = self.overlay.to_vec();
        let mut child_arguments: Vec<OsString> = self.arguments.to_vec();
        match step {
            GitStep::Person => {
                // The person's `git worktree add` is the checkout of the new worktree: it gets parallel workers where nothing sets them.
                if self.facts.creates
                    && decided_parallel(&mut self.parallel, self.invocation, self.arguments)
                {
                    insert_parallel_checkout(&mut child_arguments);
                }
            }
            GitStep::WithoutCheckout(at) => {
                // The index was read from the same arguments, so the word before it is `add`.
                if *at == 0 || *at > child_arguments.len() || child_arguments[*at - 1] != "add" {
                    return Err(WorktreeCopyError(String::from(
                        "monochromatic-git-policy-cli: the worktree plan does not match the arguments.",
                    )));
                }
                take_out_the_checkout_words(&mut child_arguments, *at);
                child_arguments.insert(*at, OsString::from("--no-checkout"));
            }
            GitStep::Other {
                arguments: other,
                environment,
            } => {
                child_arguments = other.to_vec();
                child_overlay.extend(environment.iter().cloned());
                // The ladder's own checkout after a failed snapshot is the same checkout, so it takes the same option.
                if is_fallback_checkout(child_arguments.as_slice())
                    && decided_parallel(&mut self.parallel, self.invocation, self.arguments)
                {
                    insert_parallel_checkout(&mut child_arguments);
                }
            }
        }
        // Only a step the ladder started has a ceiling; the person's own command waits as long as native Git does, whichever
        //  word it names, and a filter or a filesystem that never answers must not hold a ladder step (owner: nothing waits
        //  forever).
        let ladder_started: bool = matches!(step, GitStep::Other { .. });
        // The person's step is the person's command and keeps the person's monitor setting; a ladder step is the wrapper's own.
        let owner: StartOwner = if ladder_started {
            StartOwner::Wrapper
        } else {
            StartOwner::Person
        };
        let ceiling: Option<std::time::Duration> = if ladder_started {
            crate::extra_working_folders_for_one_project::making_a_worktree_quickly::ladder_step_ceilings::ceiling_of(child_arguments.as_slice())
        } else {
            None
        };
        let ran: Result<ChildOutcome, GitRunFailure> = match ceiling {
            Some(longest) => run_real_git_until(
                self.real_git,
                child_arguments.as_slice(),
                child_overlay.as_slice(),
                longest,
                owner,
            ),
            None => match self.relayed_step(
                owner,
                child_arguments.as_slice(),
                child_overlay.as_slice(),
                step,
            ) {
                Some(answered) => answered,
                None => run_real_git_naming(
                    self.real_git,
                    child_arguments.as_slice(),
                    child_overlay.as_slice(),
                    child_started,
                    owner,
                ),
            },
        };
        match ran {
            Ok(ChildOutcome::Exited(code)) => {
                return Ok(GitStatus {
                    code: Some(code),
                });
            }
            Ok(ChildOutcome::Signaled(signal)) => {
                self.signalled = Some(signal);
                return Ok(GitStatus {
                    code: None,
                });
            }
            // A step that was ended at its ceiling did start, so the failure says what happened rather than that it could not start.
            Err(GitRunFailure::AfterStart(error))
                if error.kind() == std::io::ErrorKind::TimedOut =>
            {
                return Err(WorktreeCopyError(format!(
                    "monochromatic-git-policy-cli: the step `{}` did not finish: {error}",
                    words_of(child_arguments.as_slice())
                )));
            }
            Err(error) => {
                return Err(WorktreeCopyError(format!(
                    "monochromatic-git-policy-cli: {}",
                    error.explanation(self.real_git)
                )));
            }
        }
    }
}

/// Controls for the words a rung takes out stay out of the release executable.
#[cfg(test)]
#[path = "worktree_copy_forward_step_runner_tests.rs"]
mod tests;
