//! What:
//! The cargo versions,
//! the release-archive tools and the version directories the known locks name:
//! what one lock's JSON text names,
//! and what the locks found for the repository name together with the ones a caller named.
//! Why:
//! Other worktrees may sit on a commit whose lock is in an older format,
//! so only the fields the frozen surface carries are read;
//! and the two lists of paths differ in what an absent file means,
//! which decides whether this deletion command refuses.
//! A caller imports from `prune_cargo` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function namedVersions(lockText: string, origin: string): Map<string, Set<string>>;
//! function namedCopies(lockText: string, origin: string): Map<string, NamedCopies>;
//! function namedByAll(discovered: string[], explicit: string[]): NamedByTheLocks;
//! ```

/// Imports the sorted collections a lock's rows are gathered into.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Imports `fs` from `std`.
use std::fs;
/// Imports `ErrorKind` from `std::io`.
use std::io::ErrorKind;
/// Imports what this file uses from `std::path`:
/// the borrowed path one lock is read at,
/// and the owned paths a cleanup reads.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `Value` from `serde_json`.
use serde_json::Value;

/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports the name a tool id becomes as a directory under the toolchain root.
use super::super::layout::install_dir_name;
/// Imports the routes a plan entry can name.
use super::super::model::Route;
/// Imports the release-archive tools a lock names.
use super::super::published_archive::{
    NamedArchive,
    every_archive_named,
    named_archives,
};
/// Imports what tells a lock that is not there from one that is there and cannot be read through,
/// and the shape of a lock the run could not read.
use super::super::worktrees::{
    UnreadableLock,
    the_state_of_a_lock_that_is_there_and_cannot_be_read_through,
};
/// Imports the read of a lock's rows that refuses one this build cannot read,
/// which runs once before the four readers below read the same text.
use super::a_row_of_a_lock_this_build_cannot_read::the_row_this_build_cannot_read;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;
/// The crate name a lock entry installs:
/// `packageId`,
/// else the origin of a `cargo:<crate>@<range>` request,
/// else the id without its `cargo:` prefix.
fn crate_of_entry(
    id: &str,
    entry: &Value,
) -> String {
    if let Some(package) = entry.get("packageId").and_then(Value::as_str) {
        return package.to_string();
    }
    if let Some(request) = entry.get("request").and_then(Value::as_str)
        && let Some(rest) = request.strip_prefix("cargo:")
    {
        return rest.split('@').next().unwrap_or(rest).to_string();
    }
    return id.strip_prefix("cargo:").unwrap_or(id).to_string();
}

/// What:
/// The `cargo-binstall` crates and versions one lock names,
/// read from its JSON text without decoding the rest of the model.
/// Why:
/// Other worktrees may sit on a commit whose lock is in an older format;
/// only `tools.<id>.version` and `route` are needed,
/// and both are part of the lock's frozen surface.
/// A `cargo-binstall` row without a `version` text is not such a surface:
/// it is refused rather than read as naming nothing,
/// because naming nothing is what lets the prune delete the crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function namedVersions(lockText: string): Map<string, Set<string>>  // throws when not a lock
/// ```
pub fn named_versions(
    lock_text: &str,
    origin: &str,
) -> Result<BTreeMap<String, BTreeSet<String>>, ToolchainError> {
    let lock: Value = match serde_json::from_str(lock_text) {
        Ok(value) => value,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "{origin} is not JSON: {error}"
            )));
        }
    };
    let Some(tools) = lock.get("tools").and_then(Value::as_object) else {
        return Err(ToolchainError::failure(format!(
            "{origin} has no `tools` object"
        )));
    };
    let mut named: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (id, entry) in tools {
        // What: a `route` field that is there and is not text, which no lock this build wrote can be.
        // Why: a later format may change that field's shape,
        //  and reading such a row as no route at all would remove the crate it names;
        //  a crate version kept for a row this build cannot place costs one directory,
        //  where a version removed costs an install (L-6 of the second-pass read of `0.2.7-alpha.31`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (entry.route !== undefined && typeof entry.route !== 'string') {
        //   if (typeof entry.version === 'string') named.get(crateOfEntry(id, entry)).add(entry.version);
        //   continue;
        // }
        // ```
        if entry
            .get("route")
            .is_some_and(|spelled| return !spelled.is_string())
        {
            if let Some(version) = entry.get("version").and_then(Value::as_str) {
                named
                    .entry(crate_of_entry(id, entry))
                    .or_default()
                    .insert(version.to_string());
            }
            continue;
        }
        if entry.get("route").and_then(Value::as_str) != Some("cargo-binstall") {
            continue;
        }
        let Some(version) = entry.get("version").and_then(Value::as_str) else {
            // A row this command cannot read would protect nothing, and this is a deletion command: refusing keeps
            // the crate it installs instead of reading the lock as if the row were not there.
            return Err(ToolchainError::failure(format!(
                "{origin} names a cargo-binstall tool without a version, so nothing was deleted; tools.{id} has no `version` text"
            )));
        };
        named
            .entry(crate_of_entry(id, entry))
            .or_default()
            .insert(version.to_string());
    }
    return Ok(named);
}

