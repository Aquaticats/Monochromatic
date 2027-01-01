#![allow(dead_code)]
//! What:
//! Shared fixtures for the tool-version entry tests:
//! disposable folders under the build directory,
//! environment snapshots and executable stand-in commands.
//! Why:
//! No test may write under the system temporary directory or touch a real home,
//! and a stand-in command lets each case choose exactly what a tool prints and how it ends.

/// Import the sorted map.
/// What:
/// `BTreeMap` is a map that owns its keys and keeps them sorted.
/// Why:
/// The machine view keeps an environment as a sorted map of names to values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment = new Map<string, string>();
/// ```
use std::collections::BTreeMap;

/// Import the operating system text type.
/// What:
/// `OsString` is an owned name whose bytes may be any the operating system allows.
/// Its sibling `String` is always valid UTF-8.
/// Why:
/// Environment variable names and values are stored as `OsString`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OsString = string;
/// ```
use std::ffi::OsString;

/// Import the file functions.
/// What:
/// `fs` is the standard library part that creates,
/// writes and removes files.
/// Why:
/// Each fixture folder and file is made through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the Unix permission constructor.
/// What:
/// `PermissionsExt` is the Unix-specific trait that adds `from_mode` to file permissions.
/// Why:
/// A stand-in command file on `PATH` must look executable to the lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's chmodSync(path, 0o755) sets the same bits.
/// ```
use std::os::unix::fs::PermissionsExt;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a file path lent to a function;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Helpers borrow fixture folders and return new paths they made.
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
/// Import the type of a disposable directory.
/// `TempDir` removes its folder when it is dropped.
/// Why:
/// Every test gets its own folder and leaves nothing behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempSync } from 'node:fs';
/// ```
use tempfile::TempDir;

/// What:
/// Import the switch lists of one prepared segment.
/// `SegmentSwitches` holds the four lists a decision reads.
/// Why:
/// Tests build a segment's switches without loading a configuration file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type SegmentSwitches } from '@monochromatic-dev/async-prompt/reading_the_configuration/configuration_ready_to_use.ts';
/// ```
use async_prompt::reading_the_configuration::configuration_ready_to_use::SegmentSwitches;

/// What:
/// Import one switch entry with its name and off flag.
/// `SwitchEntry` is one item of a switch list.
/// Why:
/// The fixture builder makes one entry per text a test writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type SwitchEntry } from '@monochromatic-dev/async-prompt/reading_the_configuration/configuration_ready_to_use.ts';
/// ```
use async_prompt::reading_the_configuration::configuration_ready_to_use::SwitchEntry;

/// What:
/// Import the loaded configuration result.
/// `LoadedConfiguration` holds the prepared configuration and its notices.
/// Why:
/// The shipped-default test reads segment switches from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type LoadedConfiguration } from '@monochromatic-dev/async-prompt/reading_the_configuration/configuration_ready_to_use.ts';
/// ```
use async_prompt::reading_the_configuration::configuration_ready_to_use::LoadedConfiguration;

/// What:
/// Import the function that loads configuration files from a folder.
/// `load_configuration_from_folder` merges the shipped default and every `.jsonc` file.
/// Why:
/// A fixture folder with no files yields the shipped default's own switch lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loadConfigurationFromFolder } from '@monochromatic-dev/async-prompt/reading_the_configuration/reading_the_configuration_folder.ts';
/// ```
use async_prompt::reading_the_configuration::reading_the_configuration_folder::load_configuration_from_folder;

/// What:
/// Import the machine view that holds the environment.
/// `MachineThePromptRunsOn` keeps a file-tree root and the environment map.
/// Why:
/// Tests pass a snapshot instead of changing this process's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MachineThePromptRunsOn } from '@monochromatic-dev/async-prompt/reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use async_prompt::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// What:
/// The folder under the package's build directory that holds disposable test folders.
/// Why:
/// Scratch lives under the build directory,
/// never under the system temporary directory,
/// as rule `ATH` requires.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_SCRATCH_FOLDER = 'test-scratch';
/// ```
const TEST_SCRATCH_FOLDER: &str = "test-scratch";

/// What:
/// The permission bits for a stand-in executable file.
/// It is the usual `0755`:
/// readable and executable by the owner and executable by others.
/// Why:
/// The program lookup requires at least one execute bit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXECUTABLE_PERMISSIONS = 0o755;
/// ```
const EXECUTABLE_PERMISSIONS: u32 = 0o755;

/// What:
/// The system directories appended to a stand-in's `PATH`.
/// Why:
/// Some stand-in scripts run `/bin/sh` and `sleep` from the usual system directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SYSTEM_PATH_ADDITION = '/usr/bin:/bin';
/// ```
const SYSTEM_PATH_ADDITION: &str = "/usr/bin:/bin";

