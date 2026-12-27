//! What:
//! Changes the settings of one container so that a stand-in in it works.
//! Why:
//! Podman hands these settings over before it creates the container,
//! and a build step writes them into its folder.
//! Without a stand-in nothing is changed,
//! and a failure leaves the settings as they were and writes why into the journal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function settingsForOneContainer(input: string, bundle: string, around: Around, port: () => number): string | undefined;
//! ```

/// What:
/// Files,
/// folders and metadata.
/// Why:
/// The container's list is read from its image folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, rmSync, statSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The standard library's part for reading.
/// Why:
/// A read of a secret file stops after its limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fileHandle.read().
/// ```
use std::io::Read;

/// What:
/// The types for paths.
/// Why:
/// The bundle,
/// image folder and list files all have paths.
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
/// JSON values as Podman writes them.
/// `serde_json` keeps the order of fields and numbers as they were written
/// with the two features that the package names.
/// Why:
/// The settings hold fields of which this file knows nothing,
/// and they must survive unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse and JSON.stringify.
/// ```
use serde_json::Value;

/// What:
/// Recognising a stand-in in a container's variables or files.
/// Why:
/// Only a container with a stand-in of a running program of the person gets the settings for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { aStandInThatCounts } from '../making_stand_ins/stand_ins.ts';
/// ```
use crate::making_stand_ins::stand_ins::a_stand_in_that_counts;

/// What:
/// Where everything of the installation is.
/// Why:
/// The hook,
/// the certificates and the folder of certificates come from there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { COMMAND, allCertificatesOf, certificateOf } from '../places_on_this_computer/where_everything_is.ts';
/// import { personForPlacesOnThisComputer } from '../places_on_this_computer/the_person_outside_a_user_namespace.ts';
/// ```
use crate::places_on_this_computer::{
    the_person_outside_a_user_namespace::person_for_places_on_this_computer,
    where_everything_is::{
        COMMAND,
        all_certificates_of,
        certificate_of,
    },
};

/// What:
/// The folder in memory where the certificate lists are made.
/// Why:
/// The places of a person point there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { folderBase } from './certificate_lists_for_a_container.ts';
/// ```
use crate::preparing_containers::certificate_lists_for_a_container::folder_base;

/// What:
/// How large a file under `/run/secrets` may be to be looked into.
/// A stand-in is about a hundred bytes;
/// this leaves room for a value around it and keeps a mounted file from filling memory.
/// Why:
/// A build step can get a file there instead of a variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SMALL_SECRET_FILE = 64 * 1024;
/// ```
const SMALL_SECRET_FILE: u64 = 64 * 1024;

/// What:
/// The usual height of a number of a port and a folder of Podman.
/// Why:
/// The settings of one container hang on these places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAMES_FILE = '/etc/resolv.conf', HOSTS_FILE = '/etc/hosts';
/// ```
pub(super) const NAMES_FILE: &str = "/etc/resolv.conf";
/// What:
/// The hosts file of a container.
/// Why:
/// The door gives its contents to the helper inside the container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOSTS_FILE = '/etc/hosts';
/// ```
pub(super) const HOSTS_FILE: &str = "/etc/hosts";

/// What:
/// The names of the empty files in the folder with the certificates.
/// Why:
/// A container without names or hosts gets these in place of the missing ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EMPTY_NAMES_FILE = 'empty-resolv.conf', EMPTY_HOSTS_FILE = 'empty-hosts';
/// ```
pub(super) const EMPTY_NAMES_FILE: &str = "empty-resolv.conf";
/// What:
/// The empty hosts file of a container without one.
/// Why:
/// The door still gets a file to mount in place of the missing one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EMPTY_HOSTS_FILE = 'empty-hosts';
/// ```
pub(super) const EMPTY_HOSTS_FILE: &str = "empty-hosts";

/// What:
/// What the settings of a container are changed around.
/// Why:
/// The tests put their own files and command in it,
/// and the command uses the installed ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Around = { command: string; oursList: string; computerList: string; folderBase: string; lookInRunSecrets: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Around {
    /// The installed command that the door hook starts.
    pub command: String,
    /// The file with only the authority of the service.
    pub ours_list: PathBuf,
    /// The file with this computer's authorities and ours.
    pub computer_list: PathBuf,
    /// The folder in which the temporary folder with the lists is made.
    pub folder_base: PathBuf,
    /// Whether a file under `/run/secrets` also counts as a stand-in,
    /// which a build step can get.
    pub look_in_run_secrets: bool,
}

