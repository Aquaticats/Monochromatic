//! Reads Firefox's profile metadata,
//! and says what a profile is for every browser the picker offers profiles of.

/// Imports the file,
/// path,
/// and native argument types used by browser profile stores.
use std::{
    collections::BTreeMap,
    ffi::OsString,
    fs,
    path::{
        Component,
        Path,
        PathBuf,
    },
};

/// Imports GLib's INI reader for Firefox's profile and compatibility files.
use gio::glib::{
    KeyFile,
    KeyFileFlags,
};

/// Imports SQLite's connection and read-only flag for Firefox Selectable Profiles.
use rusqlite::{
    Connection,
    OpenFlags,
};

/// The copy a database is read from.
/// What:
///     `copied_database` copies a database and its log into the login's runtime folder
///     and answers `None` when that fails.
/// Why:
///     Opening the original would let SQLite write beside it,
///     in a folder the server watches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { copiedDatabase } from './temporary_copy_of_a_profile_database.ts';
/// ```
use crate::temporary_copy_of_a_profile_database::copied_database;

/// What:
/// The role of a folder the browser list is read from.
/// `FirefoxRoot` holds `profiles.ini`,
/// `ProfileGroups` holds the group databases,
/// `Profile` holds `compatibility.ini`,
/// and `HeliumRoot` holds `Local State`.
/// Why:
/// The waiting server judges a changed path against the exact source files of its role.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SourceFolder = 'firefoxRoot' | 'profileGroups' | 'profile' | 'heliumRoot';
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SourceFolder {
    /// A Firefox root folder.
    FirefoxRoot,
    /// A Firefox root's `Profile Groups` folder.
    ProfileGroups,
    /// One Firefox profile folder.
    Profile,
    /// Helium's root folder.
    HeliumRoot,
}

/// What:
/// Describes a named profile's browser arguments before adding the target.
/// Why:
/// The picker binds a visible name to exact arguments without a shell command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Profile = { name: string; arguments: NativeString[] };
/// ```
pub(crate) struct Profile {
    /// Profile name from the browser's metadata.
    pub(crate) name: String,
    /// Existing directory verified again when launching the profile.
    pub(crate) directory: PathBuf,
    /// Individual native arguments that select the profile.
    pub(crate) arguments: Vec<OsString>,
}

/// What:
/// One Firefox profile folder under the name Firefox recorded and under its real name.
/// Why:
/// The recorded name starts the browser,
/// because Firefox writes the name it was started with into `profiles.ini` for good.
/// A program that keeps profiles in memory puts a link in the folder's place,
/// and the real name behind that link is gone after the next restart of the computer.
/// The real name only tells whether two records mean one folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProfileDirectory = { recorded: Path; real: Path; belowRoot: boolean };
/// ```
struct ProfileDirectory {
    /// The folder as Firefox recorded it,
    /// with its links kept.
    recorded: PathBuf,
    /// The same folder with every link resolved.
    real: PathBuf,
    /// Whether the record names a folder below Firefox's root.
    below_root: bool,
}

/// What:
/// Holds a Firefox profile plus the browser installation last observed using it.
/// Why:
/// Native Firefox variants can share a profile catalog while running separate instances.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FirefoxProfile = { name: string; directory: ProfileDirectory; platform?: Path };
/// ```
pub(crate) struct FirefoxProfile {
    /// Name shown in the picker.
    name: String,
    /// The profile's folder under its recorded and its real name.
    directory: ProfileDirectory,
    /// Canonical application directory recorded by Firefox.
    platform: Option<PathBuf>,
}

/// What:
/// Identifies the installation that last opened a profile,
/// if recorded.
/// Why:
/// Reading `compatibility.ini` avoids confusing ESR,
/// Developer Edition,
/// and release Firefox.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lastPlatform(profile: Path): Path | undefined;
/// ```
fn last_platform(
    profile: &Path,
    follow: &mut dyn FnMut(&Path, SourceFolder),
) -> Option<PathBuf> {
    // Tell the watcher about the profile folder before reading its compatibility file.
    follow(profile, SourceFolder::Profile);
    // Load the existing compatibility file. A new profile may have no such file.
    let metadata = KeyFile::new();
    metadata
        .load_from_file(profile.join("compatibility.ini"), KeyFileFlags::NONE)
        .ok()?;
    let path = metadata.string("Compatibility", "LastPlatformDir").ok()?;
    let recorded_path = Path::new(path.as_str());
    let canonical =
        fs::canonicalize(recorded_path).unwrap_or_else(|_| return recorded_path.to_path_buf());
    return Some(canonical);
}

