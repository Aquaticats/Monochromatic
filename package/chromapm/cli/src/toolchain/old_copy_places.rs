//! What:
//! The places where a link to an old copy of a repository tool can be:
//! `~/.local/bin`,
//! the machine-global exposure directory (the global farm),
//! the shared cargo bin directory the copies sit in (a sibling link there would dangle once the copy is gone),
//! and the `.cache/*-bin` directories of every checkout of the repository.
//! Also the scan that finds the links in them that resolve to one given file.
//! Why:
//! The owner's words for the cleanup:
//! "links in known places (~/.local/bin,
//! every checkout's .cache/*-bin,
//! the global farm)".
//! A place that cannot be listed is recorded as a reason the cleanup must not remove anything,
//! so no link that could be seen is ever left dangling.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // old-copy-places.ts
//! export function knownPlaces(scope: Scope, env: EnvMap, runner: Runner): { directories: Place[]; incomplete: string[] }
//! export function linksToCopy(places: Places, copy: string): { found: FoundLink[]; unreadable: string[] }
//! ```

/// Imports `BTreeSet` from `std::collections`.
use std::collections::BTreeSet;
/// Imports `fs` from `std`.
use std::fs;
/// Imports `ErrorKind` from `std::io`.
use std::io::ErrorKind;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the folder record the visible checkouts come from.
use super::installed_folders::evidence_of;
/// Imports `cargo_bin_dir` from `super::layout`.
use super::layout::cargo_bin_dir;
/// Imports `Runner` from `super::runner`.
use super::runner::Runner;
/// Imports what this module uses from `super::scope`.
use super::scope::{
    EnvMap,
    Scope,
    ScopeKind,
    global_scope,
};
/// Imports the side-by-side reader that asks other folders together.
use super::the_reads_of_other_folders_side_by_side::read_side_by_side;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// The suffix of the link directories a checkout keeps under `.cache`
/// (`monochromatic-git-policy-cli-bin`,
/// `search-shadow-bin`,
/// `chromapm-bin`).
/// The directories are found by this suffix,
/// not by a list,
/// because the postinstall step of a tool decides its own directory name.
const LINK_DIRECTORY_SUFFIX: &str = "-bin";

/// Which kind of place a directory is.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum PlaceKind {
    /// `~/.local/bin`,
    /// where the global scope's postinstall links go.
    LocalBin,
    /// The machine-global exposure directory.
    GlobalFarm,
    /// The shared cargo bin directory itself,
    /// where a sibling link to a copy (`git` to `cli-git-native`) can sit beside the copy.
    CargoBin,
    /// A `.cache/*-bin` directory of one checkout of the repository.
    Checkout,
}

/// The methods of `PlaceKind`.
impl PlaceKind {
    /// Whether the place belongs to no checkout.
    pub fn is_outside_checkout(self) -> bool {
        return self != PlaceKind::Checkout;
    }
}

/// One directory whose symbolic links the cleanup inspects.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Place {
    /// The kind of place.
    pub kind: PlaceKind,
    /// The directory.
    pub directory: PathBuf,
}

/// The places a run can see,
/// and the reasons it cannot see all of them.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Places {
    /// Every directory to inspect.
    pub directories: Vec<Place>,
    /// Why some place is unseen;
    /// while this is not empty,
    /// no old copy is removed.
    pub incomplete: Vec<String>,
}

/// One symbolic link found in a place.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct FoundLink {
    /// The link itself.
    pub path: PathBuf,
    /// The kind of place it sits in.
    pub kind: PlaceKind,
}

/// The links to one file,
/// and the directories that could not be listed.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LinkScan {
    /// The links that resolve to the file,
    /// sorted.
    pub found: Vec<FoundLink>,
    /// Directories that exist but cannot be listed.
    pub unreadable: Vec<PathBuf>,
}

