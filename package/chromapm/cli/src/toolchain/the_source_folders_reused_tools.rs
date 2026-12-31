//! What:
//! The locked tools whose programs a source folder's launcher and link records name,
//! so an install into another folder reuses them instead of installing them again.
//! Why:
//! `chromapm install --reuse-from <source>` must find a tool that only the source folder's own records know,
//! but only when a record's version is the locked one and its program is still there.
//! The folder is only a place with links and launcher records,
//! never a worktree or a Git checkout to chromapm.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function programsReusedFromSource(ctx: Context, alreadyReused: string[]): Map<string, Map<string, string>>;
//! ```

/// Imports `BTreeMap` from `std::collections`,
/// the sorted map that holds the found programs.
use std::collections::BTreeMap;
/// Imports the file-system module that reads links and launcher records.
use std::fs;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the bundle of seams the install decision receives.
use super::context::Context;
/// Imports the launcher record type a source folder holds.
use super::launcher::LaunchRecord;
/// Imports the launcher record reader and the suffix beside a launcher.
use super::launcher::{
    RECORD_SUFFIX,
    parse_record,
    record_path,
};
/// Imports the lock-pin reader and the program a launcher runs.
use super::launcher_current_link::{
    locked_version,
    program_to_run,
    version_that_runs,
};
/// Imports the OS filter for a plan row.
use super::layout::applies_to_family;
/// Imports the directory-name rule that checks an id or version as one path segment.
use super::layout::install_dir_name;
/// Imports the executable-file check for a found program.
use super::layout::is_executable;
/// Imports the locked tool and its route.
use super::model::{
    LockedTool,
    Route,
};
/// Imports the comparison with the lock and the package name of a row.
use super::observe::{
    compared_with_lock,
    package_name,
};
/// Imports the version comparison that accepts a prefixed or suffixed version text.
use super::parse_output::version_matches;
/// Imports the scope with the source folder's own paths.
use super::scope::{
    Scope,
    repo_scope,
};
/// Imports the order the lock's tools are visited in.
use super::sync::sync_order;
/// Imports the primary name an alias in the plan points at.
use super::system_packages::primary;
/// Imports the question whether this scope's own store already holds the locked copy.
use super::the_accounts_installed_tools::a_finished_copy_holds_the_lock;
/// Imports the reuse result of the account's default toolchain.
use super::the_accounts_installed_tools::{
    ReusedAccount,
    the_accounts_reused_tools,
};
/// Imports the scope that may be extended with the source folder's programs.
use std::borrow::Cow;

/// What:
/// The source folder's records read once for the whole run:
/// its lock text,
/// its launcher records by launcher name,
/// its launcher folder and its exposure folder.
/// Why:
/// Every locked row asks the same source folder,
/// so its small folders are read once.
struct SourceRecords {
    /// The source checkout's lock file text,
    /// when it can be read.
    lock_text: Option<String>,
    /// The source folder's launcher records,
    /// keyed by the launcher's file name (the bin name).
    launchers: BTreeMap<String, LaunchRecord>,
    /// The source folder's launcher directory.
    launcher_dir: PathBuf,
    /// The source folder's exposure directory.
    exposure_dir: PathBuf,
}

/// What:
/// Whether two folders name the same directory,
/// comparing resolved paths when the text spellings differ.
/// Why:
/// A source folder can be reached through a symlink,
/// while the links inside it carry either spelling.
fn same_folder(
    first: &Path,
    second: &Path,
) -> bool {
    if first == second {
        return true;
    }
    let (Ok(left), Ok(right)) = (fs::canonicalize(first), fs::canonicalize(second)) else {
        return false;
    };
    return left == right;
}

/// What:
/// Reads the source folder's lock,
/// launcher records and link folders,
/// or `None` when the folder cannot be read as a checkout.
/// Why:
/// A source folder that holds nothing usable is not an error;
/// the caller installs the locked tools normally.
fn read_source_records(
    ctx: &Context,
    source: &Path,
) -> Option<SourceRecords> {
    let source_scope: Scope = repo_scope(source, ctx.env).ok()?;
    let lock_text: Option<String> = fs::read_to_string(&source_scope.lock_file).ok();
    let mut launchers: BTreeMap<String, LaunchRecord> = BTreeMap::new();
    if let Ok(entries) = fs::read_dir(&source_scope.launcher_dir) {
        for entry in entries.flatten() {
            let name: String = entry.file_name().to_string_lossy().to_string();
            let Some(bin) = name.strip_suffix(RECORD_SUFFIX) else {
                continue;
            };
            let Ok(text) = fs::read_to_string(entry.path()) else {
                continue;
            };
            if let Some(record) = parse_record(&text) {
                launchers.insert(bin.to_string(), record);
            }
        }
    }
    return Some(SourceRecords {
        lock_text,
        launchers,
        launcher_dir: source_scope.launcher_dir,
        exposure_dir: source_scope.exposure_dir,
    });
}

