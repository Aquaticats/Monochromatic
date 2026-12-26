//! What:
//! `secret list` and `secret status`.
//! Why:
//! They show names and rules and never a value,
//! so they need no confirmation.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function list(): number; function status(): number;
//! ```

/// What:
/// Files.
/// Why:
/// The rules are read as they are now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The types for paths.
/// Why:
/// The folder of the person has several files in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// The number of the person this program runs for.
/// Why:
/// It says whose secrets are meant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `process.getuid()`.
/// ```
use rustix::process::getuid;

/// What:
/// Writes a line of the answer.
/// Why:
/// A reader that has gone away must not end the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { say } from '../telling_the_person/lines_for_a_person.ts';
/// ```
use crate::telling_the_person::lines_for_a_person::say;

/// What:
/// Asking the service.
/// Why:
/// `secret status` is about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { askTheService, unexpected } from './asking_the_service.ts';
/// ```
use crate::doing_what_is_asked::{
    asking_the_service::{
        ask_the_service,
        unexpected,
    },
    becoming_the_administrator::is_the_administrator,
};

/// What:
/// The names and files of secrets.
/// Why:
/// Only the names are looked at here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderOfSecrets, WhatIsThere } from '../keeping_secrets_in_files/one_file_for_each_secret.ts';
/// ```
use crate::keeping_secrets_in_files::{
    names_of_secrets::SecretName,
    one_file_for_each_secret::{
        FolderOfSecrets,
        WhatIsThere,
    },
    the_folder_of_master_keys::FolderOfMasterKeys,
};

/// What:
/// A person and where their folder is.
/// Why:
/// Looking needs no special rights.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { folderOf } from '../places_on_this_computer/where_everything_is.ts';
/// ```
use crate::places_on_this_computer::{
    a_person::Person,
    where_everything_is::{
        folder_files,
        folder_of,
    },
};

/// What:
/// Patterns and the checked rules.
/// Why:
/// The list says where each secret goes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rules, SecretRule } from '../reading_the_rules/rules_that_were_checked.ts';
/// ```
use crate::reading_the_rules::{
    patterns_for_the_whole_text::{
        Pattern,
        any_fits,
    },
    rules_that_were_checked::{
        Rules,
        SecretRule,
    },
};

/// What:
/// What can be asked and answered.
/// Why:
/// This asks how the service is doing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer, Question } from '../speaking_with_the_service/questions_and_answers.ts';
/// ```
use crate::speaking_with_the_service::questions_and_answers::{
    Answer,
    Question,
};

/// What:
/// The person whose secrets are meant.
/// Why:
/// The administrator looks at those of whoever asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whoseSecrets = () => isTheAdministrator() ? whoAskedTheAdministrator() : Person.withNumber(process.getuid());
/// ```
pub fn whose_secrets() -> Result<Person, String> {
    if is_the_administrator() {
        return Person::who_asked_the_administrator();
    }
    return Person::with_number(getuid().as_raw());
}

/// The folder with the master keys of that person.
/// Only the names of the files can be read by everyone who may see the secrets.
pub fn master_keys_of_the_person() -> Result<FolderOfMasterKeys, String> {
    let folder: PathBuf = folder_of(&whose_secrets()?);
    return Ok(FolderOfMasterKeys::at(
        folder.join(folder_files::MASTER_KEYS),
    ));
}

/// What:
/// What there is and what the rules say,
/// as far as either can be read.
/// Why:
/// With a mistake in the rules a person still wants to see their secrets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Store = { found: WhatIsThere; rules: Rules; mistakes: string[] };
/// ```
pub struct Store {
    /// The names of the secrets and what does not belong there.
    pub found: WhatIsThere,
    /// The rules,
    /// or none if there are mistakes.
    pub rules: Rules,
    /// The mistakes,
    /// each in one line.
    pub mistakes: Vec<String>,
    /// The files with a hash of each app password.
    pub app_passwords: Vec<String>,
}

/// What:
/// Looks at the names and the rules of the person.
/// Why:
/// Nothing is opened for that but the rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function look(): Store
/// ```
pub fn look() -> Result<Store, String> {
    let person: Person = whose_secrets()?;
    let folder: PathBuf = folder_of(&person);
    let secrets: FolderOfSecrets = FolderOfSecrets::at(folder.join(folder_files::SECRETS));
    let found: WhatIsThere = match secrets.what_is_there() {
        Ok(found) => found,
        Err(problem) => {
            return Err(format!(
                "{problem}; if it is not installed yet, type: sudo secret install"
            ));
        }
    };
    let path: PathBuf = folder.join(folder_files::RULES);
    let source: String = match fs::read_to_string(&path) {
        Ok(source) => source,
        Err(problem) => return Err(format!("{} cannot be read: {problem}", path.display())),
    };
    let app_passwords: Vec<String> = files_in(&folder.join(folder_files::APP_PASSWORDS))?;
    return Ok(match Rules::read(&source, &person.home.to_string_lossy()) {
        Ok(rules) => Store {
            found,
            rules,
            mistakes: Vec::new(),
            app_passwords,
        },
        Err(wrong) => {
            let mut mistakes: Vec<String> = Vec::new();
            for mistake in wrong {
                mistakes.push(mistake.to_string());
            }
            Store {
                found,
                rules: Rules::default(),
                mistakes,
                app_passwords,
            }
        }
    });
}

