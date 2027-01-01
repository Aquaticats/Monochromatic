//! What:
//! The folder of a person and what the administrator keeps about it.
//! Why:
//! What is there already stays.
//! Installing again must never cost a secret.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function prepareTheFolder(person: Person): TheFolder; function prepareTheState(person: Person, folder: TheFolder): number;
//! ```

/// What:
/// Files and folders.
/// Why:
/// What is missing is made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// A folder that is there already is no failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `error.code === 'EEXIST'`.
/// ```
use std::io;

/// What:
/// Sockets,
/// for finding a port that nobody uses.
/// Why:
/// Trying is the only way to know.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createServer } from 'node:net';
/// ```
use std::net::{
    TcpListener,
    UdpSocket,
};

/// What:
/// Owners and permissions.
/// Why:
/// The person may read some of the files and change none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, chownSync } from 'node:fs';
/// ```
use std::os::unix::fs::{
    PermissionsExt,
    chown,
};

/// What:
/// The types for paths.
/// Why:
/// Everything has its place.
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
/// Making the authority for certificates.
/// Why:
/// Each person gets one at the first installation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { newAuthority } from '../certificates_for_sites/the_authority.ts';
/// ```
use crate::certificates_for_sites::the_authority::{
    AuthorityText,
    new_authority,
};

/// What:
/// The rules that a person begins with.
/// Why:
/// They allow nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FIRST_RULES } from './texts_for_other_programs.ts';
/// ```
use crate::installing::texts_for_other_programs::FIRST_RULES;

/// What:
/// The text of the ignore file that Kopia reads beside the master keys.
/// Why:
/// Kopia runs as the person and may not read the keys,
/// so it needs the file that leaves the whole folder out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KOPIA_IGNORE } from './texts_for_other_programs.ts';
/// ```
use crate::installing::texts_for_other_programs::KOPIA_IGNORE;

/// What:
/// Replacing a file at once.
/// Why:
/// A reader never sees half of one.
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
/// A person and where everything of theirs is.
/// Why:
/// All paths come from there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { folderOf, stateOf } from '../places_on_this_computer/where_everything_is.ts';
/// ```
use crate::places_on_this_computer::{
    a_person::Person,
    the_folder_of_a_person::{
        ADMINISTRATOR,
        TheFolder,
    },
    where_everything_is::{
        folder_files,
        folder_of,
        state_files,
        state_of,
    },
};

/// What:
/// A folder that the group of the person may look into.
/// Why:
/// A backup of the home folder can then copy what is in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOR_THE_GROUP = 0o750;
/// ```
const FOR_THE_GROUP: u32 = 0o750;

/// What:
/// The same with a mark that gives new files in it to the same group.
/// Why:
/// The service reads them by that group,
/// and a backup can copy them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PASSED_ON_TO_FILES = 0o2750;
/// ```
const PASSED_ON_TO_FILES: u32 = 0o2750;

/// What:
/// A folder or file for its owner alone.
/// Why:
/// The keys are kept like this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOR_THE_OWNER = 0o700;
/// ```
const FOR_THE_OWNER: u32 = 0o700;

/// What:
/// A key file.
/// Why:
/// Only the administrator may read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_KEY = { mode: 0o600 };
/// ```
pub const A_KEY: Access = Access {
    mode: 0o600,
    group: None,
};

/// What:
/// A file for everyone to read.
/// Why:
/// The rules are no secret.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOR_EVERYONE = { mode: 0o644 };
/// ```
pub const FOR_EVERYONE: Access = Access {
    mode: 0o644,
    group: None,
};

/// What:
/// Where Linux says which ports it gives to programs by itself.
/// Why:
/// A port below them stays free for the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PORTS_OF_LINUX = '/proc/sys/net/ipv4/ip_local_port_range';
/// ```
const PORTS_OF_LINUX: &str = "/proc/sys/net/ipv4/ip_local_port_range";

/// What:
/// The first port that needs no special rights.
/// Why:
/// Those below it belong to well-known services.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_FREE = 1024;
/// ```
const FIRST_FREE: u16 = 1024;

