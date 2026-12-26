//! What:
//! Decides what the answer to a question is.
//! Why:
//! Whoever asks,
//! the rules are read here and nowhere else.
//! There are no connections in this file,
//! so every case can be tested.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function answerTo(service: Service, caller: Caller, question: Question): Answer
//! ```

/// What:
/// A value that several owners share.
/// Why:
/// The rules stay the same for one answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object can be shared.
/// ```
use std::sync::Arc;

/// What:
/// A wrapper that overwrites its contents when they are no longer needed.
/// Why:
/// Real values pass through here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: call `buffer.fill(0)` by hand on a Uint8Array.
/// ```
use zeroize::Zeroizing;

/// What:
/// Who asks,
/// and the answers for apps.
/// Why:
/// An app is checked in more ways than a shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { forAnApp } from './answers_for_apps.ts';
/// ```
use crate::being_the_service::{
    answers_for_apps::for_an_app,
    who_asks::{
        Around,
        Caller,
        ONLY_THE_COMMAND,
    },
};

/// What:
/// The checked name of a secret.
/// Why:
/// It is also the name of its variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SecretName } from '../keeping_secrets_in_files/names_of_secrets.ts';
/// ```
use crate::keeping_secrets_in_files::names_of_secrets::SecretName;

/// What:
/// A program and when it started.
/// Why:
/// A stand-in is made for the one that asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RunningProgram } from '../making_stand_ins/programs_that_are_running.ts';
/// ```
use crate::making_stand_ins::programs_that_are_running::RunningProgram;

/// What:
/// Everything that the service holds.
/// Why:
/// The rules,
/// the secrets and the stand-ins are in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Held } from '../passing_requests_on/what_the_service_holds.ts';
/// ```
use crate::passing_requests_on::what_the_service_holds::Held;

/// What:
/// Whether one of several patterns fits.
/// Why:
/// The rules name programs with patterns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { anyFits } from '../reading_the_rules/patterns_for_the_whole_text.ts';
/// ```
use crate::reading_the_rules::patterns_for_the_whole_text::any_fits;

/// What:
/// The rules.
/// Why:
/// They say who gets what.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Mistake, Rules, SecretRule } from '../reading_the_rules/rules_that_were_checked.ts';
/// ```
use crate::reading_the_rules::rules_that_were_checked::{
    Mistake,
    Rules,
    SecretRule,
};

/// What:
/// Questions and answers.
/// Why:
/// This file turns the one into the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer, Question, Variable } from '../speaking_with_the_service/questions_and_answers.ts';
/// ```
use crate::speaking_with_the_service::questions_and_answers::{
    Answer,
    Question,
    Variable,
};

/// What:
/// Decides on an answer.
/// Why:
/// A refusal always says why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerTo(held: Held, around: Around, caller: Caller, question: Question): Answer
/// ```
pub fn answer_to(
    held: &Held,
    around: &Around,
    caller: Caller,
    question: &Question,
) -> Answer {
    if caller.person != around.person {
        return refused("these secrets belong to somebody else");
    }
    let rules: Arc<Rules> = match held.rules.current() {
        Ok(rules) => rules,
        Err(mistakes) => return refused(&all_mistakes(&mistakes)),
    };
    let result: Result<Answer, String> = match question {
        Question::ForThisShell {
            process,
            folder,
        } => for_a_shell(held, around, caller, &rules, *process, folder),
        Question::ForAProgram {
            path,
            folder,
        } => for_a_program(held, around, caller, &rules, path, folder),
        Question::ForAnApp(request) => for_an_app(held, around, caller, &rules, request),
        Question::Status {} => Ok(status(&rules, held.keys.names())),
    };
    return match result {
        Ok(answer) => answer,
        Err(why) => refused(&why),
    };
}

/// What:
/// A refusal with its reason.
/// Why:
/// The person reads these words behind the name of the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refused = (why: string): Answer => ({ answer: 'refused', why });
/// ```
fn refused(why: &str) -> Answer {
    return Answer::Refused {
        why: why.to_owned(),
    };
}

/// What:
/// All mistakes in the rules,
/// one on each line.
/// Why:
/// They can be repaired in one go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const allMistakes = (mistakes: Mistake[]) => mistakes.join('\\n');
/// ```
fn all_mistakes(mistakes: &[Mistake]) -> String {
    let mut words: String =
        String::from("nothing is given out until the rules are repaired, with: secret rules");
    for mistake in mistakes {
        words.push_str(&format!("\n  {mistake}"));
    }
    return words;
}

