//! What:
//! `secret doctor`.
//! Why:
//! Most mistakes would otherwise show only as a program that cannot sign in.
//! It shows names and never a value,
//! so it needs no confirmation.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function check(): number;
//! ```

/// What:
/// Files.
/// Why:
/// A program that a rule names can be missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realpathSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The type for a path.
/// Why:
/// The path in a rule is compared with the one it leads to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use std::path::Path;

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
/// What there is and what the rules say,
/// the mark of a `secret shell`,
/// and what could start in place of this command.
/// Why:
/// They are compared with each other here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wrongOrder } from './whether_another_secret_comes_first.ts';
/// import { look, ruleFor } from './looking_at_the_store.ts';
/// import { MARK } from './starting_a_shell.ts';
/// ```
use crate::doing_what_is_asked::{
    asking_the_service::ask_the_service,
    becoming_the_administrator::is_the_administrator,
    looking_at_the_store::{
        Store,
        look,
        master_keys_of_the_person,
        rule_for,
        whose_secrets,
    },
    starting_a_shell::{
        MARK,
        this_folder,
    },
    whether_another_secret_comes_first::wrong_order,
};

/// What:
/// Whether `sudo` asks this person.
/// Why:
/// Without that the confirmations mean nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { IT_NEVER_ASKS, sudoNeverAsks } from '../installing/whether_sudo_asks.ts';
/// ```
use crate::installing::{
    master_keys_on_this_computer::{
        Locked,
        cannot_be_opened,
        needs_a_choice,
    },
    whether_sudo_asks::{
        IT_NEVER_ASKS,
        sudo_never_asks,
    },
};

/// What:
/// Where the installed command is.
/// Why:
/// Whoever starts it by this path does not depend on PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { COMMAND } from '../places_on_this_computer/where_everything_is.ts';
/// ```
use crate::places_on_this_computer::where_everything_is::{
    COMMAND,
    folder_files,
    folder_of,
};

/// What:
/// The checked name of a secret.
/// Why:
/// Every finding names one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SecretName } from '../keeping_secrets_in_files/names_of_secrets.ts';
/// ```
use crate::keeping_secrets_in_files::{
    names_of_secrets::SecretName,
    the_folder_of_master_keys::Kind,
};

/// What:
/// What the service is asked and what it answers.
/// Why:
/// Only the service knows which master keys could be opened.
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
/// How every stand-in begins.
/// Why:
/// A variable without it holds something else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BEGINNING } from '../making_stand_ins/stand_ins.ts';
/// ```
use crate::making_stand_ins::stand_ins::BEGINNING;

/// What:
/// Patterns and the checked rules.
/// Why:
/// What they name must be there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Rules, SecretRule } from '../reading_the_rules/rules_that_were_checked.ts';
/// ```
use crate::reading_the_rules::{
    patterns_for_the_whole_text::any_fits,
    rules_that_were_checked::{
        Rules,
        SecretRule,
    },
};

