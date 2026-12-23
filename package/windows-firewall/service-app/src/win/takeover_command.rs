//! What:
//!     The `takeover-plan`,
//!     `takeover` and `takeover-rollback` command-line actions.
//! Why:
//!     They show the numbers first,
//!     need a typed y,
//!     continue a killed step and run the documented rollback.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function takeoverPlan(arguments: string[]): void
//! export function takeoverApply(arguments: string[]): void
//! export function takeoverRollback(arguments: string[]): void
//! ```

/// What:
///     `BufRead` is the standard library's trait for reading a buffered source line by line;
///     its method `read_line` fills a `String` with one line of input.
/// Why:
///     The confirmation prompt reads the person's typed answer from locked standard input
///     with `read_line`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createInterface } from 'node:readline';
/// ```
use std::io::BufRead;
/// What:
///     `PathBuf` is the standard library's owned file-system path;
///     its sibling `Path` is a borrowed view,
///     as `String` and `&str` are for text.
/// Why:
///     The parsed `--program-folder` override is stored as an owned `PathBuf`,
///     and `current_exe` returns the running program's owned path for the entry calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string path is enough in Node.
/// ```
use std::path::PathBuf;

/// What:
///     `TakeoverFailure` is the failure value a failed takeover or rollback command returns,
///     carrying the ending name and a readable message.
/// Why:
///     The command holds each `Result<..., TakeoverFailure>` so a failure still prints its
///     structured ending line and the readable error text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverFailure } from './takeover_command_failure.ts';
/// ```
use crate::takeover_command_failure::TakeoverFailure;
/// What:
///     `TakeoverPhase` names the takeover phases from `Prepared` through `Done`
///     and the rolling-back ones.
/// Why:
///     `parse_phase` maps a `--pause-at-phase` word to its `TakeoverPhase`,
///     and `TakeoverOptions` carries the optional phase a kill test pauses at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverPhase } from './takeover_journal.ts';
/// ```
use crate::takeover_journal::TakeoverPhase;
/// What:
///     `TakeoverPlan` holds the report counts,
///     trust state and kept reasons the plan prints.
/// Why:
///     `print_plan` reads those values,
///     `plan_command` returns the plan to the command,
///     and both confirmation callbacks receive it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverPlan } from './takeover_report.ts';
/// ```
use crate::takeover_report::TakeoverPlan;
/// What:
///     `is_elevated` tells whether this process runs with administrator rights.
/// Why:
///     `takeover` and `takeover-rollback` refuse to run before changing anything
///     when the caller is not elevated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isElevated } from './acl.ts';
/// ```
use crate::win::acl::is_elevated;
/// What:
///     `TakeoverOutcome` names how the take-over or rollback ended:
///     `Done` with its plan,
///     `Declined` or `RolledBack`.
/// Why:
///     The command matches on the outcome to print its human line and its structured ending line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverOutcome } from './takeover_apply.ts';
/// ```
use crate::win::takeover_apply::TakeoverOutcome;
/// What:
///     `confirm_and_apply` asks once,
///     checks the plan again and applies it;
///     `plan_command` computes and prints the dry-run plan.
/// Why:
///     `takeover-plan` calls `plan_command`,
///     and a confirmed `takeover` calls `confirm_and_apply`
///     with the progress reporter and confirmation callback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { confirmAndApply, planCommand } from './takeover_entry.ts';
/// ```
use crate::win::takeover_entry::{
    confirm_and_apply,
    plan_command,
};
/// What:
///     `print_plan` writes the plan numbers and kept reasons to the console.
/// Why:
///     The plan printer lives beside the command under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printPlan } from './takeover_plan_print.ts';
/// ```
use crate::win::takeover_plan_print::print_plan;
/// What:
///     `rollback_command` asks for confirmation and runs the rollback entry point.
/// Why:
///     `takeover-rollback` hands it the confirmation callback and the progress reporter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rollbackCommand } from './takeover_roll_command.ts';
/// ```
use crate::win::takeover_roll_command::rollback_command;
/// What:
///     `print_rule_progress` writes one readable rule progress line,
///     such as `added 100 of N rules`.
/// Why:
///     `ProgressReporter::emit` calls it in human mode,
///     while JSON mode builds its own line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printRuleProgress } from './takeover_rules.ts';
/// ```
use crate::win::takeover_rules::print_rule_progress;
/// What:
///     `TakeoverEnding` names how a run ended (`Done`,
///     `Declined`,
///     `RolledBack`,
///     `PlanChanged`,
///     `Failed`,
///     `RollbackFailed`),
///     and `format_takeover_ending_line_with_state` builds the one JSON line
///     carrying `what: "ending"`,
///     that name and a rollback's old-service state.
/// Why:
///     `ProgressReporter::ending` writes that line for each outcome and the command prints each outcome
///     in human mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverEnding, formatTakeoverEndingLineWithState } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    TakeoverEnding,
    TakeoverFailureReason,
    format_takeover_ending_line_with_direction,
};

