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
//! ```

/// Imports `Context` from `super::super::context`,
/// the seams the parts question and its adds run through.
use super::super::context::Context;
/// Imports `ToolchainError` from `super::super::error`,
/// the failure a question or an add answers with.
use super::super::error::ToolchainError;
/// Imports `reconcile_rust_parts` from `super::super::install_rust_android`,
/// which asks the one listing and adds only the parts it misses.
use super::super::install_rust_android::reconcile_rust_parts;
/// Imports `LockedTool` from `super::super::model`,
/// whose declaration names the channel and the declared parts.
use super::super::model::LockedTool;
/// Imports `Recovered` from `super::super::archive_staging`,
/// which says whether this run put the row's version at its name.
use super::super::archive_staging::Recovered;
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
    let reconciled: Result<(), ToolchainError> = reconcile_rust_parts(ctx, tool, &mut added);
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
            .push((tool.declaration.id.clone(), error.message)),
    }
}
