//! What:
//! The one answer to whether a call of `podman` works on the person's own storage.
//! Why:
//! A call that uses another home,
//! another XDG folder,
//! another Podman storage or remote,
//! root,
//! or a nested user namespace must not be remembered,
//! because a later pass over the person's storage could remove what it should not.
//! In doubt the answer is no.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function callWorksOnThePersonsOwnStorage(arguments: string[]): boolean
//! ```

/// Import the argument scanner for options that move storage or name a remote.
use crate::arguments_that_move_storage::arguments_move_storage;
/// Import the reader of a configuration file named by `CONTAINERS_CONF` or `CONTAINERS_CONF_OVERRIDE`.
use crate::containers_conf_file_that_moves_storage::containers_conf_moves_storage;
/// Import the four manager XDG folders and the question that asks the manager.
use crate::manager_xdg_folders::{
    ManagerXdgFolders,
    ask_the_accounts_manager,
};
/// Import the C library calls that read the user database and user id.
use std::ffi::{
    CStr,
    OsStr,
    OsString,
};
/// Import the account's home folder lookup's byte helpers.
use std::os::unix::ffi::OsStrExt;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// The environment variables whose presence names storage or a remote Podman.
const FORBIDDEN_ENVIRONMENT_NAMES: [&str; 4] = [
    "CONTAINER_HOST",
    "CONTAINER_CONNECTION",
    "STORAGE_DRIVER",
    "STORAGE_OPTS",
];

/// What:
/// `StorageFacts` is what the question reads about this process and account,
/// excluding the manager's XDG folders.
/// Why:
/// Tests state each fact alone,
/// and the production path reads them from the operating system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StorageFacts = { effectiveUid: number; environment: Map<string, string>; accountHome?: string; inInitialUserNamespace: boolean };
/// ```
pub struct StorageFacts {
    /// The effective user id.
    pub effective_uid: u32,
    /// This process's environment variables.
    pub environment: Vec<(OsString, OsString)>,
    /// The home folder the user database gives this account.
    pub account_home: Option<PathBuf>,
    /// Whether this process stands in the first user namespace.
    pub in_initial_user_namespace: bool,
}

/// What:
/// `fn environment_value<'a>(facts: &'a StorageFacts, name: &str) -> Option<&'a OsStr>` finds one non-empty
/// environment value.
/// Why:
/// A missing or empty XDG variable means Podman uses its usual place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environmentValue = (facts: StorageFacts, name: string): string | undefined => facts.environment.find(([k]) => k === name)?.[1] || undefined;
/// ```
fn environment_value<'a>(
    facts: &'a StorageFacts,
    name: &str,
) -> Option<&'a OsStr> {
    for (key, value) in &facts.environment {
        if key.as_bytes() != name.as_bytes() {
            continue;
        }
        if value.is_empty() {
            return None;
        }
        return Some(value.as_os_str());
    }
    return None;
}

/// What:
/// `fn environment_moves_storage(facts: &StorageFacts) -> bool` says whether an environment variable names
/// storage or a remote Podman.
/// Why:
/// `CONTAINERS_CONF` and `CONTAINERS_CONF_OVERRIDE` are allowed when the file they name can be read and only
/// sets settings that move no storage,
/// while every other `CONTAINERS_*` names a storage or configuration file,
/// `CONTAINER_*` names a remote or its key,
/// and the two `STORAGE_*` variables choose the storage driver or its options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function environmentMovesStorage(facts: StorageFacts): boolean {
///   for (const [name, value] of facts.environment) {
///     if (name === 'CONTAINERS_CONF' || name === 'CONTAINERS_CONF_OVERRIDE') { if (containersConfMovesStorage(value)) return true; continue; }
///     if (name.startsWith('CONTAINERS_') || name.startsWith('CONTAINER_') || ['STORAGE_DRIVER','STORAGE_OPTS'].includes(name)) return true;
///   }
///   return false;
/// }
/// ```
fn environment_moves_storage(facts: &StorageFacts) -> bool {
    for (key, value) in &facts.environment {
        let bytes: &[u8] = key.as_bytes();
        if bytes == b"CONTAINERS_CONF" || bytes == b"CONTAINERS_CONF_OVERRIDE" {
            if containers_conf_moves_storage(Path::new(value)) {
                return true;
            }
            continue;
        }
        if bytes.starts_with(b"CONTAINERS_")
            || bytes.starts_with(b"CONTAINER_")
            || FORBIDDEN_ENVIRONMENT_NAMES
                .iter()
                .any(|name| return bytes == name.as_bytes())
        {
            return true;
        }
    }
    return false;
}