/// What:
///     `ProgressReporter` writes either human progress or one JSON object per line.
/// Why:
///     Integrations need what,
///     count and total as JSON while people keep the readable lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ProgressReporter { emit(what: string, count: number, of: number): void }
/// ```
struct ProgressReporter {
    /// Whether each progress value is a JSON line.
    json: bool,
}

/// What:
///     `ProgressReporter` methods write progress and outcome lines for one mode.
/// Why:
///     Integrations read JSON lines while people keep human lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ProgressReporter { emit(what, count, of); outcome(what, human, count, of); }
/// ```
impl ProgressReporter {
    /// What:
    ///     `emit` writes one progress value in the chosen mode.
    /// Why:
    ///     Rule and phase progress share one format.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emit(what: string, count: number, of: number): void
    /// ```
    fn emit(
        &self,
        what: &'static str,
        count: usize,
        of: usize,
    ) {
        if self.json {
            println!("{{\"what\":\"{what}\",\"count\":{count},\"of\":{of}}}");
        } else {
            print_rule_progress(what, count, of);
        }
    }

    /// What:
    ///     `outcome` writes one human result when human progress is chosen.
    /// Why:
    ///     JSON mode writes only the structured ending line so no second outcome line confuses the end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// outcome(human: string): void { if (!this.json) console.log(human); }
    /// ```
    fn outcome(
        &self,
        human: &str,
    ) {
        if !self.json {
            println!("{human}");
        }
    }

    /// What:
    ///     `ending` writes one structured ending line in JSON mode.
    /// Why:
    ///     The command reads how the service ended from this line and never from error text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ending(ending: TakeoverEnding): void { if (this.json) console.log(formatTakeoverEndingLine(ending)); }
    /// ```
    fn ending(
        &self,
        ending: TakeoverEnding,
    ) {
        self.ending_with_state(ending, None);
    }

    /// What:
    ///     `ending_with_state` writes one ending line in JSON mode and adds the old service's before state.
    /// Why:
    ///     The console judges a put-back against whether the older service ran before the take-over.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// endingWithState(ending: TakeoverEnding, oldServiceWasRunning: boolean | undefined): void {
    ///   if (this.json) console.log(formatTakeoverEndingLineWithState(ending, oldServiceWasRunning));
    /// }
    /// ```
    fn ending_with_state(
        &self,
        ending: TakeoverEnding,
        old_service_was_running: Option<bool>,
    ) {
        // `direction` is put-back for a rollback ending and forward for a done ending.
        let direction: Option<bool> = match ending {
            TakeoverEnding::RolledBack => Some(true),
            TakeoverEnding::Done
            | TakeoverEnding::Declined
            | TakeoverEnding::PlanChanged
            | TakeoverEnding::Failed
            | TakeoverEnding::RollbackFailed => Some(false),
        };
        self.ending_with_details(ending, old_service_was_running, None, None, direction);
    }

    /// What:
    ///     `ending_with_details` writes one ending line with old-service state and a failure reason.
    /// Why:
    ///     The console reads the structured reason from the line instead of guessing from error text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// endingWithDetails(ending: TakeoverEnding, oldServiceWasRunning: boolean | undefined, reason: TakeoverFailureReason | undefined): void {
    ///   if (this.json) console.log(formatTakeoverEndingLineWithDetails(ending, oldServiceWasRunning, reason));
    /// }
    /// ```
    fn ending_with_details(
        &self,
        ending: TakeoverEnding,
        old_service_was_running: Option<bool>,
        reason: Option<&TakeoverFailureReason>,
        going_back_reason: Option<&TakeoverFailureReason>,
        putting_back: Option<bool>,
    ) {
        if self.json {
            println!(
                "{}",
                format_takeover_ending_line_with_direction(
                    ending,
                    old_service_was_running,
                    reason.cloned(),
                    going_back_reason.cloned(),
                    putting_back
                )
            );
        }
    }
}

