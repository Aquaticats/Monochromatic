//! What:
//! `chromapm store prune` as a person runs it:
//! the scope the working directory (or `--global`) selects,
//! the locks named with `--lockfile`,
//! and one line per path the run deleted or would delete.
//! Why:
//! `cli.rs` hands the parsed arguments here,
//! so the command's wiring sits beside the rule it runs and prints what the rule decided.
//! A caller imports from `prune_cargo` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runPruneCommand(matches: ParsedArgs): number;
//! ```

/// Imports the directory type an extra lock is held in.
use std::path::PathBuf;

/// Imports `ArgMatches` from `clap`.
use clap::ArgMatches;

/// Imports what this file uses from `super::super::context`.
use super::super::context::{
    Context,
    Host,
};
/// Imports `NoNetwork` from `super::super::http`,
/// because a prune asks no version and reaches no registry.
use super::super::http::NoNetwork;
/// Imports `load_agreeing` from `super::super::load`,
/// which refuses a lock that disagrees with the plan.
use super::super::load::load_agreeing;
/// Imports the lock `load_agreeing` answers with.
use super::super::lock::Lock;
/// Imports what this file uses from `super::super::manager_installs`.
use super::super::manager_installs::{
    leftovers_nothing_records,
    retire_with,
};
/// Imports the plan `load_agreeing` answers with,
/// renamed because this file already speaks of a plan of deletions.
use super::super::plan::Plan as ToolchainPlan;
/// Imports the runner the cleanup starts git through.
use super::super::runner::ProcessRunner;
/// Imports what this file uses from `super::super::scope`.
use super::super::scope::{
    EnvMap,
    Scope,
    resolve_scope,
};

/// Imports the cleanup this command runs,
/// and the report that names the room its process-kept versions take.
use super::the_prune_itself::prune_toolchain_report;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;
/// What:
/// `chromapm store prune [--global] [--dry-run] [--lockfile <file>]...`:
/// runs `prune_toolchain` for the scope the working directory (or `--global`) selects and prints the result.
/// Why:
/// `cli.rs` hands the parsed arguments here,
/// so the command's wiring sits beside the rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runPruneCommand(matches: ParsedArgs): number
/// ```
pub fn run_prune_command(
    matches: &ArgMatches,
    managers: bool,
) -> i32 {
    let env: EnvMap = EnvMap::from_process();
    let start: PathBuf = match std::env::current_dir() {
        Ok(directory) => directory,
        Err(_) => PathBuf::from("."),
    };
    let scope: Scope = match resolve_scope(matches.get_flag("global"), &start, &env) {
        Ok(found) => found,
        Err(error) => {
            crate::toolchain::error::say_the_refusal(&error);
            return error.exit_code();
        }
    };
    let mut extras: Vec<PathBuf> = Vec::new();
    if let Some(values) = matches.get_many::<String>("lockfile") {
        for value in values {
            extras.push(PathBuf::from(value));
        }
    }
    let dry_run: bool = matches.get_flag("dry-run");
    if matches.get_flag("yes") && !dry_run {
        crate::toolchain::installed_folders::clear_first_run_hold(&scope);
    }
    // What: `--managers` is the second scoped prune,
    //  and it works from the plan, the lock and the record of manager installs.
    // Why: `--toolchain` deletes version directories under the toolchain root,
    //  which is a different question from what a package manager installed for a row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (matches.getFlag('managers')) return runTheManagers(scope, env, dryRun);
    // ```
    if managers {
        return run_the_managers(&scope, &env, &extras, dry_run);
    }
    return match prune_toolchain_report(&scope, &ProcessRunner, &extras, dry_run) {
        Ok(report) => {
            let removed = report.removed;
            let verb: &str = if dry_run { "would delete" } else { "deleted" };
            // What: whether every line of this report reached standard output,
            //  taken from the whole report and not from its last line.
            // Why: a dry run's result is every path it names,
            //  so one lost line leaves a caller with part of it and the status has to say so
            //  (the second-pass read of `0.2.7-alpha.23`, M1).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const path of removed) reached = reached.andTheLineAfter(reportLine(`${verb} ${path}`));
            // ```
            let mut reached = crate::notices::TheReportReachedTheStream::Whole;
            for path in &removed {
                reached = reached.and_the_line_after(crate::notices::report_line(&format!(
                    "{verb} {}",
                    shown_in_a_sentence(path)
                )));
            }
            if removed.is_empty() {
                // What: what an empty result says, for a run that deleted nothing and could still have left a copy
                //  it may not judge.
                // Why: the line said every tool version there is named by a known lock, which is false for a copy whose
                //  install has not finished, for a directory whose name two tool ids share, for a name this build would
                //  spell differently, and for a directory a row of a route this build does not know names
                //  (L-1 and L-4 of the second-pass read of `0.2.7-alpha.30`).
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // reached = reportLine(`nothing to delete under ${root}: ...`);
                // ```
                let room_sentence: String = if report.room_the_versions_a_process_keeps_take > 0 {
                    format!(
                        "; the versions no known lock names stay and take {} bytes",
                        report.room_the_versions_a_process_keeps_take
                    )
                } else {
                    String::new()
                };
                reached = crate::notices::report_line(&format!(
                    "nothing to delete under {}: this run found no cargo version, no tool version and no release archive \
                     of this repository it may delete; a copy whose finish does not show, a directory this run does not \
                     judge, a version that arrived after this run listed the versions, and the newest finished \
                     version of a tool this repository publishes are kept{room_sentence}",
                    shown_in_a_sentence(&scope.toolchain_root)
                ));
            }
            // A dry run deletes nothing, so its lines are the whole of what it produced;
            // a real run's deletions are its product and its status stays 0 whatever the lines met.
            if dry_run {
                return reached.the_status_when_the_report_is_the_only_product(0);
            }
            return 0;
        }
        Err(error) => {
            crate::toolchain::error::say_the_refusal(&error);
            error.exit_code()
        }
    };
}

