//! What:
//! Opens the folder of the person and reads the name of a secret.
//! Why:
//! Every command of `secret set`,
//! `secret show` and `secret remove` starts there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function openTheirFolder(): { person: Person; folder: TheFolder };
//! function readName(typed: string): SecretName;
//! ```

/// What:
/// The names and the files of secrets.
/// Why:
/// A name is checked and the file of a secret names its master key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderOfSecrets, SecretName } from '../keeping_secrets_in_files/index.ts';
/// ```
use crate::keeping_secrets_in_files::{
    names_of_master_keys::MasterKeyName,
    names_of_secrets::SecretName,
    one_file_for_each_secret::FolderOfSecrets,
};

/// What:
/// Opening the folder of a person.
/// Why:
/// The folder is checked before anything in it is used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openTheFolderOf } from '../installing/files_of_a_person.ts';
/// ```
use crate::installing::files_of_a_person::open_the_folder_of;

/// What:
/// Where everything of a person is.
/// Why:
/// The folder of the person and their name travel together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Person } from '../places_on_this_computer/a_person.ts';
/// import type { TheFolder } from '../places_on_this_computer/the_folder_of_a_person.ts';
/// ```
use crate::places_on_this_computer::{
    a_person::Person,
    the_folder_of_a_person::TheFolder,
};

/// What:
/// What is in the store.
/// Why:
/// Checking that a secret exists reads the list of secrets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { look } from './looking_at_the_store.ts';
/// ```
use crate::doing_what_is_asked::looking_at_the_store::look;

/// What:
/// Opens the folder of whoever asked the administrator.
/// Why:
/// Editing the rules needs it as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openTheirFolder(): { person: Person; folder: TheFolder }
/// ```
pub fn open_their_folder() -> Result<(Person, TheFolder), String> {
    let person: Person = Person::who_asked_the_administrator()?;
    let folder: TheFolder = open_the_folder_of(&person)?;
    return Ok((person, folder));
}

/// The master key that a secret is locked with,
/// or nothing if there is no such secret.
pub(super) fn master_key_of(
    secrets: &FolderOfSecrets,
    name: &SecretName,
) -> Result<Option<MasterKeyName>, String> {
    return match secrets.what_is_there() {
        Ok(mut found) => Ok(found.locked_with.remove(name)),
        Err(problem) => Err(problem.to_string()),
    };
}

/// What:
/// Checks a name that was typed.
/// Why:
/// All three commands take one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readName = (typed: string) => SecretName.fromText(typed);
/// ```
pub(super) fn read_name(typed: &str) -> Result<SecretName, String> {
    return match SecretName::from_text(typed) {
        Ok(name) => Ok(name),
        Err(problem) => Err(problem.to_string()),
    };
}

/// What:
/// Makes sure that there is a secret with this name,
/// before the administrator is needed.
/// Why:
/// Nobody should confirm something that then fails because of a typing mistake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mustBeThere(typed: string): void
/// ```
pub fn must_be_there(typed: &str) -> Result<(), String> {
    let name: SecretName = read_name(typed)?;
    if look()?.found.names.contains(&name) {
        return Ok(());
    }
    return Err(format!(
        "there is no secret {name}; to see their names, type: secret list"
    ));
}
