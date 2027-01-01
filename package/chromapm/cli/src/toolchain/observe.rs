//! What:
//! What is installed right now,
//! per route:
//! one observer for each way a tool gets installed,
//! each returning the installed version or `None`,
//! and `list`'s report built from them.
//! Why:
//! `list` compares the observation with the lock;
//! `install` uses the same observation to skip tools that
//!           already match and `update` uses it to find npm and PyPI tools that are not installed.
//! The observers are files of their own,
//! named for the record each route leaves:
//! what a program prints (`what_a_program_prints`),
//! what the file system holds (`what_the_file_system_holds`),
//! and what a `rustup` toolchain holds (`what_a_rustup_components_row_holds`).
//! This file keeps the name a row installs as,
//! the switch over the routes,
//! the comparison with the lock and the report.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // observe.ts
//! export function packageName(tool: LockedTool): string
//! export function observeTool(ctx: Context, tool: LockedTool): string | undefined
//! export function observeAll(ctx: Context, tools: LockedTool[]): Observation[]
//! export * from './observe/what_a_program_prints.ts';
//! export * from './observe/what_the_file_system_holds.ts';
//! ```

/// Imports `winning_version` from `super::across_roots`.
use super::across_roots::winning_version;
/// Imports what this module uses from `super::cargo_installs`.
use super::cargo_installs::is_repository_published;
/// Imports `Context` from `super::context`.
use super::context::Context;
/// Counts all tools observed,
/// including any that drifted.
use super::counted_nouns::counted_tools;
/// Imports `ToolchainError` from `super::error`,
/// which carries the failure of a question this command ended at its deadline.
use super::error::ToolchainError;
/// Imports `applies_to_family` from `super::layout`.
use super::layout::applies_to_family;
/// Imports what this module uses from `super::model`.
use super::model::{
    Declaration,
    LockedTool,
    Origin,
    Route,
};
/// Imports `version_matches` from `super::parse_output`.
use super::parse_output::version_matches;
/// Imports `is_published_archive` from `super::published_archive`.
use super::published_archive::is_published_archive;
/// Imports what `use` switched to a build.
use super::use_program::{
    BuildRun,
    what_a_tool_runs_from,
};
/// Imports `compare_versions` from `crate::version`.
use crate::version::compare_versions;
/// Imports `Ordering` from `std::cmp`.
use std::cmp::Ordering;

/// The versions `bin`'s own configuration records.
mod the_bin_install_record;
/// One manager listing per run.
mod the_manager_listings_cached_for_one_run;
/// Re-exports the guard that keeps one manager listing per run,
/// and the forgetting of one manager's listing after an install.
pub(crate) use self::the_manager_listings_cached_for_one_run::{
    cache_the_manager_listings_for_this_run,
    forget_the_manager_listing_of_this_run,
};
/// What a program prints about the tools it installed.
mod what_a_program_prints;
/// What the parts of a `rustup` toolchain are,
/// for a row that installs nothing of its own.
mod what_a_rustup_components_row_holds;
/// What the file system holds for the routes that leave a record there.
mod what_the_file_system_holds;

/// Imports the observers that read a program's output.
use self::what_a_program_prints::{
    observe_bin_sourced,
    observe_pnpm,
    observe_rustup_toolchain,
    observe_uv,
};
/// Imports the reading of a `rustup-components` row,
/// which `list` and `install` both take from `rustup`:
/// the parts its channel's toolchain holds,
/// and why the row is not at them.
use self::what_a_rustup_components_row_holds::{
    AComponentsRow,
    read_a_components_row,
};
/// Imports the observers that read a file the installer left.
use self::what_the_file_system_holds::{
    observe_android_sdk,
    observe_cargo_binstall,
    observe_cargo_git,
    observe_go_install,
    observe_version_directory,
};

