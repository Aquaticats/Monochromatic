//! What:
//! The rules after every check.
//! Why:
//! The rest of the program only ever sees rules without a mistake in them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readRules(source: string, home: string): Rules // throws Mistake[]
//! ```

/// What:
/// Import a list of pairs that finds an entry by its key.
/// Its sibling `BTreeMap` also keeps the keys sorted.
/// Why:
/// It remembers which secret already has a variable,
/// and no order is needed for that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Map<string, string>()
/// ```
use std::collections::HashMap;

/// What:
/// Import the standard library's part for turning values into text.
/// Why:
/// Mistakes are shown to the person who wrote the rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a class has `toString()`.
/// ```
use std::fmt;

/// What:
/// Import the function that reads JSONC into a type.
/// `monochromatic-jsonc-edit` is the JSONC library of this repository.
/// Why:
/// The rules file may have comments in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseJsoncAs } from '@monochromatic-dev/jsonc-edit-core-ts/ts';
/// ```
use monochromatic_jsonc_edit::parse_jsonc_as;

/// What:
/// The checked name of a secret.
/// Why:
/// The names in the rules become variables and file names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SecretName } from '../keeping_secrets_in_files/names_of_secrets.ts';
/// ```
use crate::keeping_secrets_in_files::names_of_secrets::SecretName;

/// What:
/// Patterns,
/// what they are matched against and whether one of a list fits.
/// Why:
/// Every list in the rules but one is a list of patterns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { anyFits, Kind, Pattern } from './patterns_for_the_whole_text.ts';
/// ```
use crate::reading_the_rules::patterns_for_the_whole_text::{
    Kind,
    Pattern,
    any_fits,
};

/// What:
/// The rules as they stand in the file.
/// Why:
/// The checks turn these into the types of this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RulesFile, WrittenAppPassword, WrittenSecret } from './rules_as_written.ts';
/// ```
use crate::reading_the_rules::rules_as_written::{
    RulesFile,
    WrittenAppPassword,
    WrittenSecret,
};

/// What:
/// One thing that is wrong in the rules.
/// Why:
/// The place is a way of keys such as `secrets.GH_TOKEN.goesTo[0]`.
/// It can be searched for,
/// and it stays right when lines are added in front of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Mistake = { place: string; problem: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Mistake {
    /// Where in the file it is.
    pub place: String,
    /// What is wrong there,
    /// and what to write instead.
    pub problem: String,
}

/// What:
/// A mistake in one line.
/// Why:
/// Several of them are listed below each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// toString() { return `${this.place}: ${this.problem}`; }
/// ```
impl fmt::Display for Mistake {
    /// Writes the place first.
    fn fmt(
        &self,
        out: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return write!(out, "{}: {}", self.place, self.problem);
    }
}

/// What:
/// The rules for one secret.
/// Why:
/// The service asks it for every request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SecretRule = { name: SecretName; goesTo: Pattern[]; /* ... */ };
/// ```
#[derive(Clone, Debug)]
pub struct SecretRule {
    /// Which secret.
    pub name: SecretName,
    /// The sites that get the real value.
    pub goes_to: Vec<Pattern>,
    /// The headers it is sent in.
    pub sent_in: Vec<Pattern>,
    /// The fields of the address it is sent in.
    pub sent_in_address: Vec<Pattern>,
    /// The texts in front of it when it is a part of the path.
    pub sent_in_path: Vec<Pattern>,
    /// The fields of a JSON text or a form it is sent in.
    pub sent_in_text: Vec<Pattern>,
    /// More variables that hold the same stand-in.
    pub also_called: Vec<SecretName>,
    /// Programs that get the real value and can only reach `goes_to`.
    pub real_value_for: Vec<Pattern>,
    /// Programs that get the real value and can reach everything.
    pub real_value_without_limits_for: Vec<Pattern>,
}

