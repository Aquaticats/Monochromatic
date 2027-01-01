//! What:
//! Makes the settings of one container that gets a stand-in.
//! Why:
//! The hook and a build step both ask for the changed settings,
//! and a failure must leave the container as it was.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function settingsForOneContainer(input: string, bundle: string, around: Around, port: () => number): string | undefined;
//! ```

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
/// Each person has a different certificate file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.getuid().
/// ```
use rustix::process::getuid;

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
/// import { ALL_AND_OURS_IN_THE_CONTAINER, FOLDER_IN_THE_CONTAINER, OURS_IN_THE_CONTAINER, listsForAnImage, makeEmptyFileInTheFolder, makeFolderForOneContainer } from './certificate_lists_for_a_container.ts';
/// ```
use crate::preparing_containers::certificate_lists_for_a_container::{
    ALL_AND_OURS_IN_THE_CONTAINER,
    FOLDER_IN_THE_CONTAINER,
    OURS_IN_THE_CONTAINER,
    lists_for_an_image,
    make_empty_file_in_the_folder,
    make_folder_for_one_container,
};

/// What:
/// The parts of the settings that this file reads.
/// Why:
/// A stand-in,
/// a network and the files of a container are checked there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Around, Network, aFileOfTheContainer, imageRoot, networkOf, secretsHaveAStandIn, text, variablesHaveAStandIn, variablesOf } from './settings_for_a_container.ts';
/// ```
use crate::preparing_containers::settings_for_a_container::{
    Around,
    Network,
    a_file_of_the_container,
    image_root,
    network_of,
    secrets_have_a_stand_in,
    text,
    variables_have_a_stand_in,
    variables_of,
};

/// What:
/// The usual settings files of a container.
/// Why:
/// Its names and hosts files are passed to the door helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EMPTY_HOSTS_FILE, EMPTY_NAMES_FILE, HOSTS_FILE, NAMES_FILE } from './settings_for_a_container.ts';
/// ```
use crate::preparing_containers::settings_for_a_container::{
    EMPTY_HOSTS_FILE,
    EMPTY_NAMES_FILE,
    HOSTS_FILE,
    NAMES_FILE,
};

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
    let port: u16 = service_port()?;
    // What:
    // The folder to mount and the names of the two lists inside it.
    // Why:
    // A container on the host's network gets no door to remove a folder of its own,
    // so it mounts the installed certificates folder directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [folder, certificates] = network === Host ? installedFolder(around) : newFolder(around, root);
    // ```
    let (folder, certificates): (PathBuf, CertificateFiles) = if network == Network::Host {
        let parent: &Path = around.ours_list.parent().ok_or_else(|| {
            return format!("{} is in no folder", around.ours_list.display());
        })?;
        if around.computer_list.parent() != Some(parent) {
            return Err(String::from(
                "the two certificate files of this computer are not in one folder",
            ));
        }
        let ours_name: &str = around
            .ours_list
            .file_name()
            .and_then(|name| return name.to_str())
            .ok_or_else(|| return String::from("the certificate file has no readable name"))?;
        let all_name: &str = around
            .computer_list
            .file_name()
            .and_then(|name| return name.to_str())
            .ok_or_else(|| return String::from("the certificate list has no readable name"))?;
        (
            parent.to_path_buf(),
            CertificateFiles {
                ours: format!("{FOLDER_IN_THE_CONTAINER}/{ours_name}"),
                all_and_ours: format!("{FOLDER_IN_THE_CONTAINER}/{all_name}"),
            },
        )
    } else {
        let lists = lists_for_an_image(&root, &around.ours_list, &around.computer_list)?;
        (
            make_folder_for_one_container(&around.folder_base, &lists)?,
            CertificateFiles {
                ours: OURS_IN_THE_CONTAINER.to_owned(),
                all_and_ours: ALL_AND_OURS_IN_THE_CONTAINER.to_owned(),
            },
        )
    };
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
            String::from("--certificates"),
            folder.display().to_string(),
        ],
        None => Vec::new(),
    };
    let hook: Option<(&str, &[String])> = if names_hosts.is_some() {
        Some((&around.command, &hook_arguments))
    } else {
        None
    };
    // The door removes the folder when the container ends,
    // so a failure here leaves it for nobody; the next start makes a new one.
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
