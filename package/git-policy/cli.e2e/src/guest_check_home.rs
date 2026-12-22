//! What:
//!  The shared Git guest check child-home rule.
//! Why:
//!  The TypeScript helper `the-home-a-check-gives-its-children-for-tests.ts` reads `CHECK_HOME`,
//!  makes the seven check folders,
//!  answers the child environment of a guest driver and resolves the home a guest driver
//!  reads the host's side of a share under.
//!  The guest drivers share this one Rust module instead of carrying separate copies.
//!  A run that names no check home keeps every inherited variable and inherits the process
//!  environment,
//!  so behavior outside a check is unchanged.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import {
//!   environmentAGuestDriversChildIsGiven,
//!   theEnvironmentItsChildrenAreGiven,
//!   theHomeACheckGivesItsChildren,
//!   theHomeAGuestDriverReadsTheShareUnder,
//! } from './bin/the-home-a-check-gives-its-children-for-tests.ts';
//! ```

/// Import the ordered environment map.
/// What:
///  `BTreeMap` holds one value per variable name in sorted order.
/// Why:
///  Tests inject complete environments and compare deterministic maps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment: Record<string, string> = {};
/// ```
use std::collections::BTreeMap;

/// Import filesystem creation and permission calls.
/// What:
///  `create_dir_all` makes the seven nested folders and
///  `set_permissions` states the runtime folder's owner-only mode.
/// Why:
///  A named check home makes its folders before any child starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmod, mkdir } from 'node:fs/promises';
/// ```
use std::fs::{
    Permissions,
    create_dir_all,
    set_permissions,
};

/// Import the Unix permission mode constructor.
/// What:
///  `PermissionsExt` turns the shared numeric folder mode into `Permissions`.
/// Why:
///  The runtime folder mode does not depend on the process umask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { mode: 0o700 }
/// ```
use std::os::unix::fs::PermissionsExt;

/// Import the shared owner-only folder mode.
/// What:
///  `FOLDER_MODE` is the captured `0o700` runtime folder mode.
/// Why:
///  One constant owns the mode every check-home runtime folder receives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FOLDER_MODE } from './mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;

/// Import the shared supervisor-backed process runner.
/// What:
///  `SupervisorProgramRunner` starts child commands with either this process's
///  environment or a complete variable list.
/// Why:
///  Every guest driver's production runner is built by this one module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SupervisorProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;

/// Import the shared POSIX path joiner.
/// What:
///  `join_posix` formats the child paths as Node's `path.join` does.
/// Why:
///  The captured child environment uses Node-shaped joined paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(folder, 'home');
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;

/// Import the shared typed refusal.
/// What:
///  `GuestScriptRefusal` carries the plain Error class name and exact sentence.
/// Why:
///  A failed folder creation or missing account home is reported like a guest step refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(message);
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// Import the current account id for the `os.homedir()` fallback.
/// What:
///  `getuid` reads the process's account id without changing process state.
/// Why:
///  Node reads the home from the password entry when `HOME` is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// os.userInfo().uid;
/// ```
use rustix::process::getuid;

/// The variable a run uses to name the folder a check's children are given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_HOME_A_CHECK_GIVES_ITS_CHILDREN_VARIABLE = 'CHECK_HOME';
/// ```
pub const THE_HOME_A_CHECK_GIVES_ITS_CHILDREN_VARIABLE: &str = "CHECK_HOME";

/// The session bus variable no check child inherits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DBUS_SESSION_BUS_ADDRESS = 'DBUS_SESSION_BUS_ADDRESS';
/// ```
const DBUS_SESSION_BUS_ADDRESS: &str = "DBUS_SESSION_BUS_ADDRESS";

/// The session runtime variable replaced by the check's own runtime folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const XDG_RUNTIME_DIR = 'XDG_RUNTIME_DIR';
/// ```
const XDG_RUNTIME_DIR_VARIABLE: &str = "XDG_RUNTIME_DIR";

/// The seven folder names made below one check home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOLDER_NAMES = ['home', 'runtime', 'tmp', 'cache', 'config', 'data', 'state'];
/// ```
const CHECK_HOME_FOLDER_NAMES: &[&str] =
    &["home", "runtime", "tmp", "cache", "config", "data", "state"];

