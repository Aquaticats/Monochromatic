//! What:
//! What a master key can be called.
//! Why:
//! The name is part of file names and is shown to the person.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class MasterKeyName { static fromText(text: string): MasterKeyName }
//! ```

/// What:
/// Turning values into text.
/// Why:
/// Names stand in messages and in file names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a class has `toString()`.
/// ```
use std::fmt;

/// What:
/// The master key for secrets that are replaced when this computer is gone.
/// Why:
/// Every installation makes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THIS_COMPUTER = 'this-computer';
/// ```
pub const THIS_COMPUTER: &str = "this-computer";

/// What:
/// The master key for secrets that must outlive this computer.
/// Why:
/// Every installation makes it as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WITH_A_COPY = 'with-a-copy';
/// ```
pub const WITH_A_COPY: &str = "with-a-copy";

/// What:
/// A checked name.
/// Why:
/// It cannot lead to another folder or be mistaken for the ending of a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MasterKeyName = Brand<string, 'MasterKeyName'>;
/// ```
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct MasterKeyName(
    /// The text.
    String,
);

/// What:
/// Checking a name and reading it.
/// Why:
/// `from_text` is the only way to get one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MasterKeyName = { fromText, asText };
/// ```
impl MasterKeyName {
    /// What:
    /// Checks a text.
    /// Why:
    /// Small letters,
    /// digits and hyphens are enough for a name such as `throwaway` or `family-photos`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static fromText(text: string): MasterKeyName
    /// ```
    pub fn from_text(text: &str) -> Result<MasterKeyName, String> {
        let fits: bool = text
            .chars()
            .all(|sign| return sign.is_ascii_lowercase() || sign.is_ascii_digit() || sign == '-');
        if text.is_empty() || !fits || text.starts_with('-') {
            return Err(format!(
                "{text:?} cannot be the name of a master key: use small letters, digits and hyphens, and do not start with a hyphen"
            ));
        }
        return Ok(MasterKeyName(text.to_owned()));
    }

    /// What:
    /// The master key for secrets that are replaced when this computer is gone.
    /// Why:
    /// Its name is known to be right.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static thisComputer(): MasterKeyName
    /// ```
    pub fn this_computer() -> MasterKeyName {
        return MasterKeyName(THIS_COMPUTER.to_owned());
    }

    /// What:
    /// The master key for secrets that must outlive this computer.
    /// Why:
    /// Its name is known to be right.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static withACopy(): MasterKeyName
    /// ```
    pub fn with_a_copy() -> MasterKeyName {
        return MasterKeyName(WITH_A_COPY.to_owned());
    }

    /// The name as text.
    pub fn as_text(&self) -> &str {
        return &self.0;
    }
}

/// What:
/// The name in a message.
/// Why:
/// It is shown as it is typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// toString() { return this.#text; }
/// ```
impl fmt::Display for MasterKeyName {
    /// Writes the text.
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
/// // names_of_master_keys.unit.test.ts
/// ```
#[cfg(test)]
#[path = "names_of_master_keys_tests.rs"]
mod tests;