/// What:
/// Writes the ignore file beside the master keys,
/// so that Kopia leaves the folder out of a backup.
/// Why:
/// The master keys belong to the administrator and Kopia runs as the person,
/// and a file it may not read ends a backup with an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeIgnoreFileForBackups(folder: TheFolder): void
/// ```
pub fn write_ignore_file_for_backups(folder: &TheFolder) -> Result<(), String> {
    return put(
        &folder.at(folder_files::IGNORE_FOR_BACKUPS),
        KOPIA_IGNORE.as_bytes(),
        FOR_EVERYONE,
    );
}

/// What:
/// Makes sure that the folder of the person has everything in it.
/// Why:
/// The folder is checked and kept open before anything is put into it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareTheFolder(person: Person): TheFolder
/// ```
pub fn prepare_the_folder(person: &Person) -> Result<TheFolder, String> {
    let path: PathBuf = folder_of(person);
    if let Some(around) = path.parent()
        && make_a_folder(around, FOR_THE_OWNER)?
    {
        in_words(
            chown(around, Some(person.number), Some(person.group)),
            around,
        )?;
    }
    make_a_folder(&path, FOR_THE_GROUP)?;
    let folder: TheFolder = match TheFolder::open(&path, ADMINISTRATOR, None) {
        Ok(folder) => folder,
        Err(problem) => return Err(problem.to_string()),
    };
    // A name with a dot behind it leads into the open folder itself.
    for (name, mode) in [
        (".", FOR_THE_GROUP),
        (folder_files::SECRETS, PASSED_ON_TO_FILES),
        (folder_files::APP_PASSWORDS, PASSED_ON_TO_FILES),
        (folder_files::MASTER_KEYS, FOR_THE_GROUP),
    ] {
        let inside: PathBuf = folder.at(name);
        make_a_folder(&inside, FOR_THE_OWNER)?;
        in_words(
            chown(&inside, Some(ADMINISTRATOR), Some(person.group)),
            &inside,
        )?;
        in_words(
            fs::set_permissions(&inside, fs::Permissions::from_mode(mode)),
            &inside,
        )?;
    }
    // The ignore file is written at each installation too, so the folder has it from the start.
    write_ignore_file_for_backups(&folder)?;
    let rules: PathBuf = folder.at(folder_files::RULES);
    if !is_there(&rules)? {
        put(&rules, FIRST_RULES.as_bytes(), FOR_EVERYONE)?;
    }
    return Ok(folder);
}

/// What:
/// Opens the folder of a person,
/// if it is the one from the installation.
/// Why:
/// A program could have put another one in its place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openTheFolderOf(person: Person): TheFolder
/// ```
pub fn open_the_folder_of(person: &Person) -> Result<TheFolder, String> {
    let record: PathBuf = state_of(person.number).join(state_files::NUMBER_OF_THE_FOLDER);
    let recorded: u64 = match fs::read_to_string(&record) {
        Ok(text) => match text.trim().parse::<u64>() {
            Ok(number) => number,
            Err(problem) => return Err(format!("{} is damaged: {problem}", record.display())),
        },
        Err(_) => {
            return Err(format!(
                "it is not installed for {} yet; type: secret install",
                person.name
            ));
        }
    };
    return match TheFolder::open(&folder_of(person), ADMINISTRATOR, Some(recorded)) {
        Ok(folder) => Ok(folder),
        Err(problem) => Err(problem.to_string()),
    };
}