/// The four folders one check-home record exposes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheHomeACheckGivesItsChildren = { folder: string; home: string; runtime: string; temporary: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckHomeFolders {
    /// The root folder holding every other check folder.
    pub folder: String,
    /// The folder a child is given as `HOME`.
    pub home: String,
    /// The folder a child is given as `XDG_RUNTIME_DIR`.
    pub runtime: String,
    /// The folder a child is given as `TMPDIR` and `TMP`.
    pub temporary: String,
}

/// Read the check home an environment map names.
/// What:
///  `check_home_named` answers absent or empty as `None` and any other text as the folder.
/// Why:
///  An absent or empty variable means a real run that names no check home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const named = process.env.CHECK_HOME;
/// return (named === undefined || named === '') ? undefined : named;
/// ```
pub fn check_home_named(environment: &BTreeMap<String, String>) -> Option<String> {
    // Read the named word from the map.
    // Why: The value chooses between a check run and a real run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = environment[CHECK_HOME];
    // ```
    let named_word: Option<&String> = environment.get(THE_HOME_A_CHECK_GIVES_ITS_CHILDREN_VARIABLE);
    return match named_word {
        Some(folder_text) if !folder_text.is_empty() => Some(folder_text.clone()),
        _other => None,
    };
}

/// Read the check home an inherited pair list names.
/// What:
///  `check_home_named_in_pairs` reads the first `CHECK_HOME` pair and treats absent or empty as `None`.
/// Why:
///  Drivers holding inherited pairs share the same rule as drivers holding a map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const named = pairs.find(([name]) => name === 'CHECK_HOME')?.[1];
/// return (named === undefined || named === '') ? undefined : named;
/// ```
pub fn check_home_named_in_pairs(inherited: &[(String, String)]) -> Option<String> {
    // Find the first CHECK_HOME pair in order.
    // Why: A driver's inherited environment holds one value per name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pair = inherited.find(([name]) => name === CHECK_HOME);
    // ```
    let named_pair = inherited
        .iter()
        .find(|(name, _value)| return name == THE_HOME_A_CHECK_GIVES_ITS_CHILDREN_VARIABLE);
    return match named_pair {
        Some((_name, value)) if !value.is_empty() => Some(value.clone()),
        _other => None,
    };
}

/// Join one folder name below a check-home root.
/// What:
///  `check_home_child_path` joins the root text and child name with Node's POSIX rules.
/// Why:
///  Every child path matches the TypeScript helper's `join(folder, name)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(folder, child);
/// ```
fn check_home_child_path(
    folder: &str,
    child_name: &str,
) -> String {
    // Build the joined child path as one owned string.
    // Why: The helper records these exact path texts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(folder, childName);
    // ```
    return join_posix(&[folder.to_owned(), child_name.to_owned()]);
}

/// Make the seven folders one named check home holds,
/// or adopt existing ones.
/// What:
///  `ensure_check_home` creates every folder recursively,
///  gives the runtime folder its owner-only mode and answers the root paths.
/// Why:
///  Every child of a check writes only below this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await Promise.all(folders.map((each) => mkdir(each, { recursive: true })));
/// await chmod(runtime, 0o700);
/// ```
pub fn ensure_check_home(folder: &str) -> Result<CheckHomeFolders, GuestScriptRefusal> {
    // Start a list of every child folder path under the root.
    // Why: One loop makes all seven folders with the shared error mapping.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folders = FOLDER_NAMES.map((name) => join(folder, name));
    // ```
    let mut child_folders: Vec<String> = Vec::new();
    for child_name in CHECK_HOME_FOLDER_NAMES {
        child_folders.push(check_home_child_path(folder, child_name));
    }
    // Create every child folder recursively before any child starts.
    // Why: A missing folder would send a child's writes outside the check home.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const each of folders) await mkdir(each, { recursive: true });
    // ```
    for child_folder in &child_folders {
        create_dir_all(child_folder.as_str())
            .map_err(|error| return GuestScriptRefusal::plain(error.to_string()))?;
    }
    // Read the joined paths the caller needs by role.
    // Why: The record names the home,
    // runtime and temporary folders its callers use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [home, runtime, temporary] = folders;
    // ```
    let home_path: String = check_home_child_path(folder, "home");
    let runtime_path: String = check_home_child_path(folder, "runtime");
    let temporary_path: String = check_home_child_path(folder, "tmp");
    // Tighten the runtime folder to owner-only permissions.
    // Why: Programs that keep sockets refuse a folder another account may read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await chmod(runtime, 0o700);
    // ```
    set_permissions(runtime_path.as_str(), Permissions::from_mode(FOLDER_MODE))
        .map_err(|error| return GuestScriptRefusal::plain(error.to_string()))?;
    return Ok(CheckHomeFolders {
        folder: folder.to_owned(),
        home: home_path,
        runtime: runtime_path,
        temporary: temporary_path,
    });
}

