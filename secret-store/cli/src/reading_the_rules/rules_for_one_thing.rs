//! What:
//! The rules for one secret and for one app password,
//! and one mistake in them.
//! Why:
//! The whole set of rules is made of these.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type SecretRule = { name: SecretName; goesTo: Pattern[]; /* ... */ };
//! ```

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
/// The type for a borrowed path.
/// Why:
/// It knows the folders around a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dirname } from 'node:path';
/// ```
use std::path::Path;

/// What:
/// The checked name of a secret.
/// Why:
/// Every rule is about one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SecretName } from '../keeping_secrets_in_files/names_of_secrets.ts';
/// ```
use crate::keeping_secrets_in_files::names_of_secrets::SecretName;

/// What:
/// A checked pattern,
/// and whether one of a list fits.
/// Why:
/// Most parts of a rule are lists of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { anyFits, Pattern } from './patterns_for_the_whole_text.ts';
/// ```
use crate::reading_the_rules::patterns_for_the_whole_text::{
    Pattern,
    any_fits,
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
    /// Whether it is a key for SSH that the service signs with.
    pub ssh_key: bool,
    /// The folders in which terminals and programs have it,
    /// or none if they have it everywhere.
    pub in_folders: Vec<Pattern>,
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

    /// What:
    /// How far in the folder is that makes this rule count here,
    /// or `None` when it does not count here.
    /// A rule without folders counts everywhere and gives 0.
    /// Why:
    /// A folder counts with everything in it.
    /// When two rules fill the same variable,
    /// the folder further in decides.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// depthIn(folder: string): number | undefined
    /// ```
    pub fn depth_in(
        &self,
        folder: &str,
    ) -> Option<usize> {
        if self.in_folders.is_empty() {
            return Some(0);
        }
        for place in Path::new(folder).ancestors() {
            if let Some(text) = place.to_str()
                && any_fits(&self.in_folders, text)
            {
                return Some(place.components().count());
            }
        }
        return None;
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
    /// The labels that such a program has to have,
    /// or none if the label does not matter.
    pub labels: Vec<Pattern>,
}
