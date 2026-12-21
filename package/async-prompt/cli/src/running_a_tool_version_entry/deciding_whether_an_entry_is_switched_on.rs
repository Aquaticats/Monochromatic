//! What:
//! Decides from a folder and the environment whether a tool-version entry is switched on.
//! Why:
//! Starship switches each tool module on by names in the current folder or variables in the environment,
//! and names starting with `!` turn it off when present.
//! This repeats that decision so what Starship detects keeps showing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function entryIsSwitchedOn(
//!   folder: string,
//!   machine: MachineThePromptRunsOn,
//!   switches: SegmentSwitches,
//! ): boolean;
//! ```

/// Import the set that finds a name quickly.
/// What:
/// `HashSet` is the standard library's table of unique keys that finds one in constant time.
/// Its siblings are `BTreeSet`,
/// which keeps keys sorted,
/// and `Vec`,
/// which allows repeated values and scans them in order.
/// Why:
/// A folder can hold many files and a switch list can be checked for each of them,
/// and the order of names never matters here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const names = new Set<string>();
/// ```
use std::collections::HashSet;

/// Import the bare name of one file or folder.
/// What:
/// `OsString` is an owned name whose bytes may be any the operating system allows.
/// Its sibling `String` is always valid UTF-8.
/// Why:
/// Folder entries come from the operating system as `OsString`,
/// and the lossy conversion keeps the reader close to Starship's own scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a name is a plain string in TS.
/// ```
use std::ffi::OsString;

/// Import the borrowed name of one file extension.
/// What:
/// `OsStr` is a borrowed view of an operating system name.
/// Its sibling `OsString` owns its bytes.
/// Why:
/// `Path::extension` lends the extension of a path,
/// which is enough to copy it into the set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a name is a plain string in TS.
/// ```
use std::ffi::OsStr;

/// Import the folder reading functions.
/// What:
/// `fs` is the part of the standard library that reads and lists files.
/// Its functions hand back a failure as a value instead of throwing it.
/// Why:
/// Detection reads only the children of the current folder,
/// as Starship's directory scan does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdirSync } from 'node:fs';
/// ```
use std::fs;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a file path lent to a function;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// The folder is lent by the caller,
/// and each entry's path is built as an owned `PathBuf`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// Import the compiled switch lists of one segment.
/// `SegmentSwitches` holds the four lists the configuration prepared:
/// files,
/// extensions,
/// folders and environment variables.
/// Why:
/// The decision reads exactly the entries the configuration piece produced,
/// so a `!` exclusion is already split from its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type SegmentSwitches } from '../reading_the_configuration/configuration_ready_to_use.ts';
/// ```
use crate::reading_the_configuration::configuration_ready_to_use::SegmentSwitches;

/// What:
/// Import one switch entry with its name and whether it turns the segment off.
/// `SwitchEntry` is one item of a switch list.
/// Why:
/// Each loop needs to test both whether the entry turns off and whether its name is present.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type SwitchEntry } from '../reading_the_configuration/configuration_ready_to_use.ts';
/// ```
use crate::reading_the_configuration::configuration_ready_to_use::SwitchEntry;

/// What:
/// Import the machine view that holds the environment variables.
/// `MachineThePromptRunsOn` keeps a file-tree root and the environment map.
/// Why:
/// Tests pass an environment snapshot instead of changing this process's variables,
/// and the real prompt passes its own environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MachineThePromptRunsOn } from '../reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// What:
/// The names one folder holds,
/// grouped the way Starship's scan groups them.
/// `file_names` holds every non-folder child's name,
/// `extensions` holds the last and whole suffixes of non-hidden files,
/// and `folders` holds every child folder's name.
/// Why:
/// A positive file name can match only a file,
/// an extension only a non-hidden file's suffix,
/// and a folder name only a direct child folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderNames = {
///   fileNames: Set<string>;
///   extensions: Set<string>;
///   folders: Set<string>;
/// };
/// ```
struct FolderNames {
    /// The names of the files and other non-folder entries directly in the folder.
    file_names: HashSet<String>,
    /// The extensions of non-hidden files directly in the folder.
    extensions: HashSet<String>,
    /// The names of the folders directly in the folder.
    folders: HashSet<String>,
}

