//! What:
//!  The host facts the step 22 driver reads before its first step:
//!  the process home,
//!  the `CHECK_HOME` folder tree and child environment,
//!  and the backend hostname including a virtual provider record.
//! Why:
//!  The TypeScript driver derives its guest home,
//!  its children's environment and a virtual provider guest's hostname
//!  without touching any process-wide state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-home-a-check-gives-its-children-for-tests.ts
//! // package/git-policy/cli/bin/mvm-guest-backend.ts
//! const home = await theHomeAGuestDriverReadsTheShareUnder();
//! const backendHostname = backend.hostnameOf(name);
//! ```

/// What:
///  `BTreeMap` stores typed environment variables in a stable order.
///  Sibling `HashMap` is unordered and `Vec` would need lookup and duplicate handling.
/// Why:
///  Tests compare the child environment and the driver reads variables by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment: Record<string, string> = {};
/// ```
use std::collections::BTreeMap;

/// What:
///  `GuestBackend` and `GuestBackendKind` are the shared backend record and
///  its closed kind enum;
///  `provider_records_folder` and `recorded_provider_of` read the virtual
///  provider store.
///  They stay shared so this module never repeats backend tables.
/// Why:
///  The hostname rule differs only for the virtual provider,
///  whose record names the concrete provider.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GUEST_BACKENDS, recordedProviderOf } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackend,
    GuestBackendKind,
    provider_records_folder,
    recorded_provider_of,
};

/// What:
///  `FOLDER_MODE` is the captured owner-only `0o700` folder mode.
/// Why:
///  The `CHECK_HOME` runtime folder must belong to this account alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FOLDER_MODE } from './mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;

/// What:
///  `GuestScriptRefusal` carries the captured error class name and message.
/// Why:
///  A failed folder creation or missing home is reported like every guest step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(message);
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// What:
///  `join_posix` joins folder parts with Node's POSIX `path.join` rules.
/// Why:
///  The `CHECK_HOME` child variables carry Node-shaped joined paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;

/// What:
///  `Permissions` and `PermissionsExt` set the runtime folder's explicit
///  owner-only mode.
/// Why:
///  The mode must not depend on the process umask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await chmod(runtime, 0o700);
/// ```
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `Path` and `PathBuf` are borrowed and owned filesystem paths for the
///  provider record folder.
/// Why:
///  The shared provider record reader takes a borrowed folder path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // path.join(recordsDirectory, `${name}.json`)
/// ```
use rustix::process::getuid;

/// What:
///  The variable naming the folder a check's children are given as their
///  home.
///  `&'static str` is baked into the binary (sibling `String` would allocate).
/// Why:
///  Both the home reader and the child environment use this one name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_HOME_A_CHECK_GIVES_ITS_CHILDREN_VARIABLE = 'CHECK_HOME';
/// ```
pub const CHECK_HOME_VARIABLE: &str = "CHECK_HOME";

/// What:
///  The four folders of one `CHECK_HOME` tree a guest driver reads:
///  the root,
///  home,
///  runtime and temporary folders.
///  All fields own `String` paths because the record outlives the parsing
///  that built it (sibling `&str` would borrow the environment map).
/// Why:
///  The home reader needs `home`,
///  while the child environment needs every folder path.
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

/// What:
///  The `CHECK_HOME` folder named by an environment map,
///  or absent when the variable is unset or empty.
///  `Option<&str>` borrows the map's value for this read only.
/// Why:
///  An empty variable means a real run and leaves the process home in use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const named = process.env[CHECK_HOME];
/// if (named === undefined || named === '') return undefined;
/// return named;
/// ```
pub fn check_home_named(environment: &BTreeMap<String, String>) -> Option<String> {
    // Read the variable as an optional borrowed word.
    // Why: An absent or empty value means no check home was named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = environment[CHECK_HOME_VARIABLE];
    // ```
    let named: Option<&String> = environment.get(CHECK_HOME_VARIABLE);
    return match named {
        // A non-empty value names the folder.
        // Why: A check names its disposable home here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (named !== '') return named;
        // ```
        Some(folder) if !folder.is_empty() => Some(folder.clone()),
        // Absent or empty means a real run.
        // Why: The caller then uses the account's own home.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        _ => None,
    };
}