/// What:
/// Makes sure that the administrator has everything about the installation of a person,
/// and gives back the port of the service.
/// Why:
/// The authority and the port stay the same when it is installed again,
/// so open shells go on working.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareTheState(person: Person, folder: TheFolder): number
/// ```
pub fn prepare_the_state(
    person: &Person,
    folder: &TheFolder,
) -> Result<u16, String> {
    let state: PathBuf = state_of(person.number);
    in_words(fs::create_dir_all(&state), &state)?;
    in_words(
        fs::set_permissions(&state, fs::Permissions::from_mode(FOR_THE_OWNER)),
        &state,
    )?;
    let key: PathBuf = state.join(state_files::AUTHORITY_KEY);
    let certificate: PathBuf = state.join(state_files::AUTHORITY_CERTIFICATE);
    if !is_there(&key)? || !is_there(&certificate)? {
        let made: AuthorityText = match new_authority() {
            Ok(made) => made,
            Err(problem) => return Err(problem.to_string()),
        };
        put(&key, made.key.as_bytes(), A_KEY)?;
        put(&certificate, made.certificate.as_bytes(), A_KEY)?;
    }
    put(
        &state.join(state_files::NUMBER_OF_THE_FOLDER),
        format!("{}\n", folder.number()).as_bytes(),
        A_KEY,
    )?;
    let port_file: PathBuf = state.join(state_files::PORT);
    if let Ok(text) = fs::read_to_string(&port_file)
        && let Ok(port) = text.trim().parse::<u16>()
    {
        return Ok(port);
    }
    let port: u16 = choose_a_port()?;
    put(&port_file, format!("{port}\n").as_bytes(), A_KEY)?;
    return Ok(port);
}

/// What:
/// Finds a port that is free for connections and for packets.
/// Why:
/// Linux gives the ports above a certain number to any program that asks for one.
/// One of those could be taken when the computer starts,
/// so the search begins right below them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chooseAPort(): number
/// ```
fn choose_a_port() -> Result<u16, String> {
    let range: String = match fs::read_to_string(PORTS_OF_LINUX) {
        Ok(range) => range,
        Err(problem) => return Err(format!("{PORTS_OF_LINUX} cannot be read: {problem}")),
    };
    let first: Option<u16> = match range.split_whitespace().next() {
        Some(number) => number.parse::<u16>().ok(),
        None => None,
    };
    let Some(end) = first else {
        return Err(format!("{PORTS_OF_LINUX} is not in the expected form"));
    };
    for port in (FIRST_FREE..end).rev() {
        let for_connections: io::Result<TcpListener> = TcpListener::bind(("127.0.0.1", port));
        let for_packets: io::Result<UdpSocket> = UdpSocket::bind(("127.0.0.1", port));
        if for_connections.is_ok() && for_packets.is_ok() {
            return Ok(port);
        }
    }
    return Err(String::from("there is no free port on this computer"));
}

/// What:
/// Makes a folder and says whether it is a new one.
/// Why:
/// One that is there already is as good.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeAFolder(path: string, mode: number): boolean
/// ```
fn make_a_folder(
    path: &Path,
    mode: u32,
) -> Result<bool, String> {
    return match fs::create_dir(path) {
        Ok(()) => {
            in_words(
                fs::set_permissions(path, fs::Permissions::from_mode(mode)),
                path,
            )?;
            Ok(true)
        }
        Err(problem) if problem.kind() == io::ErrorKind::AlreadyExists => Ok(false),
        Err(problem) => Err(format!("{} cannot be made: {problem}", path.display())),
    };
}

/// What:
/// Whether something is there.
/// Why:
/// When that cannot be found out,
/// making a new one could replace what is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isThere = (path: string) => existsSync(path);
/// ```
fn is_there(path: &Path) -> Result<bool, String> {
    return match path.try_exists() {
        Ok(answer) => Ok(answer),
        Err(problem) => Err(format!("{} cannot be looked at: {problem}", path.display())),
    };
}

/// What:
/// Writes a file at once.
/// Why:
/// Every file of the installation is made like this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function put(path: string, contents: Uint8Array, access: Access): void
/// ```
pub fn put(
    path: &Path,
    contents: &[u8],
    access: Access,
) -> Result<(), String> {
    let mut name: std::ffi::OsString = std::ffi::OsString::from(".");
    name.push(path.file_name().unwrap_or_default());
    name.push(".new");
    let temporary: PathBuf = path.with_file_name(name);
    let _left_over = fs::remove_file(&temporary);
    return in_words(write_in_one_step(path, &temporary, contents, access), path);
}

/// What:
/// Adds the path to the words of a failure.
/// Why:
/// The system leaves it out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inWords(result: () => void, path: string): void
/// ```
fn in_words(
    result: io::Result<()>,
    path: &Path,
) -> Result<(), String> {
    return match result {
        Ok(()) => Ok(()),
        Err(problem) => Err(format!("{} cannot be set up: {problem}", path.display())),
    };
}