/// What:
/// The names of the files in a folder.
/// Why:
/// Only the names are needed to see which app passwords there are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const filesIn = (folder: string) => readdirSync(folder);
/// ```
fn files_in(folder: &Path) -> Result<Vec<String>, String> {
    let mut names: Vec<String> = Vec::new();
    let entries: fs::ReadDir = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(problem) => return Err(format!("{} cannot be read: {problem}", folder.display())),
    };
    for entry in entries {
        match entry {
            Ok(found) => names.push(found.file_name().to_string_lossy().into_owned()),
            Err(problem) => return Err(format!("{} cannot be read: {problem}", folder.display())),
        }
    }
    return Ok(names);
}

/// What:
/// Prints each secret with what the rules say about it.
/// Why:
/// A secret without a rule is shown as well,
/// since it is of no use to any program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function list(): number
/// ```
pub fn list() -> Result<i32, String> {
    let store: Store = look()?;
    let mut widest: usize = 0;
    for name in &store.found.names {
        widest = widest.max(name.as_text().len());
    }
    for name in &store.found.names {
        let about: String = if store.mistakes.is_empty() {
            who_gets_it(&store.rules, name)
        } else {
            String::from("the rules have a mistake, see: secret doctor")
        };
        let master: String = match store.found.locked_with.get(name) {
            Some(master) => format!("; master key: {master}"),
            None => String::new(),
        };
        say(&format!("{:widest$}  {about}{master}", name.as_text()));
    }
    if store.found.names.is_empty() {
        say("There are no secrets yet. To add one, type: secret set NAME");
    }
    return Ok(0);
}

/// What:
/// The rule for a secret.
/// Why:
/// There is at most one,
/// which the reading of the rules made sure of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ruleFor = (rules: Rules, name: SecretName) => rules.secrets.find(rule => rule.name === name);
/// ```
pub fn rule_for<'a>(
    rules: &'a Rules,
    name: &SecretName,
) -> Option<&'a SecretRule> {
    for rule in &rules.secrets {
        if rule.name == *name {
            return Some(rule);
        }
    }
    return None;
}

/// What:
/// What the rules say about a secret,
/// in one line.
/// Why:
/// The ways to get a secret are named by how strict they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whoGetsIt(rules: Rules, name: SecretName): string
/// ```
fn who_gets_it(
    rules: &Rules,
    name: &SecretName,
) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(rule) = rule_for(rules, name) {
        parts.extend(in_words(rule));
    }
    for app_password in &rules.app_passwords {
        if any_fits(&app_password.read, name.as_text()) {
            parts.push(format!(
                "{} gets it with the app password {}",
                as_written(&app_password.apps),
                app_password.name
            ));
        }
    }
    if parts.is_empty() {
        return String::from("no program gets it");
    }
    return parts.join("; ");
}

/// What:
/// What one rule allows,
/// each way by itself.
/// Why:
/// App passwords are named elsewhere in the rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inWords(rule: SecretRule): string[]
/// ```
fn in_words(rule: &SecretRule) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    if rule.gets_a_stand_in() {
        parts.push(format!("goes to {}", as_written(&rule.goes_to)));
    }
    if rule.ssh_key {
        parts.push(String::from("signs in over SSH and is never given out"));
    }
    if !rule.real_value_for.is_empty() {
        parts.push(format!(
            "{} gets the real value and can only reach {}",
            as_written(&rule.real_value_for),
            as_written(&rule.goes_to)
        ));
    }
    if !rule.real_value_without_limits_for.is_empty() {
        parts.push(format!(
            "{} gets the real value without limits",
            as_written(&rule.real_value_without_limits_for)
        ));
    }
    for other_name in &rule.also_called {
        parts.push(format!("also called {other_name}"));
    }
    if !rule.in_folders.is_empty() {
        parts.push(format!("only in {}", as_written(&rule.in_folders)));
    }
    return parts;
}

/// What:
/// Patterns as the person wrote them.
/// Why:
/// They can be found in the rules again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asWritten = (patterns: Pattern[]) => patterns.map(one => one.written).join(' or ');
/// ```
fn as_written(patterns: &[Pattern]) -> String {
    let mut texts: Vec<&str> = Vec::new();
    for pattern in patterns {
        texts.push(pattern.written());
    }
    return texts.join(" or ");
}

/// What:
/// Prints how the service is doing.
/// Why:
/// Asking starts it if it was not running,
/// so an answer means that it works.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function status(): Promise<number>
/// ```
pub fn status() -> Result<i32, String> {
    let answer: Answer = ask_the_service(&Question::Status {})?;
    let Answer::Status {
        version,
        stand_ins,
        ..
    } = answer
    else {
        return Err(unexpected(&answer));
    };
    say(&format!("The service works. It is version {version}."));
    if version != env!("CARGO_PKG_VERSION") {
        say(&format!(
            "This command is version {}. To bring them together, type: sudo secret install",
            env!("CARGO_PKG_VERSION")
        ));
    }
    if stand_ins.is_empty() {
        say("No rule gives a shell a stand-in.");
    } else {
        say(&format!(
            "A secret shell gets stand-ins for {}.",
            stand_ins.join(", ")
        ));
    }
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
/// // looking_at_the_store.unit.test.ts
/// ```
#[cfg(test)]
#[path = "looking_at_the_store_tests.rs"]
mod tests;
