//! What:
//! `mpm-shadow update` and `mpm-shadow outdated`:
//! the lock is resolved and written for every tool or for the ones named,
//! or the same report is printed with nothing written.
//! Why:
//! `pnpm outdated` reports and exits 1 when anything would move,
//! and `pnpm update` writes,
//! so both print one report and the exit code says which question was asked.
//! A lookup that fails ends `outdated` and a named `update` at 1;
//! a plain `update` holds the tool and ends at `THE_UPDATE_HELD_TOOLS_EXIT_CODE`,
//! which is how a caller reads that the lock was written with tools left behind.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function updateAndOutdatedVerbs(name: string, matches: ParsedArgs, scope: Scope, env: EnvMap): number
//! ```

/// Imports the `clap` type for reading a parsed command line.
use clap::ArgMatches;

/// Imports `Host` from `super::super::context`.
use super::super::context::Host;
/// Imports `connect_or_explain` from `super::super::http`.
use super::super::http::connect_or_explain;
/// Imports `ProcessRunner` from `super::super::runner`.
use super::super::runner::ProcessRunner;
/// Imports what this module uses from `super::super::scope`.
use super::super::scope::{
    EnvMap,
    Scope,
};
/// Imports what this module uses from `super::super::update`.
use super::super::update::{
    format_update_report,
    run_update_for,
};
/// Imports what this module uses from `super::what_every_verb_prints`.
use super::what_every_verb_prints::{
    report,
    warn_older_locks,
};

/// What:
/// Runs `update` or `outdated` (whichever `name` is) with the arguments `matches` and returns the exit code.
/// Why:
/// Only these two verbs differ in whether anything is written,
/// so one function takes the name and asks the one question that depends on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function updateAndOutdatedVerbs(name: string, matches: ParsedArgs, scope: Scope, env: EnvMap): number
/// ```
pub(super) fn update_verbs(
    name: &str,
    matches: &ArgMatches,
    scope: &Scope,
    env: &EnvMap,
) -> i32 {
    // pnpm outdated reports and exits 1 when anything is outdated; pnpm update writes.
    let check: bool = name == "outdated";
    let names: Vec<String> = match matches.get_many::<String>("tool") {
        Some(given) => given.cloned().collect(),
        None => Vec::new(),
    };
    let http = connect_or_explain();
    return match run_update_for(
        scope,
        env,
        &ProcessRunner,
        http.as_ref(),
        &Host::current(),
        check,
        &names,
    ) {
        Ok(update_report) => {
            let reached = crate::notices::report(&format_update_report(&update_report, check));
            warn_older_locks(name, scope);
            // What: the status the run's own work gives it: 0 when nothing was held, 1 for a failure or for the
            //  movement `outdated` reports, and its own number when the lock was written with tools held.
            // Why: a caller that lands the lock has to tell those three apart, and the rule lives with the report it
            //  reads rather than here; `outdated` never answers the held status.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const statusOfTheWork = updateReport.theStatusOfTheWork(check);
            // ```
            let status_of_the_work: i32 = update_report.the_status_of_the_work(check);
            // `update` wrote the lock, so its status is the work's own whatever the report met;
            // `outdated` writes nothing and the report is the whole of what it has to say.
            if check {
                return reached.the_status_when_the_report_is_the_only_product(status_of_the_work);
            }
            return status_of_the_work;
        }
        Err(error) => report(&error),
    };
}