/// Find one account's home in `/etc/passwd` text by account id.
/// What:
///  `home_from_passwd_text` reads the sixth colon-separated field of the matching line.
/// Why:
///  Node's `os.homedir()` falls back to the password entry when `HOME` is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const line of text.split('\n')) {
///   const fields = line.split(':');
///   if (fields[2] === String(uid) && fields[5]) return fields[5];
/// }
/// ```
fn home_from_passwd_text(
    uid: u32,
    passwd_text: &str,
) -> Option<String> {
    // Spell the account id as the decimal text the password file stores.
    // Why: The uid field is text in `/etc/passwd`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const uidText = String(uid);
    // ```
    let uid_text: String = uid.to_string();
    for line_text in passwd_text.split('\n') {
        // Split the account line into colon-separated fields.
        // Why: The uid is the third field and the home is the sixth.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fields = line.split(':');
        // ```
        let fields: Vec<&str> = line_text.split(':').collect();
        if fields.len() > 5 && fields[2] == uid_text.as_str() && !fields[5].is_empty() {
            // Return the matching account's home folder text.
            // Why: The first matching non-empty home answers the lookup.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return fields[5];
            // ```
            return Some(fields[5].to_owned());
        }
    }
    return None;
}

/// Answer the account home this environment names,
/// as Node `os.homedir()` does.
/// What:
///  `process_home_directory` answers `HOME` even when empty and otherwise reads
///  this account's password entry.
/// Why:
///  A real guest driver reads the host's share under this home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { homedir } from 'node:os';
/// homedir();
/// ```
pub fn process_home_directory(
    environment: &BTreeMap<String, String>
) -> Result<String, GuestScriptRefusal> {
    // Prefer the HOME variable whenever it is present, including empty text.
    // Why: Node returns the variable's value as given when HOME exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ('HOME' in environment) return environment.HOME;
    // ```
    if let Some(home_value) = environment.get("HOME") {
        return Ok(home_value.clone());
    }
    // Read this process's account id for the password-entry fallback.
    // Why: Node's homedir() asks the password database when HOME is absent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const uid = os.userInfo().uid;
    // ```
    let uid: u32 = getuid().as_raw();
    // Read the password file text.
    // Why: The account's entry names its home folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync('/etc/passwd', 'utf8');
    // ```
    let passwd_text: String = match std::fs::read_to_string("/etc/passwd") {
        Ok(text) => text,
        Err(error) => return Err(GuestScriptRefusal::plain(error.to_string())),
    };
    // Find the current account's home in that text.
    // Why: A missing account entry leaves the home unknown.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = homeFromPasswdText(uid, text);
    // ```
    return match home_from_passwd_text(uid, passwd_text.as_str()) {
        Some(home_value) => Ok(home_value),
        None => Err(GuestScriptRefusal::plain(format!(
            "the home folder of user {uid} could not be found"
        ))),
    };
}

/// Resolve the home a guest driver reads the host's share under.
/// What:
///  `resolve_guest_home` uses the named check home when CHECK_HOME is set and
///  otherwise answers the process account home.
/// Why:
///  A check reads its own disposable store while a real run reads the account's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const named = theFolderTheRunNamedForTheChildrenOfACheck();
/// if (named.kind === 'this-run-named-none') return homedir();
/// return (await theHomeACheckGivesItsChildren({ name })).home;
/// ```
pub fn resolve_guest_home(
    environment: &BTreeMap<String, String>
) -> Result<String, GuestScriptRefusal> {
    // Ask whether this environment names a check home.
    // Why: A named folder wins over the account's own home.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = checkHomeNamed(environment);
    // ```
    let named_folder: Option<String> = check_home_named(environment);
    if let Some(folder_text) = named_folder {
        // Make or adopt the folders and return the check home.
        // Why: The guest share lives below the check's own home.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return (await theHomeACheckGivesItsChildren({ name })).home;
        // ```
        let folders: CheckHomeFolders = ensure_check_home(folder_text.as_str())?;
        return Ok(folders.home);
    }
    // Fall back to the process account home for a real run.
    // Why: A run with no named folder reads the account store.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return homedir();
    // ```
    return process_home_directory(environment);
}

