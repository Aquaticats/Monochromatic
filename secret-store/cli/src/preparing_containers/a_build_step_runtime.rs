//! What:
//! Does the work of `secret precreate` for one step of a build,
//! and then becomes the real runtime of the container.
//! Why:
//! Podman refuses the stage before a container is created during a build,
//! so the program in front of Podman names this program as the runtime of each step.
//! It is started under another name,
//! which is a link to the command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function becomeTheRuntime(args: string[]): never
//! ```

/// What:
/// Texts of the system.
/// Why:
/// The arguments and the search path can hold any bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::{
    OsStr,
    OsString,
};

/// What:
/// Files,
/// folders and permissions.
/// Why:
/// The settings are read from the bundle and written back in one step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, statSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// A failure of a step is told in words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Error.
/// ```
use std::io;

/// What:
/// Whether a file may be started and who may read a settings file.
/// Why:
/// Only an executable is a runtime,
/// and the settings keep their permissions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, constants } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;

/// What:
/// Replacing this program by another one.
/// Why:
/// The real runtime must have the same process and the same arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: Node.js can only start a second program.
/// ```
use std::os::unix::process::CommandExt;

/// What:
/// The types for paths.
/// Why:
/// The bundle and its settings have paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// Another program and the arguments for it.
/// Why:
/// The real runtime is started with the arguments of this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// What:
/// Replacing a file at once.
/// Why:
/// The runtime must not find half of the settings of its step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeInOneStep } from '../keeping_secrets_in_files/writing_a_file_in_one_step.ts';
/// ```
use crate::keeping_secrets_in_files::writing_a_file_in_one_step::{
    Access,
    write_in_one_step,
};

/// What:
/// Writing a line into the journal.
/// Why:
/// A build has no terminal where the mistake of this step could be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { journal } from '../telling_the_person/lines_in_the_journal.ts';
/// ```
use crate::telling_the_person::lines_in_the_journal::journal;

/// What:
/// Asking the service where it listens.
/// Why:
/// The settings of a step name the port of the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { portOfTheService } from './port_of_the_service.ts';
/// ```
use crate::preparing_containers::port_of_the_service::port_of_the_service;

/// What:
/// Changing the settings of one container.
/// Why:
/// A step of a build gets the same work as a container that Podman starts itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Around, outputForOneContainer } from './settings_for_a_container.ts';
/// ```
use crate::preparing_containers::changing_the_settings_of_a_container::{
    kept_inside_a_panic,
    output_for_one_container,
};

/// What:
/// The places of one person for one container.
/// Why:
/// The runtime change uses the same settings as a container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Around } from './settings_for_a_container.ts';
/// ```
use crate::preparing_containers::settings_for_a_container::Around;

/// What:
/// The runtimes of containers,
/// best first.
/// Why:
/// `crun` is the usual runtime that Podman uses,
/// and `runc` is there where it is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUNTIMES = ['crun', 'runc'];
/// ```
const RUNTIMES: [&str; 2] = ["crun", "runc"];

/// What:
/// The settings file in a bundle.
/// Why:
/// Podman and every runtime read the settings from this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SETTINGS_FILE = 'config.json';
/// ```
const SETTINGS_FILE: &str = "config.json";

/// What:
/// The options before the command that take a separate value.
/// Why:
/// A value that happens to be the word `create` is not the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPTIONS_WITH_A_VALUE = ['--root', '--log' /* ... */];
/// ```
const OPTIONS_WITH_A_VALUE: [&str; 9] = [
    "--root",
    "--log",
    "--log-format",
    "--log-level",
    "--preserve-fds",
    "--criu",
    "--cgroup-manager",
    "--tmpdir",
    "--hooks-dir",
];

/// What:
/// The place of the command among the arguments of an OCI runtime.
/// Why:
/// The word `create` counts only here and not as the value of another option.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commandIndex(args: string[]): number | undefined
/// ```
fn command_index(arguments: &[OsString]) -> Option<usize> {
    let mut index: usize = 0;
    while index < arguments.len() {
        let argument: &OsString = &arguments[index];
        let Some(text) = argument.to_str() else {
            return Some(index);
        };
        if text == "--" {
            return arguments.get(index + 1).map(|_| return index + 1);
        }
        if !text.starts_with('-') {
            return Some(index);
        }
        if text.contains('=') || !OPTIONS_WITH_A_VALUE.contains(&text) {
            index += 1;
        } else {
            index += 2;
        }
    }
    return None;
}

/// What:
/// The folder behind `--bundle` when this runtime is asked to create a container.
/// `None` means that this invocation is not a creation.
/// Why:
/// Only creation reads and changes the settings of a step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bundleToCreate(args: string[]): string | undefined
/// ```
fn bundle_to_create(arguments: &[OsString]) -> Option<PathBuf> {
    let command: usize = command_index(arguments)?;
    if arguments.get(command)? != "create" {
        return None;
    }
    let mut bundle: Option<PathBuf> = None;
    let mut index: usize = command + 1;
    while index < arguments.len() {
        let argument: &OsString = &arguments[index];
        if argument == "--bundle" || argument == "-b" {
            if let Some(next) = arguments.get(index + 1) {
                bundle = Some(PathBuf::from(next));
                index += 1;
            }
        } else if let Some(text) = argument.to_str()
            && let Some(path) = text.strip_prefix("--bundle=")
        {
            bundle = Some(PathBuf::from(path));
        }
        index += 1;
    }
    return bundle;
}

