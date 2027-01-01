//! What:
//! `secret key`,
//! `secret new-master-key`,
//! `secret before-bios-update` and `secret after-bios-update`.
//! Why:
//! Two master keys are made by the installation,
//! and these commands are for the rare moments when a person has to do something about them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function showAMasterKey(typed?: string): Promise<number>
//! ```

/// What:
/// A question and the folder of the person.
/// Why:
/// A new master key is only made after a yes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { yes } from './asking_a_question.ts';
/// ```
use crate::doing_what_is_asked::{
    asking_a_question::yes,
    changing_a_secret::open_their_folder,
    looking_at_the_store::master_keys_of_the_person,
};

/// What:
/// What the administrator does with master keys.
/// Why:
/// The installation needs the same steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { giveUpTheName, leaveTheChipOut, openOne /* ... */ } from '../installing/master_keys_on_this_computer.ts';
/// ```
use crate::installing::master_keys_on_this_computer::{
    give_up_the_name,
    leave_the_chip_out,
    let_the_service_start_again,
    make_another,
    make_the_usual_ones,
    open_one,
    tell_what_needs_a_new_value,
};

/// What:
/// Names and kinds of master keys.
/// Why:
/// Only some of them are shown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderOfMasterKeys } from '../keeping_secrets_in_files/the_folder_of_master_keys.ts';
/// ```
use crate::keeping_secrets_in_files::{
    names_of_master_keys::MasterKeyName,
    the_folder_of_master_keys::Kind,
};

/// What:
/// Write a line of the answer and one beside it.
/// Why:
/// Only the key itself may get into a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remark, say } from '../telling_the_person/lines_for_a_person.ts';
/// ```
use crate::telling_the_person::lines_for_a_person::{
    remark,
    say,
};

/// Which master key is to be shown.
/// Without a name it is the usual one with a copy.
/// One that stays here is refused,
/// because it is meant to be useless anywhere else.
pub fn which_to_show(typed: Option<&str>) -> Result<MasterKeyName, String> {
    let name: MasterKeyName = match typed {
        Some(text) => MasterKeyName::from_text(text)?,
        None => MasterKeyName::with_a_copy(),
    };
    return match master_keys_of_the_person()?.kind_of(&name)? {
        Some(Kind::WithACopy) => Ok(name),
        Some(_) => Err(format!(
            "{name} stays on this computer and is not shown, because its secrets can simply be got again; the master key to keep a copy of is shown by: secret key"
        )),
        None => Err(format!("there is no master key {name}")),
    };
}

/// What:
/// Shows a master key that a person keeps a copy of.
/// Why:
/// A backup of the home folder cannot have it,
/// and without a copy elsewhere its secrets are lost with this computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function showAMasterKey(typed?: string): Promise<number>
/// ```
pub fn show_a_master_key(typed: Option<&str>) -> Result<i32, String> {
    let name: MasterKeyName = which_to_show(typed)?;
    let (_, folder) = open_their_folder()?;
    let key = open_one(&folder, &name)?;
    // This goes beside the answer, so that only the key gets into a file.
    remark(&format!(
        "This is the master key {name}. Whoever has this master key and your encrypted secrets can open every secret that it locks."
    ));
    remark("Keep it where you would find it without this computer, such as in a password manager.");
    say(without_the_public_half(&key.to_text()));
    return Ok(0);
}

/// The line of a key that opens secrets.
/// The public half stands above it as a comment and is very long.
/// It can be made from this line at any time.
fn without_the_public_half(text: &str) -> &str {
    for line in text.lines() {
        if !line.starts_with('#') {
            return line;
        }
    }
    return "";
}

/// Makes another master key.
/// The service has to start again to have it.
pub fn new_master_key(
    typed: &str,
    kind: Kind,
) -> Result<i32, String> {
    let name: MasterKeyName = MasterKeyName::from_text(typed)?;
    let (person, folder) = open_their_folder()?;
    make_another(&folder, &name, kind)?;
    let_the_service_start_again(person.number)?;
    say(&format!(
        "The master key {name} is there, and secret set offers it for new secrets."
    ));
    if kind == Kind::WithACopy {
        say(&format!(
            "Keep a copy of it elsewhere. To see it, type: secret key {name}"
        ));
    }
    return Ok(0);
}

/// What:
/// Leaves the security chip out of the lock for a BIOS update.
/// Why:
/// The update may clear the chip,
/// and then nothing could open these master keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function beforeABiosUpdate(): Promise<number>
/// ```
pub fn before_a_bios_update() -> Result<i32, String> {
    let (_, folder) = open_their_folder()?;
    if !leave_the_chip_out(&folder)? {
        say(
            "Go ahead. Your master keys are not tied to the security chip, so the update cannot close them.",
        );
        return Ok(0);
    }
    say("Now do the update, or change the setting.");
    say(
        "After the next start of this computer, secret ties the master keys to it again by itself.",
    );
    say("Until then, whoever gets a copy of the whole disk could open their secrets.");
    say("If you start the computer for something else first, type this command again.");
    return Ok(0);
}

/// What:
/// Looks whether every master key still opens,
/// and makes a new one for each that does not.
/// The old one is kept,
/// in case that a changed setting is changed back.
/// Why:
/// Somebody who forgot the first command needs a way out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function afterABiosUpdate(): Promise<number>
/// ```
pub fn after_a_bios_update() -> Result<i32, String> {
    let (person, folder) = open_their_folder()?;
    let mut all_open: bool = true;
    for name in master_keys_of_the_person()?.of_kind(Kind::OnlyHere)? {
        let Err(problem) = open_one(&folder, &name) else {
            continue;
        };
        all_open = false;
        say(&problem);
        say("");
        if !yes(&format!(
            "Make a new master key {name}? Its secrets then need new values."
        ))? {
            continue;
        }
        let closed = give_up_the_name(&folder, &name)?;
        make_another(&folder, &name, Kind::OnlyHere)?;
        say("");
        tell_what_needs_a_new_value(&closed);
    }
    if all_open {
        say("Everything is in order. All master keys open.");
    }
    make_the_usual_ones(&folder, None)?;
    let_the_service_start_again(person.number)?;
    return Ok(0);
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // changing_master_keys.unit.test.ts
/// ```
#[cfg(test)]
#[path = "changing_master_keys_tests.rs"]
mod tests;
