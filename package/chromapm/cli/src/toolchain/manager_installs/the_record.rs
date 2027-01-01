//! What:
//! The record of what this tool installed for a row through a package manager,
//! the installs a later install of the same row superseded,
//! and the write one successful install makes to it.
//! Why:
//! A manager keeps its own listing,
//! and that listing cannot say whether this tool or a person installed a package:
//! `pnpm list --global` names `@github/copilot` whatever put it there.
//! So the tool writes down what it asked a manager to install,
//! with the row it was for and the version it saw come back,
//! and a later run removes only what that record names.
//! A row that moves to another route,
//! package or rustup channel leaves the install it had;
//! that install is kept under `superseded` so a later run still knows it made it,
//! which is what lets it be removed once the row's new install succeeded.
//! A new worktree starts as a snapshot of the checkout it was made from,
//! `.cache` included,
//! so every entry says which scope recorded it,
//! and a run judges another scope's worktree record as well as its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Manager = 'pnpm' | 'uv' | 'rustup' | 'bin';
//! type Entry = { id: string; scope: string; route: string; manager: Manager; package: string; version: string; programs: string[] };
//! type Record = { installs: Map<string, Entry>; superseded: Entry[] };
//! type HeldRecord = { file: string; root: string; record: Record };
//! export function recordAnInstall(ctx: Context, tool: LockedTool): void;  // throws
//! export function heldRecords(ctx: Context): HeldRecord[];  // throws
//! ```

/// The file name of the record,
/// inside the scope's launcher directory,
/// beside `.postinstall-links.json`.
pub(super) const RECORD_FILE_NAME: &str = ".manager-installs.json";

/// The JSON key holding the installs the current rows asked for,
/// as an object of tool id to entry.
pub(super) const INSTALLS_KEY: &str = "installs";

/// The JSON key holding the installs a later install of the same row superseded,
/// as a list of entries.
pub(super) const SUPERSEDED_KEY: &str = "superseded";

/// The record of every checkout of this repository.
mod the_records_a_run_judges;
/// What the record's text is read and written through,
/// and the records one run judges.
mod the_text_of_the_file;

/// Re-exports the records one run judges.
pub use self::the_records_a_run_judges::{
    held_records,
    held_records_and_evidence,
    held_records_for_retirement,
};
/// Re-exports the text reader and writer,
/// and the warning an unreadable record earns.
pub use self::the_text_of_the_file::{
    read_record,
    the_unreadable_record_sentence,
    write_record,
    write_record_at,
};

/// Imports the sorted map the entries are held in.
use std::collections::BTreeMap;
/// Imports `fs` from `std`,
/// for the physical spelling of a scope root.
use std::fs;
/// Imports what this file uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `Context` from `super::context`.
use super::super::context::Context;
/// Imports `ToolchainError` from `super::error`.
use super::super::error::ToolchainError;
/// Imports `LockedTool` and the text an observation is compared against.
use super::super::model::LockedTool;
/// Imports the route a row installs by.
use super::super::model::Route;
/// Imports `compared_with_lock` from `super::observe`.
use super::super::observe::compared_with_lock;
/// Imports `package_name` from `super::observe`.
use super::super::observe::package_name;

/// What:
/// The program that installed a payload this tool asked for:
/// `pnpm`,
/// `uv`,
/// `rustup`,
/// or the `bin` CLI.
/// Why:
/// Each one removes what it installed with a command of its own,
/// and the word in the record is what a later run reads to choose that command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Manager = 'pnpm' | 'uv' | 'rustup' | 'bin';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Manager {
    /// `pnpm add --global`,
    /// removed with `pnpm remove --global`.
    Pnpm,
    /// `uv tool install`,
    /// removed with `uv tool uninstall`.
    Uv,
    /// `rustup toolchain install`,
    /// removed with `rustup toolchain uninstall`.
    Rustup,
    /// `bin install`,
    /// removed with `bin remove`.
    Bin,
}

/// Every manager with its spelling in the record,
/// in declaration order;
/// `Manager::parse` and `Manager::as_str` read this one table.
pub const MANAGER_NAMES: [(Manager, &str); 4] = [
    (Manager::Pnpm, "pnpm"),
    (Manager::Uv, "uv"),
    (Manager::Rustup, "rustup"),
    (Manager::Bin, "bin"),
];