/// What:
///  The account home for this process's environment,
///  matching Node `os.homedir()` on Linux.
///  `environment` is borrowed;
///  the returned home is owned because the
///  environment map drops after the call.
/// Why:
///  `HOME` is read when present,
///  even empty,
///  and otherwise the password entry of the current user answers the home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { homedir } from 'node:os';
/// homedir();
/// ```
pub fn process_home_directory(environment: &BTreeMap<String, String>) -> Result<String, GuestScriptRefusal> {
    // Check whether the environment holds `HOME`, including an empty value.
    // Why: Node returns the variable's value as given when the variable exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ('HOME' in environment) return environment.HOME;
    // ```
    if let Some(home) = environment.get("HOME") {
        return Ok(home.clone());
    }
    // Look up the current account's home in `/etc/passwd`.
    // Why: Node falls back to the password entry when `HOME` is absent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return os.userInfo().homedir;
    // ```
    let uid: u32 = getuid().as_raw();
    let passwd_text: String = match std::fs::read_to_string("/etc/passwd") {
        // Keep the password file text for the matching entry.
        // Why: The current account line names its home.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = readFileSync('/etc/passwd', 'utf8');
        // ```
        Ok(text) => text,
        // Report the unreadable password file as a plain refusal.
        // Why: Without `HOME` and without the account entry no home is known.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(error.message);
        // ```
        Err(error) => return Err(GuestScriptRefusal::plain(error.to_string())),
    };
    // Match the uid field of each account line.
    // Why: The matching entry holds the home directory in its sixth field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of text.split('\n')) { ... }
    // ```
    return match home_from_passwd_text(uid, passwd_text.as_str()) {
        // Keep the matching account's home folder.
        // Why: This is Node's fallback answer when HOME is absent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return home;
        // ```
        Some(home) => Ok(home),
        // Report a missing account entry as a plain refusal.
        // Why: Without HOME and without the account entry no home is known.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`the home folder of user ${uid} could not be found`);
        // ```
        None => Err(GuestScriptRefusal::plain(format!(
            "the home folder of user {uid} could not be found"
        ))),
    };
}

