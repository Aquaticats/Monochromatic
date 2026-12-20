//! What:
//! The two places where `install` meets the cleanup of old copies of this repository's tools:
//! running it after the installs,
//! and printing the lines it produced.
//! Why:
//! Kept apart from `sync.rs` so the installer stays about installing,
//! and so the order is one readable fact:
//! the old copies are judged only after the managed ones and this tree's own links exist.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // sync-old-copies.ts
//! export function retireAfterInstall(ctx: Context, report: SyncReport): void
//! export function oldCopyLinesText(report: SyncReport): string
//! ```

/// Imports `Context` from `super::context`.
use super::context::Context;
/// Imports `retire_old_copies_with_processes` from `super::old_copy_apply`.
use super::old_copy_apply::retire_old_copies_with_processes;
/// Imports `SyncReport` from `super::sync`.
use super::sync::SyncReport;
/// Imports the running processes of this account that execute or map a copy,
/// and the line naming a process whose record this run could not read.
use super::the_processes_using_a_copy::{
    ProcessesUsingCopies,
    the_line_about_processes_this_run_cannot_read,
};

/// What:
/// Runs the cleanup of old copies and folds its result into the report:
/// its lines,
/// its loud warnings for copies that stay,
/// and its failures (which make `install` exit 1).
/// Why:
/// A tool whose install failed in this run is passed in `report.failed`,
/// so its old copy is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function retireAfterInstall(ctx: Context, report: SyncReport): void
/// ```
pub fn retire_after_install(
    ctx: &Context,
    report: &mut SyncReport,
) {
    let processes: ProcessesUsingCopies = ProcessesUsingCopies::read();
    if let Some(line) = the_line_about_processes_this_run_cannot_read(&processes) {
        report.warnings.push(line);
    }
    let retired = retire_old_copies_with_processes(ctx, &report.failed, &processes);
    report.old_copies = retired.lines;
    report.warnings.extend(retired.warnings);
    report.failed.extend(retired.failed);
    let system_managed =
        super::system_packages::retire_system_managed_copies(ctx, &report.failed, &processes);
    report.old_copies.extend(system_managed.lines);
    report.warnings.extend(system_managed.warnings);
    report.failed.extend(system_managed.failed);
}

/// The lines `install` prints for the cleanup of old copies,
/// one per action,
/// in the order they happened.
pub fn old_copy_lines_text(report: &SyncReport) -> String {
    let mut text: String = String::new();
    for line in &report.old_copies {
        text.push_str(&format!("chromapm install: {line}\n"));
    }
    return text;
}