/// What:
/// One tool's copies under the toolchain root,
/// as the known locks describe them:
/// the ids those locks write for it,
/// every version any of them pins,
/// and the programs it declares.
/// Why:
/// The cleanup keeps every version one of those locks names and removes the rest,
/// keeps a copy whose install did not finish,
/// and leaves a directory whose ids do not all spell the name it stands at,
/// because then the directory could be either tool's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NamedCopies = { ids: Set<string>; versions: Set<string>; bins: string[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct NamedCopies {
    /// The tool ids some known lock writes for this copy's directory,
    /// spelled as the lock writes them.
    pub(crate) ids: BTreeSet<String>,
    /// The versions some known lock pins for the tool.
    pub(crate) versions: BTreeSet<String>,
    /// The programs the tool declares,
    /// the first one first,
    /// which is the one an archive install must hold.
    pub(crate) bins: Vec<String>,
}

/// What:
/// Everything the known locks name,
/// in the four shapes the cleanup of the toolchain root reads them in.
/// Why:
/// The cleanup of `cargo-binstall` copies,
/// of release archives of this repository,
/// of the hidden names an install left,
/// and of the version directories every other route makes all judge by the same read of the same files,
/// so one call answers all four and they cannot come to read different locks.
/// The directory names a row of a route this build does not know names come with them:
/// such a row cannot be read as naming no copy,
/// because this build cannot know where that route installs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NamedByTheLocks = {
///   crates: Map<string, Set<string>>;
///   repositoryArchives: Map<string, NamedArchive>;
///   everyArchive: Map<string, NamedArchive>;
///   copies: Map<string, NamedCopies>;
///   unknownRouteDirectories: Set<string>;
/// };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct NamedByTheLocks {
    /// The `cargo-binstall` crate versions some known lock pins.
    pub(crate) crates: BTreeMap<String, BTreeSet<String>>,
    /// The release archives of this repository some known lock names.
    pub(crate) repository_archives: BTreeMap<String, NamedArchive>,
    /// Every archive-route tool some known lock names,
    /// whichever repository publishes it,
    /// by the directory name the tool id becomes under the toolchain root.
    /// Why:
    /// The pass over hidden names stands at a directory of that name and asks which rows name the tool there,
    /// and a lock spells a rewritten id with characters a directory name cannot hold
    ///         (`cargo:monochromatic-lint` becomes `cargo-monochromatic-lint`),
    /// so a map keyed by the lock's spelling answers nothing for eight of the eighteen `archive` rows of this
    /// repository's own lock.
    pub(crate) every_archive: BTreeMap<String, NamedArchive>,
    /// The copies some known lock names,
    /// by the directory name the tool id becomes under the toolchain root.
    pub(crate) copies: BTreeMap<String, NamedCopies>,
    /// The directory names a lock row of a route this build does not know names.
    pub(crate) unknown_route_directories: BTreeSet<String>,
}

/// What:
/// Whether any of these locks names this tool folder at all,
/// in any version and through any row.
/// Why:
/// The version directories the routes that keep one copy per version install into are judged by the name their folder
/// carries,
/// and a folder no row of any of them names holds copies no lock this run reads can vouch for:
/// that is the state a person is told about before this command deletes anything (`WDQ`),
/// because the toolchain root is one per account and another repository's lock is none of the files such a run reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namesTheToolFolder(directoryName: string): boolean {
///   return this.copies.has(directoryName) || this.everyArchive.has(directoryName) || this.unknownRouteDirectories.has(directoryName);
/// }
/// ```
impl NamedByTheLocks {
    /// What:
    /// Whether any of these locks names this tool folder at all,
    /// in any version and through any row.
    /// Why:
    /// The line this command says before it deletes asks one question of a folder,
    /// and a folder a lock names keeps the versions it names and earns no line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// namesTheToolFolder(directoryName: string): boolean;
    /// ```
    pub(crate) fn names_the_tool_folder(
        &self,
        directory_name: &str,
    ) -> bool {
        return self.copies.contains_key(directory_name)
            || self.every_archive.contains_key(directory_name)
            || self.unknown_route_directories.contains(directory_name);
    }
}