/// What:
/// The question whether programs get a stand-in for a secret.
/// Why:
/// One rule decides that,
/// for the shell and for the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SecretRule { getsAStandIn(): boolean }
/// ```
impl SecretRule {
    /// What:
    /// Whether the service would ever put the real value in for a stand-in.
    /// Why:
    /// A stand-in that nobody replaces is dangerous.
    /// A backup that was locked with one can never be opened again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// getsAStandIn(): boolean
    /// ```
    pub fn gets_a_stand_in(&self) -> bool {
        let is_sent_somewhere: bool = !self.sent_in.is_empty()
            || !self.sent_in_address.is_empty()
            || !self.sent_in_path.is_empty()
            || !self.sent_in_text.is_empty();
        return !self.goes_to.is_empty() && is_sent_somewhere;
    }
}

/// What:
/// The rules for one app password.
/// Why:
/// It is good for the programs and secrets named here and for nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AppPasswordRule = { name: SecretName; apps: Pattern[]; read: Pattern[] };
/// ```
#[derive(Clone, Debug)]
pub struct AppPasswordRule {
    /// What the app password is called.
    pub name: SecretName,
    /// The programs that may use it.
    pub apps: Vec<Pattern>,
    /// The secrets it is good for.
    pub read: Vec<Pattern>,
}

/// What:
/// All rules.
/// Why:
/// They are read as a whole or not at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Rules = { secrets: SecretRule[]; appPasswords: AppPasswordRule[] };
/// ```
#[derive(Clone, Debug, Default)]
pub struct Rules {
    /// The secrets that programs may use.
    pub secrets: Vec<SecretRule>,
    /// The app passwords.
    pub app_passwords: Vec<AppPasswordRule>,
}

/// What:
/// Reading the rules and asking them.
/// Why:
/// `read` is the only way to get any.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const Rules = { read };
/// ```
impl Rules {
    /// What:
    /// Reads and checks the text of the rules file.
    /// `home` is the folder that `~/` stands for.
    /// Why:
    /// It goes on after a mistake,
    /// so the person sees all of them at once.
    /// A single one is still enough to get no rules at all.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function read(source: string, home: string): Rules // throws Mistake[]
    /// ```
    pub fn read(
        source: &str,
        home: &str,
    ) -> Result<Rules, Vec<Mistake>> {
        let written: RulesFile = match parse_jsonc_as(source) {
            Ok(written) => written,
            Err(problem) => {
                return Err(vec![Mistake {
                    place: String::from("rules.jsonc"),
                    problem: problem.to_string(),
                }]);
            }
        };
        let mut check: Check = Check {
            home,
            mistakes: Vec::new(),
        };
        let mut rules: Rules = Rules::default();
        for (name, secret) in &written.secrets.pairs {
            if let Some(rule) = check.secret(name, secret) {
                rules.secrets.push(rule);
            }
        }
        for (name, app_password) in &written.app_passwords.pairs {
            if let Some(rule) = check.app_password(name, app_password) {
                rules.app_passwords.push(rule);
            }
        }
        check.no_variable_twice(&rules.secrets);
        check.no_app_password_twice(&rules.app_passwords);
        if check.mistakes.is_empty() {
            return Ok(rules);
        }
        return Err(check.mistakes);
    }

    /// What:
    /// The rules of the secrets that programs may send to a site.
    /// Why:
    /// With an empty list the service leaves the connection closed and passes it on as it is.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// forSite(site: string): SecretRule[]
    /// ```
    pub fn for_site(
        &self,
        site: &str,
    ) -> Vec<&SecretRule> {
        let mut fitting: Vec<&SecretRule> = Vec::new();
        for secret in &self.secrets {
            if secret.gets_a_stand_in() && any_fits(&secret.goes_to, site) {
                fitting.push(secret);
            }
        }
        return fitting;
    }
}

/// What:
/// The checks,
/// with the mistakes found so far.
/// `'a` says that the home folder is borrowed for as long as the check runs.
/// Why:
/// Every check adds to the same list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Check { home: string; mistakes: Mistake[] = []; }
/// ```
struct Check<'a> {
    /// The folder that `~/` stands for.
    home: &'a str,
    /// Everything wrong so far.
    mistakes: Vec<Mistake>,
}

