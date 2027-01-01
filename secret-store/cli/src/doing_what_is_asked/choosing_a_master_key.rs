//! What:
//! Chooses which master key a new secret gets.
//! Why:
//! The question is about the life of the person and not about keys,
//! so nobody has to know the difference in advance.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function chooseAMasterKey(name: SecretName, keys: FolderOfMasterKeys): Promise<MasterKeyName>
//! ```

/// What:
/// The standard library's part for reading and writing.
/// `IsTerminal` tells whether a person is at the other end.
/// Why:
/// The question is only asked on a terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `process.stdin.isTTY`.
/// ```
use std::io::{
    self,
    IsTerminal,
};

/// What:
/// Writes a line of the answer.
/// Why:
/// The list of master keys is shown on the terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { say } from '../telling_the_person/lines_for_a_person.ts';
/// ```
use crate::telling_the_person::lines_for_a_person::say;

/// What:
/// Questions and the list of master keys.
/// Why:
/// A new secret asks which one to use and from which kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { numberUpTo, yes } from './asking_a_question.ts';
/// import { whoseSecrets } from './looking_at_the_store.ts';
/// ```
use crate::doing_what_is_asked::{
    asking_a_question::{
        number_up_to,
        yes,
    },
    looking_at_the_store::whose_secrets,
};

/// What:
/// The lock of a master key to this computer.
/// Why:
/// What a choice means depends on how tightly the key is locked now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Locked } from '../installing/master_keys_on_this_computer.ts';
/// ```
use crate::installing::master_keys_on_this_computer::Locked;

/// What:
/// The names and kinds of master keys.
/// Why:
/// Only one of them is chosen and shown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MasterKeyName, THIS_COMPUTER, WITH_A_COPY } from '../keeping_secrets_in_files/names_of_master_keys.ts';
/// import { FolderOfMasterKeys, Kind } from '../keeping_secrets_in_files/the_folder_of_master_keys.ts';
/// ```
use crate::keeping_secrets_in_files::{
    names_of_master_keys::{
        MasterKeyName,
        THIS_COMPUTER,
        WITH_A_COPY,
    },
    names_of_secrets::SecretName,
    the_folder_of_master_keys::{
        FolderOfMasterKeys,
        Kind,
    },
};

/// What:
/// Where the lock and the secrets of the person are kept.
/// Why:
/// The answer names the file that says how the master key is locked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { folderFiles, folderOf } from '../places_on_this_computer/where_everything_is.ts';
/// ```
use crate::places_on_this_computer::where_everything_is::{
    folder_files,
    folder_of,
};

/// What:
/// Whether a secret needs another master key,
/// because it has none or a lost one.
/// Why:
/// Only then there is something to choose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isLost(keys: FolderOfMasterKeys, present?: MasterKeyName): boolean
/// ```
pub(super) fn is_lost(
    keys: &FolderOfMasterKeys,
    present: Option<&MasterKeyName>,
) -> Result<bool, String> {
    let Some(master) = present else {
        return Ok(true);
    };
    return Ok(matches!(keys.kind_of(master)?, None | Some(Kind::Lost)));
}

/// What:
/// What a choice means for the person from now on.
/// Why:
/// A BIOS update only matters when the security chip is a part of the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatThatMeans(master: MasterKeyName, kind: Kind): string
/// ```
fn what_that_means(
    master: &MasterKeyName,
    kind: Kind,
) -> Result<String, String> {
    if kind == Kind::WithACopy {
        let command: String = if *master == MasterKeyName::with_a_copy() {
            String::from("secret key")
        } else {
            format!("secret key {master}")
        };
        return Ok(format!(
            "Then you need a copy of its master key, which you keep elsewhere. To see it, type: {command}"
        ));
    }
    let how_locked = folder_of(&whose_secrets()?).join(folder_files::HOW_LOCKED);
    if Locked::read(&how_locked).is_some_and(Locked::uses_the_chip) {
        return Ok(String::from(
            "Then it opens only on this computer. Before a BIOS update, type: secret before-bios-update",
        ));
    }
    return Ok(String::from("Then it opens only on this computer."));
}

/// What:
/// Asks which master key a new secret gets.
/// Why:
/// The question is about the life of the person and not about keys,
/// so nobody has to know the difference in advance.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function chooseAMasterKey(name: SecretName, keys: FolderOfMasterKeys): Promise<MasterKeyName>
/// ```
pub(super) fn choose_a_master_key(
    name: &SecretName,
    keys: &FolderOfMasterKeys,
) -> Result<MasterKeyName, String> {
    if !io::stdin().is_terminal() {
        return Err(format!(
            "{name} is new, so say how to keep it. If you could simply get a new one, type: secret set --master-key {THIS_COMPUTER} {name}. If not, type: secret set --master-key {WITH_A_COPY} {name}"
        ));
    }
    let can_be_got_again: bool = yes(&format!(
        "If this computer were gone, could you simply get a new {name}?"
    ))?;
    let kind: Kind = if can_be_got_again {
        Kind::OnlyHere
    } else {
        Kind::WithACopy
    };
    let mut names: Vec<MasterKeyName> = keys.of_kind(kind)?;
    if names.is_empty() {
        return Err(String::from(
            "the master key for that is missing; to have it made, type: secret install",
        ));
    }
    let mut number: usize = 1;
    if names.len() > number {
        for (place, own) in names.iter().enumerate() {
            say(&format!("  {}  {own}", place + 1));
        }
        number = number_up_to("Which master key?", names.len(), number)?;
    }
    let master: MasterKeyName = names.swap_remove(number - 1);
    say(&what_that_means(&master, kind)?);
    return Ok(master);
}