/// What:
/// Reads the direct children of one folder into the three name sets.
/// `Option<FolderNames>` is either those sets or nothing when the folder cannot be listed.
/// Why:
/// A folder that cannot be read matches no file,
/// extension or folder switch,
/// while an environment switch can still switch the entry on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namesInFolder(folder: string): FolderNames | undefined
/// ```
fn names_in_folder(folder: &Path) -> Option<FolderNames> {
    // What:
    // `fs::read_dir` lists the folder's direct children as an iterator of results.
    // `.ok()` turns the `Result` into an `Option`, dropping the failure.
    // `?` returns `None` from this function when the folder cannot be listed.
    // Why:
    // A missing or unreadable folder has no names to match,
    // as Starship's `try_begin_scan` stops its module there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let entries;
    // try { entries = readdirSync(folder, { withFileTypes: false }); } catch { return undefined; }
    // ```
    let entries = fs::read_dir(folder).ok()?;
    // What:
    // `HashSet::new()` makes an empty set that finds a name in constant time.
    // Why:
    // Each of the three kinds of name is collected before any switch list is checked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileNames = new Set<string>();
    // ```
    let mut file_names: HashSet<String> = HashSet::new();
    // `HashSet::new()` makes the empty set of extensions.
    let mut extensions: HashSet<String> = HashSet::new();
    // `HashSet::new()` makes the empty set of folder names.
    let mut folders: HashSet<String> = HashSet::new();
    // What:
    // `for` walks the folder's entries one by one.
    // Why:
    // Every direct child is classified as a folder or a non-folder file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entryResult of entries) {
    // ```
    for entry_result in entries {
        // What:
        // `match` extracts the entry from a successful listing item;
        // an item that cannot be read is skipped with `continue`.
        // Why:
        // One unreadable entry must not hide the other names in the folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let entry;
        // try { entry = entryResult; } catch { continue; }
        // ```
        let entry = match entry_result {
            Ok(entry) => entry,
            Err(_unreadable_entry) => continue,
        };
        // What:
        // `entry.path()` builds the full path of the child,
        // and `entry.file_name()` owns its bare name as an `OsString`.
        // Why:
        // The bare name is what a switch list matches,
        // and the full path is what asks whether it is a folder and takes its extension.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = join(folder, entry.name);
        // const fileNameOs = entry.name;
        // ```
        let path: PathBuf = entry.path();
        let file_name_os: OsString = entry.file_name();
        // What:
        // `.to_string_lossy()` borrows the name as UTF-8 text,
        // replacing any invalid bytes with `U+FFFD`,
        // and `.into_owned()` copies it into a `String` that outlives the `OsString`.
        // Why:
        // Starship's scan stores lossy names,
        // and switch entries in the configuration are UTF-8 text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fileName = String(fileNameOs);
        // ```
        let file_name: String = file_name_os.to_string_lossy().into_owned();
        // What:
        // `path.is_dir()` asks the file system whether the path is a folder,
        // following a symbolic link to its target.
        // Why:
        // Starship follows symlinks by default,
        // so a link to a folder counts as a folder and a link to a file counts as a file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const isDirectory = statSync(path).isDirectory();
        // ```
        let is_directory: bool = path.is_dir();
        if is_directory {
            // What: `folders.insert(file_name)` stores the folder's bare name in the set.
            // Why: A folder switch matches a direct child folder by name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // folders.add(fileName);
            // ```
            folders.insert(file_name);
            continue;
        }
        if !file_name.starts_with('.') {
            // What:
            // `path.extension()` lends the last part after a dot as an `Option<&OsStr>`.
            // `if let Some(extension_name)` runs for a name that has one.
            // Why:
            // A hidden file does not contribute an extension in Starship's scan.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!fileName.startsWith('.')) {
            //   const extension = extname(path).slice(1);
            //   if (extension !== undefined) extensions.add(extension);
            // }
            // ```
            let extension: Option<&OsStr> = path.extension();
            if let Some(extension_name) = extension {
                // What: `.to_string_lossy().into_owned()` copies the extension into an owned `String`.
                // Why: The extension set holds owned names for the switch comparison.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // extensions.add(String(extension));
                // ```
                extensions.insert(extension_name.to_string_lossy().into_owned());
            }
            // What:
            // `file_name.split_once('.')` splits at the first dot into the part before and the whole suffix after it.
            // `if let Some((before_dot, suffix))` runs only for a name that contains a dot.
            // Why:
            // Starship records both the last component and the whole suffix after the first dot,
            // so `build.gradle.kts` matches both `kts` and `gradle.kts`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const dot = fileName.indexOf('.');
            // if (dot !== -1) {
            //   const suffix = fileName.slice(dot + 1);
            //   extensions.add(suffix);
            // }
            // ```
            let split_at_first_dot: Option<(&str, &str)> = file_name.split_once('.');
            if let Some((_before_dot, suffix)) = split_at_first_dot {
                // What: `.to_string()` allocates an owned copy of the borrowed suffix.
                // Why: The extension set owns its names past this loop iteration.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // extensions.add(suffix);
                // ```
                extensions.insert(suffix.to_string());
            }
        }
        // What: `file_names.insert(file_name)` stores a non-folder entry's bare name.
        // Why: A file switch matches a file by name, including a hidden file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fileNames.add(fileName);
        // ```
        file_names.insert(file_name);
    }
    // What:
    // The struct literal packs the three sets into one value;
    // `Some(...)` wraps it as the present case of `Option`.
    // Why:
    // The caller needs both the sets and the fact that the folder could be read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { fileNames, extensions, folders };
    // ```
    return Some(FolderNames {
        file_names,
        extensions,
        folders,
    });
}

