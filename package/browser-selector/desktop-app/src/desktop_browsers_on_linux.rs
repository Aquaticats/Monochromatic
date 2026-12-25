//! Reads the desktop entries of the browsers registered for web links.
//!
//! The directories,
//! the masking of duplicate desktop IDs and the mimeapps
//! precedence follow GLib's unindexed desktop-file directories.
//! Reading these files here,
//! instead of through GIO's application list,
//! keeps GIO's own folder monitors from making file calls while a waiting
//! server is on a link's path.

/// A map kept in the order of its keys.
/// What:
///     `BTreeMap` walks its entries in key order.
/// Why:
///     Browser rows are keyed by desktop ID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a `Map` sorted before walking.
/// ```
use std::collections::BTreeMap;
/// A set with no duplicates.
/// What:
///     `BTreeSet` keeps unique values in order.
/// Why:
///     A desktop ID found under two schemes is read once,
///     and a directory reached twice is walked once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Set()`.
/// ```
use std::collections::BTreeSet;
/// A borrowed and an owned path.
/// What:
///     `Path` is a path someone else owns and `PathBuf` one this value owns.
/// Why:
///     XDG folders and desktop entry files are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Reads INI-style desktop entries and mimeapps lists.
/// What:
///     `KeyFile` is GLib's parser for the desktop entry and mimeapps formats.
/// Why:
///     Both formats use that syntax,
/// with escapes and lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A small INI parser.
/// ```
use gio::glib::{
    KeyFile,
    KeyFileFlags,
};

/// The desktop file name of this picker.
const SELECTOR_ID: &str = "monochromatic.browser-selector.desktop";

/// The two content types a web browser handles.
const WEB_TYPES: [&str; 2] = ["x-scheme-handler/http", "x-scheme-handler/https"];

/// What:
///     One browser read from a desktop entry.
/// Why:
///     The list and its rows need only the ID,
///     the shown name and the command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DesktopBrowser = { identifier: string; name: string; commandline?: string };
/// ```
pub(crate) struct DesktopBrowser {
    /// The desktop file name.
    pub(crate) identifier: String,
    /// The display name.
    pub(crate) name: String,
    /// The `Exec` line,
    /// when it has one.
    pub(crate) commandline: Option<PathBuf>,
}

/// What:
///     The changes a directory's mimeapps files make for one content type.
/// Why:
///     A later directory's additions do not override an earlier removal or hit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MimeTweaks = { additions: string[]; removals: string[] };
/// ```
#[derive(Default)]
struct MimeTweaks {
    /// Desktop IDs added for the type.
    additions: Vec<String>,
    /// Desktop IDs removed for the type.
    removals: Vec<String>,
}

/// What:
///     One config or applications directory with its desktop IDs and tweaks.
/// Why:
///     Precedence is the order of these directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AppDirectory = { apps: Map<string, string>; tweaks: Map<string, MimeTweaks> };
/// ```
struct AppDirectory {
    /// Desktop ID to entry file.
    apps: BTreeMap<String, PathBuf>,
    /// Content type to its tweaks in this directory.
    tweaks: BTreeMap<String, MimeTweaks>,
}

/// What:
///     Whether `id` is already in `list`.
/// Why:
///     GLib keeps each ID once in hits,
///     removals and every directory list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const contains = (list: string[], id: string) => list.includes(id);
/// ```
fn contains(
    list: &[String],
    id: &str,
) -> bool {
    return list.iter().any(|item| return item.as_str() == id);
}

/// What:
///     Adds `ids` to `existing`,
///     skipping blocklisted IDs and duplicates.
/// Why:
///     GLib's expand_strv keeps additions and removals disjoint.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expand(existing: string[], ids: string[], blocklist: string[]): void;
/// ```
fn expand(
    existing: &mut Vec<String>,
    ids: &[String],
    blocklist: &[String],
) {
    for id in ids {
        if contains(blocklist, id.as_str()) || contains(existing.as_slice(), id.as_str()) {
            continue;
        }
        existing.push(id.clone());
    }
}

