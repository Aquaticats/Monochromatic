//! What a changed path means to the browser list:
//! the followed folders split by whether they exist,
//! telling the watcher of a folder and its role,
//! deciding whether a burst of changes can alter the list,
//! and the reason a change wakes the reading thread.

/// Sets and maps kept in path order,
/// used to remember watched folders and their roles.
/// What:
///     `BTreeSet` keeps its entries in order and finds one quickly.
///     Its sibling `HashSet` has no order.
///     `BTreeMap` keeps values by key in order;
///     its sibling `HashMap` has no order.
/// Why:
///     The same folder is asked about many times in one walk,
///     and each followed folder's role decides which of its files count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const told = new Set<string>();
/// const roles = new Map<string, Set<SourceFolder>>();
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};

/// A borrowed path and an owned one.
/// What:
///     `Path` is a path someone else owns and `PathBuf` one this value owns.
/// Why:
///     Folders are read from the environment and copied into the watches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// One report from the folder watcher.
/// What:
///     `Change` is the watcher's report:
///     either the paths that changed,
///     each with whether its folder's structure changed,
///     or the word "everything".
/// Why:
///     `change_matters` reads each reported path to decide whether the list needs a reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Change } from 'monochromatic-debounced-folder-watch';
/// ```
use monochromatic_debounced_folder_watch::Change;

/// The folders already told to the folder watcher.
/// What:
///     `KnownFolders` is the handle from `monochromatic-debounced-folder-watch`
///     to which its program tells each folder and its role before listing it.
/// Why:
///     `follow_folder` tells it of each existing folder and asks whether a watch was refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KnownFolders } from 'monochromatic-debounced-folder-watch';
/// ```
use monochromatic_debounced_folder_watch::KnownFolders;

/// Finding the browsers and profiles.
/// What:
///     The library's module for finding the picker's rows,
///     including `SourceFolder`,
///     the role of each followed folder.
/// Why:
///     `Followed` stores each folder's role and `path_matters` compares a changed name with that role's files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as browserDiscovery from '@monochromatic-dev/browser-selector/browser-discovery';
/// ```
use browser_selector::browser_discovery;

/// What:
///     The reason a change wakes the reading thread:
///     a folder burst that matters,
///     a burst that changed no source,
///     or GIO's list having been emptied.
/// Why:
///     Each wakes the reading thread for a different decision,
///     and only the first two come from the folder watcher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChangeToRead = 'folder' | 'ignored' | 'registered-applications';
/// ```
pub(crate) enum ChangeToRead {
    /// A burst with a path that can alter the browser list.
    Folder,
    /// A burst whose paths cannot alter the browser list.
    Ignored,
    /// GIO emptied its own application list and may answer differently.
    RegisteredApplications,
}

/// What:
///     The followed folders,
///     split into those that exist and those that do not yet,
///     each with the source role it holds.
/// Why:
///     Only a folder's own source files matter when it exists,
///     while a missing folder matters by its coming or going
///     and by an ancestor of it being made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Followed = {
///   existing: Map<string, Set<SourceFolder>>;
///   missing: Map<string, Set<SourceFolder>>;
/// };
/// ```
#[derive(Default)]
pub(crate) struct Followed {
    /// Folders that existed when the list was last read.
    existing: BTreeMap<PathBuf, BTreeSet<browser_discovery::SourceFolder>>,
    /// Folders that did not exist when the list was last read.
    missing: BTreeMap<PathBuf, BTreeSet<browser_discovery::SourceFolder>>,
}

/// What:
///     `Followed` with a folder's role added
///     on the side that matches whether the folder exists.
/// Why:
///     A folder that appears or leaves moves the judgement from one side to the other on the next
///     reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function record(followed: Followed, folder: string, role: SourceFolder, exists: boolean): void;
/// ```
impl Followed {
    /// Adds `role` to `folder` in `existing` or `missing`.
    fn record(
        &mut self,
        folder: &Path,
        role: browser_discovery::SourceFolder,
        exists: bool,
    ) {
        // What:     `if exists { &mut self.existing } else { &mut self.missing }` lends the chosen map.
        // Why:      The same statement fills the side that matches the folder's state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const side = exists ? followed.existing : followed.missing;
        // ```
        let side = if exists {
            &mut self.existing
        } else {
            &mut self.missing
        };
        // `.entry(folder.to_path_buf()).or_default().insert(role)` makes the folder's set if missing and
        // adds the role.
        side.entry(folder.to_path_buf()).or_default().insert(role);
    }
}