/// What:
/// `fn in_the_first_user_namespace() -> bool` reads the kernel's user namespace mapping and inode of this
/// process.
/// Why:
/// A nested user namespace maps a limited range,
/// and a Podman call there must not be remembered;
/// the first user namespace maps the whole id range and has the kernel's reserved inode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INITIAL_USER_NAMESPACE_INODE = 4026531837;
/// function inTheFirstUserNamespace(): boolean {
///   const uid = read('/proc/self/uid_map').trim().split(/\s+/);
///   const gid = read('/proc/self/gid_map').trim().split(/\s+/);
///   return uid.join(' ') === '0 0 4294967295' && gid.join(' ') === '0 0 4294967295' && readlink('/proc/self/ns/user') === `user:[${INITIAL_USER_NAMESPACE_INODE}]`;
/// }
/// ```
fn in_the_first_user_namespace() -> bool {
    /// The number that the kernel gives the first user namespace of every computer,
    /// `USER_NS_INIT_INO` in its header `linux/nsfs.h`.
    const INITIAL_USER_NAMESPACE_INODE: u64 = 4_026_531_837;
    /// The map of a namespace in which every number of a person stands for itself:
    /// from 0,
    /// to 0,
    /// for as many numbers as 32 bits hold.
    const FULL_RANGE: [&str; 3] = ["0", "0", "4294967295"];
    let Ok(uid_text) = std::fs::read_to_string("/proc/self/uid_map") else {
        return false;
    };
    let Ok(gid_text) = std::fs::read_to_string("/proc/self/gid_map") else {
        return false;
    };
    let uid: Vec<&str> = uid_text.split_whitespace().collect();
    let gid: Vec<&str> = gid_text.split_whitespace().collect();
    if uid != FULL_RANGE || gid != FULL_RANGE {
        return false;
    }
    let Ok(link) = std::fs::read_link("/proc/self/ns/user") else {
        return false;
    };
    return link.to_string_lossy() == format!("user:[{INITIAL_USER_NAMESPACE_INODE}]");
}

/// What:
/// `fn account_home_of(uid: u32) -> Option<PathBuf>` asks the user database for the account's home folder.
/// Why:
/// A `HOME` that differs from this account's home is another storage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function accountHomeOf(uid: number): string | undefined { /* getpwuid_r */ }
/// ```
fn account_home_of(uid: u32) -> Option<PathBuf> {
    let mut buffer_size: usize = 16_384;
    loop {
        let mut buffer: Vec<u8> = vec![0; buffer_size];
        let mut entry: libc::passwd = unsafe { std::mem::zeroed() };
        let mut found: *mut libc::passwd = std::ptr::null_mut();
        // SAFETY: the buffer and the zeroed passwd record outlive the call, and found is a pointer to a slot.
        let result = unsafe {
            libc::getpwuid_r(
                uid,
                &mut entry,
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                &mut found,
            )
        };
        if result == libc::ERANGE && buffer_size < (1 << 20) {
            buffer_size *= 2;
            continue;
        }
        if result != 0 || found.is_null() || entry.pw_dir.is_null() {
            return None;
        }
        // SAFETY: the C string pointer comes from the user database entry and is NUL-terminated.
        let bytes: &[u8] = unsafe { CStr::from_ptr(entry.pw_dir) }.to_bytes();
        if bytes.is_empty() {
            return None;
        }
        return Some(PathBuf::from(OsStr::from_bytes(bytes)));
    }
}

/// What:
/// `pub fn this_process_facts() -> StorageFacts` reads the effective user id,
/// environment,
/// account home and user namespace of this process.
/// Why:
/// The production path needs no injection,
/// and the remembering step reads the same facts when it asks cheap checks before the manager.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const thisProcessFacts = (): StorageFacts => ({ effectiveUid: geteuid(), environment: Object.entries(process.env), accountHome: getpwuid(geteuid())?.dir, inInitialUserNamespace: inTheFirstUserNamespace() });
/// ```
pub fn this_process_facts() -> StorageFacts {
    // SAFETY: geteuid has no preconditions.
    let uid: u32 = unsafe { libc::geteuid() };
    let environment: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    return StorageFacts {
        effective_uid: uid,
        environment,
        account_home: account_home_of(uid),
        in_initial_user_namespace: in_the_first_user_namespace(),
    };
}