/// What:
/// Whether a file exists and may be started.
/// Why:
/// A folder or a text with the name of a runtime is not the runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const canBeStarted = (path: string) => statSync(path).isFile() && (mode & 0o111) !== 0;
/// ```
fn can_be_started(path: &Path) -> bool {
    return match fs::metadata(path) {
        Ok(details) => details.is_file() && details.permissions().mode() & 0o111 != 0,
        Err(_) => false,
    };
}

/// What:
/// Finds `crun`,
/// or `runc` where there is no `crun`.
/// `search_path` is the folders of `PATH`.
/// Why:
/// A `runc` in an earlier folder of `PATH` must not win over a `crun` in a later one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findRuntime(searchPath: string): string
/// ```
pub fn find_runtime(search_path: &OsStr) -> Result<PathBuf, String> {
    let folders: Vec<PathBuf> = std::env::split_paths(search_path).collect();
    for name in RUNTIMES {
        for folder in &folders {
            let candidate: PathBuf = folder.join(name);
            if can_be_started(&candidate) {
                return match fs::canonicalize(&candidate) {
                    Ok(real) => Ok(real),
                    Err(_) => Ok(candidate),
                };
            }
        }
    }
    return Err(String::from(
        "neither crun nor runc was found in the folders of PATH",
    ));
}

/// What:
/// Writes the changed settings of a bundle in one step.
/// Why:
/// The runtime that follows must read either the old settings or the new whole ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeSettings(path: string, bytes: Uint8Array): void
/// ```
fn write_settings(
    path: &Path,
    bytes: &[u8],
) -> Result<(), String> {
    let mode: u32 = match fs::metadata(path) {
        Ok(details) => details.permissions().mode() & 0o777,
        Err(_) => 0o644,
    };
    let name: std::ffi::OsString =
        std::ffi::OsString::from(format!(".config.json.secret-{}.new", std::process::id()));
    let temporary: PathBuf = path.with_file_name(name);
    return match write_in_one_step(
        path,
        &temporary,
        bytes,
        Access {
            mode,
            group: None,
        },
    ) {
        Ok(()) => Ok(()),
        Err(problem) => Err(format!("{} cannot be written: {problem}", path.display())),
    };
}

/// What:
/// Changes the settings in the bundle of a build step when a stand-in is there.
/// Why:
/// A failure leaves the file as it was and writes why to the log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changeBundleIfNeeded(configPath: string, bundle: string, around: Around, servicePort: () => number, log: (line: string) => void): void
/// ```
pub fn change_bundle_if_needed(
    config_path: &Path,
    bundle: &Path,
    around: &Around,
    service_port: &mut dyn FnMut() -> Result<u16, String>,
    log: &mut dyn FnMut(&str),
) -> Result<(), String> {
    let input: Vec<u8> = fs::read(config_path).map_err(|problem| {
        return format!("{} cannot be read: {problem}", config_path.display());
    })?;
    let Some(changed) = output_for_one_container(&input, bundle, around, service_port, log) else {
        return Ok(());
    };
    return write_settings(config_path, &changed);
}

/// What:
/// Does the work of a build step and then becomes the real runtime.
/// Why:
/// The build's next program is the runtime itself,
/// with the same arguments and the same exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function becomeTheRuntime(args: string[]): never
/// ```
pub fn become_the_runtime(arguments: &[OsString]) -> Result<i32, String> {
    let found: Option<PathBuf> =
        kept_inside_a_panic(|| return bundle_to_create(arguments), None, &mut |line| {
            return journal(line);
        });
    if let Some(bundle) = found {
        let config_path: PathBuf = bundle.join(SETTINGS_FILE);
        let work = || -> Result<(), String> {
            let around: Around = Around::for_this_person(true)?;
            let mut service_port = || return port_of_the_service();
            let mut log = |line: &str| return journal(line);
            return change_bundle_if_needed(
                &config_path,
                &bundle,
                &around,
                &mut service_port,
                &mut log,
            );
        };
        let result: Result<(), String> =
            kept_inside_a_panic(work, Ok(()), &mut |line| return journal(line));
        if let Err(problem) = result {
            journal(&format!("secret: {problem}"));
        }
    }
    let search_path: OsString = std::env::var_os("PATH").unwrap_or_default();
    let runtime: PathBuf = find_runtime(&search_path)?;
    let name: OsString = runtime
        .file_name()
        .unwrap_or_else(|| return OsStr::new("crun"))
        .to_os_string();
    let mut command: Command = Command::new(&runtime);
    command.arg0(name).args(arguments);
    let problem: io::Error = command.exec();
    return Err(format!(
        "{} cannot be started: {problem}",
        runtime.display()
    ));
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a_build_step_runtime.unit.test.ts
/// ```
#[cfg(test)]
#[path = "a_build_step_runtime_tests.rs"]
mod tests;
