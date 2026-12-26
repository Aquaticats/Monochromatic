//! What:
//! Replaces the stand-ins in one text,
//! if the rules allow it there.
//! Why:
//! Headers,
//! addresses and texts all come down to this one question,
//! so there is one place where it is answered.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class Swap { replace(text: string, place: Place, written: Written): string | undefined }
//! ```

/// What:
/// The standard library's part for turning values into text.
/// Why:
/// Refusals and problems are logged for a person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a class has `toString()`.
/// ```
use std::fmt;

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// Looking up whether a program still runs can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Error.
/// ```
use std::io;

/// What:
/// Import the encoding for addresses.
/// `percent-encoding` is the usual library for it in Rust,
/// `utf8_percent_encode` does it,
/// an `AsciiSet` says which signs are encoded,
/// and `NON_ALPHANUMERIC` is the one with everything but letters and digits.
/// Why:
/// A secret with a `&` in it would otherwise end its field early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: encodeURIComponent, which leaves a few more signs alone.
/// ```
use percent_encoding::{
    AsciiSet,
    NON_ALPHANUMERIC,
    utf8_percent_encode,
};

/// What:
/// A wrapper that overwrites its contents when they are no longer needed.
/// Why:
/// The replaced text has a real secret in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: call `buffer.fill(0)` by hand on a Uint8Array.
/// ```
use zeroize::Zeroizing;

/// What:
/// The checked name of a secret.
/// Why:
/// Messages say which secret they are about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SecretName } from '../keeping_secrets_in_files/names_of_secrets.ts';
/// ```
use crate::keeping_secrets_in_files::names_of_secrets::SecretName;

/// What:
/// The folder with the secrets and what can go wrong with one.
/// Why:
/// The value is read only once it is needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderOfSecrets, SecretProblem } from '../keeping_secrets_in_files/one_file_for_each_secret.ts';
/// ```
use crate::keeping_secrets_in_files::one_file_for_each_secret::{
    FolderOfSecrets,
    SecretProblem,
};

/// What:
/// The key that opens a secret.
/// Why:
/// A value is encrypted until this moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TheKey } from '../keeping_secrets_in_files/the_key.ts';
/// ```
use crate::keeping_secrets_in_files::master_keys::MasterKeys;

/// What:
/// Finding stand-ins and what each is worth.
/// Why:
/// Only one that counts is replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Found, StandIns, Worth } from '../making_stand_ins/stand_ins.ts';
/// ```
use crate::making_stand_ins::stand_ins::{
    Found,
    StandIns,
    Worth,
};

/// What:
/// Whether one of several patterns fits.
/// Why:
/// The rules list the places as patterns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { anyFits } from '../reading_the_rules/patterns_for_the_whole_text.ts';
/// ```
use crate::reading_the_rules::patterns_for_the_whole_text::any_fits;

/// What:
/// The rules for one secret.
/// Why:
/// They say where in a request it may be.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SecretRule } from '../reading_the_rules/rules_that_were_checked.ts';
/// ```
use crate::reading_the_rules::rules_that_were_checked::SecretRule;

/// What:
/// Where in a request a text is.
/// `'a` says that the names are borrowed.
/// Why:
/// A site may show some parts of a request to others,
/// such as the text of a comment.
/// So a secret goes only where the rules expect it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Place = { kind: 'header' | 'address field' | 'text field'; name: string } | { kind: 'path' };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Place<'a> {
    /// In the header of this name.
    Header(
        /// The name of the header.
        &'a str,
    ),
    /// In the address,
    /// before any `?`.
    Path,
    /// In a field of the address,
    /// behind the `?`.
    AddressField(
        /// The name of the field.
        &'a str,
    ),
    /// In a field of a JSON text or a form.
    TextField(
        /// The name of the field.
        &'a str,
    ),
}

/// What:
/// The words for a place.
/// Why:
/// Refusals are easier to repair when they name the header or field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// toString(): string
/// ```
impl fmt::Display for Place<'_> {
    /// Picks the words.
    fn fmt(
        &self,
        out: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return match self {
            Place::Header(name) => write!(out, "the header {name}"),
            Place::Path => out.write_str("the path of the address"),
            Place::AddressField(name) => write!(out, "the address field {name}"),
            Place::TextField(name) => write!(out, "the text field {name}"),
        };
    }
}

/// What:
/// The signs that are encoded in a field of an address or of a form.
/// The four that are taken out never mean anything special,
/// says section 2.3 of RFC 3986.
/// Why:
/// Encoding those would be allowed,
/// but not every site puts them back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IN_A_FIELD = /[^A-Za-z0-9._~-]/g;
/// ```
const IN_A_FIELD: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

