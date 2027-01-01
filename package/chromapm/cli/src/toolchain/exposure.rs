//! What:
//! The exposure directory (a farm of symlinks,
//! one per declared binary,
//! that the scope puts first on `PATH`),
//! the postinstall links the plan requests,
//! and the postinstall commands.
//! Why:
//! Installers put binaries wherever their package manager decides;
//! the farm gives every declared name one stable place,
//! and `bin` reports it to the IDE.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // exposure.ts
//! export function rebuildExposure(ctx: Context, tools: LockedTool[]): { linked: string[]; missing: string[] }
//! export function runPostinstallLinks(ctx: Context, tools: LockedTool[]): string[]
//! export function runPostinstallCommands(ctx: Context, tools: LockedTool[]): { succeeded: string[]; failed: [string, string][] }
//! export function unresolvableBins(scope: Scope, tools: LockedTool[]): string[]
//! ```

/// Imports `fs` from `std`.
use std::fs;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `is_repository_published` from `super::cargo_installs`.
use super::cargo_installs::is_repository_published;
/// Imports `Context` from `super::context`.
use super::context::Context;
/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports `atomic_symlink` from `super::install_support`.
use super::install_support::atomic_symlink;
/// Imports `ensure_launcher` from `super::launcher`.
use super::launcher::ensure_launcher;
/// Imports the question which install of either toolchain root a program belongs to.
use super::launcher_source::install_below_root;
/// Imports what this module uses from `super::launcher_source`.
use super::launcher_source::{
    newest_installed_shadow,
    program_name,
    running_program,
};
/// Imports `LockedTool` from `super::model`.
use super::model::LockedTool;
/// Imports `Scope` from `super::scope`.
use super::scope::Scope;
/// Imports `file_name_text` from `super::util`.
use super::util::file_name_text;

/// The program an existing exposure link still names.
mod an_existing_link_still_names_the_program;
/// What:
/// The removal of the farm's links whose names no row of the lock declares,
/// which a rebuild runs after it links the declared names.
/// Why:
/// The rule that decides a removal and the sentence it prints belong beside each other,
/// and this file keeps the linking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { removeTheLinksNoRowDeclares } from './exposure/the-links-no-row-declares.ts';
/// ```
mod the_links_no_row_declares;
/// Imports the existing-link question.
use self::an_existing_link_still_names_the_program::an_existing_link_still_names_the_program;
/// Imports the removal of the farm's links no row of the lock declares,
/// and what it removed and where it stopped.
use self::the_links_no_row_declares::{
    Removals,
    remove_the_links_no_row_declares,
};

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The instant before one removal of the farm's rebuild,
/// which a build made for controls can plant:
/// another run's removal of the same link,
/// or an `unlink` the kernel refuses.
/// Why:
/// A control has to show what a run prints and leaves in those two states,
/// and neither can be made to happen on demand by a disposable fixture.
/// A shipped build holds no plant at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { atTheInstantBeforeARemoval } from './exposure/a-control-plants-a-removal.ts';
/// ```
mod a_control_plants_a_removal;
/// Re-exports the plants a control makes for its own thread.
#[cfg(test)]
pub(crate) use self::a_control_plants_a_removal::{
    What,
    planting_at_the_removal_of,
};

/// What:
/// The order the same rebuild reads the folder's entries in,
/// which a build made for controls can turn into the reverse of name order.
/// Why:
/// A control has to be able to make the directory's order differ from name order,
/// or the sort that makes a report stable is held by the file system's own hash order and not by a failing assertion.
/// A shipped build holds no plant at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readingTheFolderInReverseNameOrder } from './exposure/a-control-plants-the-order-the-folder-is-read-in.ts';
/// ```
mod a_control_plants_the_order_the_folder_is_read_in;
/// Re-exports the plant a control makes for its own thread,
/// and the two orders it can choose.
#[cfg(test)]
pub(crate) use self::a_control_plants_the_order_the_folder_is_read_in::{
    TheFoldersOrder,
    reading_the_folder_in,
};

