//! What:
//! What an install says about a declared bin the exposure folder holds no link for,
//! in the two cases that line had:
//! a bin whose tool's own install did not finish,
//! which the run counts as failed and says so,
//! and a bin whose tool installed,
//! which keeps the words the line always had.
//! Why:
//! The line alone changed no status,
//! so an install whose tools never got installed ended 0 and the daily update reported a broken machine as healthy
//! (issue 6682:
//! `0 installed, 63 unchanged, 0 failed` and exit status 0 for two tools whose build was refused).
//! A tool whose own install did not finish is not installed,
//! whatever the exposure folder says about its bins,
//! and that is a thing the counts and the status have to carry;
//! a bin the install cannot add however often it runs
//! (a `rustup-toolchain` row's program that no component it declares installs,
//! or a program a third-party archive does not hold)
//! keeps the line it always had,
//! because the row's declaration is what has to change
//! (issues 6626 and 6630).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-bins-that-did-not-resolve.ts
//! export function theBinsThatDidNotResolve(ctx: Context, entries: LockedTool[], report: SyncReport): void;
//! ```

/// Imports `Context` from `super::super::context`.
use super::super::context::Context;
/// Imports the question which declared bins of a tool the exposure folder holds no link for.
use super::super::exposure::unresolvable_bins;
/// Imports `LockedTool` from `super::super::model`.
use super::super::model::LockedTool;
/// Imports the report this run fills in.
use super::what_the_sync_did::SyncReport;

/// What:
/// ``the bin `below` ``,
/// or ``the bins `below`, `slint-lsp` ``,
/// for the names one tool declares and no link was made for.
/// Why:
/// The sentence is about one program or about several,
/// a sentence that says "the bins below" for one reads as a fault in the tool,
/// and an unquoted program named `below` reads as the word "below",
/// which the second-pass read of `0.2.7-alpha.23` found in its L8,
/// so every name is quoted the way this crate's other sentences quote one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theBins(names: string[]): string { return names.length === 1 ? `the bin ${names[0]}` : `the bins ${names.join(', ')}`; }
/// ```
fn the_bins(names: &[String]) -> String {
    let mut quoted: Vec<String> = Vec::new();
    for name in names {
        quoted.push(format!("`{name}`"));
    }
    if quoted.len() == 1 {
        return format!("the bin {}", quoted[0]);
    }
    return format!("the bins {}", quoted.join(", "));
}

/// What:
/// The sentence for a tool this run did not install whose declared bins the exposure folder links nowhere.
/// Why:
/// The counts say the tool is not installed and the status says so;
/// this sentence says which programs the plan asked for and that no install happened,
/// so a person reads the missing links here rather than in a line that changes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theInstallThatDidNotHappen(tool: LockedTool, missing: string[]): string;
/// ```
fn the_install_that_did_not_happen(
    tool: &LockedTool,
    missing: &[String],
) -> String {
    return format!(
        "{} counts as not installed: the plan declares {} for it, the exposure folder links none of them, and this run's install of it did not finish",
        tool.declaration.id,
        the_bins(missing)
    );
}

/// What:
/// Sorts every declared bin the exposure folder links nowhere into one of the report's two accounts,
/// filling both.
/// Why:
/// One line that names a bin and changes no status cannot tell a tool that is missing from a program the plan
/// asks for and no install provides,
/// and the counts are what a daily run is read by.
/// A tool counts as installed when this run put it at its version or found it there,
/// which is the same answer the counts already give;
/// everything else failed,
/// and a failure is what a later run retries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theBinsThatDidNotResolve(ctx: Context, entries: LockedTool[], report: SyncReport): void {
///   for (const name of unresolvableBins(ctx.scope, entries)) {
///     const declaring = entries.filter((tool) => tool.bins.includes(name));
///     const installed = declaring.some((tool) => !report.failed.some(([id]) => id === tool.id));
///     if (installed) { report.missingBins.push(name); }
///   }
///   for (const tool of entries) {
///     const missing = tool.bins.filter((bin) => report.missingBins.includes(bin) === false && unresolvable.includes(bin));
///     if (missing.length === 0) continue;
///     if (report.failed.some(([id]) => id === tool.id)) report.notInstalled.push(theInstallThatDidNotHappen(tool, missing));
///   }
/// }
/// ```
pub(super) fn the_bins_that_did_not_resolve(
    ctx: &Context,
    entries: &[&LockedTool],
    report: &mut SyncReport,
) {
    let unresolved: Vec<String> = unresolvable_bins(ctx.scope, entries);
    // What: the bins at least one tool this run installed declares and no link was made for.
    // Why: those are the line's own case, and a tool that failed keeps its own account below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of unresolved) if (entries.some((tool) => tool.bins.includes(name) && !report.failed.some(([id]) => id === tool.id))) report.missingBins.push(name);
    // ```
    for name in &unresolved {
        let declared_by_a_tool_this_run_installed: bool = entries.iter().any(|tool| {
            return tool.declaration.bins.contains(name)
                && !report.install_failed.contains(&tool.declaration.id);
        });
        if declared_by_a_tool_this_run_installed {
            report.missing_bins.push(name.clone());
        }
    }
    // What: one sentence per tool this run did not install whose declared bin is one of those names.
    // Why: the tool counts as not installed and the status says so, and the sentence names the programs the plan
    //  asked for, so no reader has to connect two lines to see it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const tool of entries) {
    //   const missing = tool.bins.filter((bin) => unresolved.includes(bin) && !report.missingBins.includes(bin));
    //   if (missing.length > 0 && report.failed.some(([id]) => id === tool.id)) report.notInstalled.push(theInstallThatDidNotHappen(tool, missing));
    // }
    // ```
    for tool in entries {
        let failed_this_run: bool = report.install_failed.contains(&tool.declaration.id);
        if !failed_this_run {
            continue;
        }
        let mut missing: Vec<String> = Vec::new();
        for name in &tool.declaration.bins {
            if unresolved.contains(name) && !report.missing_bins.contains(name) {
                missing.push(name.clone());
            }
        }
        if missing.is_empty() {
            continue;
        }
        report
            .not_installed
            .push(the_install_that_did_not_happen(tool, &missing));
    }
    return;
}