/// What:
/// Makes one disposable folder for a named test.
/// `TempDir` owns the path and removes the folder when dropped.
/// Why:
/// Every test gets its own folder under the build directory and leaves nothing behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scratchFolder(label: string): TempDir
/// ```
pub fn scratch_folder(label: &str) -> TempDir {
    // What:
    // `env!("CARGO_MANIFEST_DIR")` is the package folder known at compile time,
    // and `.join` adds one path piece at a time.
    // Why:
    // The build's `target` folder is a writable place that is not the system temporary directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = join(packageRoot, 'target', 'test-scratch', label);
    // ```
    let root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(TEST_SCRATCH_FOLDER)
        .join(label);
    fs::create_dir_all(&root).expect("make scratch root");
    // What:
    // `tempdir_in` makes a fresh folder inside the given root and deletes it on drop.
    // Why:
    // The folder is not under `/tmp`,
    // and parallel tests never share one name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return tempfile.tempdirIn(root);
    // ```
    return tempfile::tempdir_in(&root).expect("make scratch directory");
}

/// What:
/// Writes one file,
/// creating its parent folders first.
/// Why:
/// Fixtures need files at names inside folders that may not exist yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeFile(path: string, contents: string): void
/// ```
pub fn write_file(
    path: &Path,
    contents: &str,
) {
    if let Some(parent) = path.parent() {
        // What: `fs::create_dir_all` makes the parent folder and any missing folder above it.
        // Why: The file cannot be made before its folder exists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // mkdirSync(parent, { recursive: true });
        // ```
        fs::create_dir_all(parent).expect("make parent folder");
    }
    // What:
    // `fs::write` writes the borrowed text as the file's whole contents.
    // Why:
    // Each fixture file holds exactly the text the test states.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(path, contents);
    // ```
    fs::write(path, contents).expect("write fixture file");
}

/// What:
/// Makes an environment snapshot with the given variables and the file-tree root `/`.
/// Why:
/// Decision tests need only the environment variables a switch list names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function machineWithVariables(extra: [string, string][]): MachineThePromptRunsOn
/// ```
pub fn machine_with_variables(extra: &[(&str, &str)]) -> MachineThePromptRunsOn {
    // What:
    // `BTreeMap::new()` makes an empty map whose keys stay sorted.
    // Why:
    // The machine view stores variables in a sorted map.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = new Map<string, string>();
    // ```
    let mut environment: BTreeMap<OsString, OsString> = BTreeMap::new();
    for (name, value) in extra {
        // What:
        // `OsString::from` owns a copy of the UTF-8 text,
        // and `.insert` adds the pair to the map.
        // Why:
        // Each pair is one variable the test wants the snapshot to hold.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // environment.set(name, value);
        // ```
        environment.insert(OsString::from(*name), OsString::from(*value));
    }
    // What:
    // The struct literal builds the machine view with `/` as its file-tree root.
    // Why:
    // Decision tests never read system files,
    // so the root is only a placeholder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { root: '/', environment };
    // ```
    return MachineThePromptRunsOn {
        root: PathBuf::from("/"),
        environment,
    };
}

/// What:
/// Makes an environment snapshot whose `PATH` begins with a stand-in commands folder.
/// Why:
/// A runner test must find its stand-in commands without changing this process's `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function machineWithStandIns(standInFolder: string, extra: [string, string][]): MachineThePromptRunsOn
/// ```
pub fn machine_with_stand_ins(
    stand_in_folder: &Path,
    extra: &[(&str, &str)],
) -> MachineThePromptRunsOn {
    // What:
    // `format!` builds the `PATH` value by writing the stand-in folder,
    // a colon,
    // and the system directories.
    // Why:
    // The lookup searches the stand-in folder first and can still find system commands a script calls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = `${standInFolder}:${SYSTEM_PATH_ADDITION}`;
    // ```
    let path_value: String = format!("{}:{SYSTEM_PATH_ADDITION}", stand_in_folder.display());
    let mut variables: Vec<(&str, &str)> = vec![("PATH", path_value.as_str())];
    variables.extend_from_slice(extra);
    return machine_with_variables(&variables);
}