/// The path with symbolic links resolved when it exists,
/// otherwise as given (so two spellings of an existing directory,
/// such as `/home` and `/var/home`,
/// compare equal).
fn resolved(path: &Path) -> PathBuf {
    return match fs::canonicalize(path) {
        Ok(found) => found,
        Err(_) => path.to_path_buf(),
    };
}

/// What:
/// The `.cache/*-bin` directories of one checkout,
/// sorted,
/// and why its cache could not be listed.
/// Why:
/// Each checkout's cache is read on its own pool job when an old copy asks for the places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkoutDirectoriesOf(checkout: string): [string[], string | undefined]
/// ```
fn checkout_directories_of(checkout: PathBuf) -> (Vec<PathBuf>, Option<String>) {
    let cache: PathBuf = checkout.join(".cache");
    let entries = match fs::read_dir(&cache) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return (Vec::new(), None),
        Err(error) => {
            return (
                Vec::new(),
                Some(format!(
                    "{} cannot be listed: {error}",
                    shown_in_a_sentence(&cache)
                )),
            );
        }
    };
    let mut directories: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        let name: String = entry.file_name().to_string_lossy().to_string();
        // What: `entry.file_type()` answers a link as a link and not as the folder it points at.
        // Why: a link is not a folder holding adjacent links, so only real directories are scanned.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (name.endsWith(LINK_DIRECTORY_SUFFIX) && entry.fileType().isDirectory()) directories.push(entry.path())
        // ```
        if name.ends_with(LINK_DIRECTORY_SUFFIX)
            && entry.file_type().is_ok_and(|kind| return kind.is_dir())
        {
            directories.push(entry.path());
        }
    }
    directories.sort();
    return (directories, None);
}

/// What:
/// One checkout and its path with symbolic links resolved.
/// Why:
/// The parallel reader takes a named function,
/// and two checkouts spelled two ways must collapse to one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveCheckoutPair(checkout: string): [string, string] { return [checkout, resolved(checkout)]; }
/// ```
fn resolve_checkout_pair(checkout: PathBuf) -> (PathBuf, PathBuf) {
    let target: PathBuf = resolved(&checkout);
    return (checkout, target);
}

/// What:
/// The checkouts the run can see:
/// the scope's own folder and every recorded folder that exists.
/// A global run sees none,
/// because the global scope has no repository.
/// Why:
/// The folder record replaces asking Git for a folder list;
/// a missing recorded folder keeps only the tool versions its recorded lock names and does not block old-copy
/// removal by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function visibleCheckouts(scope: Scope, places: Places): string[]
/// ```
fn visible_checkouts(
    scope: &Scope,
    _runner: &dyn Runner,
    places: &mut Places,
) -> Vec<PathBuf> {
    if scope.kind == ScopeKind::Global {
        places.incomplete.push(
            "a global install does not search the repository's checkouts; run `chromapm install` inside a checkout to include them"
                .to_string(),
        );
        return Vec::new();
    }
    let mut checkouts: Vec<PathBuf> = vec![scope.root.clone()];
    match evidence_of(scope, false) {
        Ok(evidence) => {
            for entry in evidence.existing {
                checkouts.push(entry.folder);
            }
            for file in evidence.unreadable {
                places.incomplete.push(format!(
                    "the folder record entry {} cannot be read, so its links are unseen",
                    shown_in_a_sentence(&file)
                ));
            }
        }
        Err(error) => places.incomplete.push(error.text()),
    }
    // What: each checkout's resolved path, read beside the others.
    // Why: resolving a path on another file system can stall, and the distinct list is all the caller needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolvedPairs = readSideBySide(checkouts, (checkout) => [checkout, resolved(checkout)]);
    // ```
    let resolved_pairs: Vec<(PathBuf, PathBuf)> =
        read_side_by_side(checkouts, resolve_checkout_pair);
    let mut seen: BTreeSet<PathBuf> = BTreeSet::new();
    let mut distinct: Vec<PathBuf> = Vec::new();
    for (checkout, target) in resolved_pairs {
        if seen.insert(target) {
            distinct.push(checkout);
        }
    }
    return distinct;
}

