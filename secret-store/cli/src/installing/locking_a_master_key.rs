//! What:
//! Locks one master key with `systemd-creds` and opens it again.
//! Why:
//! A master key for secrets that can simply be got again should be useless in a backup.
//! `systemd-creds` does the locking,
//! with the security chip of the computer (TPM) and the state of Secure Boot.
//! Without a chip it locks to a key that systemd keeps outside of the home folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function openOne(folder: TheFolder, name: MasterKeyName): TheKey
//! ```

/// What:
/// Files and their failures.
/// Why:
/// A master key is read from a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The type for a path that owns its text.
/// Why:
/// A master key's file is found by its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::PathBuf;

/// What:
/// Text that is wiped from memory when it is not needed any more.
/// Why:
/// Keys are such text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // There is no such thing.
/// ```
use zeroize::Zeroizing;

/// What:
/// Putting files in place,
/// and starting another program with input.
/// Why:
/// Both exist for the installation already.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { put } from './files_of_a_person.ts';
/// import { tellWithInput } from './telling_other_programs.ts';
/// ```
use crate::installing::{
    files_of_a_person::{
        A_KEY,
        FOR_EVERYONE,
        put,
    },
    telling_other_programs::tell_with_input,
};

/// What:
/// How tightly a master key is locked to this computer.
/// Why:
/// The locking options and the record of the lock are read here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LockTo, Locked, chipIsThere, secureBootIsOn } from './how_master_keys_are_locked.ts';
/// ```
use crate::installing::how_master_keys_are_locked::{
    LockTo,
    Locked,
    chip_is_there,
    secure_boot_is_on,
};

/// What:
/// Master keys and their folder.
/// Why:
/// Secrets have to follow when a master key gets another name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderOfMasterKeys, Kind } from '../keeping_secrets_in_files/the_folder_of_master_keys.ts';
/// import { TheKey } from '../keeping_secrets_in_files/the_key.ts';
/// import { MasterKeyName } from '../keeping_secrets_in_files/names_of_master_keys.ts';
/// ```
use crate::keeping_secrets_in_files::{
    names_of_master_keys::MasterKeyName,
    the_folder_of_master_keys::{
        FolderOfMasterKeys,
        Kind,
    },
    the_key::TheKey,
};

/// What:
/// Whose files these are and where they are.
/// Why:
/// Everything here belongs to one person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TheFolder } from '../places_on_this_computer/the_folder_of_a_person.ts';
/// import { folderFiles } from '../places_on_this_computer/where_everything_is.ts';
/// ```
use crate::places_on_this_computer::{
    the_folder_of_a_person::TheFolder,
    where_everything_is::folder_files,
};

/// What:
/// Writes a line beside the answer.
/// Why:
/// A refused chip must not go unnoticed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remark } from '../telling_the_person/lines_for_a_person.ts';
/// ```
use crate::telling_the_person::lines_for_a_person::remark;

/// What:
/// A name inside of the lock.
/// Why:
/// `systemd-creds` refuses to open something under another name,
/// and a lost master key gets another file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME_IN_THE_LOCK = '--name=secret-store-master-key';
/// ```
const NAME_IN_THE_LOCK: &str = "--name=secret-store-master-key";

/// What:
/// Locks to a key that systemd keeps on this disk,
/// outside of the home folder.
/// Why:
/// It is for a computer without a usable chip,
/// and for the short time around a BIOS update.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TO_THE_DISK = ['--with-key=host'];
/// ```
pub(super) const TO_THE_DISK: [&str; 1] = ["--with-key=host"];
/// The folder with the master keys.
pub(super) fn keys_in(folder: &TheFolder) -> FolderOfMasterKeys {
    return FolderOfMasterKeys::at(folder.at(folder_files::MASTER_KEYS));
}
/// Starts `systemd-creds`,
/// which reads from its input and writes to its output.
fn lock_or_open(
    doing: &str,
    options: &[&str],
    input: &str,
) -> Result<Zeroizing<String>, String> {
    let mut arguments: Vec<&str> = vec![NAME_IN_THE_LOCK];
    arguments.extend(options);
    arguments.extend([doing, "-", "-"]);
    return match tell_with_input("systemd-creds", &arguments, input.as_bytes()) {
        Ok(output) => Ok(Zeroizing::new(output)),
        // Only the last line says what went wrong. The others are about the way there.
        Err(problem) => Err(problem.lines().last().unwrap_or_default().trim().to_owned()),
    };
}

