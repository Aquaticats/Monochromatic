//! What:
//! The record of what this tool installed for a row through a package manager,
//! and the write one successful install makes to it.
//! Why:
//! A manager keeps its own listing,
//! and that listing cannot say whether this tool or a person installed a package:
//! `pnpm list --global` names `@github/copilot` whatever put it there.
//! So the tool writes down what it asked a manager to install,
//! with the row it was for and the version it saw come back,
//! and a later run removes only what that record names.
//! A new worktree starts as a snapshot of the checkout it was made from,
//! `.cache` included,
//! so every entry says which scope recorded it and a run acts only on its own scope's entries.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Manager = 'pnpm' | 'uv' | 'rustup' | 'bin';
//! type Entry = { id: string; scope: string; route: string; manager: Manager; package: string; version: string; programs: string[] };
//! type Record = Map<string, Entry>;
//! export function recordAnInstall(ctx: Context, tool: LockedTool): void;  // throws
//! ```

/// The file name of the record,
/// inside the scope's launcher directory,
/// beside `.postinstall-links.json`.
const RECORD_FILE_NAME: &str = ".manager-installs.json";

/// The JSON key holding the entries,
/// as an object of tool id to entry.
const INSTALLS_KEY: &str = "installs";

/// Imports the sorted map the entries are held in.
use std::collections::BTreeMap;
/// Imports `fs` from `std`.
use std::fs;
/// Imports `ErrorKind` from `std::io`,
/// which tells "nothing is recorded yet" from "the record cannot be read".
use std::io::ErrorKind;
/// Imports what this file uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `Map` and `Value` from `serde_json`.
use serde_json::{
    Map,
    Value,
};

/// Imports `Context` from `super::context`.
use super::super::context::Context;
/// Imports `ToolchainError` from `super::error`.
use super::super::error::ToolchainError;
/// Imports the route a row installs by.
use super::super::model::Route;
/// Imports `LockedTool` and the text an observation is compared against.
use super::super::model::LockedTool;
/// Imports `compared_with_lock` from `super::observe`.
use super::super::observe::compared_with_lock;
/// Imports `package_name` from `super::observe`.
use super::super::observe::package_name;
/// Imports `write_atomically` from `super::publish`.
use super::super::publish::write_atomically;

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
            Route::MpmPnpm => Some(Manager::Pnpm),
            Route::MpmUvx => Some(Manager::Uv),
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

/// Every recorded install of one scope,
/// keyed by tool id.
pub type Record = BTreeMap<String, Entry>;

/// The record file of a scope.
pub fn record_file(ctx: &Context) -> PathBuf {
    return ctx.scope.launcher_dir.join(RECORD_FILE_NAME);
}

/// What:
/// The recorded installs,
/// and a warning when the record exists but cannot be read,
/// in which case nothing is retired this run.
/// Why:
/// A missing record means this tool has recorded no install in this scope,
/// which is the state before this release;
/// an unreadable one is a fault a person has to see,
/// and reading it as empty would make every recorded install invisible.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRecord(file: string): [Record, string | undefined]
/// ```
pub fn read_record(file: &Path) -> (Record, Option<String>) {
    let text: String = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return (Record::new(), None);
        }
        Err(error) => {
            return (
                Record::new(),
                Some(format!(
                    "cannot read {}, so no manager install is retired: {error}",
                    file.display()
                )),
            );
        }
    };
    return decode_record(&text, file);
}

/// What:
/// The recorded installs the JSON text holds,
/// and the warning a text that is not a record of them earns.
/// Why:
/// The text comes from a file this tool writes,
/// so a text that is not that record means someone edited it,
/// and no entry of it can be trusted to name an install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeRecord(text: string, file: string): [Record, string | undefined]
/// ```
fn decode_record(
    text: &str,
    file: &Path,
) -> (Record, Option<String>) {
    let mut record: Record = Record::new();
    let parsed: Option<Value> = serde_json::from_str(text).ok();
    let held: Option<&Map<String, Value>> = parsed
        .as_ref()
        .and_then(|value| return value.get(INSTALLS_KEY))
        .and_then(Value::as_object);
    let Some(entries) = held else {
        return (
            record,
            Some(format!(
                "{} is not a record of manager installs, so no manager install is retired",
                file.display()
            )),
        );
    };
    for (id, value) in entries {
        if let Some(entry) = decode_entry(id, value) {
            record.insert(id.clone(), entry);
        }
    }
    return (record, None);
}

