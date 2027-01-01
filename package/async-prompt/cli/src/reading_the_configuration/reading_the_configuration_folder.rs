//! What:
//! Finds the configuration folder and reads every `.jsonc` file in it.
//! Why:
//! A missing folder means the shipped default,
//! and a file that does not parse falls back to the default with a notice instead of stopping the prompt.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function configDirectory(): string;
//! function listConfigurationFiles(directory: string): string[];
//! function loadConfigurationFromFolder(directory: string): LoadedConfiguration;
//! ```

/// Import the environment variables.
/// What:
/// `env` is the part of the standard library that knows how this program was started:
/// its variables and its arguments.
/// A variable that is not set comes back as `None` instead of an empty text.
/// Why:
/// The folder is under `XDG_CONFIG_HOME` when that is set,
/// and under `HOME` when it is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const home: string | undefined = process.env.HOME;
/// ```
use std::env;

/// Import the file functions.
/// What:
/// `fs` is the part of the standard library that reads,
/// writes and lists files.
/// Its functions wait until the work is done and hand back a failure as a value instead of throwing it.
/// Why:
/// Lists the folder and reads the files in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdirSync, readFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the operating system's borrowed text.
/// What:
/// `OsStr` is a borrowed text slice in the operating system's own encoding,
/// which need not be valid UTF-8.
/// Its sibling `OsString` owns its bytes and can be kept;
/// its sibling `str` is always valid UTF-8 and would refuse some folder names.
/// Why:
/// The folder comes from environment variables,
/// and `config_directory_from` borrows them so tests can pass them without touching the environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: environment values are strings in TS.
/// ```
use std::ffi::OsStr;

/// Import the path that is only lent.
/// What:
/// `Path` is a file path that belongs to someone else.
/// A function that takes one can look at it but cannot keep it;
/// its sibling `PathBuf` owns its text.
/// Why:
/// Reading a folder and merging a file only look at their paths,
/// so being lent one is enough.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text and can grow.
/// Its sibling `Path` is the same thing,
/// only lent.
/// Why:
/// The folder path and the notice paths are kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// What:
/// Import the functions and errors that read JSONC into types.
/// `monochromatic-jsonc-edit` is the JSONC library of this repository.
/// `parse_jsonc_as` reads a whole text,
/// `JsoncReadError` says whether the text is no JSONC or only holds something unexpected.
/// Why:
/// This package says what a configuration file holds and never takes one apart by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// declare function parseJsoncAs<T>(source: string): T;
/// ```
use monochromatic_jsonc_edit::{
    JsoncReadError,
    parse_jsonc_as,
};

/// What:
/// Import what a configuration file may hold.
/// Why:
/// Each file is read into these types before it is merged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WrittenConfiguration } from './configuration_as_written.ts';
/// ```
use crate::reading_the_configuration::configuration_as_written::WrittenConfiguration;

/// What:
/// Import the notice type.
/// Why:
/// A file that cannot be read or parsed is reported as a notice naming the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Notice } from './configuration_mistakes.ts';
/// ```
use crate::reading_the_configuration::configuration_mistakes::Notice;

/// What:
/// Import the loaded configuration and the merged configuration types.
/// Why:
/// The files are merged into one shape and then prepared into the ready configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LoadedConfiguration } from './configuration_ready_to_use.ts';
/// import { MergedConfiguration, mergeWrittenConfiguration } from './merging_configuration_files.ts';
/// ```
use crate::reading_the_configuration::configuration_ready_to_use::LoadedConfiguration;

/// What:
/// Import the merged configuration and its merge function.
/// Why:
/// The default and every file are combined into this one shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MergedConfiguration, mergeWrittenConfiguration } from './merging_configuration_files.ts';
/// ```
use crate::reading_the_configuration::merging_configuration_files::{
    MergedConfiguration,
    merge_written_configuration,
};

/// What:
/// Import the preparation step.
/// Why:
/// The merged configuration is compiled and its mistakes become notices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { prepareConfiguration } from './preparing_the_configuration.ts';
/// ```
use crate::reading_the_configuration::preparing_the_configuration::prepare_configuration;

