//! What:
//! Makes master keys and locks some of them to this computer.
//! Why:
//! A master key for secrets that can simply be got again should be useless in a backup.
//! The lock state,
//! locking one key and handing keys over are in sibling files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function makeTheUsualOnes(folder: TheFolder, chosen?: LockTo): void;
//! function makeAnother(folder: TheFolder, name: MasterKeyName, kind: Kind): void;
//! ```

/// What:
/// Files and their failures.
/// Why:
/// Master keys are files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, renameSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The kinds of failures.
/// Why:
/// A file that is not there is an ordinary case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `error.code === 'ENOENT'`.
/// ```
use std::io;

/// What:
/// The type for a path that owns its text.
/// Why:
/// A key or a note is found by its path.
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
/// Putting files in place.
/// Why:
/// Master keys are written into the folder of the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { put } from './files_of_a_person.ts';
/// ```
use crate::installing::files_of_a_person::{
    A_KEY,
    put,
};

/// What:
/// How the master keys are locked to this computer.
/// Why:
/// The installation reads the lock,
/// the chip and Secure Boot,
/// and callers still name them here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { LockTo, Locked, chipIsThere, secureBootIsOn, needsAChoice } from './how_master_keys_are_locked.ts';
/// ```
pub use crate::installing::how_master_keys_are_locked::{
    LockTo,
    Locked,
    chip_is_there,
    needs_a_choice,
    secure_boot_is_on,
};

/// What:
/// Locking and opening one master key.
/// Why:
/// A new master key is locked,
/// and callers still open one here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { cannotBeOpened, openOne } from './locking_a_master_key.ts';
/// ```
pub use crate::installing::locking_a_master_key::{
    cannot_be_opened,
    open_one,
};

/// What:
/// The locking helpers of one master key.
/// Why:
/// Making and locking the usual keys uses them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chosenBefore, keysIn, lock, writeDown } from './locking_a_master_key.ts';
/// ```
use crate::installing::locking_a_master_key::{
    chosen_before,
    keys_in,
    lock,
    write_down,
};

/// What:
/// Handing master keys to the service and around a BIOS update.
/// Why:
/// Callers still name those commands here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { handOverMasterKeys, leaveTheChipOut, letTheServiceStartAgain } from './master_keys_for_the_service_and_bios_update.ts';
/// ```
pub use crate::installing::master_keys_for_the_service_and_bios_update::{
    hand_over_master_keys,
    leave_the_chip_out,
    let_the_service_start_again,
};

/// What:
/// The helpers that read secrets and turn a problem into words.
/// Why:
/// Making a master key and moving secrets uses both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { inWords, secretsIn } from './master_keys_for_the_service_and_bios_update.ts';
/// ```
use crate::installing::master_keys_for_the_service_and_bios_update::{
    in_words,
    secrets_in,
};