/// What:
///  Find one account's home folder in `/etc/passwd` text by uid.
///  `uid` is copied and `passwd_text` is borrowed;
///  the answer owns the home text when the entry exists.
/// Why:
///  Node's `os.homedir()` falls back to the password entry when HOME is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const line of text.split('\n')) {
///   const fields = line.split(':');
///   if (fields[2] === String(uid) && fields[5] !== '') return fields[5];
/// }
/// return undefined;
/// ```
fn home_from_passwd_text(
    uid: u32,
    passwd_text: &str,
) -> Option<String> {
    // Compare account fields with the uid as decimal text.
    // Why: The password file stores numeric fields as decimal words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const uidText = String(uid);
    // ```
    let uid_text: String = uid.to_string();
    for line in passwd_text.split('\n') {
        // Split the account record into colon-separated fields.
        // Why: The uid is field three and the home is field six.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fields = line.split(':');
        // ```
        let fields: Vec<&str> = line.split(':').collect();
        if fields.len() > 5 && fields[2] == uid_text.as_str() && !fields[5].is_empty() {
            // Return the matching account's home directory.
            // Why: The first matching non-empty home is the account home.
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

/// What:
///  Make or adopt the `CHECK_HOME` folder tree a check's children use.
///  `folder` is borrowed;
///  the returned record owns the joined paths.
/// Why:
///  A guest driver's children must keep their home,
///  runtime,
///  temporary,
///  cache,
///  configuration,
///  data and state folders inside the disposable check folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await Promise.all(['home', 'runtime', 'tmp', 'cache', 'config', 'data', 'state'].map((name) => mkdir(join(folder, name), { recursive: true })));
/// await chmod(join(folder, 'runtime'), 0o700);
/// ```
pub fn ensure_check_home(folder: &str) -> Result<CheckHomeFolders, GuestScriptRefusal> {
    // Join each folder under the check root with Node's POSIX rules.
    // Why: The child environment carries these exact path texts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = join(folder, 'home');
    // const runtime = join(folder, 'runtime');
    // const temporary = join(folder, 'tmp');
    // ```
    let folder_parts: Vec<String> = vec![folder.to_owned()];
    let home: String = join_posix(&[folder.to_owned(), String::from("home")]);
    let runtime: String = join_posix(&[folder.to_owned(), String::from("runtime")]);
    let temporary: String = join_posix(&[folder.to_owned(), String::from("tmp")]);
    let extra_folders: [String; 4] = [
        join_posix(&[folder.to_owned(), String::from("cache")]),
        join_posix(&[folder.to_owned(), String::from("config")]),
        join_posix(&[folder.to_owned(), String::from("data")]),
        join_posix(&[folder.to_owned(), String::from("state")]),
    ];
    // Keep the check root text for the caller's record.
    // Why: The environment also carries `CHECK_HOME` itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = folder;
    // ```
    let root: String = match folder_parts.first() {
        // Copy the supplied folder text.
        // Why: The record owns its folder word.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return folder;
        // ```
        Some(word) => word.clone(),
        // An empty part list cannot happen because one part was inserted.
        // Why: Keep the branch explicit rather than inventing a sentinel.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('CHECK_HOME is empty');
        // ```
        None => {
            return Err(GuestScriptRefusal::plain(String::from(
                "CHECK_HOME names no folder",
            )));
        }
    };
    // Create each folder recursively and map an error to a plain refusal.
    // Why: A missing folder would make a child write outside the check home.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const each of [home, runtime, temporary, ...extra]) await mkdir(each, { recursive: true });
    // ```
    let mut all_folders: Vec<String> = vec![home.clone(), runtime.clone(), temporary.clone()];
    all_folders.extend(extra_folders);
    for each_folder in &all_folders {
        if let Err(error) = std::fs::create_dir_all(each_folder.as_str()) {
            return Err(GuestScriptRefusal::plain(error.to_string()));
        }
    }
    // Give the runtime folder its explicit owner-only mode.
    // Why: Programs refuse a runtime directory another account can read or write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await chmod(runtime, 0o700);
    // ```
    if let Err(error) = std::fs::set_permissions(runtime.as_str(), std::fs::Permissions::from_mode(FOLDER_MODE)) {
        return Err(GuestScriptRefusal::plain(error.to_string()));
    }
    return Ok(CheckHomeFolders {
        folder: root,
        home,
        runtime,
        temporary,
    });
}

/// What:
///  The guest driver's own home:
///  the `CHECK_HOME` home when a check names one,
///  and otherwise this process's account home.
///  `environment` is borrowed;
///  the answer owns its path text.
/// Why:
///  A mounted guest share is read under this home so a check reads only its
///  own disposable store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const named = theFolderTheRunNamedForTheChildrenOfACheck();
/// if (named.kind === 'this-run-named-none') return homedir();
/// return (await theHomeACheckGivesItsChildren({ name })).home;
/// ```
pub fn resolve_guest_home(environment: &BTreeMap<String, String>) -> Result<String, GuestScriptRefusal> {
    // Ask whether a check named a home folder.
    // Why: A named folder wins over the account's own home.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = check_home_named(environment);
    // ```
    if let Some(folder) = check_home_named(environment) {
        // Make or adopt the check folders and answer its home.
        // Why: A check's guest store lives below its own folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return (await ensure_check_home(folder)).home;
        // ```
        let folders: CheckHomeFolders = ensure_check_home(folder.as_str())?;
        return Ok(folders.home);
    }
    // Fall back to the process account home for a real run.
    // Why: A run that named no check folder reads the account store.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return homedir();
    // ```
    return process_home_directory(environment);
}

/// What:
///  The environment every child of a guest driver receives.
///  `environment` is borrowed and the answer is either absent (inherit the
///  process environment) or the complete owned variable list.
/// Why:
///  A run with `CHECK_HOME` hands its children only the check folders and no
///  session bus or runtime place of this account,
///  while a real run inherits the process environment unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const given = await environmentAGuestDriversChildIsGiven();
/// const childEnv = given.kind === 'this-run-named-a-home' ? given.variables : process.env;
/// ```
pub fn guest_child_environment(
    environment: &BTreeMap<String, String>,
) -> Result<Option<Vec<(String, String)>>, GuestScriptRefusal> {
    // Ask whether this run names a check home.
    // Why: Only a check run replaces the inherited environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = check_home_named(environment);
    // ```
    let named_folder: Option<String> = check_home_named(environment);
    let Some(folder) = named_folder else {
        return Ok(None);
    };
    // Make or adopt the check folders for the child variables.
    // Why: The paths must exist before any child writes into them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folders = await theHomeACheckGivesItsChildren({ name });
    // ```
    let folders: CheckHomeFolders = ensure_check_home(folder.as_str())?;
    // Start from the variables a fixture child may inherit,
    // dropping the session bus and runtime place of this account.
    // Why: A fixture child must not reach this account's session manager.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept = { ...process.env };
    // delete kept.DBUS_SESSION_BUS_ADDRESS;
    // delete kept.XDG_RUNTIME_DIR;
    // ```
    let mut variables: BTreeMap<String, String> = BTreeMap::new();
    for (name, value) in environment {
        if name == "DBUS_SESSION_BUS_ADDRESS" || name == "XDG_RUNTIME_DIR" {
            continue;
        }
        variables.insert(name.clone(), value.clone());
    }
    // Override the folders and session places with the check's own.
    // Why: Every child writes under the check folder and has no account bus.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // Object.assign(kept, { CHECK_HOME: folder, HOME: folders.home, TMPDIR: folders.temporary, TMP: folders.temporary, XDG_RUNTIME_DIR: folders.runtime, ... });
    // ```
    variables.insert(String::from(CHECK_HOME_VARIABLE), folders.folder.clone());
    variables.insert(String::from("HOME"), folders.home.clone());
    variables.insert(String::from("TMPDIR"), folders.temporary.clone());
    variables.insert(String::from("TMP"), folders.temporary.clone());
    variables.insert(
        String::from("XDG_CACHE_HOME"),
        join_posix(&[folders.folder.clone(), String::from("cache")]),
    );
    variables.insert(
        String::from("XDG_CONFIG_HOME"),
        join_posix(&[folders.folder.clone(), String::from("config")]),
    );
    variables.insert(
        String::from("XDG_DATA_HOME"),
        join_posix(&[folders.folder.clone(), String::from("data")]),
    );
    variables.insert(String::from("XDG_RUNTIME_DIR"), folders.runtime.clone());
    variables.insert(
        String::from("XDG_STATE_HOME"),
        join_posix(&[folders.folder.clone(), String::from("state")]),
    );
    variables.remove("DBUS_SESSION_BUS_ADDRESS");
    // Return the variable list without the account's bus address.
    // Why: The child sees only the check folders and inherited variables.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'this-run-named-a-home', variables: kept };
    // ```
    return Ok(Some(variables.into_iter().collect()));
}

/// What:
///  The directory holding the virtual provider's machine records.
///  `process_home` and `override_value` are borrowed and the result owns the
///  path because callers keep it while reading one record.
/// Why:
///  The virtual provider's `hostnameOf` reads a record from
///  `MVM_PROVIDER_RECORDS_DIR` or below the account's home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// providerRecordsFolder();
/// ```
pub fn provider_records_directory(
    process_home: &str,
    override_value: Option<&str>,
) -> PathBuf {
    // Delegate to the shared provider record folder builder.
    // Why: One module owns the record folder layout and override trimming.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(homedir(), '.local', 'share', 'mvm', 'provider-records');
    // ```
    return provider_records_folder(Path::new(process_home), override_value);
}

/// What:
///  The hostname one guest answers on,
///  reading the virtual provider's record for the virtual backend.
///  `backend`,
///  `name` and the records folder are borrowed;
///  the answer owns
///  its hostname text.
/// Why:
///  A libvirt machine made by the virtual provider answers the run name,
///  while a cloud machine answers `mvm-<name>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// backend.hostnameOf(name);
/// ```
pub fn backend_hostname_of(
    backend: &GuestBackend,
    name: &str,
    records_directory: &Path,
) -> String {
    // Only the virtual provider reads a record;
    // every concrete backend answers from its own kind.
    // Why: The virtual provider lands on libvirt,
    // Beam or Google Cloud and only the record tells which.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (backend.kind !== 'local-beam-gcloud') return backend.hostnameOf(name);
    // ```
    if backend.kind != GuestBackendKind::LocalBeamGcloud {
        return backend.hostname_of(name);
    }
    // Read the concrete provider word from the machine's record.
    // Why: The record distinguishes a libvirt machine from a cloud instance.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const provider = recordedProviderOf({ name });
    // ```
    let provider: String = recorded_provider_of(name, records_directory);
    // Apply the virtual provider's hostname rule with that record.
    // Why: Libvirt answers the run name while other providers answer `mvm-<name>`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return virtualGuestHostnameOf({ name, provider });
    // ```
    return backend.hostname_of_with_provider(name, provider.as_str());
}

/// Sidecar tests for the step 22 driver environment helpers.
#[cfg(test)]
#[path = "measure_guest_zfs_step_22_environment_tests.rs"]
mod tests;