/// What:
/// Import the shipped default and the name a notice gives it.
/// Why:
/// Every person's file is merged onto the default,
/// and a mistake in the default still needs a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SHIPPED_DEFAULT, SHIPPED_DEFAULT_NAME } from './shipped_default.ts';
/// ```
use crate::reading_the_configuration::shipped_default::{
    SHIPPED_DEFAULT,
    SHIPPED_DEFAULT_NAME,
};

/// What:
/// Import the operating system choice and the chooser for this process.
/// Why:
/// The configuration folder follows a Unix rule or a Windows rule,
/// and the real reader asks which system this binary runs on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OperatingSystem, operatingSystemOfThisProcess } from '../knowing_the_operating_system/operating_system.ts';
/// ```
use crate::knowing_the_operating_system::operating_system::{
    OperatingSystem,
    operating_system_of_this_process,
};

/// Import the check for an absolute path.
/// What:
/// `path_is_absolute_on` says whether a path names one place on the given system,
/// whatever folder a person stands in.
/// Why:
/// Only such a home folder may be used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pathIsAbsoluteOn } from '../knowing_the_operating_system/paths_on_the_operating_system.ts';
/// ```
use crate::knowing_the_operating_system::paths_on_the_operating_system::path_is_absolute_on;

/// Import the shared rule for where a tool keeps its files.
/// What:
/// `tool_folders` gives the folders of one tool on one system,
/// `Environment` holds the variables it reads,
/// and `PublisherPlacement::Everywhere` puts `monochromatic-dev` above the tool's folder on every system.
/// Why:
/// Every tool of this repository answers this question the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { toolFolders } from '@monochromatic-dev/fs-path-tool-folders/ts';
/// ```
use monochromatic_tool_folders::{
    Environment,
    PublisherPlacement,
    tool_folders,
};

/// What:
/// The folder this program's configuration files live in.
/// Why:
/// Both the Unix and Windows rules end with this one folder name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONFIGURATION_FOLDER_NAME = 'async-prompt';
/// ```
const CONFIGURATION_FOLDER_NAME: &str = "async-prompt";

/// What:
/// Works out the configuration folder from the operating system and the environment values.
/// `home` is the person's home folder,
/// which counts only as an absolute path.
/// Why:
/// Tests pass values directly without changing the process environment.
/// A relative home would make this read the folder a person stands in,
/// whose files could then name commands to run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configDirectoryFrom(
///   operatingSystem: OperatingSystem,
///   xdgConfigHome: string | undefined,
///   home: string | undefined,
///   appdata: string | undefined,
/// ): string
/// ```
pub fn config_directory_from(
    operating_system: OperatingSystem,
    xdg_config_home: Option<&OsStr>,
    home: Option<&OsStr>,
    appdata: Option<&OsStr>,
) -> Result<PathBuf, String> {
    // What:
    // `.map(OsStr::to_os_string)` copies a borrowed value, `..Environment::default()` leaves every other variable unset,
    // and `.filter(...)` drops a home folder that is not absolute.
    // Why:
    // The shared rule reads owned values, and only these three decide this folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { config } = toolFolders({ tool: 'async-prompt', platform, environment: { XDG_CONFIG_HOME, APPDATA }, home });
    // ```
    let folders = tool_folders(
        OsStr::new(CONFIGURATION_FOLDER_NAME),
        PublisherPlacement::Everywhere,
        operating_system.in_the_folder_rule(),
        &Environment {
            xdg_config_home: xdg_config_home.map(OsStr::to_os_string),
            appdata: appdata.map(OsStr::to_os_string),
            ..Environment::default()
        },
        home.filter(|folder| return path_is_absolute_on(operating_system, folder)),
    );
    // What:
    // `.ok_or_else(...)` turns a missing folder into the failure case with a message.
    // Why:
    // With no folder to read, the hook leaves its plain prompt and says which variables are missing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (config === undefined) throw new Error(...);
    // ```
    return folders.config.ok_or_else(|| {
        return match operating_system {
            OperatingSystem::Unix => {
                String::from("neither HOME nor XDG_CONFIG_HOME is set to an absolute path")
            }
            OperatingSystem::Windows => String::from(
                "none of APPDATA, USERPROFILE and XDG_CONFIG_HOME is set to an absolute path",
            ),
        };
    });
}