/// What:
/// The signs that are encoded in the path of an address.
/// The others may stand in one part of a path,
/// says section 3.3 of RFC 3986.
/// Why:
/// The keys of some sites have a colon in them,
/// and a site may compare the path as it came.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IN_A_PATH = /[^A-Za-z0-9._~:@!$&'()*+,;=-]/g;
/// ```
const IN_A_PATH: &AsciiSet = &IN_A_FIELD
    .remove(b':')
    .remove(b'@')
    .remove(b'!')
    .remove(b'$')
    .remove(b'&')
    .remove(b'\'')
    .remove(b'(')
    .remove(b')')
    .remove(b'*')
    .remove(b'+')
    .remove(b',')
    .remove(b';')
    .remove(b'=');

/// What:
/// How a value has to be written at its place.
/// Why:
/// The same sign can be harmless in a header and end a field in an address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Written = 'as it is' | 'in a field' | 'in a path';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Written {
    /// Without a change.
    AsItIs,
    /// With `%` and two digits for every sign that could end a field.
    InAField,
    /// With `%` and two digits for every sign that could end a part of a path.
    InAPath,
}

/// What:
/// Adds a value in which some signs are encoded.
/// Why:
/// It is added piece by piece,
/// so no copy of the secret stays behind in the memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pushEncoded = (result: string, value: string, signs: RegExp) => result + value.replace(signs, encodeURIComponent);
/// ```
fn push_encoded(
    result: &mut Zeroizing<String>,
    value: &str,
    signs: &'static AsciiSet,
) {
    for piece in utf8_percent_encode(value, signs) {
        result.push_str(piece);
    }
}

/// What:
/// A stand-in that was left where it is.
/// Why:
/// The site will refuse the request,
/// and the person can then find out why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Refusal = { name: SecretName; why: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Refusal {
    /// The secret it stands for.
    pub name: SecretName,
    /// What was wrong,
    /// in words for a person.
    pub why: String,
}

/// What:
/// Why a request could not be prepared.
/// Why:
/// The request is not sent then.
/// The program gets these words as its answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SwapProblem = { kind: 'secret' | 'not text' | 'not for a header' | 'look'; /* ... */ };
/// ```
#[derive(Debug)]
pub enum SwapProblem {
    /// The secret could not be read.
    Secret(
        /// What went wrong.
        SecretProblem,
    ),
    /// The secret has bytes in it that are no text.
    NotText(
        /// Which secret.
        SecretName,
    ),
    /// The secret has a sign in it that no header can hold,
    /// such as a line break.
    NotForAHeader(
        /// The name of the header.
        String,
    ),
    /// It could not be found out whether the program still runs.
    Look(
        /// What the system says about it.
        io::Error,
    ),
}

/// What:
/// The words for a request that could not be prepared.
/// Why:
/// They name the secret and never show it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// toString(): string
/// ```
impl fmt::Display for SwapProblem {
    /// Picks the sentence.
    fn fmt(
        &self,
        out: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return match self {
            SwapProblem::Secret(problem) => write!(out, "{problem}"),
            SwapProblem::NotText(name) => {
                write!(out, "{name} is not text, so it cannot be sent in a request")
            }
            SwapProblem::NotForAHeader(header) => write!(
                out,
                "a secret for the header {header} has a line break or another sign in it that a header cannot hold"
            ),
            SwapProblem::Look(cause) => {
                write!(
                    out,
                    "cannot find out whether the program still runs: {cause}"
                )
            }
        };
    }
}

/// What:
/// Marks the type as an error.
/// Why:
/// Code that passes on any kind of error can then pass on this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SwapProblem extends Error {}
/// ```
impl std::error::Error for SwapProblem {}

/// What:
/// Everything needed to prepare one request for one site.
/// Why:
/// The rules in it are only those that name this site,
/// so no other secret can get into the request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Swap { rules: SecretRule[]; standIns: StandIns; secrets: FolderOfSecrets; keys: MasterKeys; refusals: Refusal[] = []; }
/// ```
pub struct Swap<'a> {
    /// The rules of the secrets that this site may get.
    rules: Vec<&'a SecretRule>,
    /// What recognises stand-ins.
    stand_ins: &'a StandIns,
    /// Where the values are.
    secrets: &'a FolderOfSecrets,
    /// What opens them.
    keys: &'a MasterKeys,
    /// The stand-ins that were left where they are.
    pub refusals: Vec<Refusal>,
}