/// What:
/// Says whether one folder-name switch list has a matching name with the wanted effect.
/// `turns_off` chooses between entries that turn the entry off and entries that turn it on.
/// Why:
/// The same loop checks both positives and exclusions without repeating the name lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anyFolderNameMatches(names: Set<string>, entries: SwitchEntry[], turnsOff: boolean): boolean
/// ```
fn any_folder_name_matches(
    names: &HashSet<String>,
    entries: &[SwitchEntry],
    turns_off: bool,
) -> bool {
    for entry in entries {
        if entry.turns_off != turns_off {
            continue;
        }
        // What:
        // `.contains(entry.name.as_str())` looks the switch's name up in the set,
        // borrowing the entry's owned name as a `&str`.
        // Why:
        // A switch entry matches only a present name of its own kind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const present = names.has(entry.name);
        // ```
        let present: bool = names.contains(entry.name.as_str());
        if present {
            return true;
        }
    }
    return false;
}

/// What:
/// Says whether any file,
/// extension or folder switch matches the names read from the folder.
/// `folder_names` is `None` when the folder could not be read.
/// Why:
/// Starship checks the three folder lists together:
/// any positive match switches the module on,
/// and any exclusion turns it off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderMatches(folderNames: FolderNames | undefined, switches: SegmentSwitches, turnsOff: boolean): boolean
/// ```
fn folder_matches(
    folder_names: Option<&FolderNames>,
    switches: &SegmentSwitches,
    turns_off: bool,
) -> bool {
    // What:
    // `let Some(names) = folder_names else { return false; }` extracts the present value
    // or returns early when the folder could not be read.
    // Why:
    // An unreadable folder matches no name in its three lists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (folderNames === undefined) return false;
    // const names = folderNames;
    // ```
    let Some(names) = folder_names else {
        return false;
    };
    return any_folder_name_matches(&names.file_names, &switches.files, turns_off)
        || any_folder_name_matches(&names.extensions, &switches.extensions, turns_off)
        || any_folder_name_matches(&names.folders, &switches.folders, turns_off);
}

/// What:
/// Says whether one environment-variable switch list has a present variable with the wanted effect.
/// Why:
/// A variable counts as present even when its value is empty,
/// as Starship's `var_os(...).is_some()` check does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anyEnvironmentVariableMatches(machine: MachineThePromptRunsOn, entries: SwitchEntry[], turnsOff: boolean): boolean
/// ```
fn any_environment_variable_matches(
    machine: &MachineThePromptRunsOn,
    entries: &[SwitchEntry],
    turns_off: bool,
) -> bool {
    for entry in entries {
        if entry.turns_off != turns_off {
            continue;
        }
        // What:
        // `machine.variable(name)` looks the variable up in the machine's environment map,
        // and `.is_some()` says whether it is set at all.
        // Why:
        // Starship checks presence with `env::var_os(...).is_some()`,
        // so an empty value still counts as set.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const present = machine.variables.has(entry.name);
        // ```
        let variable_present: bool = machine.variable(entry.name.as_str()).is_some();
        if variable_present {
            return true;
        }
    }
    return false;
}