/// The result of rebuilding the farm:
/// the names now linked,
/// the names whose program was not found,
/// and one sentence per link the rebuild removed because no row of the lock declares it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ExposureReport {
    /// Names linked in the exposure directory.
    pub linked: Vec<String>,
    /// Declared names no installed program was found for.
    pub missing: Vec<String>,
    /// What the rebuild removed from the directory,
    /// one sentence per symbolic link,
    /// naming the link,
    /// where it pointed,
    /// and why the rebuild took it away:
    /// that no row of the lock declares it,
    /// or that it was a temporary link the run could show an ended install had left.
    pub links_removed: Vec<String>,
    /// What the rebuild left in the directory,
    /// one sentence per temporary link it could not judge,
    /// naming the link and what deleting it by hand would risk.
    pub links_left: Vec<String>,
}

/// What:
/// The farm a rebuild left and the failures it met,
/// if any.
/// Why:
/// The links a rebuild made and removed before a later failure still left the folder a person's `PATH` reads,
/// so the run that failed must name them,
/// and an error alone would lose them (`MadeLinks` and `CommandReport` record their partial work the same way).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ExposureOutcome = { report: ExposureReport; error?: ToolchainError };
/// ```
#[derive(Debug, Default)]
pub struct ExposureOutcome {
    /// The names linked,
    /// the names missing,
    /// and the removals this run made and named.
    pub report: ExposureReport,
    /// One failure for each part of the rebuild that failed,
    /// after the removals or links it named before that failure.
    pub error: Option<ToolchainError>,
}

/// The directories searched in addition to a route's own:
/// the scope's bin directory.
pub(super) fn extra_dirs(ctx: &Context) -> Vec<PathBuf> {
    return vec![ctx.scope.toolchain_bin_dir.clone()];
}

/// What:
/// What an exposed link points at:
/// the real program,
/// or (for a repository-published tool) this tree's launcher for it.
/// Why:
/// The launcher is what warns on every run when the tree's lock pins an older version than the one that runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function exposedTarget(scope: Scope, tool: LockedTool, name: string, found: string): string
/// ```
pub(super) fn exposed_target(
    scope: &Scope,
    tool: &LockedTool,
    name: &str,
    found: &Path,
) -> Result<PathBuf, ToolchainError> {
    if is_repository_published(tool) {
        return ensure_launcher(scope, &tool.declaration.id, name, found);
    }
    return Ok(found.to_path_buf());
}

/// What:
/// Rebuilds the farm:
/// links every declared bin of `tools`,
/// then removes the links no row of the lock declares and names each removal as it makes it.
/// Why:
/// Called after the installers ran,
/// so freshly installed programs are found,
/// and the run must be able to say which links left the folder even when a later removal fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function rebuildExposure(ctx: Context, tools: LockedTool[]): ExposureOutcome
/// ```
pub fn rebuild_exposure(
    ctx: &Context,
    tools: &[&LockedTool],
) -> ExposureOutcome {
    let mut report: ExposureReport = ExposureReport::default();
    if let Err(error) = link_the_farm(ctx, tools, &mut report) {
        return ExposureOutcome {
            report,
            error: Some(error),
        };
    }
    // What:
    // the links the farm held for names no row of the lock declares, removed and each named as it is removed.
    // Why:
    // The farm is `PATH`'s first directory, so a name an earlier row declared and this lock does not
    // would go on standing in front of the machine's own programs;
    // each removal is named where it is made, so a failure after it keeps the names of the ones already gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removals = removeTheLinksNoRowDeclares(ctx);
    // report.linksRemoved = removals.sentences;
    // report.linksLeft = removals.left;
    // return { report, error: removals.error };
    // ```
    let removals: Removals = remove_the_links_no_row_declares(ctx);
    report.links_removed = removals.sentences;
    report.links_left = removals.left;
    return ExposureOutcome {
        report,
        error: removals.error,
    };
}