/// What:
/// The version in the install path of a tool's program,
/// or `None` when its route's path does not carry one.
/// Why:
/// An archive,
/// deb,
/// go or cargo-binstall program lives below `<install dir>/<version>/...`,
/// so a source record pointing at another version's folder is not the locked one.
fn version_in_install_path(
    path: &Path,
    tool: &LockedTool,
) -> Option<String> {
    let directory_name: String = match tool.declaration.route {
        Route::CargoBinstall => install_dir_name(&package_name(tool)),
        _ => install_dir_name(&tool.declaration.id),
    };
    let parts: Vec<&str> = path
        .components()
        .filter_map(|component| return component.as_os_str().to_str())
        .collect();
    for index in (0..parts.len()).rev() {
        if parts[index] != directory_name {
            continue;
        }
        if tool.declaration.route == Route::CargoBinstall
            && (index == 0 || parts[index - 1] != "cargo")
        {
            continue;
        }
        let Some(version) = parts.get(index + 1) else {
            continue;
        };
        return Some((*version).to_string());
    }
    return None;
}

/// What:
/// Whether a source record's version is the locked one,
/// requiring at least one version to be known.
/// Why:
/// A record is never used by its name alone:
/// its lock row and the version its program path names must both agree with the lock.
fn version_is_locked(
    tool: &LockedTool,
    lock_text: Option<&str>,
    observed: Option<String>,
) -> bool {
    let expected: &str = compared_with_lock(tool);
    let mut known: bool = false;
    if let Some(text) = lock_text
        && let Some(pinned) = locked_version(text, &tool.declaration.id)
    {
        known = true;
        if !version_matches(&pinned, expected) {
            return false;
        }
    }
    if let Some(version) = observed {
        known = true;
        if !version_matches(&version, expected) {
            return false;
        }
    }
    return known;
}

/// What:
/// The program a source launcher record names,
/// when its tool id,
/// its version and its program are the locked ones.
/// Why:
/// A launcher record can outlive its version and its real program,
/// so both are checked before the record is used.
fn program_from_launcher(
    tool: &LockedTool,
    record: &LaunchRecord,
    lock_text: Option<&str>,
) -> Option<PathBuf> {
    if record.tool_id != tool.declaration.id {
        return None;
    }
    let program: PathBuf = program_to_run(&record.real);
    if !is_executable(&program) {
        return None;
    }
    let observed: Option<String> = version_that_runs(&record.real)
        .or_else(|| return version_in_install_path(&record.real, tool));
    if !version_is_locked(tool, lock_text, observed) {
        return None;
    }
    return Some(program);
}

/// What:
/// The target of a symbolic link,
/// resolved beside the link when its text is relative.
/// Why:
/// The exposure links the installer writes carry absolute targets,
/// while a fixture may write a relative one.
fn link_target(link: &Path) -> Option<PathBuf> {
    let target: PathBuf = fs::read_link(link).ok()?;
    if target.is_absolute() {
        return Some(target);
    }
    return Some(link.parent()?.join(target));
}

/// What:
/// The program a source exposure link names,
/// whether it points at a launcher record or at a real program,
/// when its version and program are the locked ones.
/// Why:
/// A source link can name a launcher or a program directly,
/// and both must prove the locked version and an existing program.
fn program_from_link(
    records: &SourceRecords,
    tool: &LockedTool,
    name: &str,
) -> Option<PathBuf> {
    let link: PathBuf = records.exposure_dir.join(name);
    let target: PathBuf = link_target(&link)?;
    if target
        .parent()
        .is_some_and(|parent| return same_folder(parent, &records.launcher_dir))
    {
        let text: String = fs::read_to_string(record_path(&target)).ok()?;
        let record: LaunchRecord = parse_record(&text)?;
        return program_from_launcher(tool, &record, records.lock_text.as_deref());
    }
    if !is_executable(&target) {
        return None;
    }
    let observed: Option<String> = version_that_runs(&target).or_else(|| {
        return version_in_install_path(&target, tool).or_else(|| {
            return records
                .lock_text
                .as_deref()
                .and_then(|text| return locked_version(text, &tool.declaration.id));
        });
    });
    if !version_is_locked(tool, records.lock_text.as_deref(), observed) {
        return None;
    }
    return Some(target);
}