/// What:
/// Every place the run can inspect for links to an old copy.
/// Why:
/// The places are `~/.local/bin` and the global farm,
/// which are the same whichever scope runs,
/// then the `.cache/*-bin` directories of each visible checkout.
/// Asking git for the worktrees happens here,
/// so a caller that has no old copy to judge never calls this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function knownPlaces(scope: Scope, env: EnvMap, runner: Runner): Places
/// ```
pub fn known_places(
    scope: &Scope,
    env: &EnvMap,
    runner: &dyn Runner,
) -> Places {
    let mut places: Places = Places::default();
    match global_scope(env) {
        Ok(global) => {
            places.directories.push(Place {
                kind: PlaceKind::LocalBin,
                directory: global.link_dir,
            });
            places.directories.push(Place {
                kind: PlaceKind::GlobalFarm,
                directory: global.exposure_dir,
            });
            places.directories.push(Place {
                kind: PlaceKind::CargoBin,
                directory: cargo_bin_dir(env, &global.home),
            });
        }
        Err(error) => places.incomplete.push(error.text()),
    }
    // What: every checkout's cache directories, read beside the others.
    // Why: one checkout's `.cache` can stall on its file system without holding the next checkout's read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = readSideBySide(visibleCheckouts(scope, runner, places), checkoutDirectoriesOf);
    // ```
    let checkouts: Vec<PathBuf> = visible_checkouts(scope, runner, &mut places);
    let found: Vec<(Vec<PathBuf>, Option<String>)> =
        read_side_by_side(checkouts, checkout_directories_of);
    for (directories, problem) in found {
        if let Some(line) = problem {
            places.incomplete.push(line);
        }
        for directory in directories {
            places.directories.push(Place {
                kind: PlaceKind::Checkout,
                directory,
            });
        }
    }
    return places;
}

/// What:
/// The symbolic links in `places` whose final target is the file `copy`,
/// directly or through other links.
/// Why:
/// The comparison is between resolved paths,
/// never between texts:
/// the same file is spelled `~/.cargo/bin/x` under the home's `/home` name and under its `/var/home` target in
/// another link on the owner's machine (`/home` is a link to `var/home`).
/// A link that does not resolve cannot point at an existing file,
/// so it is never reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function linksToCopy(places: Places, copy: string): { found: FoundLink[]; unreadable: string[] }
/// ```
pub fn links_to_copy(
    places: &Places,
    copy: &Path,
) -> LinkScan {
    let mut scan: LinkScan = LinkScan::default();
    let Ok(target) = fs::canonicalize(copy) else {
        return scan;
    };
    for place in &places.directories {
        let entries = match fs::read_dir(&place.directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(_) => {
                scan.unreadable.push(place.directory.clone());
                continue;
            }
        };
        for entry in entries.flatten() {
            let is_link: bool = match entry.file_type() {
                Ok(kind) => kind.is_symlink(),
                Err(_) => false,
            };
            if !is_link {
                continue;
            }
            if let Ok(resolved_link) = fs::canonicalize(entry.path())
                && resolved_link == target
            {
                scan.found.push(FoundLink {
                    path: entry.path(),
                    kind: place.kind,
                });
            }
        }
    }
    scan.found.sort();
    return scan;
}

/// What:
/// The places of this run,
/// searched the first time they are asked for and kept in `slot` after that.
/// Why:
/// Asking git for the worktrees costs a process,
/// and a run with no copy to judge must not pay it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function placesOf(slot: { places?: Places }, ctx: Context): Places
/// ```
pub fn places_of<'a>(
    slot: &'a mut Option<Places>,
    scope: &Scope,
    env: &EnvMap,
    runner: &dyn Runner,
) -> &'a Places {
    if slot.is_none() {
        *slot = Some(known_places(scope, env, runner));
    }
    return slot.get_or_insert_with(Places::default);
}