/// What:
/// Says whether one switch entry switches the entry on.
/// Why:
/// The environment rule asks whether its list names any positive variable,
/// and a named function satisfies the closure rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entryTurnsOn = (entry: SwitchEntry): boolean => !entry.turnsOff;
/// ```
fn entry_turns_on(
    entry: &SwitchEntry,
) -> bool {
    // What:
    // `!entry.turns_off` inverts the flag that says the name turns the entry off.
    // Why:
    // A positive entry is the one whose name switches the entry on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return !entry.turnsOff;
    // ```
    return !entry.turns_off;
}

/// What:
/// Decides whether one tool-version entry is switched on in a folder and an environment.
/// Why:
/// The worker asks this before starting an entry's command,
/// and a name whose presence turns the entry off beats any matching positive name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryIsSwitchedOn(folder: string, machine: MachineThePromptRunsOn, switches: SegmentSwitches): boolean {
///   const folderNames = namesInFolder(folder);
///   if (folderMatches(folderNames, switches, true)) return false;
///   if (anyEnvironmentVariableMatches(machine, switches.environment, true)) return false;
///   const folderSwitchOn = hasFolderLists(switches) && folderMatches(folderNames, switches, false);
///   const envHasPositive = switches.environment.some((entry) => !entry.turns_off);
///   const envSwitchOn = switches.environment.length > 0
///     && (!envHasPositive || anyEnvironmentVariableMatches(machine, switches.environment, false));
///   return folderSwitchOn || envSwitchOn;
/// }
/// ```
pub fn entry_is_switched_on(
    folder: &Path,
    machine: &MachineThePromptRunsOn,
    switches: &SegmentSwitches,
) -> bool {
    let folder_names: Option<FolderNames> = names_in_folder(folder);
    // What:
    // The three folder lists and the environment list are checked for exclusions first.
    // Why:
    // Starship's scan requires every negated name to be absent before any positive name counts,
    // and an excluded environment variable turns the entry off the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (folderMatches(folderNames, switches, true)) return false;
    // if (anyEnvironmentVariableMatches(machine, switches.environment, true)) return false;
    // ```
    if folder_matches(folder_names.as_ref(), switches, true) {
        return false;
    }
    if any_environment_variable_matches(machine, &switches.environment, true) {
        return false;
    }
    // What:
    // `has_folder_lists` says whether the entry declares any file,
    // extension or folder switch at all.
    // Why:
    // An entry with no folder switch lists has no folder match to switch it on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hasFolderLists = switches.files.length > 0
    //   || switches.extensions.length > 0
    //   || switches.folders.length > 0;
    // ```
    let has_folder_lists: bool = !switches.files.is_empty()
        || !switches.extensions.is_empty()
        || !switches.folders.is_empty();
    // What:
    // `folder_positive` is true when a folder switch list has at least one positive name present.
    // Why:
    // A negative-only folder list never switches an entry on, as Starship's folder scan requires one positive name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folderPositive = hasFolderLists && folderMatches(folderNames, switches, false);
    // ```
    let folder_positive: bool =
        has_folder_lists && folder_matches(folder_names.as_ref(), switches, false);
    // What:
    // `environment_has_positive_entry` walks the environment switch list to see whether any entry switches on.
    // Why:
    // Starship's `detect_env_vars` treats a list of only exclusions as "on unless one is present",
    // while a list with a positive name needs that name present.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environmentHasPositive = switches.environment.some((entry) => !entry.turns_off);
    // ```
    let environment_has_positive_entry: bool = switches.environment.iter().any(entry_turns_on);
    let environment_list_present: bool = !switches.environment.is_empty();
    // What:
    // The environment switch is on when the list is non-empty and either has no positive entry
    // or a positive variable is present.
    // Why:
    // An empty list adds no switch,
    // and a non-empty list follows Starship's environment detection rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environmentSwitchOn = environmentListPresent
    //   && (!environmentHasPositive || anyEnvironmentVariableMatches(machine, switches.environment, false));
    // ```
    let environment_positive: bool =
        any_environment_variable_matches(machine, &switches.environment, false);
    let environment_switch_on: bool =
        environment_list_present && (!environment_has_positive_entry || environment_positive);
    // What:
    // The tail returns whether either the folder switch or the environment switch turned the entry on.
    // Why:
    // An entry with a marked file or folder and one with a set variable should each show.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return folderPositive || environmentSwitchOn;
    // ```
    return folder_positive || environment_switch_on;
}