/// What:
/// The configuration folder path for the current user.
/// Why:
/// Config files come only from the person's own folder for the system they run on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configDirectory(): string
/// ```
pub fn config_directory() -> Result<PathBuf, String> {
    // `operating_system` is the system this program was built for.
    let operating_system: OperatingSystem = operating_system_of_this_process();
    // What:
    // `env::var_os` reads one variable, and `.as_deref()` borrows its text when it is set.
    // Why:
    // The folder depends on the system, these two variables and the home folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return configDirectoryFrom(system, process.env.XDG_CONFIG_HOME, process.env[homeVariable(system)], process.env.APPDATA);
    // ```
    return config_directory_from(
        operating_system,
        env::var_os("XDG_CONFIG_HOME").as_deref(),
        env::var_os(operating_system.home_variable()).as_deref(),
        env::var_os("APPDATA").as_deref(),
    );
}

/// What:
/// Lists the `.jsonc` files directly in the configuration folder in byte order of their names.
/// Why:
/// Dot names are passed over,
/// and only files directly in the folder are read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listConfigurationFiles(directory: string): string[]
/// ```
pub fn list_configuration_files(directory: &Path) -> Result<Vec<PathBuf>, String> {
    // A person who has no configuration yet has no such folder,
    // and that is no mistake.
    let entries = match fs::read_dir(directory) {
        Ok(reader) => reader,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(format!(
                "cannot read configuration folder {}: {error}",
                directory.display()
            ));
        }
    };
    // The name is kept beside the path,
    // because the order goes by it.
    let mut named_files: Vec<(Vec<u8>, PathBuf)> = Vec::new();
    for entry_result in entries {
        // What:
        // `map_err` replaces a failure and leaves a success alone,
        // and the `?` passes the failure on.
        // Why:
        // A folder can go away while it is being read,
        // and the message should say which one it was.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entry = readDirectoryEntry(entryResult);
        // ```
        let entry = entry_result.map_err(|error| {
            return format!(
                "cannot list configuration folder {}: {error}",
                directory.display()
            );
        })?;
        // `as_encoded_bytes` lends each file name's platform encoding bytes without copying them;
        // `.to_vec()` copies them into the list's owned `Vec<u8>`.
        let name_bytes: Vec<u8> = entry.file_name().as_encoded_bytes().to_vec();
        // Files that start with a dot are hidden,
        // and some editors keep such a copy while a file is open.
        if name_bytes.first() == Some(&b'.') || !name_bytes.ends_with(b".jsonc") {
            continue;
        }
        let path: PathBuf = entry.path();
        // A folder can be called `old.jsonc` too.
        if !path.is_file() {
            continue;
        }
        named_files.push((name_bytes, path));
    }
    // What:
    // `cmp` says which of two names comes first,
    // byte by byte.
    // Why:
    // The order decides which file wins,
    // so it has to be the same on every computer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // namedFiles.sort((a, b) => Buffer.compare(a.name, b.name));
    // ```
    named_files.sort_by(|left, right| return left.0.cmp(&right.0));
    // What:
    // `into_iter` takes the list apart,
    // `map` keeps the second half of each pair,
    // and `collect` makes a list again.
    // Why:
    // The names have done their work once the order is settled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return namedFiles.map(([, path]) => path);
    // ```
    return Ok(named_files
        .into_iter()
        .map(|(_, path)| return path)
        .collect());
}