/// What:
/// Locks a master key,
/// opens it once as a trial,
/// and only then puts it in its place.
/// Why:
/// A lock that does not open again would lose the key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function putLocked(folder: TheFolder, name: MasterKeyName, key: TheKey, options: string[]): void
/// ```
pub(super) fn put_locked(
    folder: &TheFolder,
    name: &MasterKeyName,
    key: &TheKey,
    options: &[&str],
) -> Result<(), String> {
    let text: Zeroizing<String> = key.to_text();
    let locked: Zeroizing<String> = lock_or_open("encrypt", options, &text)?;
    let opened: Zeroizing<String> = lock_or_open("decrypt", &[], &locked)?;
    if *opened != *text {
        return Err(format!(
            "the master key {name} did not come back from its lock as it was"
        ));
    }
    return put(
        &keys_in(folder).path_of(name, Kind::OnlyHere),
        locked.as_bytes(),
        A_KEY,
    );
}
/// What:
/// Locks a master key as the person chose,
/// or as tightly as this computer can.
/// Why:
/// A computer without a working chip should have everything else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lock(folder: TheFolder, name: MasterKeyName, key: TheKey, to: LockTo): Locked
/// ```
pub(super) fn lock(
    folder: &TheFolder,
    name: &MasterKeyName,
    key: &TheKey,
    to: LockTo,
) -> Result<Locked, String> {
    if !chip_is_there() {
        put_locked(folder, name, key, &TO_THE_DISK)?;
        return Ok(Locked::WithoutAChip);
    }
    let mut attempts: Vec<(LockTo, Locked)> = Vec::new();
    if to == LockTo::Chip || secure_boot_is_on() {
        attempts.push((to, Locked::AsChosen(to)));
    }
    if to != LockTo::Chip {
        attempts.push((LockTo::Chip, Locked::WithoutSecureBoot));
    }
    let mut refusal: String = String::new();
    for (lock_to, locked) in attempts {
        match put_locked(folder, name, key, &lock_to.options()) {
            Ok(()) => return Ok(locked),
            Err(problem) => refusal = problem,
        }
    }
    remark(&format!("secret: the security chip refused: {refusal}"));
    put_locked(folder, name, key, &TO_THE_DISK)?;
    return Ok(Locked::ChipFailed);
}

/// Writes down how the master keys are locked.
pub(super) fn write_down(
    folder: &TheFolder,
    locked: Locked,
) -> Result<(), String> {
    return put(
        &folder.at(folder_files::HOW_LOCKED),
        format!("{}\n", locked.as_text()).as_bytes(),
        FOR_EVERYONE,
    );
}

/// What the person chose earlier.
/// Without a choice it is the lock with Secure Boot.
pub(super) fn chosen_before(folder: &TheFolder) -> LockTo {
    return match Locked::read(&folder.at(folder_files::HOW_LOCKED)) {
        Some(Locked::AsChosen(chosen)) => chosen,
        _ => LockTo::SecureBoot,
    };
}
/// What:
/// Opens one master key.
/// Why:
/// Only the administrator can,
/// and only the one that is needed is opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openOne(folder: TheFolder, name: MasterKeyName): TheKey
/// ```
pub fn open_one(
    folder: &TheFolder,
    name: &MasterKeyName,
) -> Result<TheKey, String> {
    let keys: FolderOfMasterKeys = keys_in(folder);
    let Some(kind) = keys.kind_of(name)? else {
        return Err(format!("there is no master key {name}"));
    };
    let path: PathBuf = keys.path_of(name, kind);
    let contents: Zeroizing<String> = match fs::read_to_string(&path) {
        Ok(contents) => Zeroizing::new(contents),
        Err(problem) => return Err(format!("the master key {name} cannot be read: {problem}")),
    };
    let text: Zeroizing<String> = if kind == Kind::WithACopy {
        contents
    } else {
        match lock_or_open("decrypt", &[], &contents) {
            Ok(text) => text,
            Err(problem) => {
                return Err(format!("{}\n({problem})", cannot_be_opened(name)));
            }
        }
    };
    return match TheKey::from_text(&text) {
        Ok(key) => Ok(key),
        Err(problem) => Err(format!("the master key {name}: {problem}")),
    };
}

/// What to do about a master key that does not open any more.
pub fn cannot_be_opened(name: &MasterKeyName) -> String {
    return format!(
        "this computer cannot open the master key {name} any more. That happens after a BIOS update, or when a setting of the BIOS or of Secure Boot was changed. If you changed a setting, change it back and start the computer again, and everything is as before. Otherwise type: secret after-bios-update"
    );
}