/// The methods of `Manager`.
impl Manager {
    /// The spelling the record holds (`"pnpm"`).
    pub fn as_str(self) -> &'static str {
        for (manager, name) in MANAGER_NAMES {
            if manager == self {
                return name;
            }
        }
        // Every variant is in the table; the test `every_manager_has_a_name` proves it.
        return "unknown";
    }

    /// The manager spelled `text`,
    /// or `None` for an unknown spelling.
    pub fn parse(text: &str) -> Option<Manager> {
        for (manager, name) in MANAGER_NAMES {
            if name == text {
                return Some(manager);
            }
        }
        return None;
    }

    /// What:
    /// The manager whose installs a route leaves behind,
    /// or `None` for a route whose payload is a directory under the toolchain root.
    /// Why:
    /// The routes that install through a manager are the ones whose payload lies outside the toolchain
    /// root (a pnpm store,
    /// a uv tool environment,
    /// a rustup toolchain,
    /// the `bin` CLI's folder within it),
    /// so they are the ones this record has to answer for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function managerOfRoute(route: Route): Manager | undefined
    /// ```
    pub fn of_route(route: Route) -> Option<Manager> {
        return match route {
            Route::Pnpm => Some(Manager::Pnpm),
            Route::Uv => Some(Manager::Uv),
            Route::RustupToolchain => Some(Manager::Rustup),
            Route::BinSourced => Some(Manager::Bin),
            _ => None,
        };
    }

    /// What:
    /// The payload as a person reads it:
    /// `pnpm package`,
    /// `uv tool`,
    /// `rustup toolchain`,
    /// `bin program`.
    /// Why:
    /// Every sentence about one says which kind of thing left,
    /// because `pnpm` removes a package while `uv` removes a tool and the two are not the same unit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function what(manager: Manager): string
    /// ```
    pub fn what(self) -> &'static str {
        return match self {
            Manager::Pnpm => "pnpm package",
            Manager::Uv => "uv tool",
            Manager::Rustup => "rustup toolchain",
            Manager::Bin => "bin program",
        };
    }

    /// What:
    /// The program this manager is run as,
    /// which is also the name the toolchain looks for it under.
    /// Why:
    /// The removal needs the manager itself,
    /// and the route that installed with it names it the same way.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function program(manager: Manager): string
    /// ```
    pub fn program(self) -> &'static str {
        return match self {
            Manager::Pnpm => "pnpm",
            Manager::Uv => "uv",
            Manager::Rustup => "rustup",
            Manager::Bin => "bin",
        };
    }
}

/// What:
/// One install this tool made for a row through a manager:
/// which row,
/// which scope's lock asked for it,
/// what the manager calls the thing,
/// the version this tool saw come back,
/// and the programs the row declared.
/// Why:
/// The version is what tells this tool's install from a later one a person made:
/// a manager that lists the package at another version is not holding what this record describes,
/// so the record's entry is left alone and named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Entry = { id: string; scope: string; route: string; manager: Manager; package: string; version: string; programs: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Entry {
    /// The tool id whose row asked for the install.
    pub id: String,
    /// The scope root whose lock held that row when this tool installed it.
    pub scope: String,
    /// The route the row installed by,
    /// which the removal compares with the row's route when the row is still there.
    pub route: Route,
    /// The program that installed it.
    pub manager: Manager,
    /// What the manager calls the thing:
    /// a pnpm package name,
    /// a uv package name,
    /// a rustup channel,
    /// or (for `bin`) nothing.
    pub package: String,
    /// The version the lock pinned,
    /// and the text a rustup row's channel is,
    /// which is what this tool saw satisfied on the way out.
    pub version: String,
    /// The declared programs the manager installed,
    /// which is what `bin remove` takes one at a time
    /// and what tells a program an entry covers from one no record names.
    pub programs: Vec<String>,
}

/// What:
/// Whether another entry names the same install this one does:
/// the same manager holding the same package,
/// and (for the `bin` CLI) the same programs.
/// Why:
/// A row that only moves its version has not changed what the manager installs,
/// so its entry is replaced in place;
/// a row that moves its route,
/// package or channel asks for an install of its own,
/// and the one it had is superseded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theSameInstall(a: Entry, b: Entry): boolean
/// ```
pub fn the_same_install(
    a: &Entry,
    b: &Entry,
) -> bool {
    return a.manager == b.manager && a.package == b.package && a.programs == b.programs;
}

/// What:
/// Every record of one scope:
/// the installs the rows of its lock asked for,
/// and the installs a later install of the same row superseded.
/// Why:
/// One map cannot hold both,
/// because a row has one install at a time and the entry that install replaces must survive the write,
/// or the install it names is never removed by anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Record = { installs: Map<string, Entry>; superseded: Entry[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Record {
    /// One entry per row this tool installed for,
    /// keyed by tool id.
    pub installs: BTreeMap<String, Entry>,
    /// The installs a later install of the same row replaced,
    /// in the order they were replaced.
    pub superseded: Vec<Entry>,
}

/// What:
/// One record file a run reads,
/// the scope root that owns it,
/// and its text read as a record.
/// Why:
/// What a manager installed is one install for the whole account,
/// so a checkout sees the install a worktree recorded only by reading that worktree's record;
/// the file has to travel with the record so a removal can be written where the entry lives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HeldRecord = { file: string; root: string; record: Record };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HeldRecord {
    /// The record file,
    /// as this run read it.
    pub file: PathBuf,
    /// The scope root the file belongs to.
    pub root: PathBuf,
    /// What the file holds.
    pub record: Record,
}

