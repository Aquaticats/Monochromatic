//! What:
//! The installs the known locks still name,
//! per manager,
//! read from the lock files the version cleanup already reads.
//! Why:
//! A rustup toolchain,
//! a pnpm global package,
//! a uv tool and a program of the `bin` CLI are one install for the whole account,
//! used by the machine-wide scope,
//! the main checkout and every worktree.
//! So a record entry may leave only when no known lock names the install any more,
//! which is the same rule the version cleanup applies to a version directory.
//! The locks are read as text rather than through this crate's lock decoder
//! because another worktree may sit on a commit whose lock format this release refuses,
//! and a lock read as naming nothing is a lock that protects nothing.
//! A row this file cannot read is refused instead,
//! which keeps every install.
//! A caller imports from `manager_installs` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type NamedInstalls = { pnpm: Map<string, string>; uv: Map<string, string>; rustup: Map<string, string>; bin: Map<string, string> };
//! export function namedInstalls(locks: KnownLocks): NamedInstalls  // throws
//! export function namesInLock(text: string, file: string): [Manager, string][]  // throws
//! ```

/// Imports the sorted map each manager's names are held in.
use std::collections::BTreeMap;
/// Imports `fs` from `std`.
use std::fs;
/// Imports `ErrorKind` from `std::io`,
/// which tells a lock that is gone from one that cannot be read.
use std::io::ErrorKind;
/// Imports the path type each naming lock is held as.
use std::path::{
    Path,
    PathBuf,
};

/// Imports what this reader uses from `serde_json`.
use serde_json::{
    Map,
    Value,
};

/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports the rule that says what package a lock row installs,
/// so this reader and the decoded lock answer the same question.
use super::super::observe::the_name_a_row_installs;
/// Imports `Request` from `super::super::request`.
use super::super::request::Request;
/// Imports the known locks the registry of lock files is held in.
use super::super::worktrees::KnownLocks;
/// Imports the managers a name belongs to.
use super::the_record::Manager;

/// The route text a lock row holds for each manager that installs outside the toolchain root,
/// in declaration order;
/// `names_in_lock` reads this one table.
const MANAGER_ROUTES: [(Manager, &str); 4] = [
    (Manager::Pnpm, "mpm-pnpm"),
    (Manager::Uv, "mpm-uvx"),
    (Manager::Rustup, "rustup-toolchain"),
    (Manager::Bin, "bin-sourced"),
];

/// What:
/// The installs the known locks name,
/// per manager,
/// with the lock that named each one.
/// Why:
/// A name and the file that holds it are both wanted:
/// the name decides whether an install stays,
/// and the file is what the sentence about it names,
/// so a person can go and read the lock that still asks for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NamedInstalls = { pnpm: Map<string, string>; uv: Map<string, string>; rustup: Map<string, string>; bin: Map<string, string> };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct NamedInstalls {
    /// Every pnpm package some known lock names,
    /// with the lock that names it.
    pnpm: BTreeMap<String, PathBuf>,
    /// Every uv tool some known lock names,
    /// with the lock that names it.
    uv: BTreeMap<String, PathBuf>,
    /// Every rustup channel some known lock names,
    /// with the lock that names it.
    rustup: BTreeMap<String, PathBuf>,
    /// Every program the `bin` CLI installed for some known lock's row,
    /// with the lock that names it.
    bin: BTreeMap<String, PathBuf>,
    /// Every row id some known lock declares,
    /// with the lock that declares it.
    ids: BTreeMap<String, PathBuf>,
}

/// The methods of `NamedInstalls`.
impl NamedInstalls {
    /// What:
    /// The lock that still declares the row `id`,
    /// or `None` when no known lock declares it.
    /// Why:
    /// A row that is still declared asks for some install,
    /// and when that install is not this one the row's own lock is where the decision belongs:
    /// this scope removes the old install only when its own run made the new one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// declaresTheRow(id: string): string | undefined
    /// ```
    pub fn declares_the_row(
        &self,
        id: &str,
    ) -> Option<&PathBuf> {
        return self.ids.get(id);
    }