/// What:
/// Reads and prepends the shipped default and every configuration file in the folder.
/// Why:
/// A file that cannot be read or parsed becomes a notice and leaves the default in place,
/// while every other file still counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadConfigurationFromFolder(directory: string): LoadedConfiguration
/// ```
pub fn load_configuration_from_folder(directory: &Path) -> Result<LoadedConfiguration, String> {
    // What:
    // `MergedConfiguration::default()` makes one with no lines and no segments.
    // Why:
    // The default and every file add their parts to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let merged: MergedConfiguration = { lines: [], segments: new Map() };
    // ```
    let mut merged: MergedConfiguration = MergedConfiguration::default();
    // What:
    // `parse_jsonc_as` reads the shipped default into the same type as a person's file.
    // `expect` takes the value out and ends the program if our own default were broken.
    // Why:
    // The default is part of the program,
    // so a failure here is a defect in this package and not in a person's file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shipped: WrittenConfiguration = parseJsoncAs(SHIPPED_DEFAULT);
    // ```
    let shipped: WrittenConfiguration =
        parse_jsonc_as(SHIPPED_DEFAULT).expect("shipped default configuration is valid JSONC");
    // What:
    // `Path::new(...)` lends the default's notice label as a path.
    // Why:
    // A merge records the source of every field as a path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mergeWrittenConfiguration(merged, shipped, SHIPPED_DEFAULT_NAME);
    // ```
    merge_written_configuration(&mut merged, shipped, Path::new(SHIPPED_DEFAULT_NAME));
    // What:
    // `Vec::new()` makes an empty growable list of notices.
    // Why:
    // File failures and preparation mistakes both go here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const notices: Notice[] = [];
    // ```
    let mut notices: Vec<Notice> = Vec::new();
    let mut parse_failures: Vec<PathBuf> = Vec::new();
    for path in list_configuration_files(directory)? {
        // What:
        // `match` reads the file as UTF-8 text and handles a read failure.
        // Why:
        // A file that cannot be read cannot be trusted,
        // so it is reported and the default covers it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let source;
        // try { source = readFileSync(path, 'utf8'); } catch (error) { notices.push(...); parseFailures.push(path); continue; }
        // ```
        match fs::read_to_string(&path) {
            Ok(source) => {
                // What:
                // `match` on the parse result handles valid text and both failure kinds.
                // Why:
                // A syntax error has a line and a shape error names the key.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // try { mergeWrittenConfiguration(merged, parseJsoncAs(source), path); }
                // catch (error) { notices.push(...); parseFailures.push(path); }
                // ```
                match parse_jsonc_as::<WrittenConfiguration>(&source) {
                    Ok(written) => merge_written_configuration(&mut merged, written, &path),
                    Err(JsoncReadError::Syntax {
                        position,
                        message,
                    }) => {
                        notices.push(Notice {
                            path: path.clone(),
                            rule: None,
                            message: format!(
                                "not valid .jsonc on line {}: {message}",
                                position.line
                            ),
                        });
                        parse_failures.push(path);
                    }
                    Err(JsoncReadError::Shape {
                        error,
                    }) => {
                        notices.push(Notice {
                            path: path.clone(),
                            rule: None,
                            message: error.to_string(),
                        });
                        parse_failures.push(path);
                    }
                }
            }
            Err(error) => {
                notices.push(Notice {
                    path: path.clone(),
                    rule: None,
                    message: format!("cannot read configuration file: {error}"),
                });
                parse_failures.push(path);
            }
        }
    }
    // What:
    // `?` passes a failure to list the folder to the caller.
    // Why:
    // The folder is the one thing that cannot be handled a file at a time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return prepareConfiguration(merged, parseFailures, notices);
    // ```
    return Ok(prepare_configuration(merged, &parse_failures, notices));
}

/// What:
/// Reads the configuration folder of the current user.
/// Why:
/// This is the one call the rest of the program makes to get the configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadConfiguration(): LoadedConfiguration
/// ```
pub fn load_configuration() -> Result<LoadedConfiguration, String> {
    // What:
    // `?` passes a failure to find the folder to the caller.
    // Why:
    // With no folder path there is nothing to read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = configDirectory();
    // return loadConfigurationFromFolder(directory);
    // ```
    let directory: PathBuf = config_directory()?;
    return load_configuration_from_folder(&directory);
}
