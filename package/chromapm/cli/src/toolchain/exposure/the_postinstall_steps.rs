//! What:
//! The steps a sync runs after its installers:
//! the postinstall links the plan requests,
//! and the postinstall commands.
//! Why:
//! A plan row may name one link to make beside the farm and one command to run,
//! and both read the programs the installers put on disk the same way the farm does;
//! they live beside the farm and not inside it,
//! so the farm's own rules stay in one file (`exposure.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-postinstall-steps.ts
//! export function runPostinstallLinks(ctx: Context, tools: LockedTool[]): string[]
//! export function runPostinstallCommands(ctx: Context, tools: LockedTool[]): CommandReport
//! ```

/// Imports `BTreeMap` from `std::collections`.
use std::collections::BTreeMap;
/// Imports the operating-system text types,
/// whose text-only cousins are `&str` and `String`,
/// so an inherited `PATH` that is not text reaches this module whole.
use std::ffi::{
    OsStr,
    OsString,
};
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `Context` from `super::super::context`.
use super::super::context::Context;
/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports `atomic_symlink` from `super::super::install_support`.
use super::super::install_support::atomic_symlink;
/// Imports what this module uses from `super::super::model`.
use super::super::model::{
    LockedTool,
    Postinstall,
};
/// Imports what this module uses from `super::super::runner`.
use super::super::runner::{
    RunOutcome,
    RunRequest,
};
/// Imports `Scope` from `super::super::scope`.
use super::super::scope::Scope;
/// Imports the farm's own answer to where a declared bin's link points,
/// and the directories its program is searched in.
use super::{
    exposed_target,
    extra_dirs,
};

/// The directory a postinstall link goes in:
/// the link's own `linkDir` (absolute,
/// or relative to the scope root),
/// or the scope's link directory.
pub fn link_directory(
    scope: &Scope,
    link_dir: &Option<String>,
) -> PathBuf {
    return match link_dir {
        None => scope.link_dir.clone(),
        Some(directory) => {
            let path: &Path = Path::new(directory);
            if path.is_absolute() {
                path.to_path_buf()
            } else {
                scope.root.join(path)
            }
        }
    };
}

/// One postinstall link that was just made.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MadeLink {
    /// The file name of the link.
    pub name: String,
    /// The full path of the link.
    pub path: PathBuf,
    /// What the link points at.
    pub target: PathBuf,
}

/// What:
/// The links a pass made,
/// one warning per declared link whose source program was not found,
/// and the first failure that stopped one link,
/// if any:
/// the links made before and after a failure still exist and must be recorded.
/// Why:
/// A fault in one link's toolchain question,
/// target or write can make that link unsafe or wrong,
/// and says nothing about a later independent link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MadeLinks = { made: MadeLink[]; warnings: string[]; error?: ToolchainError };
/// ```
#[derive(Debug, Default)]
pub struct MadeLinks {
    /// The links made,
    /// in plan order.
    pub made: Vec<MadeLink>,
    /// One warning per declared link whose source program was not found.
    pub warnings: Vec<String>,
    /// The first failure among the links,
    /// while every later independent link still ran.
    pub error: Option<ToolchainError>,
}

/// What:
/// Keeps `error` as a pass's first failure,
/// leaving an earlier failure in place.
/// Why:
/// A later link that fails cannot undo the first one,
/// and the report names the failure that came first
/// while every later independent link is still attempted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepFirstFailure(outcome: MadeLinks, error: ToolchainError): void {
///   if (outcome.error === undefined) outcome.error = error;
/// }
/// ```
fn keep_first_failure(
    outcome: &mut MadeLinks,
    error: ToolchainError,
) {
    if outcome.error.is_none() {
        outcome.error = Some(error);
    }
}