/// What:
/// The package or crate name a manager route installs:
/// the declared package id,
/// else the name in the request's origin (`npm:wrangler` gives `wrangler`),
/// else the tool id.
/// Why:
/// The request names the package once,
/// so a plan entry need not repeat it in `packageId`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function packageName(tool: LockedTool): string
/// ```
pub fn package_name(tool: &LockedTool) -> String {
    return declared_package_name(&tool.declaration);
}

/// The package a declaration installs,
/// from its declaration alone (the plan decoder asks this before there is a lock entry):
/// `packageId`,
/// else the name in the request,
/// else the tool id.
pub fn declared_package_name(declaration: &Declaration) -> String {
    if let Some(package_id) = &declaration.package_id {
        return package_id.clone();
    }
    return the_name_a_row_installs(&declaration.id, &declaration.request.origin());
}

/// What:
/// The package a lock row installs,
/// from the two parts a lock's text carries without being decoded:
/// the row's id and its request.
/// Why:
/// A lock of another worktree may have been written by an older release whose entries this crate's decoder refuses,
/// and a reader that read such a lock as naming nothing would let a deletion take what it protects;
/// so the raw reader asks the same question here instead of a second rule of its own.
///
pub fn the_name_a_row_installs(
    id: &str,
    origin: &Origin,
) -> String {
    return match origin {
        Origin::Cargo(name)
        | Origin::Conda(name)
        | Origin::GoModule(name)
        | Origin::Npm(name)
        | Origin::Pipx(name) => name.clone(),
        _ => id.to_string(),
    };
}