/// What:
/// `fn cheap_storage_checks_hold(arguments: &[&str], facts: &StorageFacts) -> bool` checks everything that
/// needs no manager answer.
/// Why:
/// These checks reject most other storage before any socket is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cheapStorageChecksHold(arguments: string[], facts: StorageFacts): boolean {
///   if (argumentsMoveStorage(arguments) || facts.effectiveUid === 0 || !facts.inInitialUserNamespace || environmentMovesStorage(facts)) return false;
///   const accountHome = facts.accountHome; const home = environmentValue(facts, 'HOME');
///   return accountHome !== undefined && home !== undefined && Path(home).isAbsolute() && Path(home) == Path(accountHome);
/// }
/// ```
fn cheap_storage_checks_hold(
    arguments: &[&str],
    facts: &StorageFacts,
) -> bool {
    if arguments_move_storage(arguments) {
        return false;
    }
    if facts.effective_uid == 0 {
        return false;
    }
    if !facts.in_initial_user_namespace {
        return false;
    }
    if environment_moves_storage(facts) {
        return false;
    }
    let Some(account_home) = &facts.account_home else {
        return false;
    };
    let Some(home) = environment_value(facts, "HOME") else {
        return false;
    };
    let home_path: &Path = Path::new(home);
    if !home_path.is_absolute() || home_path != account_home.as_path() {
        return false;
    }
    return true;
}

/// What:
/// `fn usual_folder(account_home: &Path, uid: u32, name: &str) -> PathBuf` is where Podman puts one XDG folder
/// when its variable is unset.
/// Why:
/// An unset variable means both Podman and the manager use this usual place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function usualFolder(accountHome: string, uid: number, name: string): string { if (name === 'XDG_RUNTIME_DIR') return `/run/user/${uid}`; if (name === 'XDG_DATA_HOME') return `${accountHome}/.local/share`; if (name === 'XDG_CONFIG_HOME') return `${accountHome}/.config`; return `${accountHome}/.local/state`; }
/// ```
fn usual_folder(
    account_home: &Path,
    uid: u32,
    name: &str,
) -> PathBuf {
    return match name {
        "XDG_RUNTIME_DIR" => PathBuf::from(format!("/run/user/{uid}")),
        "XDG_DATA_HOME" => account_home.join(".local/share"),
        "XDG_CONFIG_HOME" => account_home.join(".config"),
        _ => account_home.join(".local/state"),
    };
}

/// What:
/// `fn manager_folder(manager: Option<&ManagerXdgFolders>, name: &str) -> Option<PathBuf>` gives the value
/// the manager uses for one XDG variable,
/// if it set one.
/// Why:
/// The manager's own unset variable means its usual place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const managerFolder = (manager: ManagerXdgFolders | undefined, name: string): string | undefined => { if (manager === undefined) return undefined; return { XDG_DATA_HOME: manager.dataHome, XDG_CONFIG_HOME: manager.configHome, XDG_STATE_HOME: manager.stateHome, XDG_RUNTIME_DIR: manager.runtimeDir }[name]; };
/// ```
fn manager_folder(
    manager: Option<&ManagerXdgFolders>,
    name: &str,
) -> Option<PathBuf> {
    let found: Option<&ManagerXdgFolders> = manager;
    return match (found, name) {
        (Some(folders), "XDG_DATA_HOME") => folders.data_home.clone(),
        (Some(folders), "XDG_CONFIG_HOME") => folders.config_home.clone(),
        (Some(folders), "XDG_STATE_HOME") => folders.state_home.clone(),
        (Some(folders), "XDG_RUNTIME_DIR") => folders.runtime_dir.clone(),
        _ => None,
    };
}

/// What:
/// `fn xdg_folders_match_the_manager(facts: &StorageFacts, manager: Option<&ManagerXdgFolders>) -> bool`
/// compares the effective folder of each of the four XDG variables with the manager's.
/// Why:
/// A Podman call whose XDG folder differs from the manager's service works on another storage and is not remembered.
/// When the manager cannot be told,
/// `None` means both sides use the usual places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function xdgFoldersMatchTheManager(facts: StorageFacts, manager: ManagerXdgFolders | undefined): boolean {
///   for (const name of ['XDG_DATA_HOME','XDG_CONFIG_HOME','XDG_STATE_HOME','XDG_RUNTIME_DIR']) {
///     const usual = usualFolder(facts.accountHome, facts.effectiveUid, name);
///     const caller = environmentValue(facts, name) ? Path(environmentValue(facts, name)) : usual;
///     const theirs = managerFolder(manager, name) ?? usual;
///     if (!caller.isAbsolute() || caller != theirs) return false;
///   }
///   return true;
/// }
/// ```
fn xdg_folders_match_the_manager(
    facts: &StorageFacts,
    manager: Option<&ManagerXdgFolders>,
) -> bool {
    let Some(account_home) = &facts.account_home else {
        return false;
    };
    for name in [
        "XDG_DATA_HOME",
        "XDG_CONFIG_HOME",
        "XDG_STATE_HOME",
        "XDG_RUNTIME_DIR",
    ] {
        let usual: PathBuf = usual_folder(account_home, facts.effective_uid, name);
        let caller: PathBuf = match environment_value(facts, name) {
            Some(value) => PathBuf::from(value),
            None => usual.clone(),
        };
        let theirs: PathBuf = match manager_folder(manager, name) {
            Some(value) => value,
            None => usual,
        };
        if !caller.is_absolute() || caller != theirs {
            return false;
        }
    }
    return true;
}