/// Build the complete child variables for a named check home from inherited pairs.
/// What:
///  `guest_child_environment_from_pairs` returns `None` when no check home is named,
///  or removes the session places,
///  installs every check-home path and returns the sorted variable list.
/// Why:
///  Every guest driver's real children use this one mapping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const given = await environmentAGuestDriversChildIsGiven();
/// ```
pub fn guest_child_environment_from_pairs(
    inherited: &[(String, String)]
) -> Result<Option<Vec<(String, String)>>, GuestScriptRefusal> {
    // Read the named folder and answer absence without touching the filesystem.
    // Why: A real run keeps its inherited environment unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = checkHomeNamedInPairs(inherited);
    // if (named === undefined) return { kind: 'this-run-named-none' };
    // ```
    let named_folder: Option<String> = check_home_named_in_pairs(inherited);
    let Some(folder_text) = named_folder else {
        return Ok(None);
    };
    // Create or adopt the seven folders below the named root.
    // Why: Every child writes inside these folders rather than the account's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folders = await theHomeACheckGivesItsChildren({ name });
    // ```
    let folders: CheckHomeFolders = ensure_check_home(folder_text.as_str())?;
    // Start the child map from inherited variables without the session places.
    // Why: The child keeps PATH,
    // language and custom settings but no account bus or runtime directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const variables = { ...environmentAFixtureChildMayInherit() };
    // ```
    let mut variables: BTreeMap<String, String> = BTreeMap::new();
    for (variable_name, variable_value) in inherited {
        if variable_name == DBUS_SESSION_BUS_ADDRESS || variable_name == XDG_RUNTIME_DIR_VARIABLE {
            continue;
        }
        variables.insert(variable_name.clone(), variable_value.clone());
    }
    // Recompute the four XDG folders that the record does not carry.
    // Why: Every XDG_ variable stays inside the named check folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cache = join(folder, 'cache'); ...
    // ```
    let cache_text: String = check_home_child_path(folders.folder.as_str(), "cache");
    let config_text: String = check_home_child_path(folders.folder.as_str(), "config");
    let data_text: String = check_home_child_path(folders.folder.as_str(), "data");
    let state_text: String = check_home_child_path(folders.folder.as_str(), "state");
    // Install every check-home value over the inherited map.
    // Why: These nine variables are the exact child environment of a check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // Object.assign(variables, { CHECK_HOME: folder, HOME: home, TMPDIR: temporary, TMP: temporary, XDG_RUNTIME_DIR: runtime, XDG_CACHE_HOME: cache, XDG_CONFIG_HOME: config, XDG_DATA_HOME: data, XDG_STATE_HOME: state });
    // ```
    variables.insert(
        String::from(THE_HOME_A_CHECK_GIVES_ITS_CHILDREN_VARIABLE),
        folders.folder.clone(),
    );
    variables.insert(String::from("HOME"), folders.home.clone());
    variables.insert(String::from("TMPDIR"), folders.temporary.clone());
    variables.insert(String::from("TMP"), folders.temporary.clone());
    variables.insert(String::from("XDG_RUNTIME_DIR"), folders.runtime.clone());
    variables.insert(String::from("XDG_CACHE_HOME"), cache_text);
    variables.insert(String::from("XDG_CONFIG_HOME"), config_text);
    variables.insert(String::from("XDG_DATA_HOME"), data_text);
    variables.insert(String::from("XDG_STATE_HOME"), state_text);
    return Ok(Some(variables.into_iter().collect()));
}

/// Build the complete child variables for a named check home from a map.
/// What:
///  `guest_child_environment` delegates the map to the pair-based mapping.
/// Why:
///  Drivers holding a process-environment map share the same exact rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const given = await environmentAGuestDriversChildIsGiven();
/// ```
pub fn guest_child_environment(
    environment: &BTreeMap<String, String>
) -> Result<Option<Vec<(String, String)>>, GuestScriptRefusal> {
    // Copy the map into the ordered inherited pair list.
    // Why: One mapping implementation answers both callers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inherited = Object.entries(environment);
    // ```
    let mut inherited: Vec<(String, String)> = Vec::new();
    for (variable_name, variable_value) in environment {
        inherited.push((variable_name.clone(), variable_value.clone()));
    }
    return guest_child_environment_from_pairs(inherited.as_slice());
}

