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
//! A lock this file cannot read is carried out as `UnreadableLock` rather than refused:
//! the run keeps every install such a lock might have asked for,
//! says which lock it could not read and what that kept,
//! and goes on,
//! because a state one worktree is in must not fail a night whose installs all succeeded
//! (the second-pass read of `0.2.7-alpha.25`,
//! F1).
//! A name is compared by the rule its manager compares it by:
//! a uv tool by the name uv normalises,
//! and a rustup channel by the directory rustup resolves it to on this host,
//! so two locks that spell one toolchain two ways agree about which toolchain it is
//! (the second-pass read of `0.2.7-alpha.27`,
//! L4).
//! A `--lock` file the caller named is the one refusal that stays:
//! a person typed that path,
//! and a file that is not there is a mistake only they can repair.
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
/// Imports the known locks the registry of lock files is held in,
/// and the shape of a lock the run could not read.
use super::super::worktrees::{
    KnownLocks,
    UnreadableLock,
    the_state_of_a_lock_that_is_there_and_cannot_be_read_through,
};
/// Imports the rule that says whether a row applies on this machine.
use super::super::layout::applies_to_family;
/// Imports the OS family a row may be restricted to.
use super::super::model::OsFamily;
/// Imports the managers a name belongs to.
use super::the_record::Manager;
/// Imports uv's own name rule,
/// so a lock and the record agree about which tool a name is.
use super::the_uv_name::the_uv_name;
/// Imports the one name rule a rustup toolchain is compared by,
/// so two locks that spell one toolchain two ways agree about which toolchain it is.
use super::what_a_rustup_name_names::the_directory_a_channel_resolves_to;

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
    /// The host tuple rustup resolves a channel with,
    /// when the run could ask it,
    /// which is what makes `stable`, `stable-gnu` and `stable-x86_64-unknown-linux-gnu` one toolchain here.
    rustup_host: Option<String>,
    /// Every known lock this run could not read,
    /// with the words about it.
    pub unreadable: Vec<UnreadableLock>,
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
            // What: a uv tool is looked up by the name uv knows it by.
            // Why: uv folds every run of `-`, `_` and `.` into one hyphen and lower-cases the rest, so a lock that
            //  spells the tool `foo_bar` or `foo.bar` names the tool this entry records as `foo-bar`; a comparison
            //  by lower case alone read three tools where uv reads one (the second-pass read of `0.2.7-alpha.26`,
            //  M2).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Manager.Uv => self.uv.get(theUvName(entry.package))
            // ```
            Manager::Uv => self.uv.get(&the_uv_name(&entry.package)),
            // What: a rustup channel is looked up by the directory rustup resolves it to on this host.
            // Why: rustup fills every part of the tuple a name leaves out from the host tuple, so `stable`,
            //  `stable-gnu` and `stable-x86_64-unknown-linux-gnu` are one toolchain; compared by exact text, the
            //  checkout's row leaving removed the toolchain another lock still names (the second-pass read of
            //  `0.2.7-alpha.27`, L4). A run that could not ask rustup for the host tuple keeps the exact-text
            //  comparison, which is what every release before this one did.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Manager.Rustup => self.rustup.get(theRustupKey(entry.package, self.rustupHost))
            // ```
            Manager::Rustup => self.rustup.get(&the_rustup_key(&entry.package, self.rustup_host.as_deref())),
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
/// The text a rustup toolchain is stored and looked up under:
/// the directory rustup resolves the name to on this host when the run could ask rustup for the host tuple,
/// and the name itself when it could not.
/// Why:
/// The two sides of the comparison have to be the same text,
/// so one rule builds the key a lock's channel is stored under and the key an entry's channel is looked up by.
/// A free function rather than a method, because the map a lock's names are stored in borrows the struct mutably
/// while the key is built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRustupKey(name: string, rustupHost: string | undefined): string {
///   return (rustupHost && theDirectoryAChannelResolvesTo(name, rustupHost)) || name;
/// }
/// ```
fn the_rustup_key(
    name: &str,
    rustup_host: Option<&str>,
) -> String {
    if let Some(host) = rustup_host
        && let Some(resolved) = the_directory_a_channel_resolves_to(name, host)
    {
        return resolved;
    }
    return name.to_string();
}