    /// What:
    /// The lock that still names the install `entry` records,
    /// or `None` when no known lock names it.
    /// Why:
    /// This is the one question the retirement asks of the maps,
    /// and each manager's unit is different:
    /// a package,
    /// a tool,
    /// a channel,
    /// or (for the `bin` CLI) each program of the row.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// naming(entry: Entry): string | undefined
    /// ```
    pub fn naming(&self, entry: &super::the_record::Entry) -> Option<&PathBuf> {
        return match entry.manager {
            Manager::Pnpm => self.pnpm.get(&entry.package),
            Manager::Uv => self.uv.get(&entry.package),
            Manager::Rustup => self.rustup.get(&entry.package),
            Manager::Bin => {
                for program in &entry.programs {
                    if let Some(file) = self.bin.get(program) {
                        return Some(file);
                    }
                }
                return None;
            }
        };
    }

}

/// What:
/// The installs every known lock names.
/// Why:
/// The two lists differ in what an absent lock means.
/// A lock git reported may be gone by the time it is read,
/// so a missing one names none;
/// a lock a caller named with `--lock` may not be missing,
/// because reading it as naming nothing would let a removal take what it protects.
/// A lock that exists and cannot be read is refused,
/// which keeps every install this run would otherwise judge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function namedInstalls(locks: KnownLocks): NamedInstalls  // throws
/// ```
pub fn named_installs(locks: &KnownLocks) -> Result<NamedInstalls, ToolchainError> {
    let mut named: NamedInstalls = NamedInstalls::default();
    let mut to_read: Vec<(&PathBuf, bool)> = locks
        .discovered
        .iter()
        .map(|file| return (file, false))
        .collect();
    to_read.extend(locks.explicit.iter().map(|file| return (file, true)));
    for (file, named_by_the_caller) in to_read {
        let text: String = match fs::read_to_string(file) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound && !named_by_the_caller => continue,
            Err(error) if named_by_the_caller => {
                return Err(ToolchainError::failure(format!(
                    "the --lock file {} cannot be read: {error}; no manager install was removed",
                    file.display()
                )));
            }
            Err(error) => {
                return Err(ToolchainError::failure(format!(
                    "cannot read the lock {}: {error}; no manager install was removed",
                    file.display()
                )));
            }
        };
        let in_lock: NamesInLock = names_in_lock(&text, file)?;
        for (manager, name) in in_lock.installs {
            let map: &mut BTreeMap<String, PathBuf> = match manager {
                Manager::Pnpm => &mut named.pnpm,
                Manager::Uv => &mut named.uv,
                Manager::Rustup => &mut named.rustup,
                Manager::Bin => &mut named.bin,
            };
            // The first lock that names an install is the one a sentence about it names, so a person is sent to one
            // file rather than to whichever of several was read last.
            map.entry(name).or_insert_with(|| return file.clone());
        }
        for id in in_lock.rows {
            named.ids.entry(id).or_insert_with(|| return file.clone());
        }
    }
    return Ok(named);
}

/// What:
/// What one lock's text says:
/// the installs its manager routes name,
/// and every row id it declares.
/// Why:
/// The install names are what a removal keeps while anyone still wants it,
/// and the row ids are what tells a row that is still declared and now asks for another install
/// from one that left altogether.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NamesInLock = { installs: [Manager, string][]; rows: string[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct NamesInLock {
    /// The installs the manager routes of the lock name.
    pub installs: Vec<(Manager, String)>,
    /// Every row id the lock declares.
    pub rows: Vec<String>,
}

/// What:
/// What one lock's text names:
/// the installs of the four manager routes,
/// each with the manager that installs it,
/// and every row id the lock declares.
/// Why:
/// Only the rows of the four manager routes name an install this file judges,
/// and a row of another route names nothing this file judges;
/// a row of one of those routes that cannot be read is refused,
/// because a removal made on a guessed name would take something this tool cannot show it installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function namesInLock(text: string, file: string): NamesInLock  // throws
/// ```
pub fn names_in_lock(
    text: &str,
    file: &Path,
) -> Result<NamesInLock, ToolchainError> {
    let origin: String = file.display().to_string();
    let lock: Value = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "{origin} is not JSON: {error}; no manager install was removed"
            )));
        }
    };
    let Some(tools) = lock.get("tools").and_then(Value::as_object) else {
        return Err(ToolchainError::failure(format!(
            "{origin} has no `tools` object; no manager install was removed"
        )));
    };
    let mut named: Vec<(Manager, String)> = Vec::new();
    let mut rows: Vec<String> = Vec::new();
    for (id, row) in tools {
        rows.push(id.clone());
        let Some(object) = row.as_object() else {
            return Err(ToolchainError::failure(format!(
                "{origin}: tools.{id} is not an object, so the install it names cannot be told; \
                 no manager install was removed"
            )));
        };
        let Some(route) = object.get("route").and_then(Value::as_str) else {
            return Err(ToolchainError::failure(format!(
                "{origin}: tools.{id} has no `route` text, so the install it names cannot be told; \
                 no manager install was removed"
            )));
        };
        let Some((manager, _route)) = MANAGER_ROUTES
            .iter()
            .find(|(_manager, spelled)| return *spelled == route)
        else {
            continue;
        };
        match manager {
            Manager::Pnpm | Manager::Uv => {
                named.push((*manager, the_package_the_row_installs(id, object, &origin)?));
            }
            Manager::Rustup => named.push((*manager, the_channel_the_row_names(id, object, &origin)?)),
            Manager::Bin => {
                for program in the_programs_the_row_declares(id, object, &origin)? {
                    named.push((*manager, program));
                }
            }
        }
    }
    return Ok(NamesInLock {
        installs: named,
        rows,
    });
}