/// What:
/// `chromapm prune [--global] [--dry-run]`:
/// removes what this tool installed for a row through a manager once no row of the lock asks for it,
/// names the programs a manager placed that no record names,
/// and prints what it would do when given `--dry-run`.
/// Why:
/// A person needs to see the removal before it happens,
/// and the same question `install` asks has to be answerable on its own.
/// `install` converges,
/// and this shows what a convergence would take away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runTheManagers(scope: Scope, env: EnvMap, extraLocks: string[], dryRun: boolean): number
/// ```
fn run_the_managers(
    scope: &Scope,
    env: &EnvMap,
    extra_locks: &[PathBuf],
    dry_run: bool,
) -> i32 {
    let (_plan, lock): (ToolchainPlan, Lock) = match load_agreeing(scope) {
        Ok(loaded) => loaded,
        Err(error) => {
            crate::toolchain::error::say_the_refusal(&error);
            return error.exit_code();
        }
    };
    let host: Host = Host::current();
    let context: Context = Context {
        scope,
        env,
        runner: &ProcessRunner,
        http: &NoNetwork,
        host: &host,
        tools: &lock.tools,
    };
    let mut reached = crate::notices::TheReportReachedTheStream::Whole;
    // What: the programs a manager placed for a name no row declares and no record names,
    //  which this command names and leaves.
    // Why: a removal command that silently skipped them would leave them on `PATH` without a word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of leftoversNothingRecords(context)) reportLine(`chromapm prune: ${line}`);
    // ```
    // What: every line of this report, accumulated rather than replaced by the last one.
    // Why: the same rule the dry run above keeps, on the verb that prints what a manager placed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of leftoversNothingRecords(context)) reached = reached.andTheLineAfter(reportLine(`chromapm prune: ${line}`));
    // ```
    for line in leftovers_nothing_records(&context) {
        reached = reached.and_the_line_after(crate::notices::report_line(&format!(
            "chromapm prune: {line}"
        )));
    }
    return match retire_with(&context, dry_run, None, extra_locks) {
        Ok(retirement) => {
            // What: every notice about a question this run could not answer, before any line about an install.
            // Why: a notice explains what a removal would have decided, and a person who reads it after the removal
            //  reads an explanation of a decision already printed (F2 of the second-pass read of
            //  `0.2.7-alpha.29`).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const line of retirement.notices) reached = reached.andTheLineAfter(reportLine(`chromapm prune: ${line}`));
            // ```
            for line in &retirement.notices {
                reached = reached.and_the_line_after(crate::notices::report_line(&format!(
                    "chromapm prune: {line}"
                )));
            }
            for line in retirement
                .forgotten
                .iter()
                .chain(retirement.left.iter())
                .chain(retirement.removed.iter())
            {
                reached = reached.and_the_line_after(crate::notices::report_line(&format!(
                    "chromapm prune: {line}"
                )));
            }
            for (id, message) in &retirement.failed {
                crate::notices::say(&format!("chromapm prune: {id} failed: {message}"));
            }
            if retirement.removed.is_empty()
                && retirement.left.is_empty()
                && retirement.forgotten.is_empty()
                && retirement.notices.is_empty()
                && retirement.failed.is_empty()
            {
                reached = crate::notices::report_line(&format!(
                    "nothing to remove for {}: no manager install it recorded is missing from the lock",
                    shown_in_a_sentence(&scope.lock_file)
                ));
            }
            // A dry run deletes nothing, so the lines are the whole of what it produced;
            // a real run's work is what its status reports, and only a failed removal ends it non-zero.
            if dry_run {
                return reached.the_status_when_the_report_is_the_only_product(0);
            }
            return i32::from(!retirement.failed.is_empty());
        }
        Err(error) => {
            crate::toolchain::error::say_the_refusal(&error);
            error.exit_code()
        }
    };
}
