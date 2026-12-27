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
/// Catching a panic from work that may fail inside itself.
/// Why:
/// A panic in the hook must not stop Podman from starting a container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { work(); } catch { /* a panic becomes a log line */ }
/// ```
use std::panic::{
    AssertUnwindSafe,
    catch_unwind,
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
use serde_json::{
    Map,
    Value,
};

/// What:
/// The number of the person this command runs for.
/// Why:
/// Each person has a certificate of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `process.getuid()`.
/// ```
use rustix::process::getuid;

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
/// The variables that lead a program to the service and make it trust the service.
/// Why:
/// A container gets the same ones that a terminal with stand-ins has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CertificateFiles, toGoThroughTheService, toTrustTheService } from '../starting_programs/settings_for_programs.ts';
/// ```
use crate::starting_programs::settings_for_programs::{
    CertificateFiles,
    to_go_through_the_service,
    to_trust_the_service,
};

/// What:
/// The two lists and the permissions of their folder.
/// Why:
/// The container mounts the folder and the variables name the two files inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ALL_AND_OURS_IN_THE_CONTAINER, FOLDER_IN_THE_CONTAINER, OURS_IN_THE_CONTAINER, folderBase, listsForAnImage, makeEmptyFileInTheFolder, makeFolderWithLists } from './certificate_lists_for_a_container.ts';
/// ```
use crate::preparing_containers::certificate_lists_for_a_container::{
    ALL_AND_OURS_IN_THE_CONTAINER,
    FOLDER_IN_THE_CONTAINER,
    OURS_IN_THE_CONTAINER,
    folder_base,
    lists_for_an_image,
    make_empty_file_in_the_folder,
    make_folder_with_lists,
};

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
const NAMES_FILE: &str = "/etc/resolv.conf";
const HOSTS_FILE: &str = "/etc/hosts";

/// What:
/// The names of the empty files in the folder with the certificates.
/// Why:
/// A container without names or hosts gets these in place of the missing ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EMPTY_NAMES_FILE = 'empty-resolv.conf', EMPTY_HOSTS_FILE = 'empty-hosts';
/// ```
const EMPTY_NAMES_FILE: &str = "empty-resolv.conf";
const EMPTY_HOSTS_FILE: &str = "empty-hosts";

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
enum Network {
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
fn network_of(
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
fn variables_of(config: &Value) -> Result<Vec<String>, String> {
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
fn variables_have_a_stand_in(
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
fn secrets_have_a_stand_in(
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
fn a_file_of_the_container(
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
fn image_root(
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
fn text(value: &str) -> Value {
    return Value::String(value.to_owned());
}

/// What:
/// Puts the variables,
/// the mount and the hook into the settings.
/// `hook` is the path of the command and its arguments when the container gets a door.
/// Why:
/// A failed step must not leave half of them behind,
/// so this works on a copy and is given back only when all is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changedSettings(config: any, variables: Variable[], folder: string, hook: { path: string; args: string[] } | undefined): string
/// ```
fn changed_settings(
    config: &Value,
    variables: &[(String, String)],
    folder: &Path,
    hook: Option<(&str, &[String])>,
) -> Result<Vec<u8>, String> {
    let mut output: Value = config.clone();
    let object: &mut Map<String, Value> = match output.as_object_mut() {
        Some(object) => object,
        None => return Err(String::from("the container settings are not an object")),
    };
    let process: &mut Map<String, Value> =
        match object.get_mut("process").and_then(Value::as_object_mut) {
            Some(process) => process,
            None => {
                return Err(String::from(
                    "the settings have no program of the container",
                ));
            }
        };
    if !process.contains_key("env") {
        process.insert(String::from("env"), Value::Array(Vec::new()));
    }
    let environment: &mut Vec<Value> = match process.get_mut("env").and_then(Value::as_array_mut) {
        Some(environment) => environment,
        None => {
            return Err(String::from(
                "the variables of the container are not a list",
            ));
        }
    };
    let mut given: Vec<String> = Vec::new();
    for entry in environment.iter() {
        let Some(line) = entry.as_str() else {
            return Err(String::from("a variable of the container is not a text"));
        };
        let name: &str = line.split_once('=').map_or(line, |(name, _)| return name);
        given.push(name.to_owned());
    }
    for (name, value) in variables {
        if given.contains(name) {
            continue;
        }
        environment.push(text(&format!("{name}={value}")));
    }
    if !object.contains_key("mounts") {
        object.insert(String::from("mounts"), Value::Array(Vec::new()));
    }
    let mounts: &mut Vec<Value> = match object.get_mut("mounts").and_then(Value::as_array_mut) {
        Some(mounts) => mounts,
        None => return Err(String::from("the mounts of the container are not a list")),
    };
    let mut mount: Map<String, Value> = Map::new();
    mount.insert(String::from("destination"), text(FOLDER_IN_THE_CONTAINER));
    mount.insert(String::from("source"), text(&folder.display().to_string()));
    mount.insert(String::from("type"), text("bind"));
    mount.insert(
        String::from("options"),
        Value::Array(vec![
            text("bind"),
            text("ro"),
            text("nosuid"),
            text("nodev"),
        ]),
    );
    mounts.push(Value::Object(mount));
    let Some((path, arguments)) = hook else {
        return serde_json::to_vec(&output)
            .map_err(|problem| return format!("the settings cannot be written: {problem}"));
    };
    if !object.contains_key("hooks") {
        object.insert(String::from("hooks"), Value::Object(Map::new()));
    }
    let hooks: &mut Map<String, Value> =
        match object.get_mut("hooks").and_then(Value::as_object_mut) {
            Some(hooks) => hooks,
            None => return Err(String::from("the hooks of the container are not an object")),
        };
    if !hooks.contains_key("createRuntime") {
        hooks.insert(String::from("createRuntime"), Value::Array(Vec::new()));
    }
    let runtime_hooks: &mut Vec<Value> =
        match hooks.get_mut("createRuntime").and_then(Value::as_array_mut) {
            Some(runtime_hooks) => runtime_hooks,
            None => return Err(String::from("the hooks before the start are not a list")),
        };
    let mut hook_object: Map<String, Value> = Map::new();
    hook_object.insert(String::from("path"), text(path));
    hook_object.insert(
        String::from("args"),
        Value::Array(arguments.iter().map(|one| return text(one)).collect()),
    );
    runtime_hooks.push(Value::Object(hook_object));
    return serde_json::to_vec(&output)
        .map_err(|problem| return format!("the settings cannot be written: {problem}"));
}

/// What:
/// The settings of one container with the stand-in settings added.
/// `None` means that there is no stand-in,
/// or that the container keeps its settings.
/// Why:
/// The input bytes are never changed,
/// so a caller can write them back byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settingsForOneContainer(input: Uint8Array, bundle: string, around: Around, servicePort: () => number): Uint8Array | undefined
/// ```
pub fn settings_for_one_container(
    input: &[u8],
    bundle: &Path,
    around: &Around,
    service_port: &mut dyn FnMut() -> Result<u16, String>,
) -> Result<Option<Vec<u8>>, String> {
    let config: Value = serde_json::from_slice(input).map_err(|problem| {
        return format!("the container settings are not understood: {problem}");
    })?;
    if network_of(&config, around.look_in_run_secrets)? == Network::None {
        return Ok(None);
    }
    let variables: Vec<String> = variables_of(&config)?;
    // The number inside this namespace is how `/proc` shows the owner of a program here.
    let person: u32 = getuid().as_raw();
    let mut has_a_stand_in: bool = variables_have_a_stand_in(&variables, person);
    if !has_a_stand_in && around.look_in_run_secrets {
        has_a_stand_in = secrets_have_a_stand_in(&config, bundle, person)?;
    }
    if !has_a_stand_in {
        return Ok(None);
    }
    let root: PathBuf = image_root(&config, bundle)?;
    if let Some(mounts) = config.get("mounts").and_then(Value::as_array) {
        for mount in mounts {
            if mount.get("destination").and_then(Value::as_str) == Some(FOLDER_IN_THE_CONTAINER) {
                return Err(format!(
                    "the container already mounts {FOLDER_IN_THE_CONTAINER}"
                ));
            }
        }
    }
    let network: Network = network_of(&config, around.look_in_run_secrets)?;
    let names_hosts_in_the_container: Option<(Option<PathBuf>, Option<PathBuf>)> =
        if network == Network::ItsOwn {
            Some((
                a_file_of_the_container(&config, bundle, &root, NAMES_FILE),
                a_file_of_the_container(&config, bundle, &root, HOSTS_FILE),
            ))
        } else {
            None
        };
    let lists = lists_for_an_image(&root, &around.ours_list, &around.computer_list)?;
    let port: u16 = service_port()?;
    let folder: PathBuf = make_folder_with_lists(&around.folder_base, &lists)?;
    let names_hosts: Option<(PathBuf, PathBuf)> = match names_hosts_in_the_container {
        Some((found_names, found_hosts)) => {
            let names: PathBuf = match found_names {
                Some(path) => path,
                None => make_empty_file_in_the_folder(&folder, EMPTY_NAMES_FILE)?,
            };
            let hosts: PathBuf = match found_hosts {
                Some(path) => path,
                None => make_empty_file_in_the_folder(&folder, EMPTY_HOSTS_FILE)?,
            };
            Some((names, hosts))
        }
        None => None,
    };
    let certificates = CertificateFiles {
        ours: OURS_IN_THE_CONTAINER.to_owned(),
        all_and_ours: ALL_AND_OURS_IN_THE_CONTAINER.to_owned(),
    };
    let mut wanted: Vec<(String, String)> = Vec::new();
    for variable in to_trust_the_service(&certificates)
        .into_iter()
        .chain(to_go_through_the_service(&format!("127.0.0.1:{port}")))
    {
        wanted.push((variable.name, variable.value));
    }
    let hook_arguments: Vec<String> = match &names_hosts {
        Some((names, hosts)) => vec![
            String::from("secret"),
            String::from("open-the-door"),
            String::from("--port"),
            port.to_string(),
            String::from("--names"),
            names.display().to_string(),
            String::from("--hosts"),
            hosts.display().to_string(),
        ],
        None => Vec::new(),
    };
    let hook: Option<(&str, &[String])> = if names_hosts.is_some() {
        Some((&around.command, &hook_arguments))
    } else {
        None
    };
    // The folder is shared by every container with these lists,
    // so a failure here leaves it for another container to use.
    return match changed_settings(&config, &wanted, &folder, hook) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(problem) => Err(problem),
    };
}

/// What:
/// Runs work and gives back its answer,
/// or `fallback` with a line in the log when the work panics.
/// Why:
/// Podman does not start a container whose hook failed,
/// and a build must still become its runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keptInsideAPanic<T>(work: () => T, fallback: T, log: (line: string) => void): T
/// ```
pub fn kept_inside_a_panic<T>(
    work: impl FnOnce() -> T,
    fallback: T,
    log: &mut dyn FnMut(&str),
) -> T {
    return match catch_unwind(AssertUnwindSafe(work)) {
        Ok(value) => value,
        Err(_) => {
            log("secret: the work failed inside itself, so the settings stay as they were");
            fallback
        }
    };
}

/// What:
/// The settings to write or `None` to write the input unchanged,
/// with every failure written to `log`.
/// Why:
/// A mistake of ours must not stop a container,
/// and a person has to find out afterwards what happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outputForOneContainer(input: Uint8Array, bundle: string, around: Around, servicePort: () => number, log: (line: string) => void): Uint8Array | undefined
/// ```
pub fn output_for_one_container(
    input: &[u8],
    bundle: &Path,
    around: &Around,
    service_port: &mut dyn FnMut() -> Result<u16, String>,
    log: &mut dyn FnMut(&str),
) -> Option<Vec<u8>> {
    return match settings_for_one_container(input, bundle, around, service_port) {
        Ok(result) => result,
        Err(problem) => {
            log(&format!("secret: {problem}"));
            None
        }
    };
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