/// What:
/// Links every declared bin of `tools` in the exposure directory:
/// the program is searched under its route's directories,
/// aliases link their primary's program,
/// and the running `chromapm` is linked under its own name when no tool declares it.
/// Why:
/// Called after the installers ran,
/// so freshly installed programs are found;
/// a name with no program stays missing and is reported,
/// never linked to nothing,
/// and one failed link does not stop the independent links after it,
/// because each name in the farm is its own entry and one destination a person owns blocks only itself.
/// Every failure is reported with the bin,
/// tool,
/// destination and target it was for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linkTheFarm(ctx: Context, tools: LockedTool[], report: ExposureReport): void  // throws one error holding every failed link
/// ```
fn link_the_farm(
    ctx: &Context,
    tools: &[&LockedTool],
    report: &mut ExposureReport,
) -> Result<(), ToolchainError> {
    if let Err(error) = fs::create_dir_all(&ctx.scope.exposure_dir) {
        return Err(ToolchainError::failure(format!(
            "cannot create {}: {error}",
            shown_in_a_sentence(&ctx.scope.exposure_dir)
        )));
    }
    // What:
    // every independent failure this pass met, one message part per failed operation.
    // Why:
    // The pass goes on to the other links after one fails,
    // and the caller gets every failure together once no independent link is left to try.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failures: string[] = [];
    // ```
    let mut failures: Vec<String> = Vec::new();
    for tool in tools {
        if ctx.scope.system_tools.contains_key(&tool.declaration.id) {
            continue;
        }
        // What:
        // the toolchain `rustup` says this row's channel is, asked once for the whole row.
        // Why:
        // Every program of a `rustup-toolchain` row is read from that one directory,
        // so one question per row is enough, and it is `None` for every other route;
        // a question this command ended fails only this row, while later rows still link.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let channelBin: string | undefined;
        // try { channelBin = theToolchainsBinDir(ctx, tool); } catch (error) { failures.push(...error.lines); continue; }
        // ```
        let channel_bin: Option<PathBuf> = match ctx.the_toolchains_bin_dir(tool) {
            Ok(answer) => answer,
            Err(error) => {
                failures.extend(error.lines);
                continue;
            }
        };
        for name in &tool.declaration.bins {
            let primary = super::system_packages::primary(tool, name);
            // What:
            // the destination in the farm this declared name owns.
            // Why:
            // Every failure sentence below names it, and a directory or file there stays a person's.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const linkPath = join(ctx.scope.exposureDir, name);
            // ```
            let link_path: PathBuf = ctx.scope.exposure_dir.join(name);
            let existing: Option<PathBuf> = an_existing_link_still_names_the_program(
                ctx,
                tool,
                name,
                primary,
                &link_path,
                channel_bin.as_deref(),
            )
            .or_else(|| {
                return ctx.find_bin_of_in(tool, primary, &extra_dirs(ctx), channel_bin.as_deref());
            });
            match existing {
                Some(found) => {
                    // What:
                    // the link target for this name, or the failure this bin's link could not be made.
                    // Why:
                    // A launcher this tree could not make fails only this declared link;
                    // the other names and rows still get their own links.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // let target: string;
                    // try { target = exposedTarget(ctx.scope, tool, name, found); } catch (error) {
                    //   const intended = isRepositoryPublished(tool) ? join(ctx.scope.launcherDir, name) : found;
                    //   failures.push(theExposureLinkFailure(`tool \`${tool.declaration.id}\``, name, linkPath, intended, error));
                    //   continue;
                    // }
                    // ```
                    let target: PathBuf = match exposed_target(ctx.scope, tool, name, &found) {
                        Ok(target) => target,
                        Err(error) => {
                            // What: the path this link was meant to name when the launcher could not be made.
                            // Why: the failure names the exact target the failed operation was to produce.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // const intended = isRepositoryPublished(tool) ? join(ctx.scope.launcherDir, name) : found;
                            // ```
                            let intended: PathBuf = if is_repository_published(tool) {
                                ctx.scope.launcher_dir.join(name)
                            } else {
                                found.clone()
                            };
                            failures.push(the_exposure_link_failure(
                                &format!("tool `{}`", tool.declaration.id),
                                name,
                                &link_path,
                                &intended,
                                &error,
                            ));
                            continue;
                        }
                    };
                    if let Err(error) = atomic_symlink(&link_path, &target) {
                        failures.push(the_exposure_link_failure(
                            &format!("tool `{}`", tool.declaration.id),
                            name,
                            &link_path,
                            &target,
                            &error,
                        ));
                        continue;
                    }
                    report.linked.push(name.clone());
                }
                None => report.missing.push(name.clone()),
            }
        }
    }
    // What:
    // the running `chromapm`'s own link, or the failure that kept it from being made.
    // Why:
    // Every declared link has been tried already, and this last name is independent of them;
    // its failure is added to the same list a person reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try {
    //   const running = runningProgram();
    //   const name = exposeRunningShadow(ctx, running);
    //   if (name !== undefined) report.linked.push(name);
    // } catch (error) { failures.push(...error.lines); }
    // ```
    match running_program() {
        Ok(running) => match expose_running_shadow(ctx, &running) {
            Ok(Some(name)) => report.linked.push(name),
            Ok(None) => {}
            Err(error) => failures.extend(error.lines),
        },
        Err(error) => failures.extend(error.lines),
    }
    if failures.is_empty() {
        return Ok(());
    }
    return Err(ToolchainError::failure_lines(failures));
}