/// What:
///     `TakeoverOptions` holds the optional folders named on the command line.
/// Why:
///     Defaults come from the service registration and current program,
///     while a test or a person may override them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TakeoverOptions = { programFolder?: string; sourceFolder?: string };
/// ```
struct TakeoverOptions {
    /// The folder holding the installed programs,
    /// when overridden.
    program_folder: Option<PathBuf>,
    /// Whether to skip the typed yes and its prompt.
    yes: bool,
    /// Whether progress lines are one JSON value per line.
    progress_json: bool,
    /// A phase to pause at so a kill test can stop the process there.
    pause_at_phase: Option<TakeoverPhase>,
}

/// What:
///     `parse_phase` turns one journal phase word into its phase value.
/// Why:
///     `--pause-at-phase` names the same phase word the journal records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parsePhase(word: string): TakeoverPhase
/// ```
#[cfg(feature = "test-hooks")]
fn parse_phase(word: &str) -> Result<TakeoverPhase, String> {
    return match word {
        "prepared" => Ok(TakeoverPhase::Prepared),
        "staged" => Ok(TakeoverPhase::Staged),
        "stopped" => Ok(TakeoverPhase::Stopped),
        "rules_applied" => Ok(TakeoverPhase::RulesApplied),
        "binaries_swapped" => Ok(TakeoverPhase::BinariesSwapped),
        "service_configured" => Ok(TakeoverPhase::ServiceConfigured),
        "files_kept" => Ok(TakeoverPhase::FilesKept),
        "done" => Ok(TakeoverPhase::Done),
        other => Err(format!("unknown takeover phase {other:?}")),
    };
}

/// What:
///     `parse_options` reads `--program-folder` and `--source-folder` long options.
/// Why:
///     Long options are the repo convention and an unknown option is reported plainly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseOptions(arguments: string[]): TakeoverOptions
/// ```
fn parse_options(arguments: &[String]) -> Result<TakeoverOptions, String> {
    let mut options = TakeoverOptions {
        program_folder: None,
        yes: false,
        progress_json: false,
        pause_at_phase: None,
    };
    let mut index: usize = 2;
    while index < arguments.len() {
        let flag: &str = arguments[index].as_str();
        if flag == "--yes" {
            options.yes = true;
            index += 1;
            continue;
        }
        let value = arguments
            .get(index + 1)
            .ok_or_else(|| return format!("{flag} needs a value"))?;
        match flag {
            "--program-folder" => options.program_folder = Some(PathBuf::from(value.as_str())),
            "--progress" => {
                options.progress_json = match value.as_str() {
                    "human" => false,
                    "json" => true,
                    other => return Err(format!("unknown progress mode {other:?}")),
                };
            }
            #[cfg(feature = "test-hooks")]
            "--pause-at-phase" => options.pause_at_phase = Some(parse_phase(value.as_str())?),
            other => return Err(format!("unknown takeover option {other:?}")),
        }
        index += 2;
    }
    return Ok(options);
}

/// What:
///     `confirm_with_y` prints the plan and reads one line,
///     accepting only y.
/// Why:
///     Anything else leaves the PC unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function confirmWithY(prompt: string): boolean
/// ```
fn confirm_with_y(prompt: &str) -> Result<bool, String> {
    print!("{prompt}");
    std::io::Write::flush(&mut std::io::stdout())
        .map_err(|error| return format!("cannot write the prompt: {error}"))?;
    let mut line: String = String::new();
    let stdin = std::io::stdin();
    let mut handle = stdin.lock();
    handle
        .read_line(&mut line)
        .map_err(|error| return format!("cannot read the answer: {error}"))?;
    return Ok(line.trim().eq_ignore_ascii_case("y"));
}

/// What:
///     `current_exe` returns this running program path.
/// Why:
///     The default new-program folder is the folder holding this service program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function currentExe(): string
/// ```
fn current_exe() -> Result<PathBuf, String> {
    return std::env::current_exe()
        .map_err(|error| return format!("cannot find the program path: {error}"));
}

/// What:
///     `takeover_plan_command` prints the dry-run plan as JSON and takes nothing over.
/// Why:
///     Scripts and the person see counts and kept reasons before confirming.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverPlanCommand(arguments: string[]): void
/// ```
pub(crate) fn takeover_plan_command(arguments: &[String]) -> Result<(), String> {
    let options: TakeoverOptions = parse_options(arguments)?;
    let exe: PathBuf = current_exe()?;
    let plan: TakeoverPlan = plan_command(exe.as_path(), options.program_folder.as_deref())?;
    let text: String = serde_json::to_string_pretty(&plan)
        .map_err(|error| return format!("cannot encode the plan: {error}"))?;
    println!("{text}");
    if !plan.problems.is_empty() {
        return Err(format!(
            "the takeover information was not trusted: {}",
            plan.problems.join("; ")
        ));
    }
    return Ok(());
}