/// What:
/// The functions of a prepared request.
/// Why:
/// The files for headers,
/// addresses and texts all use `replace`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Swap { /* ... */ }
/// ```
impl<'a> Swap<'a> {
    /// What:
    /// Starts with a request that nothing was replaced in yet.
    /// Why:
    /// The caller has looked up the rules for the site.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(rules: SecretRule[], standIns: StandIns, secrets: FolderOfSecrets, keys: MasterKeys)
    /// ```
    pub fn new(
        rules: Vec<&'a SecretRule>,
        stand_ins: &'a StandIns,
        secrets: &'a FolderOfSecrets,
        keys: &'a MasterKeys,
    ) -> Swap<'a> {
        return Swap {
            rules,
            stand_ins,
            secrets,
            keys,
            refusals: Vec::new(),
        };
    }

    /// What:
    /// Whether any of the secrets for this site is sent in a text.
    /// Why:
    /// Only then does a text have to be read as a whole before it is passed on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// needsTheText(): boolean
    /// ```
    pub fn needs_the_text(&self) -> bool {
        for rule in &self.rules {
            if !rule.sent_in_text.is_empty() {
                return true;
            }
        }
        return false;
    }

    /// What:
    /// Replaces every stand-in that counts and is allowed at this place.
    /// `None` means that nothing had to change.
    /// Why:
    /// A text without a change can be passed on exactly as it came.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// replace(text: string, place: Place, written: Written): string | undefined
    /// ```
    pub fn replace(
        &mut self,
        text: &str,
        place: Place<'_>,
        written: Written,
    ) -> Result<Option<Zeroizing<String>>, SwapProblem> {
        let found: Vec<Found> = match self.stand_ins.find(text) {
            Ok(found) => found,
            Err(cause) => return Err(SwapProblem::Look(cause)),
        };
        let mut result: Zeroizing<String> = Zeroizing::new(String::new());
        let mut copied_until: usize = 0;
        let mut something_changed: bool = false;
        for stand_in in found {
            let in_front: &str = &text[..stand_in.place.start];
            if let Some(why) = self.reason_against(&stand_in, place, in_front) {
                self.refusals.push(Refusal {
                    name: stand_in.name,
                    why,
                });
                continue;
            }
            let value: Zeroizing<String> = self.value_of(&stand_in.name)?;
            result.push_str(&text[copied_until..stand_in.place.start]);
            match written {
                Written::AsItIs => result.push_str(&value),
                Written::InAField => push_encoded(&mut result, &value, IN_A_FIELD),
                Written::InAPath => push_encoded(&mut result, &value, IN_A_PATH),
            }
            copied_until = stand_in.place.end;
            something_changed = true;
        }
        if !something_changed {
            return Ok(None);
        }
        result.push_str(&text[copied_until..]);
        return Ok(Some(result));
    }

    /// What:
    /// Why a stand-in must stay where it is,
    /// or `None` when it may be replaced.
    /// `in_front` is the text before it.
    /// Why:
    /// Each reason has its own repair.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// #reasonAgainst(standIn: Found, place: Place, inFront: string): string | undefined
    /// ```
    fn reason_against(
        &self,
        stand_in: &Found,
        place: Place<'_>,
        in_front: &str,
    ) -> Option<String> {
        match stand_in.worth {
            Worth::Counts => {}
            Worth::ProgramEnded => {
                return Some(String::from(
                    "the shell it was made for is closed; open a new one with: secret shell",
                ));
            }
            Worth::NotOurs => {
                return Some(String::from(
                    "it was changed, or it is from before the computer was started; open a new shell with: secret shell",
                ));
            }
        }
        for rule in &self.rules {
            if rule.name == stand_in.name && expects(rule, place, in_front) {
                return None;
            }
        }
        return Some(format!(
            "the rules do not say that this site gets it in {place}"
        ));
    }

    /// What:
    /// Reads the real value.
    /// Why:
    /// Only the file of this one secret is opened.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// #valueOf(name: SecretName): string
    /// ```
    fn value_of(
        &self,
        name: &SecretName,
    ) -> Result<Zeroizing<String>, SwapProblem> {
        let bytes: Zeroizing<Vec<u8>> = match self.secrets.read(name, self.keys) {
            Ok(bytes) => bytes,
            Err(problem) => return Err(SwapProblem::Secret(problem)),
        };
        return match std::str::from_utf8(&bytes) {
            Ok(value) => Ok(Zeroizing::new(value.to_owned())),
            Err(_) => Err(SwapProblem::NotText(name.clone())),
        };
    }
}

/// What:
/// Whether the rules of a secret expect it at this place.
/// Why:
/// In a path there are no names,
/// so the text in front of the secret stands for one,
/// such as `/bot` for Telegram.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expects(rule: SecretRule, place: Place, inFront: string): boolean
/// ```
fn expects(
    rule: &SecretRule,
    place: Place<'_>,
    in_front: &str,
) -> bool {
    return match place {
        Place::Header(name) => any_fits(&rule.sent_in, name),
        Place::Path => any_fits(&rule.sent_in_path, in_front),
        Place::AddressField(name) => any_fits(&rule.sent_in_address, name),
        Place::TextField(name) => any_fits(&rule.sent_in_text, name),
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
/// // replacing_stand_ins.unit.test.ts
/// ```
#[cfg(test)]
#[path = "replacing_stand_ins_tests.rs"]
mod tests;