/// The record file of a scope.
pub fn record_file(ctx: &Context) -> PathBuf {
    return ctx.scope.launcher_dir.join(RECORD_FILE_NAME);
}

/// What:
/// The record file of a repository worktree,
/// from this scope's own launcher directory:
/// the same relative path under that worktree's root.
/// Why:
/// A worktree is a checkout of the same repository,
/// so its record sits where this scope's does;
/// a scope whose launcher directory is outside its root (the machine-wide one) has no such file to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordFileUnder(ctx: Context, root: string): string | undefined
/// ```
pub(super) fn record_file_under(
    ctx: &Context,
    root: &Path,
) -> Option<PathBuf> {
    let suffix: &Path = ctx.scope.launcher_dir.strip_prefix(&ctx.scope.root).ok()?;
    return Some(root.join(suffix).join(RECORD_FILE_NAME));
}

/// What:
/// The root a path names with every symbolic link resolved,
/// or the path as it is spelled when it cannot be resolved.
/// Why:
/// The same checkout reached through a symbolic link is one scope,
/// and a record that judged it by the spelling would call its own entries another scope's
/// and erase them on the next write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function physicalPath(path: string): string
/// ```
pub fn physical_path(path: &Path) -> PathBuf {
    return fs::canonicalize(path).unwrap_or_else(|_| return path.to_path_buf());
}

/// What:
/// Whether a record's `scope` text names this scope.
/// Why:
/// A record written before this rule holds the spelling the run was started with,
/// which may be the symbolic link's,
/// so the two spellings are compared with every link resolved rather than as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thisScope(scopeText: string, root: string): boolean
/// ```
pub fn this_scope(
    scope_text: &str,
    root: &Path,
) -> bool {
    if scope_text == root.to_string_lossy() {
        return true;
    }
    return physical_path(Path::new(scope_text)) == physical_path(root);
}
/// What:
/// The entry an install of `tool` records,
/// or `None` for a route whose payload this record does not cover.
/// Why:
/// The entry is built from the row and the lock alone,
/// so it names the same row and version every run of the same lock would.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theEntryOf(ctx: Context, tool: LockedTool): Entry | undefined
/// ```
pub fn the_entry_of(
    ctx: &Context,
    tool: &LockedTool,
) -> Option<Entry> {
    let manager: Manager = Manager::of_route(tool.declaration.route)?;
    // The channel of a rustup row and the version of every other row, which is the text the lock compares an
    // install against.
    let version: String = compared_with_lock(tool).to_string();
    let package: String = match manager {
        // `bin remove` takes one program at a time, so a bin-sourced entry names no package.
        Manager::Bin => String::new(),
        Manager::Rustup => version.clone(),
        Manager::Pnpm | Manager::Uv => package_name(tool),
    };
    // What: the programs the row declared that the manager itself installed,
    //  one per bin, with a declared alias left out.
    // Why: an alias is a link inside the exposure folder, not a program the manager placed,
    //  and the names are what tells a program an entry covers from one no record names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const programs = tool.declaration.bins.filter((name) => !(name in aliases));
    // ```
    let mut programs: Vec<String> = Vec::new();
    let aliases: Vec<(String, String)> = tool
        .declaration
        .options
        .bin_aliases
        .clone()
        .unwrap_or_default();
    for name in &tool.declaration.bins {
        let is_alias: bool = aliases.iter().any(|(alias, _)| return alias == name);
        if !is_alias {
            programs.push(name.clone());
        }
    }
    return Some(Entry {
        id: tool.declaration.id.clone(),
        scope: physical_path(&ctx.scope.root).to_string_lossy().to_string(),
        route: tool.declaration.route,
        manager,
        package,
        version,
        programs,
    });
}

/// What:
/// Records the install this run just made of `tool` through its manager.
/// Why:
/// Only the run that itself started the manager records the install,
/// so a package that was already at its locked version,
/// installed by a person or by an earlier release,
/// is never recorded as this tool's and is never removed later.
/// An entry the new install replaces is kept under `superseded`,
/// because the install it names is still on the machine and only this file can say the tool made it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function recordAnInstall(ctx: Context, tool: LockedTool): void  // throws
/// ```
pub fn record_an_install(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<(), ToolchainError> {
    let Some(entry): Option<Entry> = the_entry_of(ctx, tool) else {
        return Ok(());
    };
    let file: PathBuf = record_file(ctx);
    let (mut record, unreadable): (Record, Option<String>) = read_record(ctx.scope.kind, &file);
    if let Some(warning) = unreadable {
        return Err(ToolchainError::failure(warning));
    }
    if let Some(old) = record.installs.get(&entry.id).cloned()
        && !the_same_install(&old, &entry)
        && !record
            .superseded
            .iter()
            .any(|kept| return kept.id == old.id && the_same_install(kept, &old))
    {
        record.superseded.push(old);
    }
    record.installs.insert(entry.id.clone(), entry);
    return write_record(ctx, &record);
}