/// What:
/// The failure sentence for one exposure link the rebuild could not make:
/// the link's name,
/// the tool or running program it belonged to,
/// the destination in the farm,
/// the target it was to point at,
/// and the failure the link write answered.
/// Why:
/// A rebuild goes on with the independent links after one fails,
/// and a person has to know which link stayed missing and what it was to reach.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theExposureLinkFailure(owner: string, name: string, linkPath: string, target: string, error: Error): string {
///   return `the exposure link \`${name}\` for ${owner} was not made at ${linkPath} pointing at ${target}: ${error.message}`;
/// }
/// ```
fn the_exposure_link_failure(
    owner: &str,
    name: &str,
    link_path: &Path,
    target: &Path,
    error: &ToolchainError,
) -> String {
    return format!(
        "the exposure link `{name}` for {owner} was not made at {} pointing at {}: {}",
        shown_in_a_sentence(link_path),
        shown_in_a_sentence(target),
        error.text()
    );
}

/// What:
/// The farm link that makes the running `chromapm` reachable under its own name,
/// or `None` when there is nothing to link.
/// Why:
/// The sentences `chromapm` prints name it as the program a person runs:
/// the machine-global older-lock sentence (`chromapm update -g <tool id>`),
/// the launcher's advice when a program under `current` is missing (`chromapm install -g`),
/// and `chromapm --help` in the shim's help.
/// A shell outside a checkout reaches only this scope's farm,
/// so a machine whose global plan declares no `chromapm` entry left every one of those commands unrunnable
/// (measured 2026-11-11 in a home laid out like this machine's:
/// `/bin/sh: line 1: chromapm: command not found`,
/// exit status 127).
/// The link names the installed program,
/// never the running file,
/// so a run from a build folder puts no build on the machine's `PATH`,
/// and it goes through `current`,
/// so a later install that removes the version it names never leaves it dangling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function exposeRunningShadow(ctx: Context, running: string): string | undefined
/// ```
pub fn expose_running_shadow(
    ctx: &Context,
    running: &Path,
) -> Result<Option<String>, ToolchainError> {
    let Some(installed) = newest_installed_shadow(ctx.scope, running) else {
        return Ok(None);
    };
    let Some(program) = program_name(&installed) else {
        return Ok(None);
    };
    let name: String = program.to_string_lossy().to_string();
    // A plan row that declares this bin owns the farm link and the launcher record behind it,
    // which names that tool's id; a second link here would take the name over with a record no lock row knows.
    if declares_bin(ctx.tools, &name) {
        return Ok(None);
    }
    // What:
    // the farm path this program's own name owns.
    // Why:
    // The failure sentence below names the destination and the installed target it could not reach.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const linkPath = join(ctx.scope.exposureDir, name);
    // ```
    let link_path: PathBuf = ctx.scope.exposure_dir.join(&name);
    if let Err(error) = atomic_symlink(&link_path, &installed) {
        return Err(ToolchainError::failure(the_exposure_link_failure(
            "the running chromapm",
            &name,
            &link_path,
            &installed,
            &error,
        )));
    }
    return Ok(Some(name));
}

/// What:
/// The name the farm links an installed `chromapm` under:
/// the program's own file name,
/// which every sentence this tool prints tells a person to type.
/// Why:
/// The farm keeps that one name while an install of the program exists,
/// so the name the rule asks about lives beside the rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PROGRAMS_OWN_NAME = 'chromapm';
/// ```
pub(crate) const THE_PROGRAMS_OWN_NAME: &str = "chromapm";

/// What:
/// The crate this program is published as,
/// which names the directory a cargo-route install of it sits in:
/// `<toolchain root>/cargo/<crate>`.
/// Why:
/// The farm's own-name link is kept only while it resolves into an install of this program,
/// and a cargo install of it is named after the crate while a release-archive one is named after the tool,
/// so the rule compares the install's own directory against both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PROGRAMS_CRATE = 'monochromatic-chromapm';
/// ```
const THE_PROGRAMS_CRATE: &str = env!("CARGO_PKG_NAME");