/// What:
///     The current desktop names from `XDG_CURRENT_DESKTOP`,
///     validated as GLib does.
/// Why:
///     Desktop-specific mimeapps files and show-in filters use them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function currentDesktops(): string[];
/// ```
fn current_desktops() -> Vec<String> {
    let value = std::env::var_os("XDG_CURRENT_DESKTOP")
        .map(|text| return text.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut valid = Vec::new();
    for part in value.split(':') {
        if !part.is_empty()
            && part
                .chars()
                .all(|letter| return letter.is_ascii_alphanumeric() || letter == '-' || letter == '_')
        {
            valid.push(part.to_owned());
        }
    }
    return valid;
}

/// What:
///     Reads the `Added` or `Removed` group of one mimeapps file into `tweaks`.
/// Why:
///     Each file's groups add and remove IDs for the two web content types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readGroup(tweaks, file, group, add: boolean): void;
/// ```
fn read_group(
    tweaks: &mut BTreeMap<String, MimeTweaks>,
    key_file: &KeyFile,
    group: &str,
    add: bool,
) {
    let Ok(keys) = key_file.keys(group) else {
        return;
    };
    for mime in keys.iter() {
        let mime_name = mime.as_str();
        let Some(tweak) = tweaks.get_mut(mime_name) else {
            continue;
        };
        let Ok(ids) = key_file.string_list(group, mime_name) else {
            continue;
        };
        let values: Vec<String> = ids
            .iter()
            .map(|id| return id.as_str().to_owned())
            .collect();
        if add {
            expand(&mut tweak.additions, &values, &tweak.removals);
        } else {
            expand(&mut tweak.removals, &values, &tweak.additions);
        }
    }
}

/// What:
///     Reads one mimeapps list file when it exists.
/// Why:
///     A missing or malformed file changes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readMimeappsFile(tweaks, path, addedGroup): void;
/// ```
fn read_mimeapps_file(
    tweaks: &mut BTreeMap<String, MimeTweaks>,
    path: &Path,
    added_group: &str,
) {
    let key_file = KeyFile::new();
    if key_file.load_from_file(path, KeyFileFlags::NONE).is_err() {
        return;
    }
    read_group(tweaks, &key_file, added_group, true);
    read_group(tweaks, &key_file, "Removed Associations", false);
}

/// What:
///     The tweaks of one config or applications directory.
/// Why:
///     A directory's `mimeapps.list` and desktop-specific lists set its precedence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function directoryTweaks(path, isData): Map<string, MimeTweaks>;
/// ```
fn directory_tweaks(
    path: &Path,
    is_data: bool,
) -> BTreeMap<String, MimeTweaks> {
    let mut tweaks = BTreeMap::new();
    for scheme in WEB_TYPES {
        tweaks.insert(scheme.to_owned(), MimeTweaks::default());
    }
    read_mimeapps_file(&mut tweaks, &path.join("mimeapps.list"), "Added Associations");
    if is_data {
        read_mimeapps_file(&mut tweaks, &path.join("mimeinfo.cache"), "MIME Cache");
    }
    return tweaks;
}

/// What:
///     Every desktop entry below an applications directory,
///     with its desktop ID.
/// Why:
///     GLib derives a subdirectory entry's ID by prefixing its folder name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanApplications(dirname: string): Map<string, string>;
/// ```
fn scan_applications(dirname: &Path) -> BTreeMap<String, PathBuf> {
    let mut apps = BTreeMap::new();
    let mut stack: Vec<(PathBuf, String)> = vec![(dirname.to_path_buf(), String::new())];
    let mut seen: BTreeSet<PathBuf> = BTreeSet::new();
    while let Some((folder, prefix)) = stack.pop() {
        let Ok(canonical) = std::fs::canonicalize(&folder) else {
            continue;
        };
        if !seen.insert(canonical) {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            let path = entry.path();
            if name.ends_with(".desktop") {
                let _ = apps.entry(format!("{prefix}{name}")).or_insert(path);
            } else if path.is_dir() {
                stack.push((path, format!("{prefix}{name}-")));
            }
        }
    }
    return apps;
}

/// What:
///     All config directories followed by all applications directories.
/// Why:
///     That is GLib's precedence order for desktop entries and mimeapps lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appDirectories(): AppDirectory[];
/// ```
fn app_directories() -> Vec<AppDirectory> {
    let mut directories = Vec::new();
    let mut config_dirs = vec![gio::glib::user_config_dir()];
    config_dirs.extend(gio::glib::system_config_dirs());
    for path in config_dirs {
        directories.push(AppDirectory {
            apps: BTreeMap::new(),
            tweaks: directory_tweaks(&path, false),
        });
    }
    let mut data_dirs = vec![gio::glib::user_data_dir()];
    data_dirs.extend(gio::glib::system_data_dirs());
    for data_dir in data_dirs {
        let applications = data_dir.join("applications");
        directories.push(AppDirectory {
            apps: scan_applications(&applications),
            tweaks: directory_tweaks(&applications, true),
        });
    }
    return directories;
}

/// What:
///     Whether a desktop entry `key_file` should be shown in the picker's environment.
/// Why:
///     `NoDisplay`,
///     `OnlyShowIn` and `NotShowIn` hide entries from browsers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shouldShow(keyFile: KeyFile): boolean;
/// ```
fn should_show(key_file: &KeyFile) -> bool {
    if key_file
        .boolean("Desktop Entry", "NoDisplay")
        .unwrap_or(false)
    {
        return false;
    }
    let only = key_file.string_list("Desktop Entry", "OnlyShowIn").ok();
    let excluded = key_file.string_list("Desktop Entry", "NotShowIn").ok();
    let desktops = current_desktops();
    for desktop in &desktops {
        if let Some(list) = &only
            && list
                .iter()
                .any(|item| return item.as_str() == desktop.as_str())
        {
            return true;
        }
        if let Some(list) = &excluded
            && list
                .iter()
                .any(|item| return item.as_str() == desktop.as_str())
        {
            return false;
        }
    }
    return only.is_none();
}

/// What:
///     Reads one desktop entry as a browser,
///     or nothing when it is not shown or takes no link.
/// Why:
///     GIO's own loader validates entries and tests whether their program exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseDesktopEntry(path: string, identifier: string): DesktopBrowser | undefined;
/// ```
fn parse_desktop_entry(
    path: &Path,
    identifier: &str,
) -> Option<DesktopBrowser> {
    let key_file = KeyFile::new();
    key_file.load_from_file(path, KeyFileFlags::NONE).ok()?;
    let starts_with_desktop_entry = key_file
        .groups()
        .iter()
        .next()
        .is_some_and(|group| return group.as_str() == "Desktop Entry");
    if !starts_with_desktop_entry {
        return None;
    }
    let entry_type = key_file.string("Desktop Entry", "Type").ok()?;
    if entry_type.as_str() != "Application" {
        return None;
    }
    if key_file
        .boolean("Desktop Entry", "Hidden")
        .unwrap_or(false)
    {
        return None;
    }
    if !should_show(&key_file) {
        return None;
    }
    if let Ok(try_exec) = key_file.string("Desktop Entry", "TryExec")
        && !try_exec.is_empty()
        && gio::glib::find_program_in_path(Path::new(try_exec.as_str())).is_none()
    {
        return None;
    }
    let Ok(exec) = key_file.string("Desktop Entry", "Exec") else {
        return None;
    };
    if exec.is_empty() || (!exec.contains("%u") && !exec.contains("%U")) {
        return None;
    }
    let arguments = gio::glib::shell_parse_argv(exec.as_str()).ok()?;
    let program = arguments.first()?;
    if gio::glib::find_program_in_path(Path::new(program)).is_none() {
        return None;
    }
    let name = key_file
        .locale_string("Desktop Entry", "Name", None)
        .map(|value| return value.to_string())
        .unwrap_or_default();
    return Some(DesktopBrowser {
        identifier: identifier.to_owned(),
        name,
        commandline: Some(PathBuf::from(exec.as_str())),
    });
}

/// What:
///     The desktop IDs associated with one content type,
///     in GLib's precedence order.
/// Why:
///     Masked entries from lower directories and earlier removals do not count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function associatedIds(directories: AppDirectory[], mimeType: string): string[];
/// ```
fn associated_ids(
    directories: &[AppDirectory],
    mime_type: &str,
) -> Vec<String> {
    let mut hits: Vec<String> = Vec::new();
    let mut blocklist: Vec<String> = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for directory in directories {
        let Some(tweak) = directory.tweaks.get(mime_type) else {
            for id in directory.apps.keys() {
                let _ = seen.insert(id.clone());
            }
            continue;
        };
        for id in &tweak.additions {
            if !seen.contains(id)
                && !contains(&blocklist, id.as_str())
                && !contains(&hits, id.as_str())
            {
                hits.push(id.clone());
            }
        }
        for id in &tweak.removals {
            if !seen.contains(id)
                && !contains(&blocklist, id.as_str())
                && !contains(&hits, id.as_str())
            {
                blocklist.push(id.clone());
            }
        }
        for id in directory.apps.keys() {
            let _ = seen.insert(id.clone());
        }
    }
    return hits;
}

/// What:
///     Every browser registered for web links,
///     keyed by desktop ID.
/// Why:
///     The picker lists these browsers without letting GIO watch folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function webBrowsers(): Map<string, DesktopBrowser>;
/// ```
pub(crate) fn web_browsers() -> BTreeMap<String, DesktopBrowser> {
    let directories = app_directories();
    let mut identifiers = BTreeSet::new();
    for scheme in WEB_TYPES {
        for id in associated_ids(&directories, scheme) {
            let _ = identifiers.insert(id);
        }
    }
    let mut browsers = BTreeMap::new();
    for identifier in identifiers {
        if identifier == SELECTOR_ID {
            continue;
        }
        let Some(path) = directories
            .iter()
            .find_map(|directory| return directory.apps.get(&identifier))
        else {
            continue;
        };
        if let Some(browser) = parse_desktop_entry(path, &identifier) {
            let _ = browsers.insert(identifier, browser);
        }
    }
    return browsers;
}