/// What:
/// The name a known lock holds one tool by,
/// which is one of four,
/// because the cleanup reads a lock through four readers:
/// the crate's own name for a `cargo-binstall` row,
/// the id the lock spells for a release archive of this repository,
/// and the directory name under the toolchain root for a row that installs one copy per version there,
/// whether that row is an archive's or any other of those routes.
/// Why:
/// The four deletion sites of the cleanup ask one question of the same lock files,
/// and each site's version is named in the map its own route is read into,
/// so the question carries the map as well as the name;
/// a site that guessed the wrong map would ask about a tool nobody named at that version and delete it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheNameALockHoldsItBy =
///   | { of: 'the-crates-own-name'; name: string }
///   | { of: 'the-archives-id'; name: string }
///   | { of: 'the-copy-directorys-name'; name: string }
///   | { of: 'the-archive-directorys-name'; name: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum TheNameALockHoldsItBy {
    /// The crate's own name,
    /// which a `cargo-binstall` row writes as its `packageId` or as the origin of its request.
    TheCrateName(String),
    /// The id a release-archive row of this repository spells,
    /// which is the key that map holds the row under.
    TheArchiveId(String),
    /// The directory name under the toolchain root,
    /// as a row that installs one copy per version there names it.
    TheCopyDirectoryName(String),
    /// The directory name under the toolchain root,
    /// as an archive row's id becomes it.
    TheArchiveDirectoryName(String),
}

/// What:
/// The one version directory a deletion site is about to remove,
/// in the name a known lock holds its tool by.
/// Why:
/// The question "does a known lock name this version" is asked of the same files at each of the four deletion sites,
/// and each of them has only a name, a version and the path it would remove,
/// so those three are the whole of what the question needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheVersionADeletionWouldTake = { path: string; name: TheNameALockHoldsItBy; version: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct TheVersionADeletionWouldTake {
    /// The path the site would remove,
    /// which the line about a kept version names.
    pub(super) path: PathBuf,
    /// The name a known lock holds this version's tool by.
    pub(super) name: TheNameALockHoldsItBy,
    /// The version about to be deleted.
    pub(super) version: String,
}

/// The methods of `NamedByTheLocks`.
impl NamedByTheLocks {
    /// What:
    /// Whether any of these locks names the version `about` is about,
    /// read through the map that version's route installs by.
    /// Why:
    /// The cleanup deletes a version a lock names only when a rule that read that name decided it,
    /// so the same question is asked of the locks the plan was made from and,
    /// at every deletion site, of the same files read again;
    /// one function answers both,
    /// and a second read cannot come to ask a different question from the first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// names(about: TheVersionADeletionWouldTake): boolean {
    ///   switch (about.name.of) {
    ///     case 'the-crates-own-name': return this.crates.get(about.name.name)?.has(about.version) ?? false;
    ///     case 'the-archives-id': return this.repositoryArchives.get(about.name.name)?.versions.has(about.version) ?? false;
    ///     case 'the-copy-directorys-name': return this.copies.get(about.name.name)?.versions.has(about.version) ?? false;
    ///     case 'the-archive-directorys-name': return this.everyArchive.get(about.name.name)?.versions.has(about.version) ?? false;
    ///   }
    /// }
    /// ```
    pub(super) fn names(
        &self,
        about: &TheVersionADeletionWouldTake,
    ) -> bool {
        // What: the version's own text, borrowed once for the four questions below.
        // Why: each map answers with the versions it holds, and the question is whether this one is there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const version = about.version;
        // ```
        let version: &str = about.version.as_str();
        // What: the one map this version's route is read into, asked whether it holds this version.
        // Why: a `cargo-binstall` crate, a release archive of this repository, a copy under the toolchain root and
        //  every archive row there are four different maps, and a question asked of the wrong one answers nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (about.name.of) { ... }
        // ```
        return match &about.name {
            TheNameALockHoldsItBy::TheCrateName(crate_name) => self
                .crates
                .get(crate_name)
                .is_some_and(|versions| return versions.contains(version)),
            TheNameALockHoldsItBy::TheArchiveId(id) => self
                .repository_archives
                .get(id)
                .is_some_and(|archive| return archive.versions.contains(version)),
            TheNameALockHoldsItBy::TheCopyDirectoryName(name) => self
                .copies
                .get(name)
                .is_some_and(|copy| return copy.versions.contains(version)),
            TheNameALockHoldsItBy::TheArchiveDirectoryName(name) => self
                .every_archive
                .get(name)
                .is_some_and(|archive| return archive.versions.contains(version)),
        };
    }
}