/// Build the production runner for one injected environment map.
/// What:
///  `supervisor_runner_from_environment` gives children the check environment when
///  CHECK_HOME is named and otherwise returns the runner that inherits this process's environment.
/// Why:
///  A real run's children keep their existing inherited environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const given = await environmentAGuestDriversChildIsGiven();
/// return given.kind === 'this-run-named-a-home'
///   ? new SupervisorProgramRunner({ environment: given.variables })
///   : new SupervisorProgramRunner();
/// ```
pub fn supervisor_runner_from_environment(
    environment: &BTreeMap<String, String>
) -> Result<SupervisorProgramRunner, GuestScriptRefusal> {
    // Ask whether this environment names a check home.
    // Why: Only a check run replaces the child environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const given = await environmentAGuestDriversChildIsGiven();
    // ```
    return match guest_child_environment(environment)? {
        Some(variables) => Ok(SupervisorProgramRunner::with_environment(variables)),
        None => Ok(SupervisorProgramRunner::new()),
    };
}

/// Build the production runner for one injected inherited pair list.
/// What:
///  `supervisor_runner_from_inherited_environment` gives children the check environment when
///  CHECK_HOME is named and otherwise gives them the inherited pairs unchanged.
/// Why:
///  A driver entry handed its inherited pairs keeps those exact pairs outside a check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const given = await environmentAGuestDriversChildIsGiven();
/// return new SupervisorProgramRunner({ environment: given.kind === 'this-run-named-a-home' ? given.variables : inherited });
/// ```
pub fn supervisor_runner_from_inherited_environment(
    inherited: &[(String, String)]
) -> Result<SupervisorProgramRunner, GuestScriptRefusal> {
    // Ask whether these inherited pairs name a check home.
    // Why: A named check home replaces the child environment completely.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const given = await environmentAGuestDriversChildIsGiven();
    // ```
    return match guest_child_environment_from_pairs(inherited)? {
        Some(variables) => Ok(SupervisorProgramRunner::with_environment(variables)),
        None => Ok(SupervisorProgramRunner::with_environment(
            inherited.to_vec(),
        )),
    };
}

/// Build the production runner from this process's own environment.
/// What:
///  `supervisor_runner_from_process_check_home` responds to a named CHECK_HOME with that check's
///  complete child environment and otherwise returns the process-inheriting runner.
/// Why:
///  A guest driver binary uses this one call to bind every child it starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const given = await environmentAGuestDriversChildIsGiven();
/// return given.kind === 'this-run-named-a-home'
///   ? new SupervisorProgramRunner({ environment: given.variables })
///   : new SupervisorProgramRunner();
/// ```
pub fn supervisor_runner_from_process_check_home()
-> Result<SupervisorProgramRunner, GuestScriptRefusal> {
    // Read the optional CHECK_HOME word from this process.
    // Why: Absence or empty text leaves this process's environment inherited.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = process.env.CHECK_HOME;
    // ```
    let named_word: Option<String> =
        std::env::var(THE_HOME_A_CHECK_GIVES_ITS_CHILDREN_VARIABLE).ok();
    let check_named: bool = match named_word {
        Some(folder_text) => !folder_text.is_empty(),
        None => false,
    };
    if !check_named {
        return Ok(SupervisorProgramRunner::new());
    }
    // Gather every Unicode inherited variable for the check child environment.
    // Why: The child keeps the process's ordinary variables and loses session places.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inherited = Object.entries(process.env);
    // ```
    let mut inherited: Vec<(String, String)> = Vec::new();
    for (variable_name, variable_value) in std::env::vars_os() {
        if let (Ok(name_text), Ok(value_text)) =
            (variable_name.into_string(), variable_value.into_string())
        {
            inherited.push((name_text, value_text));
        }
    }
    // Build the check child environment and its runner.
    // Why: One named folder makes all child paths before the driver dispatches a step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const given = await environmentAGuestDriversChildIsGiven();
    // return new SupervisorProgramRunner({ environment: given.variables });
    // ```
    return match guest_child_environment_from_pairs(inherited.as_slice())? {
        Some(variables) => Ok(SupervisorProgramRunner::with_environment(variables)),
        None => Ok(SupervisorProgramRunner::new()),
    };
}

/// Sidecar tests for the shared guest check child-home rule.
#[cfg(test)]
#[path = "guest_check_home_tests.rs"]
mod tests;