/// What:
/// Writes an executable stand-in command script under a fixture folder.
/// `PathBuf` is the path it made.
/// Why:
/// Each test chooses what its stand-in prints and which status it exits with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeStandIn(folder: string, name: string, body: string): string
/// ```
pub fn write_stand_in(
    folder: &Path,
    name: &str,
    body: &str,
) -> PathBuf {
    // What:
    // `format!` puts the shebang line above the test's shell body.
    // Why:
    // The operating system starts the script with `/bin/sh`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const contents = `#!/bin/sh\n${body}\n`;
    // ```
    let contents: String = format!("#!/bin/sh\n{body}\n");
    // What:
    // `folder.join(name)` builds the path of the stand-in inside the fixture folder.
    // Why:
    // The fixture folder becomes the child's `PATH` entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(folder, name);
    // ```
    let path: PathBuf = folder.join(name);
    write_file(&path, contents.as_str());
    // What:
    // `fs::set_permissions` sets the mode from `Permissions::from_mode`.
    // Why:
    // The program lookup requires an execute bit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(path, EXECUTABLE_PERMISSIONS);
    // ```
    fs::set_permissions(&path, fs::Permissions::from_mode(EXECUTABLE_PERMISSIONS))
        .expect("make stand-in executable");
    return path;
}

/// What:
/// Builds one switch entry from the text a configuration file writes.
/// `SwitchEntry` holds the name and whether a leading `!` turned it off.
/// Why:
/// Tests write switch lists the same way the configuration does,
/// so `!` parsing is checked against the same rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function switchEntry(raw: string): SwitchEntry
/// ```
pub fn switch_entry(raw: &str) -> SwitchEntry {
    // What:
    // `raw.strip_prefix('!')` answers `Some(rest)` for an exclusion and `None` otherwise.
    // Why:
    // A leading `!` turns the entry off when its name is present.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const turnsOff = raw.startsWith('!');
    // const name = turnsOff ? raw.slice(1) : raw;
    // ```
    let (turns_off, name): (bool, &str) = match raw.strip_prefix('!') {
        Some(rest) => (true, rest),
        None => (false, raw),
    };
    // What:
    // The struct literal stores the name as an owned `String` and the off flag as a `bool`.
    // Why:
    // The decision compares the name with folder entries and environment variables.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { name, turnsOff };
    // ```
    return SwitchEntry {
        name: name.to_string(),
        turns_off,
    };
}

/// What:
/// Builds the list of switch entries from the text forms a test writes.
/// Why:
/// Each test's switch list reads as the same `!name` text the configuration uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function switchEntries(raw: string[]): SwitchEntry[]
/// ```
fn switch_entries(raw: &[&str]) -> Vec<SwitchEntry> {
    // What:
    // `.iter()` walks the borrowed list,
    // `.map` calls `switch_entry` for each text,
    // and `.collect()` builds the owned list.
    // Why:
    // The prepared segment stores its switch lists as owned `Vec<SwitchEntry>`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return raw.map(switchEntry);
    // ```
    return raw.iter().map(|text| return switch_entry(text)).collect();
}

/// What:
/// Builds one segment's four switch lists from the text forms a test writes.
/// Why:
/// Every decision test can name all four kinds in one call without repeating the struct fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function switchesWith(files: string[], extensions: string[], folders: string[], environment: string[]): SegmentSwitches
/// ```
pub fn switches_with(
    files: &[&str],
    extensions: &[&str],
    folders: &[&str],
    environment: &[&str],
) -> SegmentSwitches {
    // What:
    // The struct literal fills each of the four lists through `switch_entries`.
    // Why:
    // The decision reads all four from one prepared segment value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return {
    //   files: switchEntries(files),
    //   extensions: switchEntries(extensions),
    //   folders: switchEntries(folders),
    //   environment: switchEntries(environment),
    // };
    // ```
    return SegmentSwitches {
        files: switch_entries(files),
        extensions: switch_entries(extensions),
        folders: switch_entries(folders),
        environment: switch_entries(environment),
    };
}

/// What:
/// Builds a command line as owned `String`s from the words a test writes.
/// Why:
/// `start_entry_command` takes the same `Vec<String>` a prepared `run` field holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commandLine(words: string[]): string[] { return [...words]; }
/// ```
pub fn command_line(words: &[&str]) -> Vec<String> {
    // What:
    // `.iter()` walks the borrowed list and `.map` converts each borrowed word with `.to_string()`.
    // `.collect()` gathers the owned strings into a `Vec<String>`.
    // Why:
    // The runner takes owned arguments like the configuration's `run` list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...words];
    // ```
    return words.iter().map(|word| return word.to_string()).collect();
}

/// What:
/// Loads the configuration from a fixture folder that holds or omits `.jsonc` files.
/// Why:
/// A nodejs test can use the shipped default's own switch lists instead of repeating them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadConfiguration(folder: string): LoadedConfiguration
/// ```
pub fn load_configuration(folder: &Path) -> LoadedConfiguration {
    // What:
    // `load_configuration_from_folder` returns a result of the loaded configuration or an error text.
    // `.expect(...)` takes the loaded configuration out or fails the test with the message.
    // Why:
    // The fixture folder always exists and its files are written by the test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return loadConfigurationFromFolder(folder);
    // ```
    return load_configuration_from_folder(folder).expect("load fixture configuration");
}
