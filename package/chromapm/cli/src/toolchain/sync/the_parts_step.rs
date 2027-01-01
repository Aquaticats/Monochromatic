//! What:
//! The parts step of one row:
//! ask `rustup` what the row's toolchain holds,
//! add every declared component and target it lacks,
//! and record each added part and any failure in the report.
//! Why:
//! Two places run it:
//! the sync's branch for a row that is already at its version,
//! and the step of a `rustup-components` row,
//! which installs nothing of its own and writes no version directory
//! (issue 6789).
//! Asking first is what keeps a complete machine free of adds,
//! and each part this does add is named by the sentence `reconcile_rust_parts` records.
//! It stands in a file of its own because `the_sync_itself` is at the crate's code-line limit
//! (`rust/max-lines` in `monochromatic-lint.config.jsonc`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-parts-step.ts
//! export function thePartsStep(ctx: Context, tool: LockedTool, recovered: Recovered, report: SyncReport): void
//! export function theComponentsRowsStep(ctx: Context, tool: LockedTool, report: SyncReport): void
//! ```

/// Imports `Recovered` from `super::super::archive_staging`,
/// which says whether this run put the row's version at its name.
use super::super::archive_staging::Recovered;
/// Imports `Context` from `super::super::context`,
/// the seams the parts question and its adds run through.
use super::super::context::Context;
/// Imports `ToolchainError` from `super::super::error`,
/// the failure a question or an add answers with.
use super::super::error::ToolchainError;
/// Imports `reconcile_rust_parts` and `reconcile_rustup_default` from `super::super::install_rust_android`,
/// which ask the one listing and add only the parts it misses,
/// and make the row's toolchain rustup's default when the option asks for it.
use super::super::install_rust_android::{
    reconcile_rust_parts,
    reconcile_rustup_default,
};
/// Imports `LockedTool` from `super::super::model`,
/// whose declaration names the channel and the declared parts.
use super::super::model::LockedTool;
/// Imports `observe_tool` from `super::super::observe`,
/// which answers whether a row is at what it asks,
/// without adding anything.
use super::super::observe::observe_tool;
/// Imports `SyncReport` from `super::what_the_sync_did`,
/// the report one run answers with.
use super::what_the_sync_did::SyncReport;

/// What:
/// The parts step of one row:
/// ask `rustup` what the row's toolchain holds,
/// add every declared part it lacks,
/// and record each added part and any failure in the report.
/// Why:
/// A row whose parts are all there adds nothing,
/// so a complete machine stays free of adds;
/// a part that was added is named in the report's reconciled sentences,
/// and a question or an add that failed is named as that tool's failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePartsStep(ctx: Context, tool: LockedTool, recovered: Recovered, report: SyncReport): void
/// ```
pub(super) fn the_parts_step(
    ctx: &Context,
    tool: &LockedTool,
    recovered: &Recovered,
    report: &mut SyncReport,
) {
    // What: the sentences for the parts this adds,
    // and the failure of the listing or of an add, if any.
    // Why: the sentences are the report's record of which part was missing,
    // and the `Result` is what decides whether the row counts as installed, unchanged or failed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const added: string[] = []; const reconciled = reconcileRustParts(ctx, tool, added);
    // ```
    let mut added: Vec<String> = Vec::new();
    let mut reconciled: Result<(), ToolchainError> = reconcile_rust_parts(ctx, tool, &mut added);
    // What: the account's default is reconciled only after every declared part is there.
    // Why: a default naming a toolchain that lacks a declared part would point every terminal at an unfinished
    //  toolchain, and a failed default change is this row's failure like a failed part add.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (reconciled.ok) {
    //   const changed = reconcileRustupDefault(ctx, tool);  // throws
    //   if (changed) added.push(`${tool.id}: rustup's default toolchain was set to ${tool.rustupChannel()}`);
    // }
    // ```
    if reconciled.is_ok() {
        match reconcile_rustup_default(ctx, tool) {
            Ok(true) => added.push(format!(
                "{}: rustup's default toolchain was set to {}",
                tool.declaration.id,
                tool.rustup_channel()
            )),
            Ok(false) => {}
            Err(error) => reconciled = Err(error),
        }
    }
    let added_anything: bool = !added.is_empty();
    // Parts added before a later failure still happened, so their sentences stay in the report.
    report.reconciled.extend(added);
    match reconciled {
        // What: the row counts as installed when this step added a part,
        // which is the one change it makes.
        // Why: the row installs nothing else,
        // so a part it added is the whole of what this run did for it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case Ok: ... break;
        // ```
        Ok(()) if added_anything => report.installed.push(tool.declaration.id.clone()),
        Ok(()) if recovered.installed_here_or_meanwhile() => {
            report.installed.push(tool.declaration.id.clone());
        }
        Ok(()) => report.unchanged.push(tool.declaration.id.clone()),
        Err(error) => report
            .failed
            .push((tool.declaration.id.clone(), error.text())),
    }
}