/// What:
/// Makes each postinstall link of `tools`:
/// `<link dir>/<link name>` pointing at the tool's `sourceBin`,
/// reports every link made even when another failed,
/// and keeps the first failure while later independent entries still run.
/// Why:
/// The cleanup of links the lock no longer declares needs the full path and target of each link made,
/// and one blocked link must not cost the links of the tools after it.
pub fn make_postinstall_links(
    ctx: &Context,
    tools: &[&LockedTool],
) -> MadeLinks {
    let mut outcome: MadeLinks = MadeLinks::default();
    for tool in tools {
        let Some(Postinstall::Link(link)) = &tool.declaration.options.postinstall else {
            continue;
        };
        // What:
        // the toolchain `rustup` says this row's channel is,
        // and the link not made when that question was ended at its deadline.
        // Why:
        // A link written from an answer nobody gave would point at whatever the search found instead,
        // so the pass stops with the question's own failure, which the caller reports.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let answer: string | undefined; try { answer = theToolchainsBinDir(ctx, tool); } catch (error) { outcome.error = error; return outcome; }
        // ```
        let answer: Option<PathBuf> = match ctx.the_toolchains_bin_dir(tool) {
            Ok(answer) => answer,
            Err(error) => {
                // What: keeps this tool's question failure as the pass's first failure and moves on.
                // Why: another tool's link does not depend on this row's toolchain question.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // keepFirstFailure(outcome, error); continue;
                // ```
                keep_first_failure(&mut outcome, error);
                continue;
            }
        };
        let found_bin: Option<PathBuf> =
            ctx.find_bin_of_in(tool, &link.source_bin, &extra_dirs(ctx), answer.as_deref());
        let Some(found) = found_bin else {
            outcome.warnings.push(format!(
                "the postinstall link `{}` for tool `{}` was not made: the program `{}` its sourceBin names was not found; check the row's `bins` and `sourceBin`, or whether its install finished",
                link.link_name, tool.declaration.id, link.source_bin
            ));
            continue;
        };
        let target: PathBuf = match exposed_target(ctx.scope, tool, &link.source_bin, &found) {
            Ok(target) => target,
            Err(error) => {
                // What: keeps this tool's target failure as the pass's first failure and moves on.
                // Why: another tool's link does not depend on this row's launcher or target.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // keepFirstFailure(outcome, error); continue;
                // ```
                keep_first_failure(&mut outcome, error);
                continue;
            }
        };
        let path: PathBuf = link_directory(ctx.scope, &link.link_dir).join(&link.link_name);
        if let Err(error) = atomic_symlink(&path, &target) {
            // What: keeps this link's write failure as the pass's first failure and moves on.
            // Why: a directory or refusal at one path says nothing about the next tool's link.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // keepFirstFailure(outcome, error); continue;
            // ```
            keep_first_failure(&mut outcome, error);
            continue;
        }
        outcome.made.push(MadeLink {
            name: link.link_name.clone(),
            path,
            target,
        });
    }
    return outcome;
}

/// What:
/// Makes each postinstall link of `tools`:
/// `<link dir>/<link name>` pointing at the tool's `sourceBin`,
/// and reports the first failure after every independent link was attempted.
/// Why:
/// A project can publish an alternate name in a directory on its search path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runPostinstallLinks(ctx: Context, tools: LockedTool[]): string[]
/// ```
pub fn run_postinstall_links(
    ctx: &Context,
    tools: &[&LockedTool],
) -> Result<Vec<String>, ToolchainError> {
    let outcome: MadeLinks = make_postinstall_links(ctx, tools);
    if let Some(error) = outcome.error {
        return Err(error);
    }
    let mut names: Vec<String> = Vec::with_capacity(outcome.made.len());
    for link in outcome.made {
        names.push(link.name);
    }
    return Ok(names);
}

/// The postinstall commands' outcome:
/// tool ids that succeeded,
/// and tool id with the failure text for those that did not.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CommandReport {
    /// Tools whose command exited 0.
    pub succeeded: Vec<String>,
    /// Tools whose command failed,
    /// with what it printed.
    pub failed: Vec<(String, String)>,
}

/// What:
/// The `PATH` a postinstall command runs with:
/// the exposure directory and the toolchain bin directory first,
/// then the inherited `PATH`.
/// The inherited list arrives as operating-system text,
/// so an entry whose bytes are not valid UTF-8 is an entry like any other (issue 6803).
/// Why:
/// A directory name holding the path separator cannot be joined into `PATH`,
/// so the failure is returned for the caller to report instead of being thrown away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function postinstallPath(exposure: string, toolchainBin: string, inherited?: Buffer): string  // throws
/// ```
pub(crate) fn postinstall_path(
    exposure: &Path,
    toolchain_bin: &Path,
    inherited: Option<&OsStr>,
) -> Result<String, std::env::JoinPathsError> {
    let mut directories: Vec<PathBuf> = vec![exposure.to_path_buf(), toolchain_bin.to_path_buf()];
    // What: `split_paths(inherited)` splits the inherited list at this platform's own separator, one owned path at
    // a time, with each entry's bytes handed over untouched.
    // Why: The list is the platform's to split, and a text read would have lost a value that is not text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (inherited !== undefined) directories.push(...splitPaths(inherited))
    // ```
    if let Some(existing) = inherited {
        directories.extend(std::env::split_paths(existing));
    }
    return std::env::join_paths(&directories).map(path_text);
}