/// What:
/// Master keys,
/// secrets and their folders.
/// Why:
/// Secrets have to follow when a master key gets another name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderOfMasterKeys } from '../keeping_secrets_in_files/index.ts';
/// ```
use crate::keeping_secrets_in_files::{
    names_of_master_keys::MasterKeyName,
    names_of_secrets::SecretName,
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
/// import { folderFiles, unitOf } from '../places_on_this_computer/index.ts';
/// ```
use crate::places_on_this_computer::{
    the_folder_of_a_person::TheFolder,
    where_everything_is::folder_files,
};

/// What:
/// Writes a line beside the answer.
/// Why:
/// A weaker lock must not go unnoticed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remark, say } from '../telling_the_person/lines_for_a_person.ts';
/// ```
use crate::telling_the_person::lines_for_a_person::{
    remark,
    say,
};

/// What:
/// Makes sure that the two usual master keys are there,
/// and that those that stay here are locked as they should be.
/// Why:
/// Nobody should have to set them up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeTheUsualOnes(folder: TheFolder, chosen?: LockTo): void
/// ```
pub fn make_the_usual_ones(
    folder: &TheFolder,
    chosen: Option<LockTo>,
) -> Result<(), String> {
    let here: MasterKeyName = MasterKeyName::this_computer();
    let copied: MasterKeyName = MasterKeyName::with_a_copy();
    let to: LockTo = chosen.unwrap_or_else(|| return chosen_before(folder));
    let keys: FolderOfMasterKeys = keys_in(folder);
    take_over_the_old_key(folder, &here, to)?;
    if keys.kind_of(&here)?.is_none() {
        let closed: Vec<SecretName> = give_up_the_name(folder, &here)?;
        tell_what_needs_a_new_value(&closed);
        write_down(folder, lock(folder, &here, &TheKey::new_random(), to)?)?;
    }
    lock_all(folder, to)?;
    if keys.kind_of(&copied)?.is_none() {
        make_the_one_with_a_copy(folder, &copied)?;
    }
    return Ok(());
}

/// What:
/// Locks every master key that stays here again,
/// if they are not locked as they should be.
/// Why:
/// The person may have chosen another lock,
/// or the computer has a chip now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockAll(folder: TheFolder, to: LockTo): void
/// ```
fn lock_all(
    folder: &TheFolder,
    to: LockTo,
) -> Result<(), String> {
    let wanted: Locked = Locked::AsChosen(to);
    let mut present: Option<Locked> = Locked::read(&folder.at(folder_files::HOW_LOCKED));
    if present != Some(wanted) {
        for name in keys_in(folder).of_kind(Kind::OnlyHere)? {
            match open_one(folder, &name) {
                Ok(key) => present = Some(lock(folder, &name, &key, to)?),
                Err(problem) => remark(&format!("secret: {problem}")),
            }
        }
        if let Some(locked) = present {
            write_down(folder, locked)?;
        }
    }
    if let Some(warning) = present.and_then(Locked::warning) {
        say(&format!("Please note: {warning}"));
        say("");
    }
    return Ok(());
}

/// What:
/// Makes the master key that a person keeps a copy of.
/// If secrets wait for an old one,
/// it says how to bring that back.
/// Why:
/// A new one could not open any of those.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeTheOneWithACopy(folder: TheFolder, name: MasterKeyName): void
/// ```
fn make_the_one_with_a_copy(
    folder: &TheFolder,
    name: &MasterKeyName,
) -> Result<(), String> {
    let mut waiting: Vec<String> = Vec::new();
    for (secret, master) in in_words(secrets_in(folder).what_is_there())?.locked_with {
        if master == *name {
            waiting.push(secret.to_string());
        }
    }
    if waiting.is_empty() {
        return put(
            &keys_in(folder).path_of(name, Kind::WithACopy),
            TheKey::new_random().to_text().as_bytes(),
            A_KEY,
        );
    }
    say(&format!(
        "Please note: the master key {name} is missing, and these secrets need it: {}. Put the line from your copy into ~/.config/secret/master-keys/{name}.key, which needs sudo.",
        waiting.join(", ")
    ));
    return Ok(());
}

/// What:
/// Makes the single key of an older version the one of this computer.
/// The old file goes last.
/// Why:
/// If the computer stops in between,
/// the next installation does the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeOverTheOldKey(folder: TheFolder, here: MasterKeyName, to: LockTo): void
/// ```
fn take_over_the_old_key(
    folder: &TheFolder,
    here: &MasterKeyName,
    to: LockTo,
) -> Result<(), String> {
    let path: PathBuf = folder.at(folder_files::OLD_KEY);
    let text: Zeroizing<String> = match fs::read_to_string(&path) {
        Ok(text) => Zeroizing::new(text),
        Err(problem) if problem.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(problem) => return Err(format!("the old key cannot be read: {problem}")),
    };
    let old: TheKey = match TheKey::from_text(&text) {
        Ok(old) => old,
        Err(problem) => return Err(problem.to_string()),
    };
    if keys_in(folder).kind_of(here)?.is_some()
        && *open_one(folder, here)?.to_text() != *old.to_text()
    {
        return Err(format!(
            "there is a master key {here} already, and ~/.config/secret/key is another one; move that file away and try again"
        ));
    }
    write_down(folder, lock(folder, here, &old, to)?)?;
    in_words(secrets_in(folder).name_the_master_key_of_older_files(here))?;
    if let Err(problem) = fs::remove_file(&path) {
        return Err(format!("the old key cannot be removed: {problem}"));
    }
    return Ok(());
}

/// What:
/// Makes room for a new master key of this name.
/// The old file is kept under another name,
/// and so are the secrets that it locks.
/// Why:
/// When a setting of the BIOS is changed back,
/// the old one opens again and its secrets with it.
/// The secrets go first,
/// so that after a power loss this can be done again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function giveUpTheName(folder: TheFolder, name: MasterKeyName): SecretName[]
/// ```
pub fn give_up_the_name(
    folder: &TheFolder,
    name: &MasterKeyName,
) -> Result<Vec<SecretName>, String> {
    let keys: FolderOfMasterKeys = keys_in(folder);
    let lost: MasterKeyName = keys.name_for_a_lost_one(name)?;
    let closed: Vec<SecretName> = in_words(secrets_in(folder).call_the_master_key(name, &lost))?;
    let renamed: io::Result<()> = fs::rename(
        keys.path_of(name, Kind::OnlyHere),
        keys.path_of(&lost, Kind::Lost),
    );
    return match renamed {
        Ok(()) => Ok(closed),
        Err(problem) if problem.kind() == io::ErrorKind::NotFound => Ok(closed),
        Err(problem) => Err(format!(
            "the master key {name} cannot be set aside: {problem}"
        )),
    };
}

/// Names the secrets that cannot be opened any more.
pub fn tell_what_needs_a_new_value(closed: &[SecretName]) {
    if closed.is_empty() {
        return;
    }
    say("These secrets need a new value, because their master key is lost. Type for each:");
    for name in closed {
        say(&format!("  secret set {name}"));
    }
    say("");
}

/// What:
/// Makes another master key.
/// Why:
/// Some people want to keep more things apart than two master keys can.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeAnother(folder: TheFolder, name: MasterKeyName, kind: Kind): void
/// ```
pub fn make_another(
    folder: &TheFolder,
    name: &MasterKeyName,
    kind: Kind,
) -> Result<(), String> {
    let keys: FolderOfMasterKeys = keys_in(folder);
    if keys.kind_of(name)?.is_some() {
        return Err(format!("there is a master key {name} already"));
    }
    let key: TheKey = TheKey::new_random();
    if kind == Kind::OnlyHere {
        lock(folder, name, &key, chosen_before(folder))?;
        return Ok(());
    }
    return put(&keys.path_of(name, kind), key.to_text().as_bytes(), A_KEY);
}