/// What:
/// The routes that install one copy per version into `<toolchain root>/<tool id>/<version>`,
/// and so leave a version directory behind when a row leaves.
/// A row of any other route installs into a manager's own home (a pnpm package,
/// a uv tool,
/// a rustup toolchain,
/// or a `bin` program),
/// or installs nothing of its own (`rustup-components`),
/// so it makes no directory this walk could meet.
/// Why:
/// `cargo-binstall` installs under `<toolchain root>/cargo`,
/// and every other route that makes a version directory of its own makes it at the same place as a release archive does,
/// so one walk over the toolchain root judges `archive`,
/// `cargo-git`,
/// `go-install` and `android-sdk` rows together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROUTES_THAT_MAKE_A_VERSION_DIRECTORY: Route[] = [Route.Archive, Route.CargoGit, Route.GoInstall, Route.AndroidSdk];
/// ```
const ROUTES_THAT_MAKE_A_VERSION_DIRECTORY: [Route; 4] = [
    Route::Archive,
    Route::CargoGit,
    Route::GoInstall,
    Route::AndroidSdk,
];

/// What:
/// The copies one lock's text names,
/// by the directory name the tool id becomes,
/// for the routes that make a version directory of their own,
/// and the directory names its rows of a route this build does not know name.
/// Why:
/// The cleanup of those directories has to keep every version a known lock names,
/// and a row it could not read as naming a version would let the cleanup delete that version;
/// so a row on one of those routes without a `version` text refuses the read instead.
/// The row's declared programs come with it,
/// because what makes a Go or Android copy finished is the programs it holds.
/// A `route` this build does not know is not read as naming no directory of its own:
/// a newer release may add one that installs a copy per version at the same place,
/// and reading its row as naming nothing would remove the versions it installs
/// (L-4 of the second-pass read of `0.2.7-alpha.30`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheCopiesOneLockNames = { copies: Map<string, NamedCopies>; unknownRouteDirectories: Set<string> };
/// function namedCopies(lockText: string, origin: string): TheCopiesOneLockNames  // throws
/// ```
struct TheCopiesOneLockNames {
    /// The copies this lock's rows name,
    /// by directory name.
    copies: BTreeMap<String, NamedCopies>,
    /// The directory names its rows of a route this build does not know name.
    unknown_route_directories: BTreeSet<String>,
}

