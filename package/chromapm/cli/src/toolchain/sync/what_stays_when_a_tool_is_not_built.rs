//! What:
//! What a sync does with a tool whose install would have had to compile:
//! which installed version of it stays,
//! and what the report says about it.
//! Why:
//! The installed version keeps working,
//! so the run names the tool and goes on;
//! only a tool with no installed version at all is a failed install.
//! A caller imports from `sync` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function theVersionThatStays(ctx: Context, tool: LockedTool, observed?: string): string | undefined;
//! export function reportAToolThatWasNotBuilt(ctx, tool, stays, refusal, report): void;
//! ```

/// Imports `newest_installed`,
/// which finds the version a `cargo-binstall` tool has when the locked one is not there.
use super::super::cargo_installs::newest_installed;
/// Imports the name of the option every line about such a tool names.
use super::super::compiling_on_this_computer::THE_OPTION_THAT_ALLOWS_COMPILING;
/// Imports the bundle of seams an install receives.
use super::super::context::Context;
/// Imports the error type that carries the installer's answer.
use super::super::error::ToolchainError;
/// Imports the locked tool and its route.
use super::super::model::{
    LockedTool,
    Route,
};
/// Imports `package_name`,
/// the name cargo records a crate under.
use super::super::observe::package_name;
/// Imports the builder of the command a remedy prints,
/// which adds `-g` for a machine-wide run.
use super::super::the_command_a_remedy_prints::the_command;
/// Imports the report the sync answers with.
use super::what_the_sync_did::SyncReport;

/// What:
///     The version of `tool` that is installed now and stays when the locked one is not installed,
///     or `None` (TS `undefined`) when there is none.
///     `observed` is `&Option<String>`:
///     a borrowed "maybe a text",
///     which every route but `cargo-binstall` already answers with the older version.
/// Why:
///     `cargo-binstall` is asked only about the locked version's own folder,
///     so its older copies have to be looked for here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theVersionThatStays(ctx: Context, tool: LockedTool, observed?: string): string | undefined
/// ```
pub(super) fn the_version_that_stays(
    ctx: &Context,
    tool: &LockedTool,
    observed: &Option<String>,
) -> Option<String> {
    if tool.declaration.route == Route::CargoBinstall {
        // `&` lends the path and the name; the answer is an owned copy of the newest version's folder name.
        return newest_installed(&ctx.scope.toolchain_root, &package_name(tool));
    }
    // `.clone()` copies the borrowed answer so the caller owns it.
    return observed.clone();
}

/// What:
///     Puts into `report` what a person reads about a tool this run did not build.
///     `&mut SyncReport` is a borrowed report this function may change.
///     `stays` is `Option<&str>`,
///     a borrowed text or nothing.
/// Why:
///     With an installed version the tool still works,
///     so it is named in `stayed_behind` and the run does not fail for it;
///     with none,
///     the tool the lock asks for is missing,
///     and that is a failed install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reportAToolThatWasNotBuilt(ctx, tool, stays: string | undefined, refusal: ToolchainError, report): void
/// ```
pub(super) fn report_a_tool_that_was_not_built(
    ctx: &Context,
    tool: &LockedTool,
    stays: Option<&str>,
    refusal: &ToolchainError,
    report: &mut SyncReport,
) {
    let id: &str = &tool.declaration.id;
    let command: String = the_command(
        ctx.scope.kind,
        "install",
        // `&format!(..)` lends a text built here, as a TS template literal would be passed.
        &format!("--{THE_OPTION_THAT_ALLOWS_COMPILING}"),
    );
    // `.first()` answers "maybe the first line"; `map_or_else` picks the empty text when there is none.
    let why: &str = refusal
        .lines
        .first()
        .map_or("", |line| return line.as_str());
    let remedy: String = format!("To compile it on this computer, run `{command}`");
    // `match` is a `switch` that also takes the value out of the "maybe" type.
    let sentence: String = match stays {
        Some(old) => format!(
            "{id} stayed behind at {old} (the lock pins {new}): {why}. {remedy}",
            new = tool.version
        ),
        None => format!(
            "{new} was not installed and no other version of {id} is: {why}. {remedy}",
            new = tool.version
        ),
    };
    // `vec![..]` is an array literal.
    let mut lines: Vec<String> = vec![sentence];
    // `.iter().skip(1)` walks every line after the first, and `.cloned()` copies each one.
    lines.extend(refusal.lines.iter().skip(1).cloned());
    if stays.is_some() {
        report.stayed_behind.extend(lines);
        report.stayed_behind_tools.push(id.to_string());
        return;
    }
    report.install_failed.push(id.to_string());
    // `(a, b)` is a pair, a TS tuple; `.join` makes one text of the lines.
    report.failed.push((id.to_string(), lines.join("\n")));
}