/// What:
/// One function for each part of the file.
/// Why:
/// Each of them knows the place it is looking at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Check { /* ... */ }
/// ```
impl Check<'_> {
    /// What:
    /// Adds a mistake to the list.
    /// Why:
    /// The other functions stay short.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// add(place: string, problem: string): void
    /// ```
    fn add(
        &mut self,
        place: String,
        problem: String,
    ) {
        self.mistakes.push(Mistake {
            place,
            problem,
        });
    }

    /// What:
    /// Checks the entry of one secret.
    /// `None` means that its name could not be used.
    /// Why:
    /// The parts of an entry only make sense together,
    /// and the message about a missing one says what it is for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// secret(name: string, written: WrittenSecret): SecretRule | undefined
    /// ```
    fn secret(
        &mut self,
        name: &str,
        written: &WrittenSecret,
    ) -> Option<SecretRule> {
        let place: String = format!("secrets.{name}");
        let is_sent_somewhere: bool = !written.sent_in.is_empty()
            || !written.sent_in_address.is_empty()
            || !written.sent_in_path.is_empty()
            || !written.sent_in_text.is_empty();
        if written.goes_to.is_empty() && is_sent_somewhere {
            self.add(
                place.clone(),
                String::from(
                    "sentIn says how a site gets this secret, so goesTo has to say which sites",
                ),
            );
        }
        if written.goes_to.is_empty() && !written.real_value_for.is_empty() {
            self.add(
                place.clone(),
                String::from(
                    "a program in realValueFor can only reach the sites in goesTo, so goesTo has to be there; a program that has to reach everything belongs in realValueWithoutLimitsFor",
                ),
            );
        }
        if !written.goes_to.is_empty() && !is_sent_somewhere && written.real_value_for.is_empty() {
            self.add(
                place.clone(),
                String::from(
                    "goesTo needs to know where in a request the secret is, for example \"sentIn\": [\"authorization\"]; there are also sentInAddress, sentInPath and sentInText",
                ),
            );
        }
        let mut also_called: Vec<SecretName> = Vec::new();
        for (index, text) in written.also_called.iter().enumerate() {
            if let Some(other_name) = self.name(format!("{place}.alsoCalled[{index}]"), text) {
                also_called.push(other_name);
            }
        }
        let goes_to = self.patterns(&place, "goesTo", &written.goes_to, Kind::Site);
        let sent_in = self.patterns(&place, "sentIn", &written.sent_in, Kind::Header);
        let sent_in_address = self.patterns(
            &place,
            "sentInAddress",
            &written.sent_in_address,
            Kind::Field,
        );
        let sent_in_path = self.patterns(&place, "sentInPath", &written.sent_in_path, Kind::Field);
        let sent_in_text = self.patterns(&place, "sentInText", &written.sent_in_text, Kind::Field);
        let real_value_for = self.patterns(
            &place,
            "realValueFor",
            &written.real_value_for,
            Kind::Program,
        );
        let real_value_without_limits_for = self.patterns(
            &place,
            "realValueWithoutLimitsFor",
            &written.real_value_without_limits_for,
            Kind::Program,
        );
        // What:
        // The `?` ends the function with `None` when the name was refused.
        // Why:
        // The rest was checked before,
        // so its mistakes are in the list as well.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const checked = this.name(place, name);
        // if (checked === undefined) return undefined;
        // ```
        let checked_name: SecretName = self.name(place, name)?;
        return Some(SecretRule {
            name: checked_name,
            goes_to,
            sent_in,
            sent_in_address,
            sent_in_path,
            sent_in_text,
            also_called,
            real_value_for,
            real_value_without_limits_for,
        });
    }

    /// What:
    /// Checks the entry of one app password.
    /// Why:
    /// One without programs or secrets would never work,
    /// and nobody would be told why.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// appPassword(name: string, written: WrittenAppPassword): AppPasswordRule | undefined
    /// ```
    fn app_password(
        &mut self,
        name: &str,
        written: &WrittenAppPassword,
    ) -> Option<AppPasswordRule> {
        let place: String = format!("appPasswords.{name}");
        if written.apps.is_empty() {
            self.add(
                format!("{place}.apps"),
                String::from("name at least one program that may use this app password"),
            );
        }
        if written.read.is_empty() {
            self.add(
                format!("{place}.read"),
                String::from("name at least one secret that this app password is good for"),
            );
        }
        let apps = self.patterns(&place, "apps", &written.apps, Kind::Program);
        let read = self.patterns(&place, "read", &written.read, Kind::Field);
        let checked_name: SecretName = self.name(place, name)?;
        return Some(AppPasswordRule {
            name: checked_name,
            apps,
            read,
        });
    }

    /// What:
    /// Checks one name.
    /// Why:
    /// The same rule counts for secrets,
    /// for their other names and for app passwords.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// name(place: string, text: string): SecretName | undefined
    /// ```
    fn name(
        &mut self,
        place: String,
        text: &str,
    ) -> Option<SecretName> {
        return match SecretName::from_text(text) {
            Ok(name) => Some(name),
            Err(problem) => {
                self.add(place, problem.to_string());
                None
            }
        };
    }

    /// What:
    /// Checks a list of patterns.
    /// Why:
    /// The place names the entry in the list,
    /// counted from 0 as in the file format.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// patterns(place: string, key: string, written: string[], kind: Kind): Pattern[]
    /// ```
    fn patterns(
        &mut self,
        place: &str,
        key: &str,
        written: &[String],
        kind: Kind,
    ) -> Vec<Pattern> {
        let mut patterns: Vec<Pattern> = Vec::new();
        for (index, text) in written.iter().enumerate() {
            match Pattern::read(text, kind, self.home) {
                Ok(pattern) => patterns.push(pattern),
                Err(problem) => self.add(format!("{place}.{key}[{index}]"), problem.to_string()),
            }
        }
        return patterns;
    }

    /// What:
    /// Finds variables that two secrets would share,
    /// and secrets that are written down twice.
    /// Why:
    /// A program would get one of the two,
    /// and nobody could say which.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// noVariableTwice(secrets: SecretRule[]): void
    /// ```
    fn no_variable_twice(
        &mut self,
        secrets: &[SecretRule],
    ) {
        let mut owners: HashMap<&SecretName, &SecretName> = HashMap::new();
        for secret in secrets {
            let mut variables: Vec<&SecretName> = vec![&secret.name];
            variables.extend(&secret.also_called);
            for variable in variables {
                // What:
                // `insert` gives back what was there before under the same key.
                // Why:
                // That is the secret which already has this variable.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const before = owners.get(variable); owners.set(variable, secret.name);
                // ```
                if let Some(before) = owners.insert(variable, &secret.name) {
                    self.add(
                        format!("secrets.{}", secret.name),
                        format!("the name {variable} is already taken by {before}"),
                    );
                }
            }
        }
    }

    /// What:
    /// Finds app passwords that are written down twice.
    /// Why:
    /// There is one hash for each name,
    /// so two entries would share it without anyone noticing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// noAppPasswordTwice(appPasswords: AppPasswordRule[]): void
    /// ```
    fn no_app_password_twice(
        &mut self,
        app_passwords: &[AppPasswordRule],
    ) {
        let mut seen: Vec<&SecretName> = Vec::new();
        for app_password in app_passwords {
            if seen.contains(&&app_password.name) {
                self.add(
                    format!("appPasswords.{}", app_password.name),
                    String::from("there is another entry with this name"),
                );
            }
            seen.push(&app_password.name);
        }
    }
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // rules_that_were_checked.unit.test.ts
/// ```
#[cfg(test)]
#[path = "rules_that_were_checked_tests.rs"]
mod tests;
