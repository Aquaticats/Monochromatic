//! What:
//! Decides whether an app gets a secret for its app password.
//! Why:
//! Three things have to fit:
//! the password,
//! the program and,
//! if the rules name one,
//! the label that AppArmor or SELinux gives it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function forAnApp(held: Held, around: Around, caller: Caller, rules: Rules, request: AppRequest): Answer
//! ```

/// What:
/// A wrapper that overwrites its contents when they are no longer needed.
/// Why:
/// The real value passes through here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: call `buffer.fill(0)` by hand on a Uint8Array.
/// ```
use zeroize::Zeroizing;

/// What:
/// Who asks and what an answer needs.
/// Why:
/// Only the installed command may ask this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Around, Caller } from './who_asks.ts';
/// ```
use crate::being_the_service::who_asks::{
    Around,
    Caller,
    ONLY_THE_COMMAND,
};

/// What:
/// The checked name.
/// Why:
/// What the app asks for is checked first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SecretName } from '../keeping_secrets_in_files/names_of_secrets.ts';
/// ```
use crate::keeping_secrets_in_files::names_of_secrets::SecretName;

/// What:
/// Everything that the service holds.
/// Why:
/// The hashes and the secrets are in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Held } from '../passing_requests_on/what_the_service_holds.ts';
/// ```
use crate::passing_requests_on::what_the_service_holds::Held;

/// What:
/// Patterns and rules.
/// Why:
/// They name the programs,
/// the labels and the secrets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { anyFits } from '../reading_the_rules/patterns_for_the_whole_text.ts';
/// ```
use crate::reading_the_rules::{
    patterns_for_the_whole_text::any_fits,
    rules_that_were_checked::{
        AppPasswordRule,
        Rules,
    },
};

/// What:
/// What an app asks and what it gets.
/// Why:
/// The value is hidden from logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer, AppRequest, Hidden } from '../speaking_with_the_service/questions_and_answers.ts';
/// ```
use crate::speaking_with_the_service::questions_and_answers::{
    Answer,
    AppRequest,
    Hidden,
};

/// What:
/// Checks everything and gives out one secret.
/// Why:
/// Each refusal says which of the checks failed.
/// A person who sets up an app needs that,
/// and it tells a thief nothing that is not in the rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forAnApp(held: Held, around: Around, caller: Caller, rules: Rules, request: AppRequest): Answer
/// ```
pub fn for_an_app(
    held: &Held,
    around: &Around,
    caller: Caller,
    rules: &Rules,
    request: &AppRequest,
) -> Result<Answer, String> {
    if caller.group != around.group_of_the_command {
        return Err(String::from(ONLY_THE_COMMAND));
    }
    let name: SecretName = match SecretName::from_text(&request.app_password) {
        Ok(name) => name,
        Err(problem) => return Err(problem.to_string()),
    };
    let secret: SecretName = match SecretName::from_text(&request.secret) {
        Ok(secret) => secret,
        Err(problem) => return Err(problem.to_string()),
    };
    match held.app_passwords.is_right(&name, &request.password.0) {
        Ok(true) => {}
        Ok(false) => return Err(format!("this is not the app password {name}")),
        Err(problem) => {
            return Err(format!(
                "the app password {name} cannot be checked: {problem}"
            ));
        }
    }
    let Some(rule) = rule_for(rules, &name) else {
        return Err(format!("the rules do not name the app password {name}"));
    };
    if !any_fits(&rule.apps, &request.program) {
        return Err(format!(
            "{} may not use the app password {name}; appPasswords.{name}.apps names other programs",
            request.program
        ));
    }
    if !rule.labels.is_empty() {
        let has_the_label: bool = match &request.label {
            Some(label) => any_fits(&rule.labels, label),
            None => false,
        };
        if !has_the_label {
            return Err(format!(
                "{} runs with the label {}, and appPasswords.{name}.labels names another",
                request.program,
                request.label.as_deref().unwrap_or("of nobody")
            ));
        }
    }
    if !any_fits(&rule.read, secret.as_text()) {
        return Err(format!("the app password {name} is not good for {secret}"));
    }
    let bytes: Zeroizing<Vec<u8>> = match held.secrets.read(&secret, &held.keys) {
        Ok(bytes) => bytes,
        Err(problem) => return Err(problem.to_string()),
    };
    return match std::str::from_utf8(&bytes) {
        Ok(value) => Ok(Answer::OneValue {
            value: Hidden(value.to_owned()),
        }),
        Err(_) => Err(format!(
            "{secret} is not text, so an app cannot get it this way"
        )),
    };
}

/// What:
/// The rule for an app password.
/// Why:
/// There is at most one,
/// which the reading of the rules made sure of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ruleFor = (rules: Rules, name: SecretName) => rules.appPasswords.find(rule => rule.name === name);
/// ```
fn rule_for<'a>(
    rules: &'a Rules,
    name: &SecretName,
) -> Option<&'a AppPasswordRule> {
    for rule in &rules.app_passwords {
        if rule.name == *name {
            return Some(rule);
        }
    }
    return None;
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // answers_for_apps.unit.test.ts
/// ```
#[cfg(test)]
#[path = "answers_for_apps_tests.rs"]
mod tests;
