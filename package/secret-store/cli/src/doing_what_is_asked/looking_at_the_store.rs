//! What:
//! `secret list`,
//! `secret status` and `secret check`.
//! Why:
//! They show names and rules and never a value,
//! so they need no confirmation.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function list(): number; function status(): number; function check(): number;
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
struct Store {
    /// The names of the secrets and what does not belong there.
    found: WhatIsThere,
    /// The rules,
    /// or none if there are mistakes.
    rules: Rules,
    /// The mistakes,
    /// each in one line.
    mistakes: Vec<String>,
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
fn look() -> Result<Store, String> {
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
    return Ok(match Rules::read(&source, &person.home.to_string_lossy()) {
        Ok(rules) => Store {
            found,
            rules,
            mistakes: Vec::new(),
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
            }
        }
    });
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
        let about: String = match rule_for(&store.rules, name) {
            Some(rule) => in_words(rule),
            None if store.mistakes.is_empty() => String::from("no program gets it"),
            None => String::from("the rules have a mistake, see: secret check"),
        };
        println!("{:widest$}  {about}", name.as_text());
    }
    if store.found.names.is_empty() {
        println!("There are no secrets yet. To add one, type: secret set NAME");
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
fn rule_for<'a>(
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
/// A rule in one line.
/// Why:
/// The three ways to get a secret are named by how strict they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inWords(rule: SecretRule): string
/// ```
fn in_words(rule: &SecretRule) -> String {
    let mut parts: Vec<String> = Vec::new();
    if rule.gets_a_stand_in() {
        parts.push(format!("goes to {}", as_written(&rule.goes_to)));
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
    if parts.is_empty() {
        return String::from("no program gets it");
    }
    return parts.join("; ");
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
    } = answer
    else {
        return Err(unexpected(&answer));
    };
    println!("The service works. It is version {version}.");
    if version != env!("CARGO_PKG_VERSION") {
        println!(
            "This command is version {}. To bring them together, type: sudo secret install",
            env!("CARGO_PKG_VERSION")
        );
    }
    if stand_ins.is_empty() {
        println!("No rule gives a shell a stand-in.");
    } else {
        println!(
            "A secret shell gets stand-ins for {}.",
            stand_ins.join(", ")
        );
    }
    return Ok(0);
}

/// What:
/// Looks for everything that is wrong or of no use.
/// The exit code is 1 when there is something.
/// Why:
/// Most of these would otherwise show only as a program that cannot sign in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function check(): number
/// ```
pub fn check() -> Result<i32, String> {
    let store: Store = look()?;
    let mut findings: Vec<String> = store.mistakes.clone();
    for file in &store.found.other_files {
        findings.push(format!("{file} is among the secrets and is none"));
    }
    if store.mistakes.is_empty() {
        for rule in &store.rules.secrets {
            if !store.found.names.contains(&rule.name) {
                findings.push(format!(
                    "secrets.{0}: there is no such secret; to add it, type: secret set {0}",
                    rule.name
                ));
            }
            for program in missing_programs(rule) {
                findings.push(format!(
                    "secrets.{}: there is no program {program}",
                    rule.name
                ));
            }
        }
        for name in &store.found.names {
            if rule_for(&store.rules, name).is_none()
                && !is_read_with_a_password(&store.rules, name)
            {
                findings.push(format!("{name}: no rule names it, so no program gets it"));
            }
        }
    }
    if findings.is_empty() {
        println!("Everything is in order.");
        return Ok(0);
    }
    for finding in &findings {
        println!("{finding}");
    }
    return Ok(1);
}

/// What:
/// Whether an app password is good for a secret.
/// Why:
/// Such a secret is of use without a rule of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isReadWithAPassword = (rules: Rules, name: SecretName) => rules.appPasswords.some(one => anyFits(one.read, name));
/// ```
fn is_read_with_a_password(
    rules: &Rules,
    name: &SecretName,
) -> bool {
    for app_password in &rules.app_passwords {
        if any_fits(&app_password.read, name.as_text()) {
            return true;
        }
    }
    return false;
}

/// What:
/// The programs in a rule that are not there.
/// Only plain paths can be looked for,
/// and not patterns that stand for many.
/// Why:
/// A path that leads to another file is a common mistake.
/// The rules are compared with the file at the end,
/// so the message names that one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function missingPrograms(rule: SecretRule): string[]
/// ```
fn missing_programs(rule: &SecretRule) -> Vec<String> {
    let mut missing: Vec<String> = Vec::new();
    for pattern in rule
        .real_value_for
        .iter()
        .chain(&rule.real_value_without_limits_for)
    {
        // A dot is always written as `[.]` or with a backslash.
        let plain: String = pattern.written().replace("[.]", ".").replace("\\.", ".");
        let is_plain: bool = plain
            .chars()
            .all(|sign| return sign.is_alphanumeric() || "/._-+@".contains(sign));
        if !is_plain || !plain.starts_with('/') {
            continue;
        }
        match fs::canonicalize(&plain) {
            Ok(real) if real == Path::new(&plain) => {}
            Ok(real) => missing.push(format!(
                "at {plain} itself, it leads to {}, so the rule has to name that",
                real.display()
            )),
            Err(_) => missing.push(plain),
        }
    }
    return missing;
}
