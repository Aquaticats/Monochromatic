//! What:
//! Hands master keys to the service and leaves the security chip out around a BIOS update.
//! Why:
//! A BIOS update may clear the chip,
//! and the service should start even when one master key does not open.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function leaveTheChipOut(folder: TheFolder): boolean;
//! function handOverMasterKeys(person: number, target: string): void;
//! ```

/// What:
/// Files and their failures.
/// Why:
/// The note and the keys are files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, statSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The kinds of failures.
/// Why:
/// A note that is not there is an ordinary case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `error.code === 'ENOENT'`.
/// ```
use std::io;

/// What:
/// The owner of a file.
/// Why:
/// The service can only read what belongs to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chownSync, statSync } from 'node:fs';
/// ```
use std::os::unix::fs::{
    MetadataExt,
    chown,
};

/// What:
/// The types for paths.
/// Why:
/// The service names the folder where it wants the keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// Putting files in place,
/// opening the folder of a person,
/// and writing the ignore file for backups.
/// Why:
/// The keys are written for the service,
/// and an older installation gets the ignore file at the next start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openTheFolderOf, put, writeIgnoreFileForBackups } from './files_of_a_person.ts';
/// import { tell } from './telling_other_programs.ts';
/// ```
use crate::installing::{
    files_of_a_person::{
        A_KEY,
        FOR_EVERYONE,
        open_the_folder_of,
        put,
        write_ignore_file_for_backups,
    },
    telling_other_programs::tell,
};

/// What:
/// How the master keys are locked now.
/// Why:
/// A BIOS update leaves the chip out only when it was part of the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Locked } from './how_master_keys_are_locked.ts';
/// ```
use crate::installing::how_master_keys_are_locked::Locked;

/// What:
/// Locking and opening one master key.
/// Why:
/// The BIOS update and the service need both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chosenBefore, keysIn, lock, openOne, putLocked, writeDown } from './locking_a_master_key.ts';
/// ```
use crate::installing::locking_a_master_key::{
    TO_THE_DISK,
    chosen_before,
    keys_in,
    lock,
    open_one,
    put_locked,
    write_down,
};

/// What:
/// Master keys and the folder that holds their secrets.
/// Why:
/// The keys are opened and their secrets are listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MasterKeyName } from '../keeping_secrets_in_files/names_of_master_keys.ts';
/// import { FolderOfSecrets } from '../keeping_secrets_in_files/one_file_for_each_secret.ts';
/// import { Kind } from '../keeping_secrets_in_files/the_folder_of_master_keys.ts';
/// import { TheKey } from '../keeping_secrets_in_files/the_key.ts';
/// ```
use crate::keeping_secrets_in_files::{
    names_of_master_keys::MasterKeyName,
    one_file_for_each_secret::FolderOfSecrets,
    the_folder_of_master_keys::Kind,
    the_key::TheKey,
};

/// What:
/// Whose files these are and where they are.
/// Why:
/// The service hands over one person's keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Person } from '../places_on_this_computer/a_person.ts';
/// import type { TheFolder } from '../places_on_this_computer/the_folder_of_a_person.ts';
/// import { folderFiles, unitOf } from '../places_on_this_computer/where_everything_is.ts';
/// ```
use crate::places_on_this_computer::{
    a_person::Person,
    the_folder_of_a_person::TheFolder,
    where_everything_is::{
        folder_files,
        unit_of,
    },
};

/// What:
/// Writes a line beside the answer.
/// Why:
/// A master key that does not open must be told.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remark } from '../telling_the_person/lines_for_a_person.ts';
/// ```
use crate::telling_the_person::lines_for_a_person::remark;

/// What:
/// Where Linux gives each start of the computer a number of its own.
/// Why:
/// The chip is left out of the lock only until the next start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THIS_START = '/proc/sys/kernel/random/boot_id';
/// ```
const THIS_START: &str = "/proc/sys/kernel/random/boot_id";

/// The folder with the secrets.
pub(super) fn secrets_in(folder: &TheFolder) -> FolderOfSecrets {
    return FolderOfSecrets::at(folder.at(folder_files::SECRETS));
}
/// The number of this start of the computer.
fn this_start() -> Result<String, String> {
    return match fs::read_to_string(THIS_START) {
        Ok(text) => Ok(text),
        Err(problem) => Err(format!("{THIS_START} cannot be read: {problem}")),
    };
}