/// What:
/// Reads profile names and paths from a Firefox Selectable Profiles database.
/// Why:
/// The toolkit profile entry only represents one member of that group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function groupProfiles(path: Path): [name: string, path: string][];
/// ```
fn group_profiles(path: &Path) -> Vec<(String, String)> {
    let Some(copied) = copied_database(path) else {
        return Vec::new();
    };
    // Open the copy in read-only mode so a missing store stays missing.
    let Ok(connection) =
        Connection::open_with_flags(&copied.path, OpenFlags::SQLITE_OPEN_READ_ONLY)
    else {
        return Vec::new();
    };
    let Ok(mut statement) = connection.prepare("SELECT name, path FROM Profiles") else {
        return Vec::new();
    };
    // The closure reads both columns as owned strings before advancing to the next row.
    let Ok(rows) = statement.query_map([], |row| return Ok((row.get(0)?, row.get(1)?))) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for row in rows {
        if let Ok(pair) = row {
            found.push(pair);
        }
    }
    return found;
}

/// What:
/// Whether one part of a path is a plain name,
/// and neither the root nor a step upwards.
/// Why:
/// A path of plain names stays below the folder it is joined to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isPlainName = (part: string) => part !== '/' && part !== '..' && part !== '.';
/// ```
fn is_plain_name(part: Component<'_>) -> bool {
    return matches!(part, Component::Normal(_));
}

/// What:
/// Finds an existing profile directory from a path relative to Firefox's data root.
/// Why:
/// Real paths deduplicate the toolkit and SQLite entries for a group member,
/// and the recorded path starts the browser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function profileDirectory(root: Path, storedPath: string): ProfileDirectory | undefined;
/// ```
fn profile_directory(
    root: &Path,
    stored_path: &str,
    follow: &mut dyn FnMut(&Path, SourceFolder),
) -> Option<ProfileDirectory> {
    if stored_path.is_empty() {
        return None;
    }
    // Joining an absolute path preserves it. Firefox also supports profiles outside the data root.
    let recorded = root.join(stored_path);
    follow(&recorded, SourceFolder::Profile);
    let real = fs::canonicalize(&recorded).ok()?;
    if real.is_dir() {
        follow(&real, SourceFolder::Profile);
        // An absolute path and one with `..` have components that are not plain names.
        let below_root = Path::new(stored_path).components().all(is_plain_name);
        return Some(ProfileDirectory {
            recorded,
            real,
            below_root,
        });
    }
    return None;
}

/// What:
/// Whether a profile's record names a folder below Firefox's root.
/// Why:
/// Such a record outlives the folder a link leads to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isNamedBelowRoot = (profile: FirefoxProfile) => profile.directory.belowRoot;
/// ```
fn is_named_below_root(profile: &FirefoxProfile) -> bool {
    return profile.directory.below_root;
}

/// What:
/// Keeps one profile per real folder.
/// A later record replaces an earlier one,
/// except when it leads around Firefox's root to a folder that a record below the root already names.
/// Why:
/// Firefox that was once started with the real name of a linked profile adds a second record of it,
/// and that record dies with the folder behind the link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepProfile(profiles: Map<Path, FirefoxProfile>, found: FirefoxProfile): void;
/// ```
fn keep_profile(
    profiles: &mut BTreeMap<PathBuf, FirefoxProfile>,
    found: FirefoxProfile,
) {
    let named_below_root = profiles
        .get(&found.directory.real)
        .is_some_and(is_named_below_root);
    if named_below_root && !found.directory.below_root {
        return;
    }
    profiles.insert(found.directory.real.clone(), found);
}

/// What:
/// Tests whether a stored name identifies a single native path component.
/// Why:
/// Group identifiers and Chromium directory keys are names within a known directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function singleComponent(name: string): boolean;
/// ```
pub(crate) fn single_component(name: &str) -> bool {
    let path = Path::new(name);
    let mut parts = path.components();
    // The matched component must equal the original to reject alternate slash spellings.
    return matches!(parts.next(), Some(Component::Normal(part)) if part == path.as_os_str())
        && parts.next().is_none();
}