/// What:
/// Building the settings around the installation of the person who runs it.
/// Why:
/// A hook and a build step both run as that person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forThisPerson(lookInRunSecrets: boolean): Around
/// ```
impl Around {
    /// What:
    /// The places of the installation for the person of this process.
    /// Why:
    /// Both entry points use the same,
    /// and they carry the number outside a user namespace.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const forThisPerson = (lookInRunSecrets: boolean): Around => { ... };
    /// ```
    pub fn for_this_person(look_in_run_secrets: bool) -> Result<Around, String> {
        let person: u32 = person_for_places_on_this_computer()?;
        return Ok(Around {
            command: COMMAND.to_owned(),
            ours_list: certificate_of(person),
            computer_list: all_certificates_of(person),
            folder_base: folder_base(person),
            look_in_run_secrets,
        });
    }
}

/// What:
/// Which network a container gets.
/// Why:
/// `none` gets nothing at all,
/// `host` reaches the service already and gets no door,
/// and a network of its own gets everything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Network = 'none' | 'host' | 'its-own';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Network {
    /// No network at all.
    None,
    /// The network of this computer.
    Host,
    /// A network that Podman made for the container.
    ItsOwn,
}

/// What:
/// Reads which network the settings describe.
/// Why:
/// Podman gives a container without a network a network entry without a path,
/// and a container with the host's network no network entry at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function networkOf(config: any): Network
/// ```
pub(super) fn network_of(
    config: &Value,
    for_a_build_step: bool,
) -> Result<Network, String> {
    let Some(linux) = config.get("linux") else {
        return Ok(Network::Host);
    };
    let Some(namespaces) = linux.get("namespaces") else {
        return Ok(Network::Host);
    };
    let list: &Vec<Value> = match namespaces.as_array() {
        Some(list) => list,
        None => return Err(String::from("the network namespaces are not a list")),
    };
    let mut found: bool = false;
    for namespace in list {
        if namespace.get("type").and_then(Value::as_str) != Some("network") {
            continue;
        }
        found = true;
        let has_path: bool = namespace
            .get("path")
            .and_then(Value::as_str)
            .is_some_and(|path| return !path.is_empty());
        if !has_path {
            return Ok(if for_a_build_step {
                Network::ItsOwn
            } else {
                Network::None
            });
        }
    }
    return Ok(if found {
        Network::ItsOwn
    } else {
        Network::Host
    });
}

/// What:
/// The variables of the container as texts.
/// Why:
/// One of them may hold a stand-in,
/// and a variable that the container sets itself stays as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function variablesOf(config: any): string[]
/// ```
pub(super) fn variables_of(config: &Value) -> Result<Vec<String>, String> {
    let Some(process) = config.get("process") else {
        return Ok(Vec::new());
    };
    let Some(environment) = process.get("env") else {
        return Ok(Vec::new());
    };
    let list: &Vec<Value> = match environment.as_array() {
        Some(list) => list,
        None => {
            return Err(String::from(
                "the variables of the container are not a list",
            ));
        }
    };
    let mut texts: Vec<String> = Vec::new();
    for entry in list {
        match entry.as_str() {
            Some(text) => texts.push(text.to_owned()),
            None => return Err(String::from("a variable of the container is not a text")),
        }
    }
    return Ok(texts);
}

/// What:
/// Whether a variable in the container holds a stand-in of a running program of the person.
/// Why:
/// That is how a container from a terminal with stand-ins is recognised,
/// and an image from a stranger cannot arm it with one of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hasAStandIn = (variables: string[], person: number) => variables.some(one => aStandInThatCounts(one, person));
/// ```
pub(super) fn variables_have_a_stand_in(
    variables: &[String],
    person: u32,
) -> bool {
    for variable in variables {
        if a_stand_in_that_counts(variable, person) {
            return true;
        }
    }
    return false;
}