/// What:
/// The copies one lock's text names,
/// by the directory name the tool id becomes,
/// for the routes that make a version directory of their own,
/// together with the directory names its rows of a route this build does not know name.
/// Why:
/// One read answers both questions of the same rows,
/// so a row cannot be read as naming a copy here and as naming nothing there.
fn named_copies(
    lock_text: &str,
    origin: &str,
) -> Result<TheCopiesOneLockNames, ToolchainError> {
    let mut named: BTreeMap<String, NamedCopies> = BTreeMap::new();
    let mut unknown_route_directories: BTreeSet<String> = BTreeSet::new();
    // What: the lock's text as JSON, or no rows at all: `named_versions` above refuses a lock that is not JSON
    //  before this read is reached, with the words a person acts on.
    // Why: one lock read twice must refuse or answer once, and the first read is the one that says why.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lock = tryParse(lockText) ?? { tools: {} };
    // ```
    let Ok(lock) = serde_json::from_str::<Value>(lock_text) else {
        return Ok(TheCopiesOneLockNames {
            copies: named,
            unknown_route_directories,
        });
    };
    let Some(tools) = lock.get("tools").and_then(Value::as_object) else {
        return Ok(TheCopiesOneLockNames {
            copies: named,
            unknown_route_directories,
        });
    };
    for (id, entry) in tools {
        // What: the route the row spells, and the route this build reads of it.
        // Why: a spelling nothing here knows may be a route that installs a copy per version at this place, so the
        //  directory it names is kept by the cleanup rather than judged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const spelled = entry.route;
        // const route = spelled === undefined ? undefined : Route.parse(spelled);
        // if (spelled !== undefined && route === undefined) { unknownRouteDirectories.add(installDirName(id)); continue; }
        // if (route === undefined || !JUDGED.includes(route)) continue;
        // ```
        // What: whether the row spells a route at all, whatever shape its value has.
        // Why: a `route` that is there and is not text is no route this build reads,
        //  and a row read as naming no copy would let this walk delete what it installs
        //  (L-6 of the second-pass read of `0.2.7-alpha.31`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const spellsARoute = entry.route !== undefined;
        // const spelledRoute = typeof entry.route === 'string' ? entry.route : undefined;
        // ```
        let spells_a_route: bool = entry.get("route").is_some();
        let spelled_route: Option<&str> = entry.get("route").and_then(Value::as_str);
        let declared_route: Option<Route> = spelled_route.and_then(Route::parse);
        let Some(route) = declared_route else {
            if spells_a_route {
                unknown_route_directories.insert(install_dir_name(id));
            }
            continue;
        };
        if !ROUTES_THAT_MAKE_A_VERSION_DIRECTORY.contains(&route) {
            continue;
        }
        let Some(version) = entry.get("version").and_then(Value::as_str) else {
            // A row this command cannot read would protect nothing, and this is a deletion command: refusing keeps
            // the copy it installs instead of reading the lock as if the row were not there.
            return Err(ToolchainError::failure(format!(
                "{origin} names a {} tool without a version, so nothing was deleted; tools.{id} has no `version` text",
                route.as_str()
            )));
        };
        let mut bins: Vec<String> = Vec::new();
        if let Some(named_bins) = entry.get("bins").and_then(Value::as_array) {
            for name in named_bins {
                if let Some(text) = name.as_str() {
                    bins.push(text.to_string());
                }
            }
        }
        let slot: &mut NamedCopies = named.entry(install_dir_name(id)).or_default();
        slot.ids.insert(id.clone());
        slot.versions.insert(version.to_string());
        slot.bins.extend(bins);
    }
    return Ok(TheCopiesOneLockNames {
        copies: named,
        unknown_route_directories,
    });
}

/// What:
/// The pairs of one known lock and whether the caller named it,
/// in the order this run reads them:
/// every lock a worktree list reported,
/// then each file given with `--lock`.
/// Why:
/// The read of the plan and the read taken again before each deletion both walk one list of files,
/// and a lock the caller named is the one list's entry whose absence may not be read as naming nothing,
/// so the order and the flag are built here once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLocksInTheOrderThisRunReadsThem(discovered: string[], explicit: string[]): [string, boolean][] {
///   return [...discovered.map((file) => [file, false]), ...explicit.map((file) => [file, true])];
/// }
/// ```
pub(super) fn the_locks_in_the_order_this_run_reads_them<'a>(
    discovered: &'a [PathBuf],
    explicit: &'a [PathBuf],
) -> Vec<(&'a PathBuf, bool)> {
    // What: one entry per lock a worktree list reported, which a caller did not name.
    // Why: a lock that is gone by the time it is read is one another run moved on, and it names none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const locksToRead: [string, boolean][] = discovered.map((file) => [file, false]);
    // ```
    let mut locks_to_read: Vec<(&PathBuf, bool)> =
        discovered.iter().map(|file| return (file, false)).collect();
    // What: one entry per file the caller named with `--lock`, which may not be missing.
    // Why: a file that said what to keep cannot be read as keeping nothing, so the read refuses it instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // locksToRead.push(...explicit.map((file) => [file, true]));
    // ```
    locks_to_read.extend(explicit.iter().map(|file| return (file, true)));
    // What: every lock in the order this run reads them, which is what the caller walks.
    // Why: one order for both reads, so a person reading two logs of the same run can compare them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return locksToRead;
    // ```
    return locks_to_read;
}

