//! What:
//! What keeps `install` from starting a compiler on this computer unless it was told to:
//! the option that tells it,
//! the answer an installer gives when only a build would install its tool,
//! and what the sync reports for such a tool while the installed version stays.
//! Why:
//! A locked tool is downloaded,
//! never compiled (`AGENTS.md`,
//! rule CM7),
//! and a daily run that compiles takes the computer away from the person using it.
//! The `cargo-git` and `go-install` routes can only build,
//! and `cargo binstall` and `uv` build when they find nothing prebuilt,
//! so each of the four asks this module's switch first.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // compiling-on-this-computer.ts
//! export function wouldCompile(why: string[]): ToolchainError;
//! export function theVersionThatStays(ctx: Context, tool: LockedTool, observed?: string): string | undefined;
//! export function reportATheToolThatStaysBehind(ctx, tool, stays, refusal, report): void;
//! ```

/// Imports `newest_installed`,
/// which finds the version a `cargo-binstall` tool has when the locked one is not there.
use super::cargo_installs::newest_installed;
/// Imports the bundle of seams an install receives.
use super::context::Context;
/// Imports the error type an installer answers with,
/// and the kind that marks this answer.
use super::error::{
    ErrorKind,
    ToolchainError,
};
/// Imports the locked tool and its route.
use super::model::{
    LockedTool,
    Route,
};
/// Imports `package_name`,
/// the name cargo records a crate under.
use super::observe::package_name;
/// Imports the report the sync answers with.
use super::sync::SyncReport;
/// Imports the builder of the command a remedy prints,
/// which adds `-g` for a machine-wide run.
use super::the_command_a_remedy_prints::the_command;

/// The `install` and `add` option that lets a run build from source here,
/// without its two leading dashes.
pub const THE_OPTION_THAT_ALLOWS_COMPILING: &str = "compile-on-this-computer";

/// What:
///     `would_compile` makes the answer of an installer that could only go on by compiling.
///     `why` is a `Vec<String>`,
///     an owned growable list (not `&[String]`,
///     a borrowed view),
///     whose first line says why nothing prebuilt is installed and whose later lines are the downloader's own reasons.
/// Why:
///     The error type keeps the list,
///     so the answer takes it over rather than copying a borrowed one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wouldCompile(why: string[]): ToolchainError {
///   return { kind: 'would-compile', lines: why };
/// }
/// ```
pub fn would_compile(why: Vec<String>) -> ToolchainError {
    // A struct literal in tail position is the return value.
    return ToolchainError {
        kind: ErrorKind::WouldCompile,
        lines: why,
    };
}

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
pub fn the_version_that_stays(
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
pub fn report_a_tool_that_was_not_built(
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
        return;
    }
    report.install_failed.push(id.to_string());
    // `(a, b)` is a pair, a TS tuple; `.join` makes one text of the lines.
    report.failed.push((id.to_string(), lines.join("\n")));
}