/// What:
/// Leaves the chip out of the lock until the computer starts the next time.
/// The answer is whether it was a part of the lock.
/// The note about it comes first.
/// Why:
/// A BIOS update may clear the chip.
/// With the note first,
/// the chip comes back also after a power loss in between.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leaveTheChipOut(folder: TheFolder): boolean
/// ```
pub fn leave_the_chip_out(folder: &TheFolder) -> Result<bool, String> {
    let locked: Option<Locked> = Locked::read(&folder.at(folder_files::HOW_LOCKED));
    if !locked.is_some_and(Locked::uses_the_chip) {
        return Ok(false);
    }
    put(
        &folder.at(folder_files::CHIP_LEFT_OUT),
        this_start()?.as_bytes(),
        FOR_EVERYONE,
    )?;
    for name in keys_in(folder).of_kind(Kind::OnlyHere)? {
        let key: TheKey = open_one(folder, &name)?;
        put_locked(folder, &name, &key, &TO_THE_DISK)?;
    }
    return Ok(true);
}

/// What:
/// Locks to the chip again if it was left out before this start of the computer.
/// Why:
/// Nobody should have to remember a second command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockToTheChipAgain(folder: TheFolder): void
/// ```
fn lock_to_the_chip_again(folder: &TheFolder) -> Result<(), String> {
    let note: PathBuf = folder.at(folder_files::CHIP_LEFT_OUT);
    let since: String = match fs::read_to_string(&note) {
        Ok(since) => since,
        Err(problem) if problem.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(problem) => return Err(format!("{} cannot be read: {problem}", note.display())),
    };
    if since == this_start()? {
        return Ok(());
    }
    for name in keys_in(folder).of_kind(Kind::OnlyHere)? {
        let key: TheKey = open_one(folder, &name)?;
        write_down(folder, lock(folder, &name, &key, chosen_before(folder))?)?;
    }
    return match fs::remove_file(&note) {
        Ok(()) => Ok(()),
        Err(problem) => Err(format!("{} cannot be removed: {problem}", note.display())),
    };
}

/// What:
/// Opens every master key for the service,
/// right before it starts.
/// One that does not open is left out.
/// Why:
/// systemd could open them itself,
/// but then the service would not start at all when one of them does not open.
/// The files are in memory,
/// belong to the service alone,
/// and it removes them as soon as it has read them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOverMasterKeys(person: number, target: string): void
/// ```
pub fn hand_over_master_keys(
    person: u32,
    target: &Path,
) -> Result<i32, String> {
    let folder: TheFolder = open_the_folder_of(&Person::with_number(person)?)?;
    return hand_over_master_keys_in(&folder, target);
}

/// What:
/// Opens every master key in an open folder for the service,
/// and writes the ignore file for backups beside them.
/// Why:
/// A computer installed earlier gets the ignore file at the next start of the service,
/// and the folder is opened only once in the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOverMasterKeysIn(folder: TheFolder, target: string): void
/// ```
fn hand_over_master_keys_in(
    folder: &TheFolder,
    target: &Path,
) -> Result<i32, String> {
    if let Err(problem) = lock_to_the_chip_again(folder) {
        remark(&format!("secret: {problem}"));
    }
    // Kopia runs as the person and may not read the keys, so it needs the ignore file beside them.
    if let Err(problem) = write_ignore_file_for_backups(folder) {
        remark(&format!("secret: {problem}"));
    }
    let owner: u32 = match fs::metadata(target) {
        Ok(details) => details.uid(),
        Err(problem) => return Err(format!("{} cannot be used: {problem}", target.display())),
    };
    let found = in_words(secrets_in(folder).what_is_there())?;
    let used: Vec<MasterKeyName> = found.locked_with.into_values().collect();
    for (name, kind) in keys_in(folder).what_is_there()? {
        // A lost one is tried only as long as a secret still waits for it.
        if kind == Kind::Lost && !used.contains(&name) {
            continue;
        }
        let key: TheKey = match open_one(folder, &name) {
            Ok(key) => key,
            Err(problem) => {
                if kind != Kind::Lost {
                    remark(&format!("secret: {problem}"));
                }
                continue;
            }
        };
        let path: PathBuf = target.join(name.as_text());
        put(&path, key.to_text().as_bytes(), A_KEY)?;
        if let Err(problem) = chown(&path, Some(owner), None) {
            return Err(format!(
                "{} cannot be handed over: {problem}",
                path.display()
            ));
        }
    }
    return Ok(0);
}

/// Ends the service of a person.
/// The next program that needs it starts it again,
/// with the master keys that are there then.
pub fn let_the_service_start_again(person: u32) -> Result<(), String> {
    tell(
        "systemctl",
        &[
            "--no-ask-password",
            "stop",
            &format!("{}.service", unit_of(person)),
        ],
    )?;
    return Ok(());
}

/// Turns a problem with a secret into its words.
pub(super) fn in_words<T>(
    result: Result<T, crate::keeping_secrets_in_files::one_file_for_each_secret::SecretProblem>
) -> Result<T, String> {
    return match result {
        Ok(value) => Ok(value),
        Err(problem) => Err(problem.to_string()),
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
/// // master_keys_for_the_service_and_bios_update.unit.test.ts
/// ```
#[cfg(test)]
#[path = "master_keys_for_the_service_and_bios_update_tests.rs"]
mod tests;