/// What:
/// What one known lock names,
/// in the four shapes the cleanup reads,
/// or nothing when a lock no caller named is not there,
/// or the refusal of a lock this run cannot read.
/// Why:
/// The two lists differ in what an absent file means.
/// A lock `git worktree list` reported may be gone by the time it is read (another run moved it on),
/// so a missing one names none.
/// A lock the caller named with `--lock` may not be missing:
/// reading it as naming nothing would let this deletion command delete the version it names,
/// so the refusal is raised where the file is read,
/// never by a check that runs before the read,
/// which a concurrent rename can outrun.
/// The read of the plan folds every lock's answer together and the read taken again before a deletion asks one
/// lock at a time whether it names the version,
/// so one function answers both and the second read cannot come to read a lock the first did not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatOneLockNames(file: string, namedByTheCaller: boolean): NamedByTheLocks | undefined  // throws
/// ```
pub(super) fn what_one_lock_names(
    file: &Path,
    named_by_the_caller: bool,
) -> Result<Option<NamedByTheLocks>, ToolchainError> {
    let mut named: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut archives: BTreeMap<String, NamedArchive> = BTreeMap::new();
    let mut every_archive: BTreeMap<String, NamedArchive> = BTreeMap::new();
    let mut copies: BTreeMap<String, NamedCopies> = BTreeMap::new();
    let mut unknown_route_directories: BTreeSet<String> = BTreeSet::new();
    // What: this lock's text, or nothing when a lock no caller named is not there, or the refusal it earns.
    // Why: every reader below reads this one text, and a file that is gone names no version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readTheLock(file, namedByTheCaller);
    // ```
    let text: String = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound && !named_by_the_caller => {
            // What: the same answer for a path that is not there and for a path that is there and cannot be read
            //  through, which is a lock behind a symbolic link whose target is missing.
            // Why: this command deletes directories, and a lock that is there may name the version it would
            //  delete, so the second state refuses the run and says which file it is and why, where the first
            //  one names nothing (the second-pass read of `0.2.7-alpha.28`, M1).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const state = theStateOfALockThatIsThereAndCannotBeReadThrough(file, error);
            // if (!state) continue;
            // throw new Error(`the lock ${file} ${state}; nothing was deleted`);
            // ```
            let Some(state) =
                the_state_of_a_lock_that_is_there_and_cannot_be_read_through(file, &error)
            else {
                // What: a lock that is not there at all names nothing, which is the answer this read gives.
                // Why: another run moved that lock on, so nothing here may be deleted on its silence.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return undefined;
                // ```
                return Ok(None);
            };
            // What: the same refusal a lock the worktree list could not name prints: the file, what is wrong with
            //  it, that nothing was deleted, and what a person does about it.
            // Why: one state read one way in two places is a sentence a person learns once.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(theUnreadableLockRefusal({ file, state, remedy: '...' }));
            // ```
            let refusal: UnreadableLock = UnreadableLock {
                    file: file.to_path_buf(),
                    state,
                    remedy: "check where the link points and put its target back, or replace the link with the lock \
                             itself"
                        .to_string(),
                };
            return Err(ToolchainError::failure(refusal.refusal()));
        }
        Err(error) if named_by_the_caller => {
            return Err(ToolchainError::failure(format!(
                "the --lock file {} cannot be read: {error}; nothing was deleted",
                shown_in_a_sentence(file)
            )));
        }
        Err(error) => {
            // What: the refusal for a lock whose bytes this run may not read, with the remedy that fits its state.
            // Why: a folder where the lock belongs, a loop of links and a file this account may not read ask three
            //  different things of a person, and a refusal that named none of them left its reader with nothing to
            //  do (F4 of the second-pass read of `0.2.7-alpha.29`).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`cannot read the lock ${file}: ${error}; nothing was deleted; ${theRemedyForALockThatCannotBeRead(error)}`);
            // ```
            return Err(ToolchainError::failure(format!(
                "cannot read the lock {}: {error}; nothing was deleted; {}",
                shown_in_a_sentence(file),
                super::super::manager_installs::the_remedy_for_a_lock_that_cannot_be_read(&error)
            )));
        }
    };
    // What: the refusal a lock whose row this build cannot read earns, raised before any of the four readers
    //  below reads a row of it.
    // Why: each of those readers asks a row for its `route`, gets nothing back from a row that is not an object
    //  and skips it, so the tool it installs is judged as a tool no lock names and the walk over the toolchain
    //  root removes every finished copy of it, the version the lock asks for among them; the owner answered on
    //  2026-11-15 that a damaged row makes the whole file unreadable and is named
    //  (`doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md`, lines 30 to 32), and this
    //  command deletes directories, so one read of the rows stops the run before it judges anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unreadable = theRowThisBuildCannotRead(text, file);
    // if (unreadable) throw new Error(`${unreadable.message}; nothing was deleted; ${theRemedyForALockThatIsNotALock(file)}`);
    // ```
    if let Err(refusal) = the_row_this_build_cannot_read(&text, &file.display().to_string()) {
        return Err(ToolchainError::failure(format!(
            "{}; nothing was deleted; {}",
            refusal.message,
            super::super::manager_installs::the_remedy_for_a_lock_that_is_not_a_lock(file)
        )));
    }
    // What: the crate versions this lock's text names, or the refusal a text this release cannot read earns.
    // Why: a lock caught between create and write, a folder where the file belongs and a text of merge markers are
    //  all states a person repairs, and a refusal that named none of them left its reader with a sentence that said
    //  nothing was deleted and no way to mend it (F4 of the second-pass read of `0.2.7-alpha.29`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let versions; try { versions = namedVersions(text, file); } catch (error) { throw new Error(`${error.message}; nothing was deleted; ${theRemedyForALockThatIsNotALock(file)}`); }
    // ```
    let versions_of_each_crate: BTreeMap<String, BTreeSet<String>> =
        match named_versions(&text, &file.display().to_string()) {
            Ok(versions) => versions,
            Err(error) => {
                return Err(ToolchainError::failure(format!(
                    "{}; nothing was deleted; {}",
                    error.message,
                    super::super::manager_installs::the_remedy_for_a_lock_that_is_not_a_lock(file)
                )));
            }
        };
    for (crate_name, versions) in versions_of_each_crate {
        named.entry(crate_name).or_default().extend(versions);
    }
    // What: the release archives this lock's text names, with the same refusal and remedy for a text that is not a
    //  lock.
    // Why: the same file is read by the same command, so one state earns the same words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let namedArchiveTools; try { namedArchiveTools = namedArchives(text, file); } catch (error) { throw new Error(`${error.message}; nothing was deleted; ${remedy}`); }
    // ```
    let named_archive_tools: BTreeMap<String, NamedArchive> =
        match named_archives(&text, &file.display().to_string()) {
            Ok(found) => found,
            Err(error) => {
                return Err(ToolchainError::failure(format!(
                    "{}; nothing was deleted; {}",
                    error.message,
                    super::super::manager_installs::the_remedy_for_a_lock_that_is_not_a_lock(file)
                )));
            }
        };
    for (id, archive) in named_archive_tools {
        let slot: &mut NamedArchive = archives.entry(id).or_default();
        slot.versions.extend(archive.versions);
        slot.first_bin = archive.first_bin;
    }
    for (id, archive) in every_archive_named(&text) {
        // What: the slot of the directory the id becomes, which is the name the pass over hidden names looks up.
        // Why: that pass stands at `<toolchain root>/<install dir name>` and asks this map about that name,
        //  so a slot keyed by the lock's spelling answers nothing for every id `install_dir_name` rewrites
        //  (L-5 of the second-pass read of `0.2.7-alpha.31`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const slot = everyArchive.get(installDirName(id)) ?? new NamedArchive();
        // ```
        let slot: &mut NamedArchive = every_archive.entry(install_dir_name(&id)).or_default();
        slot.versions.extend(archive.versions);
        slot.first_bin = archive.first_bin;
        // What: the spelling this lock writes, carried beside the directory name the slot is keyed by.
        // Why: a line about that directory prints an id a person can look up in a plan.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // slot.ids = new Set([...slot.ids, ...archive.ids]);
        // ```
        slot.ids.extend(archive.ids);
    }
    // What: the copies this lock's text names, and the directory names its rows of a route this build does not
    //  know name.
    // Why: a row of an unknown route is no row this cleanup may judge, so the folder it names is kept.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = namedCopies(text, file);
    // for (const [directoryName, found] of read.copies) { ... }
    // unknownRouteDirectories.add(...read.unknownRouteDirectories);
    // ```
    let read: TheCopiesOneLockNames = named_copies(&text, &file.display().to_string())?;
    for (directory_name, found) in read.copies {
        let slot: &mut NamedCopies = copies.entry(directory_name).or_default();
        // What: every id this lock spells the directory name through, kept as written.
        // Why: two ids that are not the same text can become one directory name, and a directory reached that way
        //  is no single tool's to judge.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // slot.ids.add(...found.ids);
        // ```
        slot.ids.extend(found.ids);
        slot.versions.extend(found.versions);
        for bin in found.bins {
            if !slot.bins.contains(&bin) {
                slot.bins.push(bin);
            }
        }
    }
    unknown_route_directories.extend(read.unknown_route_directories);
    // What: what this one lock names, in the four shapes the cleanup asks about.
    // Why: the caller folds it into the answer of every other lock, or asks it whether it names one version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { crates: named, repositoryArchives: archives, everyArchive, copies, unknownRouteDirectories };
    // ```
    return Ok(Some(NamedByTheLocks {
        crates: named,
        repository_archives: archives,
        every_archive,
        copies,
        unknown_route_directories,
    }));
}