/// What:
/// One entry read from its JSON object,
/// or `None` for an object this tool cannot read as one.
/// Why:
/// An entry that cannot be read names no install,
/// and a removal made on a guessed manager or package would touch something this tool cannot show it installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeEntry(id: string, value: unknown): Entry | undefined
/// ```
fn decode_entry(
    id: &str,
    value: &Value,
) -> Option<Entry> {
    let object: &Map<String, Value> = value.as_object()?;
    let text = |key: &str| return object.get(key).and_then(Value::as_str).map(str::to_string);
    let scope: String = text("scope")?;
    let route: Route = Route::parse(&text("route")?)?;
    let manager: Manager = Manager::parse(&text("manager")?)?;
    let version: String = text("version")?;
    let package: String = text("package").unwrap_or_default();
    let mut programs: Vec<String> = Vec::new();
    for program in object
        .get("programs")
        .and_then(Value::as_array)
        .unwrap_or(&Vec::new())
    {
        if let Some(name) = program.as_str() {
            programs.push(name.to_string());
        }
    }
    return Some(Entry {
        id: id.to_string(),
        scope,
        route,
        manager,
        package,
        version,
        programs,
    });
}

/// What:
/// The record as the JSON text this tool publishes.
/// Why:
/// The file is read by people as well as by this tool,
/// so it is pretty-printed,
/// and its keys are written in one fixed order so a diff reads as a change of entries and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderRecord(record: Record): string  // throws
/// ```
fn render_record(record: &Record) -> Result<String, ToolchainError> {
    let mut entries: Map<String, Value> = Map::new();
    for (id, entry) in record {
        let mut object: Map<String, Value> = Map::new();
        object.insert("scope".to_string(), Value::String(entry.scope.clone()));
        object.insert(
            "route".to_string(),
            Value::String(entry.route.as_str().to_string()),
        );
        object.insert(
            "manager".to_string(),
            Value::String(entry.manager.as_str().to_string()),
        );
        object.insert("package".to_string(), Value::String(entry.package.clone()));
        object.insert("version".to_string(), Value::String(entry.version.clone()));
        let mut programs: Vec<Value> = Vec::new();
        for program in &entry.programs {
            programs.push(Value::String(program.clone()));
        }
        object.insert("programs".to_string(), Value::Array(programs));
        entries.insert(id.clone(), Value::Object(object));
    }
    let mut root: Map<String, Value> = Map::new();
    root.insert(INSTALLS_KEY.to_string(), Value::Object(entries));
    return match serde_json::to_string_pretty(&Value::Object(root)) {
        Ok(text) => Ok(format!("{text}\n")),
        Err(error) => Err(ToolchainError::failure(format!(
            "cannot render the record of manager installs: {error}"
        ))),
    };
}

/// What:
/// Publishes `record` as this scope's record.
/// Why:
/// A reader sees the old record or the new one,
/// never half of each,
/// and a scope whose launcher directory does not exist yet gets it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeRecord(ctx: Context, record: Record): void  // throws
/// ```
pub fn write_record(
    ctx: &Context,
    record: &Record,
) -> Result<(), ToolchainError> {
    let file: PathBuf = record_file(ctx);
    let text: String = render_record(record)?;
    if let Some(parent) = file.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        return Err(ToolchainError::failure(format!(
            "cannot create {}: {error}",
            parent.display()
        )));
    }
    return write_atomically(&file, &text);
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
        scope: ctx.scope.root.to_string_lossy().to_string(),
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
    let (mut record, unreadable): (Record, Option<String>) = read_record(&file);
    if let Some(warning) = unreadable {
        return Err(ToolchainError::failure(warning));
    }
    record.insert(entry.id.clone(), entry);
    return write_record(ctx, &record);
}