/// What:
/// Whether a farm link is the one the program's own name carries and it resolves into an install of `chromapm`
/// in either toolchain root.
/// Why:
/// A shell outside a checkout reaches the program only through this link,
/// so a rebuild run by a binary that belongs to no install must leave it:
/// the release removed it although an installed copy existed and the link resolved,
/// and the name then came and went with whichever binary ran `install`.
/// A link whose target no longer resolves is not kept:
/// with nothing installed there the name reaches nothing,
/// and a scope that has the program installed nowhere removes it as a link no row declares.
/// Neither is a link that resolves into another tool's install directory:
/// that is not an install of this program,
/// and the name is meant for the one that is.
/// The question asked below is which install directory the resolved file sits in,
/// never which version of the program it is,
/// so a link that resolves onto an older version of this program,
/// or onto a copy under a hidden staging or replaced name inside that install directory,
/// is kept while it resolves:
/// the name reaches this program either way,
/// the newest-only rule removes the older version when a newer one is installed,
/// and the link then resolves nowhere and the next rebuild removes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLinkTheFarmKeeps(scope: Scope, name: string, linkPath: string): boolean
/// ```
fn the_link_the_farm_keeps(
    scope: &Scope,
    name: &str,
    link_path: &Path,
) -> bool {
    if name != THE_PROGRAMS_OWN_NAME {
        return false;
    }
    // What: where the link resolves, following every link on the way.
    // Why: the farm's link goes through the tool's `current`, which a later version move rewrites.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolved = canonicalize(linkPath);  // throws when the link dangles
    // ```
    let Ok(resolved) = fs::canonicalize(link_path) else {
        return false;
    };
    // What: whether the program the link resolves to is the program's own name, as a file.
    // Why: an alias a row stopped declaring resolves to the same program under another name, and must go.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (fileNameText(resolved) !== name || !resolved.isFile()) return false;
    // ```
    if file_name_text(&resolved) != name || !resolved.is_file() {
        return false;
    }
    // What: the directory of the install the resolved program belongs to, as the path below a toolchain root.
    // Why: a file of the same name that belongs to no install is not the program's own link,
    //  and neither is one inside another tool's install directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const installation = installBelowRoot(scope, resolved);
    // if (installation === undefined) return false;
    // ```
    let Some(installation): Option<PathBuf> = install_below_root(scope, &resolved) else {
        return false;
    };
    // What: whether that install is this program's own:
    // the tool's own directory for a release archive, or the cargo route's `cargo/<crate>`.
    // Why: the link is meant for the scope's installed program, and any other tool's install directory is not it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return installation === THE_PROGRAMS_OWN_NAME || installation === `cargo/${THE_PROGRAMS_CRATE}`;
    // ```
    return installation == Path::new(THE_PROGRAMS_OWN_NAME)
        || installation == Path::new("cargo").join(THE_PROGRAMS_CRATE);
}

/// Whether a tool of the scope's lock declares `name` as one of its bins.
pub(super) fn declares_bin(
    tools: &[LockedTool],
    name: &str,
) -> bool {
    for tool in tools {
        for bin in &tool.declaration.bins {
            if bin == name {
                return true;
            }
        }
    }
    return false;
}

/// What:
/// The steps a sync runs after its installers:
/// the postinstall links and the postinstall commands.
/// Why:
/// They read the programs the installers put on disk the way the farm does,
/// and they belong beside the farm rather than inside its rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { runPostinstallLinks, runPostinstallCommands } from './exposure/the-postinstall-steps.ts';
/// ```
mod the_postinstall_steps;
/// Re-exports the postinstall step every plan row may name:
/// its link,
/// its command,
/// and what each one reported.
pub use self::the_postinstall_steps::{
    CommandReport,
    MadeLink,
    MadeLinks,
    link_directory,
    make_postinstall_links,
    run_postinstall_commands,
    run_postinstall_links,
};
/// The declared binary names of `tools` whose exposure link does not resolve.
pub fn unresolvable_bins(
    scope: &Scope,
    tools: &[&LockedTool],
) -> Vec<String> {
    let mut unresolved: Vec<String> = Vec::new();
    for tool in tools {
        if scope.system_tools.contains_key(&tool.declaration.id) {
            continue;
        }
        for name in &tool.declaration.bins {
            if !scope.exposure_dir.join(name).exists() {
                unresolved.push(name.clone());
            }
        }
    }
    return unresolved;
}