/// What:
/// `from`'s rows added to `into`'s.
/// Why:
/// The read of the plan is the answer of every lock together,
/// so each lock's answer is folded into one as it is read;
/// the two fields that are one value per tool rather than a set take the later lock's answer,
/// which is what one read of the whole list gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mergeWhatOneLockNames(into: NamedByTheLocks, from: NamedByTheLocks): void {
///   for (const [crate, versions] of from.crates) for (const version of versions) into.crates.get(crate)?.add(version) ?? into.crates.set(crate, new Set(versions));
///   for (const [id, archive] of from.repositoryArchives) { const slot = into.repositoryArchives.get(id) ?? { versions: new Set(), firstBin: '', ids: new Set() }; for (const version of archive.versions) slot.versions.add(version); slot.firstBin = archive.firstBin; into.repositoryArchives.set(id, slot); }
///   for (const [name, archive] of from.everyArchive) { const slot = into.everyArchive.get(name) ?? { versions: new Set(), firstBin: '', ids: new Set() }; for (const version of archive.versions) slot.versions.add(version); slot.firstBin = archive.firstBin; for (const id of archive.ids) slot.ids.add(id); into.everyArchive.set(name, slot); }
///   for (const [name, found] of from.copies) { const slot = into.copies.get(name) ?? { ids: new Set(), versions: new Set(), bins: [] }; for (const id of found.ids) slot.ids.add(id); for (const version of found.versions) slot.versions.add(version); for (const bin of found.bins) if (!slot.bins.includes(bin)) slot.bins.push(bin); into.copies.set(name, slot); }
///   for (const name of from.unknownRouteDirectories) into.unknownRouteDirectories.add(name);
/// }
/// ```
fn merge_what_one_lock_names(
    into: &mut NamedByTheLocks,
    from: NamedByTheLocks,
) {
    for (crate_name, versions) in from.crates {
        into.crates.entry(crate_name).or_default().extend(versions);
    }
    for (id, archive) in from.repository_archives {
        let slot: &mut NamedArchive = into.repository_archives.entry(id).or_default();
        slot.versions.extend(archive.versions);
        slot.first_bin = archive.first_bin;
    }
    for (name, archive) in from.every_archive {
        let slot: &mut NamedArchive = into.every_archive.entry(name).or_default();
        slot.versions.extend(archive.versions);
        slot.first_bin = archive.first_bin;
        slot.ids.extend(archive.ids);
    }
    for (directory_name, found) in from.copies {
        let slot: &mut NamedCopies = into.copies.entry(directory_name).or_default();
        slot.ids.extend(found.ids);
        slot.versions.extend(found.versions);
        for bin in found.bins {
            if !slot.bins.contains(&bin) {
                slot.bins.push(bin);
            }
        }
    }
    into.unknown_route_directories
        .extend(from.unknown_route_directories);
}

