//! What:
//! The manager installs a full sync retires:
//! the record of what this tool installed for a row through a manager,
//! what the lock no longer asks for,
//! and the programs a manager placed that no record names.
//! Why:
//! The farm converges to the lock and nothing else did (issue 6687):
//! a package this tool installed for a row that has left stayed installed and first on `PATH`,
//! while `list` read every tool in sync.
//! The step stands in a file of its own because `the_sync_itself` is at the crate's file-size limit,
//! and it runs before the farm is rebuilt,
//! because the rebuild removes the links this scan reads.
//! A caller imports from `sync` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function retireTheManagerInstalls(ctx: Context, report: SyncReport): void;
//! ```

/// Imports `Context` from `super::super::context`.
use super::super::context::Context;
/// Imports what the record of manager installs is retired through,
/// the scan for the programs no record names,
/// and the shape of what this run's install step did.
use super::super::manager_installs::{
    ThisRun,
    held_records_for_retirement,
    leftovers_nothing_records_from,
    retire_with_held,
};
/// Imports the report a sync answers with.
use super::what_the_sync_did::SyncReport;

/// What:
/// Retires the manager installs the lock no longer asks for,
/// names the programs a manager placed that no record names,
/// and puts every sentence and every failure into `report`.
/// Why:
/// `install` prints the report at the end and decides its exit status from it,
/// so a removal that failed has to reach the same list every install failure reaches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function retireTheManagerInstalls(ctx: Context, report: SyncReport): void
/// ```
pub(super) fn retire_the_manager_installs(
    ctx: &Context,
    report: &mut SyncReport,
) {
    // What: the rows this run's install of failed, whose installs stay so the failure is not made worse.
    // Why: removing the manager install of a row whose install just failed would leave the row with nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failedIds = report.failed.map(([id]) => id);
    // ```
    let failed_ids: Vec<String> = report
        .failed
        .iter()
        .map(|(id, _)| return id.clone())
        .collect();
    // What: what this run's own install step did, which is what a record may be renewed on and what a replaced
    //  install may leave on.
    // Why: the record's version has to be a version this tool put there, so an install a person made is never
    //  recorded as this tool's and never removed as its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const thisRun = { installed: report.installed, failed: failedIds };
    // ```
    let this_run: ThisRun = ThisRun {
        installed: &report.installed,
        failed: &failed_ids,
    };
    // What: the programs a manager placed for a name no row declares and no record names, named and left.
    // Why: the rebuild that follows removes those names' links,
    //  so this is the last moment the folder still shows where each program is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // report.managerInstallsLeft.push(...leftoversNothingRecords(ctx));
    // ```
    match held_records_for_retirement(ctx, Some(this_run)) {
        Ok((held, evidence)) => {
            report
                .manager_installs_left
                .extend(leftovers_nothing_records_from(ctx, &held));
            match retire_with_held(ctx, held, evidence.as_ref(), false, Some(this_run), &[]) {
                Ok(retirement) => {
                    report.manager_install_notices = retirement.notices;
                    report.removed_manager_installs = retirement.removed;
                    report.manager_installs_left.extend(retirement.left);
                    report.manager_installs_forgotten = retirement.forgotten;
                    report.failed.extend(retirement.failed);
                }
                Err(error) => report
                    .failed
                    .push(("manager installs".to_string(), error.text())),
            }
        }
        Err(error) => {
            report
                .manager_installs_left
                .extend(leftovers_nothing_records_from(ctx, &[]));
            report
                .failed
                .push(("manager installs".to_string(), error.text()));
        }
    }
}