/// What:
/// Where Linux says whether a program without a profile of AppArmor may take one.
/// It is 1 if it may not.
/// The file is missing where there is no AppArmor.
/// Why:
/// Any program could otherwise take the label of an app that the rules trust,
/// and bring its own commands along.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WHO_MAY_TAKE_A_LABEL = '/proc/sys/kernel/apparmor_restrict_unprivileged_unconfined';
/// ```
const WHO_MAY_TAKE_A_LABEL: &str = "/proc/sys/kernel/apparmor_restrict_unprivileged_unconfined";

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
    if sudo_never_asks(None) {
        findings.push(IT_NEVER_ASKS.to_owned());
    }
    // The administrator has a PATH of their own and may write everywhere.
    // In a terminal that `secret init` prepared this command is started by its full path,
    // so PATH has no say in which one it is.
    let started_as = std::env::args_os().next().unwrap_or_default();
    if !is_the_administrator() && started_as != COMMAND {
        let search_path = std::env::var_os("PATH").unwrap_or_default();
        let shell = std::env::var_os("SHELL").unwrap_or_default();
        findings.extend(wrong_order(&search_path, &shell));
    }
    let (problems, notes) = look_at_master_keys(&store)?;
    findings.extend(problems);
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
        findings.extend(replaced_in_this_shell(
            &store.rules,
            &this_folder()?,
            |name| return std::env::var(name).ok(),
        ));
        if names_a_label(&store.rules) && anyone_may_take_a_label(Path::new(WHO_MAY_TAKE_A_LABEL)) {
            findings.push(String::from(
                "labels: on this computer any program can take a label of AppArmor, so they do not keep a thief out; to change that, set kernel.apparmor_restrict_unprivileged_unconfined to 1 in /etc/sysctl.d/",
            ));
        }
        for app_password in &store.rules.app_passwords {
            if !store
                .app_passwords
                .contains(&format!("{}.sha256", app_password.name))
            {
                findings.push(format!(
                    "appPasswords.{0}: there is no such app password; to make it, type: secret app-password {0}",
                    app_password.name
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
    let code: i32 = i32::from(!findings.is_empty());
    if findings.is_empty() {
        findings.push(String::from("Everything is in order."));
    }
    for line in findings.iter().chain(&notes) {
        say(line);
    }
    return Ok(code);
}

/// What:
/// What is wrong with the master keys and what to do about it,
/// and what is only good to know.
/// Why:
/// A master key that this computer cannot open any more closes all of its secrets,
/// and a program that fails would not say why.
/// A computer without Secure Boot is in order,
/// and its owner should still know what that means.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lookAtMasterKeys(store: Store): { findings: string[]; notes: string[] }
/// ```
fn look_at_master_keys(store: &Store) -> Result<(Vec<String>, Vec<String>), String> {
    let mut findings: Vec<String> = Vec::new();
    let mut notes: Vec<String> = Vec::new();
    let keys = master_keys_of_the_person()?;
    let folder = folder_of(&whose_secrets()?);
    // This comes first, because the service locks to the chip again when it starts.
    match ask_the_service(&Question::Status {}) {
        Ok(Answer::Status {
            master_keys,
            ..
        }) => {
            for name in keys.of_kind(Kind::OnlyHere)? {
                if !master_keys.contains(&name.to_string()) {
                    findings.push(cannot_be_opened(&name));
                }
            }
        }
        Ok(_) => {}
        Err(problem) => findings.push(problem),
    }
    for (name, master) in &store.found.locked_with {
        if matches!(keys.kind_of(master)?, None | Some(Kind::Lost)) {
            findings.push(format!(
                "{name}: its master key {master} is lost, so it needs a new value; type: secret set {name}"
            ));
        }
    }
    let how_locked = folder.join(folder_files::HOW_LOCKED);
    let locked: Option<Locked> = Locked::read(&how_locked);
    if needs_a_choice(&how_locked) {
        notes.push(String::from(
            "Please note: this computer can lock your master keys more tightly now. To choose how, type: secret install",
        ));
    } else if let Some(warning) = locked.and_then(Locked::warning) {
        if locked == Some(Locked::ChipFailed) {
            findings.push(format!("master keys: {warning}"));
        } else {
            notes.push(format!("Please note: {warning}"));
        }
    }
    if folder.join(folder_files::CHIP_LEFT_OUT).exists() {
        notes.push(String::from(
            "Please note: the security chip is left out of the lock for a BIOS update. It comes back by itself after the next start of this computer.",
        ));
    }
    return Ok((findings, notes));
}

/// What:
/// The secrets that this shell should have a stand-in for and has something else.
/// `folder` is the present one,
/// and `variable` gives the value of a variable.
/// Why:
/// A file that the shell reads when it starts can set the same variable again,
/// and programs then get the value from there.
/// A rule for other folders has no say here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replacedInThisShell(rules: Rules, folder: string, variable: (name: string) => string | undefined): string[]
/// ```
fn replaced_in_this_shell(
    rules: &Rules,
    folder: &str,
    variable: impl Fn(&str) -> Option<String>,
) -> Vec<String> {
    let mut findings: Vec<String> = Vec::new();
    if variable(MARK).is_none() {
        return findings;
    }
    for rule in rules.in_folder(folder) {
        if !rule.gets_a_stand_in() {
            continue;
        }
        let mut names: Vec<&SecretName> = vec![&rule.name];
        names.extend(&rule.also_called);
        for name in names {
            let is_a_stand_in: bool =
                variable(name.as_text()).is_some_and(|value| return value.starts_with(BEGINNING));
            if !is_a_stand_in {
                findings.push(format!(
                    "{name} is no stand-in in this shell; a file that your shell reads when it starts sets it to something else"
                ));
            }
        }
    }
    return findings;
}

/// What:
/// Whether a rule trusts a label.
/// Why:
/// Without one it does not matter who may take a label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namesALabel = (rules: Rules) => rules.appPasswords.some(one => one.labels.length > 0);
/// ```
fn names_a_label(rules: &Rules) -> bool {
    for app_password in &rules.app_passwords {
        if !app_password.labels.is_empty() {
            return true;
        }
    }
    return false;
}

/// What:
/// Whether any program may take the label of another one.
/// `setting` is the file in which Linux says so.
/// Why:
/// SELinux and computers without either have no such file,
/// and there it is not so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anyoneMayTakeALabel = (setting: string) => existsSync(setting) && readFileSync(setting, 'utf8').trim() === '0';
/// ```
fn anyone_may_take_a_label(setting: &Path) -> bool {
    return match fs::read_to_string(setting) {
        Ok(text) => text.trim() == "0",
        Err(_) => false,
    };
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
pub fn is_read_with_a_password(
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
        let Some(plain) = pattern.plain_path() else {
            continue;
        };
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

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // checking_the_store.unit.test.ts
/// ```
#[cfg(test)]
#[path = "checking_the_store_tests.rs"]
mod tests;