/// What:
/// The installs every known lock names,
/// and the ones the run could not read.
/// Why:
/// The two lists differ in what an absent lock means.
/// A lock git reported may be gone by the time it is read,
/// so a missing one names none;
/// a lock a caller named with `--lock` may not be missing,
/// because reading it as naming nothing would let a removal take what it protects.
/// A lock that exists and cannot be read is not refused:
/// it comes back in `unreadable`,
/// and the plan keeps every entry it would otherwise judge,
/// so nothing is removed on the silence of a lock nobody could read.
/// A row whose `os` names another family names no install on this machine,
/// which is the question the decoded lock asks before it installs anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function namedInstalls(locks: KnownLocks, family: OsFamily | undefined, rustupHost: string | undefined): NamedInstalls  // throws
/// ```
pub fn named_installs(
    locks: &KnownLocks,
    family: Option<OsFamily>,
    rustup_host: Option<&str>,
) -> Result<NamedInstalls, ToolchainError> {
    let mut named: NamedInstalls = NamedInstalls {
        unreadable: locks.unreadable.clone(),
        rustup_host: rustup_host.map(str::to_string),
        ..NamedInstalls::default()
    };
    let mut to_read: Vec<(&PathBuf, bool)> = locks
        .discovered
        .iter()
        .map(|file| return (file, false))
        .collect();
    to_read.extend(locks.explicit.iter().map(|file| return (file, true)));
    for (file, named_by_the_caller) in to_read {
        let text: String = match fs::read_to_string(file) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound && !named_by_the_caller => {
                // What: the same answer for a path that is not there and for a path that is there and cannot be read
                //  through, which is a lock behind a symbolic link whose target is missing.
                // Why: the second state may name any install, so it keeps what it may ask for and says which file it
                //  is and why, where the first one names nothing and is skipped (the second-pass read of
                //  `0.2.7-alpha.28`, M1).
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const state = theStateOfALockThatIsThereAndCannotBeReadThrough(file, error);
                // if (!state) continue;
                // named.unreadable.push({ file, state, remedy: 'put the link\'s target back, or replace the link with the lock' });
                // continue;
                // ```
                let Some(state) = the_state_of_a_lock_that_is_there_and_cannot_be_read_through(file, &error) else {
                    continue;
                };
                named.unreadable.push(UnreadableLock {
                    file: file.clone(),
                    state,
                    remedy: "check where the link points and put its target back, or replace the link with the lock \
                             itself"
                        .to_string(),
                });
                continue;
            }
            // What: a lock the caller named, which is not there.
            // Why: the path came from a person's own command line, and only they can say which file they meant.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Err(error) if (namedByTheCaller) => throw new Error(`the --lock file ${file} cannot be read: ${error}; no manager install was removed`);
            // ```
            Err(error) if named_by_the_caller => {
                return Err(ToolchainError::failure(format!(
                    "the --lock file {} cannot be read: {error}; no manager install was removed",
                    file.display()
                )));
            }
            // What: a lock git reported that exists and cannot be read.
            // Why: it may ask for any install, so the plan keeps every entry it judges and says which file to fix.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Err(error) => { named.unreadable.push({ file, state: `cannot be read (${error})`, remedy: 'check that the file is readable by this account' }); continue; }
            // ```
            Err(error) => {
                named.unreadable.push(UnreadableLock {
                    file: file.clone(),
                    state: format!("cannot be read ({error})"),
                    remedy: "check that this account may read it".to_string(),
                });
                continue;
            }
        };
        // What: what the lock's text names, or why it names nothing this run can trust.
        // Why: a lock caught between create and write, or one holding merge-conflict markers, is a state a person
        //  repairs; it is not proof that nothing is wanted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let inLock: NamesInLock;
        // try { inLock = namesInLock(text, file, family); }
        // catch (error) { named.unreadable.push({ file, state: error.message, remedy: '...' }); continue; }
        // ```
        let in_lock: NamesInLock = match names_in_lock(&text, file, family) {
            Ok(parsed) => parsed,
            Err(error) => {
                named.unreadable.push(UnreadableLock {
                    file: file.clone(),
                    state: error.message,
                    remedy: the_remedy_for_a_lock_that_is_not_a_lock(file),
                });
                continue;
            }
        };
        for (manager, name) in in_lock.installs {
            let map: &mut BTreeMap<String, PathBuf> = match manager {
                Manager::Pnpm => &mut named.pnpm,
                // What: a uv tool is stored under the name uv knows it by.
                // Why: uv normalises the name it installs a tool under, so `pipx:Bar` in one lock and `bar` in the
                //  record are one tool, and `naming` asks for that same text.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // Manager.Uv => &mut named.uv,  // keyed with theUvName(name) below
                // ```
                Manager::Uv => &mut named.uv,
                Manager::Rustup => &mut named.rustup,
                Manager::Bin => &mut named.bin,
            };
            // What: the key this name is stored under, which is uv's own name for a tool and the directory rustup
            //  resolves a channel to for a rustup one.
            // Why: the map is keyed by what `naming` asks with, and shadowing the loop's own binding would make the
            //  line below read as if it stored the name the lock spelled.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const key = manager === Manager.Uv ? theUvName(name) : manager === Manager.Rustup ? theRustupKey(name, rustupHost) : name;
            // ```
            let key: String = match manager {
                Manager::Uv => the_uv_name(&name),
                Manager::Rustup => the_rustup_key(&name, rustup_host),
                Manager::Pnpm | Manager::Bin => name,
            };
            // The first lock that names an install is the one a sentence about it names, so a person is sent to one
            // file rather than to whichever of several was read last.
            map.entry(key).or_insert_with(|| return file.clone());
        }
        for id in in_lock.rows {
            named.ids.entry(id).or_insert_with(|| return file.clone());
        }
    }
    return Ok(named);
}