/// What:
/// The installed version of one tool,
/// by its route,
/// or `None` when it is not installed.
/// Why:
/// Each route leaves its record somewhere different;
/// this is the one switch over them.
///
/// A question this command ended at its deadline,
/// and a `rustup-components` row that no question could answer,
/// are the failures here:
/// the route's answer would otherwise read as "the tool is not installed",
/// which is the state an install acts on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function observeTool(ctx: Context, tool: LockedTool): string | undefined  // throws when nothing could be read
/// ```
pub fn observe_tool(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<Option<String>, ToolchainError> {
    if ctx.scope.system_tools.contains_key(&tool.declaration.id) {
        return Ok(Some(tool.version.clone()));
    }
    match tool.declaration.route {
        Route::BinSourced => return observe_bin_sourced(ctx, tool),
        Route::CargoBinstall => return Ok(observe_cargo_binstall(ctx, tool)),
        // A build from a Git source is finished when its marker and the plan's own executables are there,
        // because `cargo install --root` makes the directory before it fetches anything.
        Route::CargoGit => return Ok(observe_cargo_git(ctx.scope, tool)),
        Route::Pnpm => return observe_pnpm(ctx, tool),
        Route::Uv => return observe_uv(ctx, tool),
        Route::GoInstall => return Ok(observe_go_install(ctx, tool)),
        Route::RustupToolchain => return observe_rustup_toolchain(ctx, tool),
        Route::AndroidSdk => return Ok(observe_android_sdk(ctx, tool)),
        // What: a release archive of this repository is the newest finished version,
        // as for a `monochromatic-` crate.
        // Why: its record is a version directory like the route below,
        // and the lock asks for the newest one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'archive': if (isPublishedArchive(tool)) return winningVersion(ctx.scope, tool); break;
        // ```
        Route::Archive if is_published_archive(tool) => {
            return Ok(winning_version(ctx.scope, tool));
        }
        Route::Archive => {
            return Ok(observe_version_directory(ctx, tool));
        }
        // What: a `deb` row leaves the version directory its package unpacked into.
        // Why: the completion marker and the installed program are the record `list` reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'deb': return observeVersionDirectory(ctx, tool);
        // ```
        Route::Deb => {
            return Ok(observe_version_directory(ctx, tool));
        }
        // What:
        // a `rustup-components` row is what the toolchain its channel names holds,
        // and it is present only when every declared part is there.
        // Why:
        // The row writes nothing of its own to the toolchain root,
        // so the version directory an archive install leaves is no record of it (issue 6789);
        // `rustup` is, and a row whose parts are all there is present rather than retried every run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'rustup-components': { const row = readAComponentsRow(ctx, tool); return row.missingParts.length === 0 ? row.toolchain : undefined; }
        // ```
        Route::RustupComponents => {
            // What: this row's reading,
            // or the failure of a question that could not be read.
            // Why: `install` acts on an absent row by running its step,
            // so a question nobody answered must not be read as that absence.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const row = readAComponentsRow(ctx, tool);  // throws the question's failure
            // ```
            let row: AComponentsRow = read_a_components_row(ctx, tool)?;
            if row.missing_parts.is_empty() {
                return Ok(row.toolchain);
            }
            return Ok(None);
        }
    }
}

/// What:
/// The text an observation of `tool` is compared against:
/// the rustup channel a `rustup-toolchain` or `rustup-components` row names,
/// else the locked version.
/// Why:
/// `rustup` reports its toolchains by channel plus host triple,
/// while every other route reports the version the lock pins;
/// a `rustup-components` row installs nothing of its own either,
/// so the channel it names is the identity `rustup` answers with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function comparedWithLock(tool: LockedTool): string
/// ```
pub fn compared_with_lock(tool: &LockedTool) -> &str {
    return match tool.declaration.route {
        Route::RustupToolchain | Route::RustupComponents => tool.rustup_channel(),
        _ => &tool.version,
    };
}

/// What:
/// Whether an installed version satisfies the lock:
/// equal for most tools,
/// equal or newer for a repository-published tool.
/// Why:
/// Older repository-published tools are never kept,
/// so a tree whose lock pins an older one runs the newer install and that is not drift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function satisfiesLock(tool: LockedTool, observed: string): boolean
/// ```
pub fn satisfies_lock(
    tool: &LockedTool,
    observed: &str,
) -> bool {
    if is_repository_published(tool) {
        return compare_versions(observed, &tool.version) != Ordering::Less;
    }
    return version_matches(observed, compared_with_lock(tool));
}

/// One line of the status report:
/// the tool,
/// the locked version,
/// the installed version (if any),
/// whether they match,
/// and the declared Rust parts a toolchain that is otherwise at its version lacks.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Observation {
    /// Tool id.
    pub id: String,
    /// The version the lock pins.
    pub locked: String,
    /// The installed version,
    /// or `None` when the tool is not installed.
    pub observed: Option<String>,
    /// Whether the installed version matches the locked one.
    pub in_sync: bool,
    /// What `install` would change although the version matches:
    /// one sentence per declared Rust component or target the toolchain lacks,
    /// or the failure that stopped `list` reading them.
    /// For a `rustup-components` row it is also the reason the row is not present when the toolchain itself is
    /// missing,
    /// and that sentence names the command which installs the toolchain.
    /// Empty for every other route,
    /// and for a toolchain that holds every declared part.
    pub missing_parts: Vec<String>,
    /// What `chromapm use --program` switched this tool to,
    /// when the tool's program link runs a build right now.
    pub build_run: Option<BuildRun>,
}