/// What:
/// The package a `mpm-pnpm` or `mpm-uvx` row installs,
/// from its `packageId` or the package its request names.
/// Why:
/// The name is the install's identity,
/// so it is asked exactly the way the decoded lock asks it
/// (`declared_package_name`),
/// and a row that names neither is refused rather than read as naming nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePackageTheRowInstalls(id: string, row: object, origin: string): string  // throws
/// ```
fn the_package_the_row_installs(
    id: &str,
    row: &Map<String, Value>,
    origin: &str,
) -> Result<String, ToolchainError> {
    if let Some(package) = row.get("packageId").and_then(Value::as_str)
        && !package.is_empty()
    {
        return Ok(package.to_string());
    }
    let Some(request_text) = row.get("request").and_then(Value::as_str) else {
        return Err(ToolchainError::failure(format!(
            "{origin}: tools.{id} names no package and has no `request` text; no manager install was removed"
        )));
    };
    let request: Request = match Request::parse(request_text) {
        Ok(parsed) => parsed,
        Err(why) => {
            return Err(ToolchainError::failure(format!(
                "{origin}: tools.{id} has a request this release cannot read ({why}), \
                 so the package it installs cannot be told; no manager install was removed"
            )));
        }
    };
    return Ok(the_name_a_row_installs(id, &request.origin()));
}

/// What:
/// The channel a `rustup-toolchain` row names:
/// its `packageId`,
/// else its `version`.
/// Why:
/// `rustup` names a toolchain by the channel it was installed as,
/// and `LockedTool::rustup_channel` reads the same two fields;
/// a row that carries neither is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theChannelTheRowNames(id: string, row: object, origin: string): string  // throws
/// ```
fn the_channel_the_row_names(
    id: &str,
    row: &Map<String, Value>,
    origin: &str,
) -> Result<String, ToolchainError> {
    if let Some(channel) = row.get("packageId").and_then(Value::as_str)
        && !channel.is_empty()
    {
        return Ok(channel.to_string());
    }
    return match row.get("version").and_then(Value::as_str) {
        Some(version) if !version.is_empty() => Ok(version.to_string()),
        _ => Err(ToolchainError::failure(format!(
            "{origin}: tools.{id} names no rustup channel: it has no `packageId` and no `version` text; \
             no manager install was removed"
        ))),
    };
}

/// What:
/// The programs a `bin-sourced` row declares,
/// which are what `bin remove` takes one at a time.
/// Why:
/// The `bin` CLI names its programs and never a package,
/// so a row's `bins` is the only text that says which install it asks for.
/// A `bins` field that is present and is not a list of names is refused,
/// while a row with no `bins` at all declares no program and so names none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theProgramsTheRowDeclares(id: string, row: object, origin: string): string[]  // throws
/// ```
fn the_programs_the_row_declares(
    id: &str,
    row: &Map<String, Value>,
    origin: &str,
) -> Result<Vec<String>, ToolchainError> {
    let Some(declared) = row.get("bins") else {
        return Ok(Vec::new());
    };
    let Some(names) = declared.as_array() else {
        return Err(ToolchainError::failure(format!(
            "{origin}: tools.{id}.bins is not a list of program names; no manager install was removed"
        )));
    };
    let mut programs: Vec<String> = Vec::new();
    for name in names {
        let Some(text) = name.as_str() else {
            return Err(ToolchainError::failure(format!(
                "{origin}: tools.{id}.bins holds something that is not a program name; \
                 no manager install was removed"
            )));
        };
        programs.push(text.to_string());
    }
    return Ok(programs);
}