/// What:
/// The stand-ins for a shell.
/// That is the process in `other`,
/// or the one that asks.
/// Why:
/// They count until that shell is closed,
/// and the service stays for as long.
/// Stand-ins for the shell of another person would be worth nothing,
/// and asking for them can only be a mistake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forAShell(held: Held, around: Around, caller: Caller, rules: Rules, other: number | undefined, folder: string): Answer
/// ```
fn for_a_shell(
    held: &Held,
    around: &Around,
    caller: Caller,
    rules: &Rules,
    other: Option<u32>,
    folder: &str,
) -> Result<Answer, String> {
    let program: RunningProgram = match RunningProgram::look_up(other.unwrap_or(caller.process)) {
        Ok(Some(program)) => program,
        Ok(None) => return Err(String::from("the program that asked has ended")),
        Err(cause) => return Err(format!("cannot find out who asks: {cause}")),
    };
    // Whose process it is that asks was settled before.
    if other.is_some() {
        match program.belongs_to(caller.person) {
            Ok(true) => {}
            Ok(false) => return Err(String::from("this shell belongs to somebody else")),
            Err(cause) => return Err(format!("cannot find out whose shell it is: {cause}")),
        }
    }
    held.terminals.stay_for(program, &held.work);
    let here: Vec<&SecretRule> = rules.in_folder(folder);
    let mut variables: Vec<Variable> = Vec::new();
    for secret in &here {
        if secret.gets_a_stand_in() {
            add_variables(
                &mut variables,
                secret,
                &held.stand_ins.make(&secret.name, &program),
            );
        }
    }
    let mut for_ssh: Option<String> = None;
    let mut programs: Vec<String> = Vec::new();
    for secret in &here {
        if secret.ssh_key {
            for_ssh = Some(around.for_ssh.clone());
        }
        for pattern in secret
            .real_value_for
            .iter()
            .chain(&secret.real_value_without_limits_for)
        {
            if let Some(path) = pattern.plain_path()
                && !programs.contains(&path)
            {
                programs.push(path);
            }
        }
    }
    return Ok(Answer::Shell {
        variables,
        for_ssh,
        go_between: around.go_between.clone(),
        by_folder: rules.depend_on_the_folder(),
        programs,
    });
}

/// What:
/// What a program gets that the command is about to start.
/// Why:
/// Only the installed command may ask,
/// because it is what holds the program to its sites.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forAProgram(held: Held, around: Around, caller: Caller, rules: Rules, path: string, folder: string): Answer
/// ```
fn for_a_program(
    held: &Held,
    around: &Around,
    caller: Caller,
    rules: &Rules,
    path: &str,
    folder: &str,
) -> Result<Answer, String> {
    let mut with_limits: Vec<&SecretRule> = Vec::new();
    let mut without_limits: Vec<&SecretRule> = Vec::new();
    for secret in rules.in_folder(folder) {
        if any_fits(&secret.real_value_without_limits_for, path) {
            without_limits.push(secret);
        } else if any_fits(&secret.real_value_for, path) {
            with_limits.push(secret);
        }
    }
    if with_limits.is_empty() && without_limits.is_empty() {
        return Ok(Answer::Nothing {
            go_between: around.go_between.clone(),
            for_http3: around.for_http3.clone(),
        });
    }
    if caller.group != around.group_of_the_command {
        return Err(String::from(ONLY_THE_COMMAND));
    }
    if let (Some(limited), Some(unlimited)) = (with_limits.first(), without_limits.first()) {
        return Err(format!(
            "{path} is in realValueFor of {} and in realValueWithoutLimitsFor of {}, and a program cannot be both limited and not",
            limited.name, unlimited.name
        ));
    }
    if !without_limits.is_empty() {
        return Ok(Answer::RealValuesWithoutLimits {
            variables: real_values(held, &without_limits)?,
        });
    }
    let mut only_to: Vec<String> = Vec::new();
    for secret in &with_limits {
        for site in &secret.goes_to {
            only_to.push(site.written().to_owned());
        }
    }
    return Ok(Answer::RealValuesWithLimits {
        variables: real_values(held, &with_limits)?,
        only_to,
    });
}

/// What:
/// The variables with the real values of these secrets.
/// Why:
/// If one of them cannot be read,
/// the program is not started at all.
/// Half of what it needs would only confuse it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function realValues(held: Held, secrets: SecretRule[]): Variable[]
/// ```
fn real_values(
    held: &Held,
    secrets: &[&SecretRule],
) -> Result<Vec<Variable>, String> {
    let mut variables: Vec<Variable> = Vec::new();
    for secret in secrets {
        let bytes: Zeroizing<Vec<u8>> = match held.secrets.read(&secret.name, &held.keys) {
            Ok(bytes) => bytes,
            Err(problem) => return Err(problem.to_string()),
        };
        let Ok(value) = std::str::from_utf8(&bytes) else {
            return Err(format!(
                "{} is not text, so it cannot be a variable",
                secret.name
            ));
        };
        if value.contains('\0') {
            return Err(format!(
                "{} has a zero byte in it, so it cannot be a variable",
                secret.name
            ));
        }
        add_variables(&mut variables, secret, value);
    }
    return Ok(variables);
}

/// What:
/// Adds the variable of a secret,
/// under its own name and all its other names.
/// Why:
/// Programs expect the same key under different names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addVariables(variables: Variable[], secret: SecretRule, value: string): void
/// ```
fn add_variables(
    variables: &mut Vec<Variable>,
    secret: &SecretRule,
    value: &str,
) {
    let mut names: Vec<&SecretName> = vec![&secret.name];
    names.extend(&secret.also_called);
    for name in names {
        // A rule for a folder further in was here before.
        if variables
            .iter()
            .any(|one| return one.name == name.as_text())
        {
            continue;
        }
        variables.push(Variable {
            name: name.as_text().to_owned(),
            value: value.to_owned(),
        });
    }
}

/// What:
/// How the service is doing.
/// Why:
/// It says which version runs,
/// which can be an older one than the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function status(rules: Rules, masterKeys: string[]): Answer
/// ```
fn status(
    rules: &Rules,
    master_keys: Vec<String>,
) -> Answer {
    let mut stand_ins: Vec<String> = Vec::new();
    for secret in &rules.secrets {
        if secret.gets_a_stand_in() {
            stand_ins.push(secret.name.as_text().to_owned());
        }
    }
    return Answer::Status {
        version: env!("CARGO_PKG_VERSION").to_owned(),
        stand_ins,
        master_keys,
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
/// // answers.unit.test.ts
/// ```
#[cfg(test)]
#[path = "answers_tests.rs"]
mod tests;
