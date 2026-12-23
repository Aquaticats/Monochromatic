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
///     `BufRead` provide the read,
///     buffered-line and write methods this module calls.
/// Why:
///     Files and command input are read and written through standard IO traits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BufRead } from 'std::io';
/// ```
use std::io::BufRead;
/// What:
///     `PathBuf` name file and folder places as borrowed or owned paths.
/// Why:
///     The takeover steps pass every file and folder place as one standard path value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PathBuf } from 'std::path';
/// ```
use std::path::PathBuf;

/// What:
///     `TakeoverPhase` carry the takeover journal version,
///     phases and file helpers.
/// Why:
///     Every phase is recorded before the next step so a killed takeover can resume.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverPhase } from 'crate::takeover_journal';
/// ```
use crate::takeover_journal::TakeoverPhase;
/// What:
///     `TakeoverPlan` hold the report numbers and kept-reason types the plan prints.
/// Why:
///     The person confirms the same values that apply later writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverPlan } from 'crate::takeover_report';
/// ```
use crate::takeover_report::TakeoverPlan;
/// What:
///     `is_elevated` provide the data folder,
///     elevation check and system-admin ACL helper.
/// Why:
///     Takeover runs elevated and repairs its folders through the same ACL code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { is_elevated } from 'crate::win::acl';
/// ```
use crate::win::acl::is_elevated;
/// What:
///     `TakeoverOutcome, confirm_and_apply, plan_command, rollback_command` run the plan,
///     apply and rollback takeover commands through the journal.
/// Why:
///     The command line enters takeover through these one-way functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverOutcome, confirm_and_apply, plan_command, rollback_command } from 'crate::win::takeover_apply';
/// ```
use crate::win::takeover_apply::{
    TakeoverOutcome,
    confirm_and_apply,
    plan_command,
    rollback_command,
};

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
    /// The folder holding the new programs to copy,
    /// when overridden.
    source_folder: Option<PathBuf>,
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
        source_folder: None,
        pause_at_phase: None,
    };
    let mut index: usize = 2;
    while index < arguments.len() {
        let flag: &str = arguments[index].as_str();
        let value = arguments
            .get(index + 1)
            .ok_or_else(|| return format!("{flag} needs a folder path"))?;
        match flag {
            "--program-folder" => options.program_folder = Some(PathBuf::from(value.as_str())),
            "--source-folder" => options.source_folder = Some(PathBuf::from(value.as_str())),
            "--pause-at-phase" => options.pause_at_phase = Some(parse_phase(value.as_str())?),
            other => return Err(format!("unknown takeover option {other:?}")),
        }
        index += 2;
    }
    return Ok(options);
}

/// What:
///     `print_plan` writes the numbers and kept reasons a person reads before confirming.
/// Why:
///     Dry-run names folders,
///     rules and old files before any change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printPlan(plan: TakeoverPlan): void
/// ```
fn print_plan(plan: &TakeoverPlan) {
    println!(
        "folders: {} (answers {}, kept {})",
        plan.folders, plan.folder_answers, plan.folders_kept
    );
    println!(
        "single programs: {} (total programs {})",
        plan.single_programs, plan.programs
    );
    println!(
        "answers: {}; old Windows rules: {}; new Windows rules: {}",
        plan.answers, plan.old_rules, plan.new_rules
    );
    println!(
        "old rules to remove: {}; kept old rules: {}",
        plan.rules_to_remove, plan.rules_kept
    );
    for folder in &plan.kept_folders {
        println!(
            "kept folder {} ({}): {}",
            folder.root, folder.id, folder.reason
        );
    }
    for rule in &plan.kept {
        println!(
            "kept rule {} ({}): {}",
            rule.name, rule.program, rule.reason
        );
    }
    println!("old files kept as: {}", plan.old_files_kept.join(", "));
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
    if !is_elevated() {
        return Err("planning a takeover needs an administrator command prompt".to_string());
    }
    let options: TakeoverOptions = parse_options(arguments)?;
    let exe: PathBuf = current_exe()?;
    let plan: TakeoverPlan = plan_command(exe.as_path(), options.program_folder.as_deref())?;
    let text: String = serde_json::to_string_pretty(&plan)
        .map_err(|error| return format!("cannot encode the plan: {error}"))?;
    println!("{text}");
    if !plan.trusted && plan.older {
        return Err(format!(
            "the older watch list was not trusted: {}",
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
    let mut confirm = |plan: &TakeoverPlan| -> Result<bool, String> {
        print_plan(plan);
        return confirm_with_y("Type y to take over: ");
    };
    let outcome: TakeoverOutcome = confirm_and_apply(
        exe.as_path(),
        options.program_folder.as_deref(),
        options.source_folder.as_deref(),
        options.pause_at_phase,
        &mut confirm,
    )?;
    match outcome {
        TakeoverOutcome::Done {
            plan,
        } => {
            println!("took over the older wfwc installation; the new service is running");
            println!("old files kept as: {}", plan.old_files_kept.join(", "));
        }
        TakeoverOutcome::Declined => println!("nothing changed"),
        TakeoverOutcome::RolledBack => {
            println!("rollback finished; the older wfwc service is running again");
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
    let _options: TakeoverOptions = parse_options(arguments)?;
    let mut confirm = |_plan: &TakeoverPlan| -> Result<bool, String> {
        return confirm_with_y("Type y to roll back the takeover: ");
    };
    let outcome: TakeoverOutcome = rollback_command(&mut confirm)?;
    match outcome {
        TakeoverOutcome::RolledBack => {
            println!("rollback finished; the older wfwc service is running again");
        }
        TakeoverOutcome::Declined => println!("nothing changed"),
        TakeoverOutcome::Done {
            ..
        } => {}
    }
    return Ok(());
}