/// What:
/// The program a source link or launcher record names for one bin of `tool`.
/// Why:
/// A source folder's copy can be known by its exposure link or by its launcher record alone.
fn source_program_for(
    records: &SourceRecords,
    tool: &LockedTool,
    name: &str,
) -> Option<PathBuf> {
    if let Some(program) = program_from_link(records, tool, name) {
        return Some(program);
    }
    if let Some(record) = records.launchers.get(name) {
        return program_from_launcher(tool, record, records.lock_text.as_deref());
    }
    return None;
}

/// What:
/// The account's reused tools and the source folder's reused programs for one install,
/// extending `selected_scope` with the found programs.
/// Why:
/// `sync_tools` asks this once,
/// so the source folder's records are read only when `--reuse-from` named a folder,
/// and the account's default toolchain keeps its own rule.
pub(super) fn reuse_before_install(
    supplied: &Context,
    selected_scope: &mut Cow<Scope>,
    full: bool,
) -> Option<ReusedAccount> {
    if !full {
        return None;
    }
    let (account, programs) = {
        let base_ctx = Context {
            scope: selected_scope,
            env: supplied.env,
            runner: supplied.runner,
            http: supplied.http,
            host: supplied.host,
            tools: supplied.tools,
        };
        let account: Option<ReusedAccount> = the_accounts_reused_tools(&base_ctx);
        let programs: BTreeMap<String, BTreeMap<String, PathBuf>> =
            if supplied.scope.reuse_from.is_some() {
                let mut excluded: Vec<String> = Vec::new();
                if let Some(found) = &account {
                    excluded.extend(found.ids.iter().cloned());
                }
                programs_reused_from_source(&base_ctx, &excluded)
            } else {
                BTreeMap::new()
            };
        (account, programs)
    };
    if !programs.is_empty() {
        selected_scope.to_mut().reused_programs = programs;
    }
    return account;
}

/// What:
/// The programs of every locked tool that the source folder's records prove at the locked version,
/// by tool id and declared bin name.
/// Why:
/// `install` skips installing those rows and links them to the source folder's programs,
/// so a tool only that folder knows is reused without a download.
pub(super) fn programs_reused_from_source(
    ctx: &Context,
    already_reused: &[String],
) -> BTreeMap<String, BTreeMap<String, PathBuf>> {
    let mut reused: BTreeMap<String, BTreeMap<String, PathBuf>> = BTreeMap::new();
    let Some(source) = ctx.scope.reuse_from.as_deref() else {
        return reused;
    };
    let Some(records) = read_source_records(ctx, source) else {
        return reused;
    };
    for tool in sync_order(ctx.tools) {
        if !applies_to_family(&tool.declaration.os, ctx.host.family) {
            continue;
        }
        if ctx.scope.system_tools.contains_key(&tool.declaration.id)
            || already_reused.contains(&tool.declaration.id)
            || tool.declaration.route == Route::RustupComponents
            || tool.declaration.bins.is_empty()
        {
            continue;
        }
        if a_finished_copy_holds_the_lock(ctx, tool) {
            continue;
        }
        let mut programs: BTreeMap<String, PathBuf> = BTreeMap::new();
        let mut every_bin_found: bool = true;
        for name in &tool.declaration.bins {
            let primary_name: &str = primary(tool, name);
            let program: PathBuf = match programs.get(primary_name) {
                Some(found) => found.clone(),
                None => match source_program_for(&records, tool, primary_name) {
                    Some(found) => found,
                    None => {
                        every_bin_found = false;
                        break;
                    }
                },
            };
            programs.insert(primary_name.to_string(), program.clone());
            programs.insert(name.clone(), program);
        }
        if every_bin_found {
            reused.insert(tool.declaration.id.clone(), programs);
        }
    }
    return reused;
}