/// What:
/// `fn judge_storage(arguments: &[&str], facts: &StorageFacts, manager: Option<&ManagerXdgFolders>) -> bool`
/// answers whether the call works on the person's own storage from stated facts.
/// Why:
/// The tests state each way of another storage alone without changing this machine's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function judgeStorage(arguments: string[], facts: StorageFacts, manager?: ManagerXdgFolders): boolean { return cheapStorageChecksHold(arguments, facts) && xdgFoldersMatchTheManager(facts, manager); }
/// ```
pub fn judge_storage(
    arguments: &[&str],
    facts: &StorageFacts,
    manager: Option<&ManagerXdgFolders>,
) -> bool {
    return cheap_storage_checks_hold(arguments, facts)
        && xdg_folders_match_the_manager(facts, manager);
}

/// What:
/// `pub fn call_works_on_the_persons_own_storage_with(arguments: &[&str], facts: &StorageFacts, ask_manager: &mut dyn FnMut(u32) -> Option<ManagerXdgFolders>) -> bool`
/// answers whether one call works on the person's own storage,
/// asking the manager through `ask_manager` only when the cheap checks pass.
/// Why:
/// The tests count how often the manager is asked without changing this machine's environment;
/// `&mut dyn FnMut(u32) -> Option<ManagerXdgFolders>` is a lent function that may change what it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function callWorksOnThePersonsOwnStorageWith(arguments: string[], facts: StorageFacts, askManager: (uid: number) => ManagerXdgFolders | undefined): boolean {
///   if (!cheapStorageChecksHold(arguments, facts)) return false;
///   return xdgFoldersMatchTheManager(facts, askManager(facts.effectiveUid));
/// }
/// ```
pub fn call_works_on_the_persons_own_storage_with(
    arguments: &[&str],
    facts: &StorageFacts,
    ask_manager: &mut dyn FnMut(u32) -> Option<ManagerXdgFolders>,
) -> bool {
    if !cheap_storage_checks_hold(arguments, facts) {
        return false;
    }
    let manager: Option<ManagerXdgFolders> = ask_manager(facts.effective_uid);
    return xdg_folders_match_the_manager(facts, manager.as_ref());
}

/// What:
/// `pub fn call_works_on_the_persons_own_storage(arguments: &[&str]) -> bool` answers whether one call of
/// `podman` works on the person's own storage.
/// Why:
/// Only such a call may remember its checkout,
/// and in doubt the answer is no.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function callWorksOnThePersonsOwnStorage(arguments: string[]): boolean {
///   const facts = thisProcessFacts();
///   return callWorksOnThePersonsOwnStorageWith(arguments, facts, askTheAccountsManager);
/// }
/// ```
pub fn call_works_on_the_persons_own_storage(arguments: &[&str]) -> bool {
    let facts: StorageFacts = this_process_facts();
    return call_works_on_the_persons_own_storage_with(arguments, &facts, &mut |uid| {
        return ask_the_accounts_manager(uid);
    });
}

/// What:
/// `pub fn call_works_on_the_persons_own_storage_without_asking_the_manager(arguments: &[&str], facts: &StorageFacts) -> bool`
/// answers whether the call works on the person's own storage when all four XDG variables stand at their usual places.
/// Why:
/// A checkout remembered within the day asks the manager nothing,
/// so the usual XDG folders are compared without the socket question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function callWorksOnThePersonsOwnStorageWithoutAskingTheManager(arguments: string[], facts: StorageFacts): boolean { return cheapChecksHold(arguments, facts) && xdgFoldersMatchTheManager(facts, undefined); }
/// ```
pub fn call_works_on_the_persons_own_storage_without_asking_the_manager(
    arguments: &[&str],
    facts: &StorageFacts,
) -> bool {
    return cheap_storage_checks_hold(arguments, facts)
        && xdg_folders_match_the_manager(facts, None);
}

/// The tests of the storage question.
#[cfg(test)]
#[path = "storage_of_the_person_tests.rs"]
mod storage_of_the_person_tests;

/// The tests of the configuration files a call names.
#[cfg(test)]
#[path = "storage_of_the_person_containers_conf_tests.rs"]
mod storage_of_the_person_containers_conf_tests;

/// The tests of the option words that move storage or name a remote.
#[cfg(test)]
#[path = "storage_of_the_person_arguments_tests.rs"]
mod storage_of_the_person_arguments_tests;