/// What:
/// Reads a Firefox profile catalog and overlays its Selectable Profiles names and paths,
/// telling `follow` of each folder before reading it.
/// Why:
/// The picker needs current profiles from either storage format without duplicate paths.
pub(crate) fn firefox_profiles_at_following(
    root: &Path,
    follow: &mut dyn FnMut(&Path, SourceFolder),
) -> Vec<FirefoxProfile> {
    follow(root, SourceFolder::FirefoxRoot);
    let index = KeyFile::new();
    // A missing legacy catalog can coexist with readable modern profile databases.
    let _ = index.load_from_file(root.join("profiles.ini"), KeyFileFlags::NONE);
    // A path-keyed map retains just one label for each real profile directory.
    let mut profiles = BTreeMap::new();
    let mut groups = BTreeMap::new();
    let group_root = root.join("Profile Groups");
    for section in index.groups().iter() {
        let group = section.as_str();
        if !group.starts_with("Profile") {
            continue;
        }
        let Ok(stored_path) = index.string(group, "Path") else {
            continue;
        };
        let anchor = profile_directory(root, stored_path.as_str(), follow);
        if let Ok(store) = index.string(group, "StoreID")
            && single_component(store.as_str())
        {
            // The anchor's last platform also gives an installation for a new member with no compatibility file yet.
            let parent_platform = match anchor.as_ref() {
                Some(directory) => last_platform(&directory.real, follow),
                None => None,
            };
            let database = group_root.join(format!("{store}.sqlite"));
            groups.insert(database, parent_platform);
        }
        if let Some(directory) = anchor
            && let Ok(name) = index.string(group, "Name")
        {
            let platform = last_platform(&directory.real, follow);
            keep_profile(
                &mut profiles,
                FirefoxProfile {
                    name: name.to_string(),
                    platform,
                    directory,
                },
            );
        }
    }
    // Firefox can leave selectable group metadata with no StoreID in the legacy catalog.
    follow(&group_root, SourceFolder::ProfileGroups);
    if let Ok(entries) = fs::read_dir(&group_root) {
        for directory_entry in entries.flatten() {
            let path = directory_entry.path();
            if path.extension() == Some(std::ffi::OsStr::new("sqlite")) && path.is_file() {
                groups.entry(path).or_insert(None);
            }
        }
    }

    for (database, anchor_platform) in groups {
        if let Some(folder) = database.parent() {
            follow(folder, SourceFolder::ProfileGroups);
        }
        let rows = group_profiles(&database);
        let mut members = Vec::new();
        let mut platforms = std::collections::BTreeSet::new();
        for (name, stored_path) in rows {
            if let Some(directory) = profile_directory(root, &stored_path, follow) {
                let platform = last_platform(&directory.real, follow);
                if let Some(found) = &platform {
                    platforms.insert(found.clone());
                }
                members.push(FirefoxProfile {
                    name,
                    platform,
                    directory,
                });
            }
        }
        // With no anchor, use a shared installation only if the evidence agrees across every known member.
        let fallback = anchor_platform.or_else(|| {
            if platforms.len() == 1 {
                return platforms.pop_first();
            }
            return None;
        });
        for mut member in members {
            if member.platform.is_none() {
                member.platform = fallback.clone();
            }
            keep_profile(&mut profiles, member);
        }
    }
    return profiles.into_values().collect();
}

/// What:
/// Reads the Firefox catalogs of every given folder into one list,
/// telling `follow` of each folder before reading it.
/// Why:
/// Firefox keeps catalogs in more than one place;
/// a profile listed in two of them appears once.
pub(crate) fn firefox_profiles_in_following(
    folders: &[PathBuf],
    follow: &mut dyn FnMut(&Path, SourceFolder),
) -> Vec<FirefoxProfile> {
    let mut profiles: Vec<FirefoxProfile> = Vec::new();
    for folder in folders {
        for profile in firefox_profiles_at_following(folder, follow) {
            if !profiles
                .iter()
                .any(|stored| return stored.directory.real == profile.directory.real)
            {
                profiles.push(profile);
            }
        }
    }
    return profiles;
}

/// What:
/// Builds Firefox profile arguments for one installed browser executable.
/// Why:
/// Firefox remotes by both profile path and channel,
/// and channels can have incompatible versions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function profilesForFirefox(profiles: FirefoxProfile[], executable: Path, onlyInstallation: boolean): Profile[];
/// ```
pub(crate) fn profiles_for_firefox(
    profiles: &[FirefoxProfile],
    executable: &Path,
    include_unassigned: bool,
) -> Vec<Profile> {
    let canonical = fs::canonicalize(executable).ok();
    let installation = canonical.as_deref().and_then(Path::parent);
    let mut selected = Vec::new();
    for profile in profiles {
        if let Some(platform) = profile.platform.as_deref() {
            if installation != Some(platform) {
                continue;
            }
        } else if !include_unassigned {
            continue;
        }

        // `--new-tab` receives the URI appended by the common launcher.
        let arguments = vec![
            "--profile".into(),
            profile.directory.recorded.clone().into_os_string(),
            "--new-tab".into(),
        ];
        selected.push(Profile {
            name: profile.name.clone(),
            directory: profile.directory.recorded.clone(),
            arguments,
        });
    }
    return selected;
}