/// One joined `PATH` list as text.
/// The list's bytes are written as their nearest text,
/// because the command's environment is text:
/// a directory name that is not text is one the command finds nothing in,
/// and every other entry stands as it was.
/// A named function and not a closure:
/// nothing is captured,
/// and a reader sees where the text comes from.
fn path_text(path: std::ffi::OsString) -> String {
    return path.to_string_lossy().to_string();
}

/// What:
/// Runs each postinstall command of `tools` from the scope root,
/// with the exposure and toolchain bin directories first on `PATH`.
/// Why:
/// A command such as `search-shadow link` decides its own links from the tools it finds on `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runPostinstallCommands(ctx: Context, tools: LockedTool[]): CommandReport
/// ```
pub fn run_postinstall_commands(
    ctx: &Context,
    tools: &[&LockedTool],
) -> CommandReport {
    let mut report: CommandReport = CommandReport::default();
    // What: `ctx.env.path_variable()` answers the inherited `PATH` as operating-system text, and `.as_deref()`
    // lends it as `Option<&OsStr>`.
    // Why: The command's own environment is text, but the list this one is built from need not be.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inherited: Buffer | undefined = ctx.env.pathVariable()
    // ```
    let inherited: Option<OsString> = ctx.env.path_variable();
    let joined: String = match postinstall_path(
        &ctx.scope.exposure_dir,
        &ctx.scope.toolchain_bin_dir,
        inherited.as_deref(),
    ) {
        Ok(path) => path,
        Err(error) => {
            // Refusing beats running the command on the inherited PATH alone, where it would miss the tools the
            // exposure and toolchain directories link.
            for tool in tools {
                if let Some(Postinstall::Run(_)) = &tool.declaration.options.postinstall {
                    report.failed.push((
                        tool.declaration.id.clone(),
                        format!(
                            "the postinstall command was not run: the exposure and toolchain directories cannot be put on PATH ({error})"
                        ),
                    ));
                }
            }
            return report;
        }
    };
    let mut env: BTreeMap<String, String> = ctx.env.all().clone();
    env.insert("PATH".to_string(), joined);
    for tool in tools {
        let Some(Postinstall::Run(step)) = &tool.declaration.options.postinstall else {
            continue;
        };
        // What:
        // the toolchain `rustup` says this row's channel is,
        // and the tool's postinstall command not run when that question was ended at its deadline.
        // Why:
        // A command run from an answer nobody gave could run another program of the same name,
        // so the run stops here and the report says the tool's postinstall step did not happen and why.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let answer: string | undefined; try { answer = theToolchainsBinDir(ctx, tool); } catch (error) { report.failed.push([tool.id, error.message]); continue; }
        // ```
        let answer: Option<PathBuf> = match ctx.the_toolchains_bin_dir(tool) {
            Ok(answer) => answer,
            Err(error) => {
                report
                    .failed
                    .push((tool.declaration.id.clone(), error.text()));
                continue;
            }
        };
        let target_bin: Option<PathBuf> =
            ctx.find_bin_of_in(tool, &step.source_bin, &extra_dirs(ctx), answer.as_deref());
        let Some(target) = target_bin else {
            report.failed.push((
                tool.declaration.id.clone(),
                format!(
                    "the postinstall command was not run: the program `{}` its sourceBin names was not found; check the row's `bins` and `sourceBin`, or whether its install finished",
                    step.source_bin
                ),
            ));
            continue;
        };
        let request: RunRequest = RunRequest {
            command: target.to_string_lossy().to_string(),
            args: step.args.clone(),
            env: Some(env.clone()),
            cwd: Some(ctx.scope.root.clone()),
            // A postinstall command is waited for however long it needs; only the two read-only
            // `rustup` questions carry a deadline.
            deadline: None,
        };
        let outcome: RunOutcome = ctx.run(&request);
        if outcome.succeeded() {
            report.succeeded.push(tool.declaration.id.clone());
        } else {
            report.failed.push((
                tool.declaration.id.clone(),
                format!(
                    "postinstall command failed with exit code {}: {}\n{}{}",
                    outcome.code,
                    request.line(),
                    outcome.stdout,
                    outcome.stderr
                ),
            ));
        }
    }
    return report;
}
