//! What:
//! The name of a secret,
//! checked once when it comes in.
//! Why:
//! The name becomes a file name and the name of a variable.
//! Text such as `../rules` must never get that far.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type SecretName = string & { readonly __brand: 'SecretName' };
//! ```

/// What:
/// Import the standard library's part for turning values into text.
/// Why:
/// Names and the message about a wrong one are both shown to a person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a class has `toString()`.
/// ```
use std::fmt;

/// What:
/// A text that was checked and can be the name of a secret.
/// The parentheses hold one field without a name,
/// and it is private,
/// so `from_text` is the only way to make one.
/// The `derive` line writes copying,
/// printing for tests,
/// comparing,
/// sorting and being looked up by.
/// Why:
/// Whoever is handed a `SecretName` does not have to check it again.
/// It is a `String`,
/// which owns its text,
/// and not a borrowed `&str`,
/// because names are kept in lists after the text they came from is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SecretName = string & { readonly __brand: 'SecretName' };
/// ```
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SecretName(
    /// The text as it was written.
    String,
);

/// What:
/// Why a text cannot be the name of a secret.
/// Why:
/// It keeps what was written,
/// so the message can show it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NameProblem extends Error { written: string }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NameProblem {
    /// The text that was refused.
    pub written: String,
}

/// What:
/// The words for a refused name.
/// `impl ... for ...` adds a known ability to a type,
/// here the one that `{}` in a text uses.
/// Why:
/// The message says what is allowed,
/// so the next try works.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// toString() { return `"${this.written}" cannot be the name of a secret: ...`; }
/// ```
impl fmt::Display for NameProblem {
    /// Writes the message into `out`.
    fn fmt(
        &self,
        out: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What:
        // `write!` puts text into `out` instead of on the screen,
        // and `escape_debug` spells out characters that cannot be seen.
        // Why:
        // A name with a line break in it would otherwise look like two messages.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `"${escape(this.written)}" cannot be ...`;
        // ```
        return write!(
            out,
            "\"{}\" cannot be the name of a secret: use the letters A to Z and a to z, digits and _, and do not start with a digit",
            self.written.escape_debug()
        );
    }
}

/// What:
/// Marks the type as an error.
/// Why:
/// Code that passes on any kind of error can then pass on this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NameProblem extends Error {}
/// ```
impl std::error::Error for NameProblem {}

/// What:
/// The functions that belong to a name.
/// Why:
/// Making one and reading one is all that can be done with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SecretName = { fromText, asText };
/// ```
impl SecretName {
    /// What:
    /// Checks a text and makes a name out of it.
    /// `Result` is either `Ok` with the name or `Err` with the problem.
    /// Why:
    /// These are the rules for variables in a shell,
    /// so every secret can become one.
    /// They also leave out `/` and `.`,
    /// so no name can lead out of the folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function fromText(text: string): SecretName // throws NameProblem
    /// ```
    pub fn from_text(text: &str) -> Result<SecretName, NameProblem> {
        // What:
        // `matches!` says whether a value has a certain form,
        // here a first character from `0` to `9`.
        // Why:
        // No shell takes a variable that starts with a digit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const startsWithADigit = /^[0-9]/.test(text);
        // ```
        let starts_with_a_digit: bool = matches!(text.chars().next(), Some('0'..='9'));
        let mut every_character_fits: bool = true;
        // `chars` gives whole characters,
        // so `é` is looked at as one letter and not as two bytes.
        for character in text.chars() {
            if !character.is_ascii_alphanumeric() && character != '_' {
                every_character_fits = false;
            }
        }
        if text.is_empty() || starts_with_a_digit || !every_character_fits {
            // What:
            // `Err` is the failure half of `Result`,
            // and `to_owned` copies the borrowed text into one that the problem owns.
            // Why:
            // The message is shown after the borrowed text may be gone.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new NameProblem(text);
            // ```
            return Err(NameProblem {
                written: text.to_owned(),
            });
        }
        // `Ok` is the success half of `Result`.
        return Ok(SecretName(text.to_owned()));
    }

    /// What:
    /// Lends the name as plain text.
    /// `self.0` is the one field,
    /// which has a number because it has no name.
    /// Why:
    /// Variables and messages take plain text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// asText(): string
    /// ```
    pub fn as_text(&self) -> &str {
        return &self.0;
    }
}

/// What:
/// Lets a name stand in `{}`.
/// Why:
/// File names and messages are put together that way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// toString() { return this.text; }
/// ```
impl fmt::Display for SecretName {
    /// Writes the name as it is.
    fn fmt(
        &self,
        out: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return out.write_str(&self.0);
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
/// // names_of_secrets.unit.test.ts
/// ```
#[cfg(test)]
#[path = "names_of_secrets_tests.rs"]
mod tests;