/// What:
///     Tells the watcher of `folder`,
///     or of its nearest existing ancestor when `folder` does not exist yet.
///     Answers whether it is watched now.
/// Why:
///     A folder created later must be followed too,
///     such as after a first start of a browser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function followFolder(known: KnownFolders, followed: Followed, folder: string): boolean;
/// ```
pub(crate) fn follow_folder(
    known: &KnownFolders,
    followed: &mut Followed,
    folder: &Path,
    role: browser_discovery::SourceFolder,
) -> bool {
    // What:     Walk from `folder` up to the nearest folder that exists.
    // Why:      `inotify` can watch only an existing folder; its parent tells when a missing one appears.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let target = folder; while (!isDirectory(target)) target = dirname(target);
    // ```
    let mut target: &Path = folder;
    while !target.is_dir() {
        let Some(parent) = target.parent() else {
            return false;
        };
        if parent == target {
            return false;
        }
        target = parent;
    }
    // What:     `followed.record(folder, role, target == folder)` remembers whether `folder` exists.
    // Why:      A missing folder matters when its ancestor appears; an existing one only by its sources.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // followed.record(folder, role, target === folder);
    // ```
    followed.record(folder, role, target == folder);
    // What:     Ask the watcher about `target` on every reading, whether it is still watched or needs its watch again.
    // Why:      A folder swapped out and back loses its watch, and only the watcher knows which watches stand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const watched = known.aboutToList(target);
    // ```
    let watched = known.about_to_list(target);
    return watched && !known.was_refused();
}

/// What:
///     Whether a reported change can alter the browser list.
/// Why:
///     A browser or desktop writes many files beside the ones the list reads;
///     refreshing for those would read the list again and again for nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changeMatters(change: Change, followed: Followed): boolean;
/// ```
pub(crate) fn change_matters(
    change: &Change,
    followed: &Followed,
) -> bool {
    // `match` picks by case: any path of a set must matter, and "everything" always does.
    let Change::Paths(dirty) = change else {
        return true;
    };
    for (path, structural) in dirty.sorted() {
        if path_matters(&path, structural, followed) {
            return true;
        }
    }
    return false;
}

/// What:
///     Whether a changed path is one of the named sources,
///     or a folder whose coming or going changes the list.
/// Why:
///     The watcher reports every entry in a watched folder;
///     only the named files and folders need a reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathMatters(path: string, structural: boolean, followed: Followed): boolean;
/// ```
fn path_matters(
    path: &Path,
    structural: bool,
    followed: &Followed,
) -> bool {
    // `.is_some_and(|folder| ...)` asks whether the parent exists in the followed map and passes it.
    let parent_roles = path
        .parent()
        .and_then(|parent| return followed.existing.get(parent));
    // `.file_name()` is the last part of the path; `.to_str()` views it as UTF-8 or answers nothing.
    let Some(name) = path.file_name().and_then(|part| return part.to_str()) else {
        return false;
    };
    // A followed folder that exists matters when it is removed or renamed.
    if structural && followed.existing.contains_key(path) {
        return true;
    }
    // A followed folder that is missing matters itself or through any ancestor made for it.
    if structural {
        for folder in followed.missing.keys() {
            // `.starts_with(path)` is true when `folder` lies at or below `path`.
            if folder.starts_with(path) {
                return true;
            }
        }
    }
    let Some(roles) = parent_roles else {
        return false;
    };
    // What:     `for role in roles` checks each role the parent folder holds.
    // Why:      The same path could belong to more than one role's folder in a test layout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const role of roles) { ... }
    // ```
    for role in roles {
        // What:     `match role` picks the exact source file names of that folder's role.
        // Why:      Firefox writes other databases in a profile all day, and they must not read the list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (role) { case 'firefoxRoot': return name === 'profiles.ini'; ... }
        // ```
        match role {
            browser_discovery::SourceFolder::FirefoxRoot => {
                if name == "profiles.ini" {
                    return true;
                }
            }
            browser_discovery::SourceFolder::ProfileGroups => {
                if is_profile_group_database(name) {
                    return true;
                }
            }
            browser_discovery::SourceFolder::Profile => {
                if name == "compatibility.ini" {
                    return true;
                }
            }
            browser_discovery::SourceFolder::HeliumRoot => {
                if name == "Local State" {
                    return true;
                }
            }
        }
    }
    return false;
}

/// What:
///     Whether `name` is a Firefox profile group database or one of its SQLite side files.
/// Why:
///     A running Firefox keeps committed group changes in the `-wal` file until it checkpoints them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isProfileGroupDatabase(name: string): boolean;
/// ```
fn is_profile_group_database(name: &str) -> bool {
    if name.ends_with(".sqlite") {
        return true;
    }
    // What:     `for ending in [...]` checks each SQLite side-file suffix in turn.
    // Why:      `-wal`, `-shm` and `-journal` belong to the database of that name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const ending of ['.sqlite-wal', '.sqlite-shm', '.sqlite-journal']) { ... }
    // ```
    for ending in [".sqlite-wal", ".sqlite-shm", ".sqlite-journal"] {
        // What:     `name.strip_suffix(ending)` answers the text before the ending, or nothing.
        // Why:      An empty base is no database name, so it does not count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const base = name.endsWith(ending) ? name.slice(0, -ending.length) : undefined;
        // ```
        if let Some(base) = name.strip_suffix(ending)
            && !base.is_empty()
        {
            return true;
        }
    }
    return false;
}
