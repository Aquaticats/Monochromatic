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
/// Imports the owned path one lock is read at,
/// which the read of one lock's text names in its refusals.
use std::path::PathBuf;

/// Imports `Value` from `serde_json`.
use serde_json::Value;

/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports the name a tool id becomes as a directory under the toolchain root.
use super::super::layout::install_dir_name;
/// Imports the routes a plan entry can name.
use super::super::model::Route;
/// Imports the release-archive tools a lock names.
use super::super::published_archive::NamedArchive;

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
    /// The version paths the first-run hold keeps.
    pub(crate) held_paths: BTreeSet<PathBuf>,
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
    /// Keeps the given version paths as if a lock named them.
    /// Why:
    /// The first-run hold keeps a version that stood when the folder record was made out of every deletion plan.
    pub(crate) fn hold_paths(
        &mut self,
        paths: &[PathBuf],
    ) {
        for path in paths {
            self.held_paths.insert(path.clone());
        }
    }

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
    CrateName {
        /// The name the crate's own row writes.
        name: String,
    },
    /// The id a release-archive row of this repository spells,
    /// which is the key that map holds the row under.
    ArchiveId {
        /// The id the lock spells.
        id: String,
    },
    /// The directory name under the toolchain root,
    /// as a row that installs one copy per version there names it.
    CopyDirectoryName {
        /// The directory name that stands under the toolchain root.
        name: String,
    },
    /// The directory name under the toolchain root,
    /// as an archive row's id becomes it.
    ArchiveDirectoryName {
        /// The directory name the id becomes.
        name: String,
    },
}

/// What:
/// The one version directory a deletion site is about to remove,
/// in the name a known lock holds its tool by.
/// Why:
/// The question "does a known lock name this version" is asked of the same files at each of the four deletion sites,
/// and each of them has only a name,
/// a version and the path it would remove,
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
    /// at every deletion site,
    /// of the same files read again;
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
        if self.held_paths.contains(&about.path) {
            return true;
        }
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
            TheNameALockHoldsItBy::CrateName {
                name: crate_name,
            } => self
                .crates
                .get(crate_name)
                .is_some_and(|versions| return versions.contains(version)),
            TheNameALockHoldsItBy::ArchiveId {
                id,
            } => self
                .repository_archives
                .get(id)
                .is_some_and(|archive| return archive.versions.contains(version)),
            TheNameALockHoldsItBy::CopyDirectoryName {
                name,
            } => self
                .copies
                .get(name)
                .is_some_and(|copy| return copy.versions.contains(version)),
            TheNameALockHoldsItBy::ArchiveDirectoryName {
                name,
            } => self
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
const ROUTES_THAT_MAKE_A_VERSION_DIRECTORY: [Route; 5] = [
    Route::Archive,
    Route::CargoGit,
    Route::GoInstall,
    Route::AndroidSdk,
    Route::Deb,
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
pub(super) struct TheCopiesOneLockNames {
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
pub(super) fn named_copies(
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

/// The order the known locks are read in,
/// one lock's answer,
/// and every lock's answer together.
mod the_read_of_every_known_lock;

/// Re-exports the whole list's lock reader,
/// which tests call.
#[cfg(test)]
pub(crate) use self::the_read_of_every_known_lock::named_by_all;
/// Re-exports the order both reads walk the known locks in.
pub(crate) use self::the_read_of_every_known_lock::the_locks_in_the_order_this_run_reads_them;
/// Re-exports the read of one known lock,
/// which the read taken again before a deletion asks one file at a time.
pub(crate) use self::the_read_of_every_known_lock::what_one_lock_names;
/// Re-exports the answer of every known lock together,
/// which the passes of this command judge by.
pub(crate) use self::the_read_of_every_known_lock::{
    named_by_known_locks,
    what_a_locks_text_names,
};