/// What:
/// Whether a file that the step gets under `/run/secrets` holds a stand-in.
/// Why:
/// A build step can receive a secret as a file there instead of a variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function secretsHaveAStandIn(config: any, bundle: string): boolean
/// ```
pub(super) fn secrets_have_a_stand_in(
    config: &Value,
    bundle: &Path,
    person: u32,
) -> Result<bool, String> {
    let Some(mounts) = config.get("mounts") else {
        return Ok(false);
    };
    let list: &Vec<Value> = match mounts.as_array() {
        Some(list) => list,
        None => return Err(String::from("the mounts of the container are not a list")),
    };
    for mount in list {
        let Some(destination) = mount.get("destination").and_then(Value::as_str) else {
            continue;
        };
        let inside_secrets: bool =
            destination == "/run/secrets" || destination.starts_with("/run/secrets/");
        if !inside_secrets {
            continue;
        }
        let Some(source) = mount.get("source").and_then(Value::as_str) else {
            continue;
        };
        let mut path: PathBuf = PathBuf::from(source);
        if path.is_relative() {
            path = bundle.join(path);
        }
        if let Some(bytes) = read_a_small_file(&path, SMALL_SECRET_FILE)?
            && a_stand_in_that_counts(&String::from_utf8_lossy(&bytes), person)
        {
            return Ok(true);
        }
    }
    return Ok(false);
}

/// What:
/// Reads a small ordinary file and refuses links,
/// folders and larger files by giving nothing back.
/// Why:
/// A secret file of a build is not a reason to read a stranger's file or fill memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readASmallFile(path: string, limit: number): Uint8Array | undefined
/// ```
fn read_a_small_file(
    path: &Path,
    limit: u64,
) -> Result<Option<Vec<u8>>, String> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(problem) if problem.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(problem) => return Err(format!("{} cannot be looked at: {problem}", path.display())),
    };
    if !metadata.file_type().is_file() || metadata.len() > limit {
        return Ok(None);
    }
    let mut file: fs::File = match fs::File::open(path) {
        Ok(file) => file,
        Err(problem) => return Err(format!("{} cannot be opened: {problem}", path.display())),
    };
    let mut bytes: Vec<u8> = Vec::new();
    file.by_ref()
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|problem| return format!("{} cannot be read: {problem}", path.display()))?;
    if bytes.len() as u64 > limit {
        return Ok(None);
    }
    return Ok(Some(bytes));
}

/// What:
/// The source of one file that Podman mounts into the container.
/// `None` means that the container has no such file.
/// Why:
/// The door gives the container's own settings for names and hosts to the program outside,
/// or an empty file when it has none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aFileOfTheContainer(config: any, bundle: string, root: string, destination: string): string | undefined
/// ```
pub(super) fn a_file_of_the_container(
    config: &Value,
    bundle: &Path,
    root: &Path,
    destination: &str,
) -> Option<PathBuf> {
    let mut source: Option<PathBuf> = None;
    if let Some(mounts) = config.get("mounts").and_then(Value::as_array) {
        for mount in mounts {
            if mount.get("destination").and_then(Value::as_str) == Some(destination)
                && let Some(text) = mount.get("source").and_then(Value::as_str)
            {
                let path: PathBuf = PathBuf::from(text);
                source = Some(if path.is_relative() {
                    bundle.join(path)
                } else {
                    path
                });
            }
        }
    }
    let found: PathBuf = match source {
        Some(path) => path,
        None => root.join(destination.trim_start_matches('/')),
    };
    if !found.is_file() {
        return None;
    }
    return Some(found);
}

/// What:
/// The root folder of the image that the container runs.
/// Why:
/// A relative path in the settings is relative to the bundle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const imageRoot = (config: any, bundle: string) => resolve(bundle, config.root.path);
/// ```
pub(super) fn image_root(
    config: &Value,
    bundle: &Path,
) -> Result<PathBuf, String> {
    let text: &str = config
        .get("root")
        .and_then(|root| return root.get("path"))
        .and_then(Value::as_str)
        .ok_or_else(|| return String::from("the settings do not name an image folder"))?;
    let path: PathBuf = PathBuf::from(text);
    return Ok(if path.is_absolute() {
        path
    } else {
        bundle.join(path)
    });
}

/// What:
/// Makes a JSON text.
/// Why:
/// The fields that are added are all texts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = (value: string) => value;
/// ```
pub(super) fn text(value: &str) -> Value {
    return Value::String(value.to_owned());
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // settings_for_a_container.unit.test.ts
/// ```
#[cfg(test)]
#[path = "settings_for_a_container_tests.rs"]
mod tests;
