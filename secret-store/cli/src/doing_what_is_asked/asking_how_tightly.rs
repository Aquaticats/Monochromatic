//! What:
//! Asks how tightly the master keys that stay here are tied to this computer.
//! Why:
//! Each step stops more thieves and needs more care,
//! and only the person can weigh that.
//! The words are for somebody who knows neither a TPM nor Secure Boot.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function howTightly(given?: LockTo): Promise<LockTo | undefined>
//! ```

/// What:
/// The question and whether somebody can answer it.
/// Why:
/// The installation also runs without a person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { numberUpTo } from './asking_a_question.ts';
/// ```
use crate::doing_what_is_asked::{
    asking_a_question::number_up_to,
    looking_at_the_store::whose_secrets,
    offering_to_every_shell::somebody_is_there,
};

/// What:
/// The possible locks and whether there is a choice.
/// Why:
/// Without a chip there is none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { needsAChoice } from '../installing/master_keys_on_this_computer.ts';
/// ```
use crate::installing::master_keys_on_this_computer::{
    LockTo,
    needs_a_choice,
};

/// What:
/// Where the earlier choice is written down.
/// Why:
/// Nobody is asked twice.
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
/// Writes a line of the answer.
/// Why:
/// The question is long,
/// so it stands above the line where the answer is typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { say } from '../telling_the_person/lines_for_a_person.ts';
/// ```
use crate::telling_the_person::lines_for_a_person::say;

/// What:
/// The question with what each choice means.
/// Why:
/// A text file is easier to read and to change than text in code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import QUESTION from './texts/how_tightly.txt' with { type: 'text' };
/// ```
const QUESTION: &str = include_str!("texts/how_tightly.txt");

/// What:
/// The choices in the order of the question.
/// Why:
/// The first one is number 1.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHOICES = ['chip', 'secure-boot', 'bios'];
/// ```
const CHOICES: [LockTo; 3] = [LockTo::Chip, LockTo::SecureBoot, LockTo::Bios];

/// What:
/// Asks if there is something to choose and nobody chose yet.
/// Nothing means that the earlier choice stays,
/// or that this computer decides.
/// Why:
/// It is asked before `sudo`,
/// so that the confirmation comes last.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function howTightly(given?: LockTo): Promise<LockTo | undefined>
/// ```
pub fn how_tightly(given: Option<LockTo>) -> Result<Option<LockTo>, String> {
    let how_locked = folder_of(&whose_secrets()?).join(folder_files::HOW_LOCKED);
    if given.is_some() || !somebody_is_there() || !needs_a_choice(&how_locked) {
        return Ok(given);
    }
    say(QUESTION);
    let mut usual: usize = 1;
    for (place, choice) in CHOICES.iter().enumerate() {
        if *choice == LockTo::SecureBoot {
            usual = place + 1;
        }
    }
    let number: usize = number_up_to("How tightly?", CHOICES.len(), usual)?;
    say("");
    return Ok(CHOICES.get(number - 1).copied());
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // asking_how_tightly.unit.test.ts
/// ```
#[cfg(test)]
#[path = "asking_how_tightly_tests.rs"]
mod tests;