/// What:
/// What a person does about a lock whose text this release cannot read:
/// the repair for each state that leaves such a text,
/// written as commands that work in those states.
/// Why:
/// A lock in the middle of a merge is the README's ordinary case,
/// and git refuses `git restore -- toolchain.lock.json` while that path is unmerged
/// (`error: path 'toolchain.lock.json' is unmerged`, exit 1),
/// so the remedy names the two commands that do work there:
/// `git merge --abort`,
/// and `git checkout HEAD -- <the lock>`,
/// which puts the committed copy back and clears the unmerged status
/// (the second-pass read of `0.2.7-alpha.27`,
/// L1,
/// whose fixture ran both).
/// The machine-wide lock is in no checkout at all,
/// so a remedy that names a checkout sent its owner to a folder git refuses
/// (`fatal: not a git repository`, exit 128):
/// that one is put back from the copy its owner keeps.
/// `mpm-shadow update` is no remedy either,
/// because it reads the lock before writing it and refuses on the same text,
/// and no verb of this tool rewrites a lock it cannot read
/// (the second-pass read of `0.2.7-alpha.26`,
/// L1,
/// which found no `lock` command behind the sentence this replaces).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRemedyForALockThatIsNotALock(file: Path): string
/// ```
fn the_remedy_for_a_lock_that_is_not_a_lock(file: &Path) -> String {
    return format!(
        "finish the merge and commit it, or abort it with `git merge --abort`, or put the committed copy back with \
         `git checkout HEAD -- {}` where that checkout is; the machine-wide lock, which is in no checkout, is put \
         back from the copy you keep of it",
        file.display()
    );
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
/// a row of one of those routes that cannot be read is an error whose words say what is wrong with the text,
/// because a removal made on a guessed name would take something this tool cannot show it installed.
/// A row whose `os` excludes this machine's family names no install here:
/// the decoded lock never installs it,
/// so a worktree whose lock is the only one naming it asks for nothing here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function namesInLock(text: string, file: string, family: OsFamily | undefined): NamesInLock  // throws
/// ```
pub fn names_in_lock(
    text: &str,
    file: &Path,
    family: Option<OsFamily>,
) -> Result<NamesInLock, ToolchainError> {
    let origin: String = file.display().to_string();
    // What: the parsed text, or the words about why it is not JSON.
    // Why: this message ends up in a sentence that already names the file, so it starts with `is` and never repeats
    //  the path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lock: unknown = JSON.parse(text);  // a throw becomes `is not JSON: ${message}`
    // ```
    let lock: Value = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(error) => {
            return Err(ToolchainError::failure(format!("is not JSON: {error}")));
        }
    };
    let Some(tools) = lock.get("tools").and_then(Value::as_object) else {
        return Err(ToolchainError::failure(
            "has no `tools` object, so it names no install".to_string(),
        ));
    };
    let mut named: Vec<(Manager, String)> = Vec::new();
    let mut rows: Vec<String> = Vec::new();
    for (id, row) in tools {
        rows.push(id.clone());
        let Some(object) = row.as_object() else {
            return Err(ToolchainError::failure(format!(
                "holds tools.{id}, which is not an object, so the install it names cannot be told"
            )));
        };
        let Some(route) = object.get("route").and_then(Value::as_str) else {
            return Err(ToolchainError::failure(format!(
                "holds tools.{id}, which has no `route` text, so the install it names cannot be told"
            )));
        };
        let Some((manager, _route)) = MANAGER_ROUTES
            .iter()
            .find(|(_manager, spelled)| return *spelled == route)
        else {
            continue;
        };
        // What: whether this row installs on this machine at all.
        // Why: a row for another family is never installed here, so the lock holding it asks for nothing on this
        //  machine, and keeping an install for it would keep it for ever.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!appliesToFamily(theRowsOs(object), family)) continue;
        // ```
        if !applies_to_family(&the_os_the_row_names(id, object)?, family) {
            continue;
        }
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
/// The OS families a row is restricted to,
/// or `None` when it names none and so applies everywhere.
/// Why:
/// A row for another family is one the decoded lock skips,
/// so the raw reader has to skip it too or the two disagree about what a worktree asks for.
/// A family name this release does not know is an error rather than a row read as applying here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theOsTheRowNames(id: string, row: object, origin: string): OsFamily[] | undefined  // throws
/// ```
fn the_os_the_row_names(
    id: &str,
    row: &Map<String, Value>,
) -> Result<Option<Vec<OsFamily>>, ToolchainError> {
    // What: an `os` of `null`, or no `os` at all, is the spelling this repository's older locks use for
    //  "every family".
    // Why: the raw reader exists to read a lock of an older shape that this release's decoder refuses, so a
    //  spelling only the older locks carry must be read, never refused: the lock of `e7e3be50ab` writes
    //  `"os": null` on every row, and refusing it would make every worktree on an older commit unreadable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const declared = row.os;
    // if (declared === undefined || declared === null) return undefined;
    // ```
    let Some(declared) = row.get("os").filter(|value| return !value.is_null()) else {
        return Ok(None);
    };
    let Some(names) = declared.as_array() else {
        return Err(ToolchainError::failure(format!(
            "holds tools.{id}.os, which is not a list of operating systems"
        )));
    };
    let mut families: Vec<OsFamily> = Vec::new();
    for name in names {
        let Some(text) = name.as_str() else {
            return Err(ToolchainError::failure(format!(
                "holds tools.{id}.os, which lists something that is not an operating system name"
            )));
        };
        let Some(family) = OsFamily::parse(text) else {
            return Err(ToolchainError::failure(format!(
                "holds tools.{id}.os, which names {text:?}, and this release knows only linux, macos and windows"
            )));
        };
        families.push(family);
    }
    return Ok(Some(families));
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
            "{origin}: tools.{id} names no package and has no `request` text"
        )));
    };
    let request: Request = match Request::parse(request_text) {
        Ok(parsed) => parsed,
        Err(why) => {
            return Err(ToolchainError::failure(format!(
                "{origin}: tools.{id} has a request this release cannot read ({why}), \
                 so the package it installs cannot be told"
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
            "{origin}: tools.{id} names no rustup channel: it has no `packageId` and no `version` text"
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
            "{origin}: tools.{id}.bins is not a list of program names"
        )));
    };
    let mut programs: Vec<String> = Vec::new();
    for name in names {
        let Some(text) = name.as_str() else {
            return Err(ToolchainError::failure(format!(
                "{origin}: tools.{id}.bins holds something that is not a program name"
            )));
        };
        programs.push(text.to_string());
    }
    return Ok(programs);
}