/// What:
///     `takeover_apply_command` confirms with y and runs or resumes takeover.
/// Why:
///     One command drives the whole resumable step and prints what happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverApplyCommand(arguments: string[]): void
/// ```
pub(crate) fn takeover_apply_command(arguments: &[String]) -> Result<(), String> {
    if !is_elevated() {
        return Err("taking over an older wfwc needs an administrator command prompt".to_string());
    }
    let options: TakeoverOptions = parse_options(arguments)?;
    let exe: PathBuf = current_exe()?;
    let reporter = ProgressReporter {
        json: options.progress_json,
    };
    let mut progress = |phase: &'static str, done: usize, total: usize| {
        reporter.emit(phase, done, total);
    };
    let yes: bool = options.yes;
    let mut confirm = |plan: &TakeoverPlan| -> Result<bool, String> {
        if !yes {
            print_plan(plan);
            return confirm_with_y("Type y to take over: ");
        }
        if !reporter.json {
            print_plan(plan);
        }
        return Ok(true);
    };
    let outcome: Result<TakeoverOutcome, TakeoverFailure> = confirm_and_apply(
        exe.as_path(),
        options.program_folder.as_deref(),
        options.pause_at_phase,
        &mut progress,
        &mut confirm,
    );
    let decided: TakeoverOutcome = match outcome {
        Ok(value) => value,
        Err(failure) => {
            reporter.ending_with_details(
                failure.ending,
                None,
                Some(&failure.reason),
                failure.going_back_reason.as_deref(),
                Some(failure.putting_back),
            );
            return Err(failure.message);
        }
    };
    match decided {
        TakeoverOutcome::Done {
            plan,
        } => {
            reporter.outcome("took over the older wfwc installation; the new service is running");
            reporter.ending(TakeoverEnding::Done);
            if !reporter.json {
                println!("old files kept as: {}", plan.old_files_kept.join(", "));
            }
        }
        TakeoverOutcome::Declined => {
            reporter.outcome("nothing changed");
            reporter.ending(TakeoverEnding::Declined);
        }
        TakeoverOutcome::RolledBack {
            old_service_was_running,
        } => {
            if old_service_was_running {
                reporter.outcome("rollback finished; the older wfwc service is running again");
            } else {
                reporter.outcome("rollback finished; the older wfwc service is stopped again");
            }
            reporter.ending_with_state(TakeoverEnding::RolledBack, Some(old_service_was_running));
        }
    }
    return Ok(());
}

/// What:
///     `takeover_rollback_command` confirms with y and restores the older installation.
/// Why:
///     Rollback returns old files,
///     rights,
///     rules and service through one documented command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverRollbackCommand(): void
/// ```
pub(crate) fn takeover_rollback_command(arguments: &[String]) -> Result<(), String> {
    if !is_elevated() {
        return Err("rolling back a takeover needs an administrator command prompt".to_string());
    }
    let options: TakeoverOptions = parse_options(arguments)?;
    let reporter = ProgressReporter {
        json: options.progress_json,
    };
    let mut progress = |phase: &'static str, done: usize, total: usize| {
        reporter.emit(phase, done, total);
    };
    let yes: bool = options.yes;
    let mut confirm = |_plan: &TakeoverPlan| -> Result<bool, String> {
        if yes {
            return Ok(true);
        }
        return confirm_with_y("Type y to roll back the takeover: ");
    };
    let outcome: Result<TakeoverOutcome, TakeoverFailure> =
        rollback_command(&mut confirm, &mut progress);
    let decided: TakeoverOutcome = match outcome {
        Ok(value) => value,
        Err(failure) => {
            reporter.ending_with_details(
                failure.ending,
                None,
                Some(&failure.reason),
                failure.going_back_reason.as_deref(),
                Some(failure.putting_back),
            );
            return Err(failure.message);
        }
    };
    match decided {
        TakeoverOutcome::RolledBack {
            old_service_was_running,
        } => {
            if old_service_was_running {
                reporter.outcome("rollback finished; the older wfwc service is running again");
            } else {
                reporter.outcome("rollback finished; the older wfwc service is stopped again");
            }
            reporter.ending_with_state(TakeoverEnding::RolledBack, Some(old_service_was_running));
        }
        TakeoverOutcome::Declined => {
            reporter.outcome("nothing changed");
            reporter.ending(TakeoverEnding::Declined);
        }
        TakeoverOutcome::Done {
            ..
        } => {}
    }
    return Ok(());
}