/// What:
/// The cargo versions and the release-archive tools every lock the two lists give names.
/// Why:
/// The version cleanup and the retirement of a manager install judge an install by one list of locks,
/// so a version one of them keeps and the other deletes cannot be the drift that makes one run undo another's work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namedByAll(discovered: string[], explicit: string[]): NamedByTheLocks  // throws
/// ```
pub(crate) fn named_by_all(
    discovered: &[PathBuf],
    explicit: &[PathBuf],
) -> Result<NamedByTheLocks, ToolchainError> {
    // What: the answer every lock together gives, which each lock's own answer is folded into.
    // Why: the passes below read one map per route, and a lock that names nothing leaves the maps as they were.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named: NamedByTheLocks = { crates: new Map(), repositoryArchives: new Map(), everyArchive: new Map(), copies: new Map(), unknownRouteDirectories: new Set() };
    // ```
    let mut named: NamedByTheLocks = NamedByTheLocks::default();
    for (file, named_by_the_caller) in
        the_locks_in_the_order_this_run_reads_them(discovered, explicit)
    {
        // What: what this lock names, or nothing for a lock another run moved on, or the refusal it earns.
        // Why: one lock that cannot be read stops the whole read, because this command deletes directories.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const read = whatOneLockNames(file, namedByTheCaller);
        // if (read === undefined) continue;
        // ```
        let Some(read): Option<NamedByTheLocks> = what_one_lock_names(file, named_by_the_caller)?
        else {
            continue;
        };
        merge_what_one_lock_names(&mut named, read);
    }
    // What: every lock's answer together, which is what the passes of this command judge by.
    // Why: the caller asks one map per route, and this is the one place the maps are complete.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return named;
    // ```
    return Ok(named);
}