/// A background install collects a components row whose parts are missing for the worker,
/// asks nothing that installs,
/// and leaves a complete row unchanged.
pub(super) fn handle_components_row(
    ctx: &Context,
    tool: &LockedTool,
    report: &mut SyncReport,
    background: Option<&mut Vec<(String, String)>>,
) {
    let Some(collector) = background else {
        the_components_rows_step(ctx, tool, report);
        return;
    };
    match observe_tool(ctx, tool) {
        Ok(Some(_)) => report.unchanged.push(tool.declaration.id.clone()),
        Ok(None) => collector.push((tool.declaration.id.clone(), tool.version.clone())),
        Err(error) => report
            .failed
            .push((tool.declaration.id.clone(), error.text())),
    }
}

/// Whether a current row still lacks declared Rust parts,
/// which the worker must add.
/// A failed question is reported as this row's failure and also returns true.
pub(super) fn background_missing_parts(
    ctx: &Context,
    tool: &LockedTool,
    report: &mut SyncReport,
) -> bool {
    return match super::super::install_rust_android::missing_rust_parts(ctx, tool) {
        Ok(missing) => !missing.is_empty(),
        Err(error) => {
            report
                .failed
                .push((tool.declaration.id.clone(), error.text()));
            true
        }
    };
}

/// What:
/// The install step of one `rustup-components` row:
/// read what the toolchain its channel names holds,
/// report the row unchanged when every declared part is there,
/// and run the parts step only when a part is missing.
/// Why:
/// The row installs nothing of its own,
/// so its whole step is the parts it asks for;
/// a complete machine then adds nothing,
/// and a part that is missing is named by the sentence `reconcile_rust_parts` records.
/// The reading is the one `list` reports,
/// so `install` and `list` cannot disagree about whether a row is at its parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theComponentsRowsStep(ctx: Context, tool: LockedTool, report: SyncReport): void
/// ```
pub(super) fn the_components_rows_step(
    ctx: &Context,
    tool: &LockedTool,
    report: &mut SyncReport,
) {
    // What: this row's reading,
    // or the failure of a question that could not be read.
    // Why: a question nobody answered must be a failure,
    // rather than the absence an install acts on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const observed = observeTool(ctx, tool);  // throws
    // ```
    let observed: Option<String> = match observe_tool(ctx, tool) {
        Ok(observed) => observed,
        Err(error) => {
            report
                .failed
                .push((tool.declaration.id.clone(), error.text()));
            return;
        }
    };
    // What: whether the toolchain holds every declared part,
    // which the reading answers as the channel text.
    // Why: the row's step adds parts,
    // and a row that is at all of them has nothing to add.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (observed !== undefined) { report.unchanged.push(tool.id); return; }
    // ```
    if observed.is_some() {
        report.unchanged.push(tool.declaration.id.clone());
        return;
    }
    // What: the parts step,
    // which asks the same question again and adds only the parts that are missing.
    // Why: it is the one place that adds a part and records the sentence naming it,
    // and this is the state where that work exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // thePartsStep(ctx, tool, Recovered.default(), report);
    // ```
    the_parts_step(ctx, tool, &Recovered::default(), report);
}