/// What:
/// Observes every tool that applies to this host,
/// in lock order.
/// Why:
/// A tool limited to another OS family would otherwise report permanent drift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function observeAll(ctx: Context, tools: LockedTool[]): Observation[]  // throws when a question ended
/// ```
pub fn observe_all(
    ctx: &Context,
    tools: &[LockedTool],
) -> Result<Vec<Observation>, ToolchainError> {
    let _listings = cache_the_manager_listings_for_this_run();
    let mut observations: Vec<Observation> = Vec::new();
    for tool in tools {
        if !applies_to_family(&tool.declaration.os, ctx.host.family) {
            continue;
        }
        // What:
        // the whole reading of a `rustup-components` row,
        // which `rustup` answers rather than the file system.
        // Why:
        // The row writes no version directory,
        // so its own line has to carry what the toolchain holds (`missing_parts`) beside whether the toolchain is
        // there at all (`observed`),
        // and both facts come from one question.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (tool.route === 'rustup-components') { const row = readAComponentsRow(ctx, tool); observations.push({...}); continue; }
        // ```
        if tool.declaration.route == Route::RustupComponents {
            let row: AComponentsRow = read_a_components_row(ctx, tool)?;
            let in_sync: bool = match row.toolchain.as_deref() {
                Some(found) => satisfies_lock(tool, found) && row.missing_parts.is_empty(),
                None => false,
            };
            observations.push(Observation {
                id: tool.declaration.id.clone(),
                locked: tool.version.clone(),
                observed: row.toolchain,
                in_sync,
                missing_parts: row.missing_parts,
                build_run: what_a_tool_runs_from(ctx.scope, tool),
            });
            continue;
        }
        // What:
        // this tool's installed version, or the failure of a `rustup` question this command ended.
        // Why:
        // A report that named such a tool `absent` would state a fact nobody observed,
        // so the whole observation stops with the question's own sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const observed = observeTool(ctx, tool);  // throws the deadline failure
        // ```
        if tool.declaration.route == Route::Uv {
            super::install_managers::recover_leftover_uv_backups(ctx, tool)?;
        }
        let observed: Option<String> = observe_tool(ctx, tool)?;
        let in_sync: bool = match observed.as_deref() {
            Some(version) => satisfies_lock(tool, version),
            None => false,
        };
        observations.push(Observation {
            id: tool.declaration.id.clone(),
            locked: tool.version.clone(),
            observed,
            in_sync,
            missing_parts: Vec::new(),
            build_run: what_a_tool_runs_from(ctx.scope, tool),
        });
    }
    return Ok(observations);
}

/// What:
/// The text `list` prints:
/// one line per tool (`ok` or `drift`) and a summary line.
/// Why:
/// Same wording as the TypeScript command,
/// so scripts reading it keep working.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function formatStatus(observations: Observation[]): string
/// ```
pub fn format_status(observations: &[Observation]) -> String {
    let mut text: String = String::new();
    for observation in observations {
        if observation.in_sync {
            let build_suffix: String = match &observation.build_run {
                Some(run) => format!("  ({})", run.sentence()),
                None => String::new(),
            };
            text.push_str(&format!(
                "ok      {}  {}{build_suffix}\n",
                observation.id, observation.locked
            ));
        } else if observation.missing_parts.is_empty() {
            let build_suffix: String = match &observation.build_run {
                Some(run) => format!("  ({})", run.sentence()),
                None => String::new(),
            };
            text.push_str(&format!(
                "drift   {}  locked={}  observed={}{build_suffix}\n",
                observation.id,
                observation.locked,
                observation.observed.as_deref().unwrap_or("(absent)")
            ));
        } else {
            // What: a drift line for a toolchain that is at its version and lacks a declared part,
            // naming each part `install` would add.
            // Why: the version alone said `ok` while the toolchain was missing what the lock asks for,
            // and a person needs the names, not only the fact.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // text += `drift   ${id}  locked=${locked}  observed=${observed}  (${missingParts.join(', ')})\n`;
            // ```
            text.push_str(&format!(
                "drift   {}  locked={}  observed={}  ({})\n",
                observation.id,
                observation.locked,
                observation.observed.as_deref().unwrap_or("(absent)"),
                observation.missing_parts.join(", ")
            ));
        }
    }
    let mut drifted: usize = 0;
    for observation in observations {
        if !observation.in_sync {
            drifted += 1;
        }
    }
    if drifted == 0 {
        text.push_str(&format!(
            "chromapm list: {} in sync with chromapm.lock.json\n",
            counted_tools(observations.len())
        ));
    } else {
        text.push_str(&format!(
            "chromapm list: {drifted} of {} drifted from chromapm.lock.json\n",
            counted_tools(observations.len())
        ));
    }
    return text;
}
