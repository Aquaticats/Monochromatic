//! What:
//! The key that opens the encrypted files,
//! and its public half that can only write them.
//! Why:
//! A secret can be changed with the public half alone,
//! so changing one never needs to open the old value.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // npm: age-encryption
//! ```

/// What:
/// Import the standard library's part for turning values into text.
/// Why:
/// Both kinds of problems in this file are shown to a person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a class has `toString()`.
/// ```
use std::fmt;

/// What:
/// Import the conversion from text.
/// `FromStr` is what makes `from_str` available on a type.
/// Why:
/// The key is kept as a line of text,
/// and the `age` library reads it through this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a static method such as `URL.parse(text)`.
/// ```
use std::str::FromStr;

/// What:
/// Import the parts for making one key out of another.
/// `hmac` is the usual library for that in Rust,
/// `Hmac` is the method itself,
/// `KeyInit` starts one with a key and `Mac` feeds text to it.
/// Why:
/// The result says nothing about the key it came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHmac } from 'node:crypto';
/// ```
use hmac::{
    Hmac,
    KeyInit,
    Mac,
};

/// What:
/// Import the hash that `Hmac` is built on.
/// Why:
/// Its result is as long as a key has to be.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createHmac('sha256', key);
/// ```
use sha2::Sha256;

/// What:
/// Import the permission to look at a protected text.
/// The `age` library hands out its key inside a wrapper that does not print itself,
/// and `expose_secret` opens the wrapper.
/// Why:
/// Writing the key into its file is the one place that needs the text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: a string in TypeScript can always be read.
/// ```
use age::secrecy::ExposeSecret;

/// What:
/// Import a wrapper that overwrites its contents when they are no longer needed.
/// `zeroize` is the usual library for that in Rust.
/// Why:
/// Freed memory keeps its old contents until something else is written there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: call `buffer.fill(0)` by hand on a Uint8Array.
/// ```
use zeroize::Zeroizing;

/// What:
/// The checked name of a master key.
/// Why:
/// What is locked says with which one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MasterKeyName } from './names_of_master_keys.ts';
/// ```
use crate::keeping_secrets_in_files::names_of_master_keys::MasterKeyName;

/// What:
/// The whole key.
/// `age::pq` is the kind of key that the `age` program makes by default.
/// Its older sibling is `age::x25519`.
/// Why:
/// Files in that format can be opened by other programs too,
/// if this one is ever gone.
/// The older kind is not meant to hold against quantum computers,
/// and the library advises against it for new keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheKey = { identity: string }; // 'AGE-SECRET-KEY-PQ-1...'
/// ```
pub struct TheKey {
    /// The key as the `age` library holds it.
    identity: age::pq::Identity,
}

/// What:
/// The public half of the key.
/// Why:
/// It can lock a value away and cannot open anything,
/// so code that only has this cannot show a secret.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeyForWriting = { recipient: string }; // 'age1pq1...'
/// ```
pub struct KeyForWriting {
    /// The name of the master key that it belongs to.
    pub(crate) master: MasterKeyName,
    /// The public half as the `age` library holds it.
    recipient: age::pq::Recipient,
}

/// What:
/// Why the text of a key file could not be used.
/// Why:
/// None of these say what the text was,
/// because it may be most of a real key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeyProblem = 'nothing in it' | 'more than one key' | 'not a key';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KeyProblem {
    /// There are only comments and empty lines.
    NothingInIt,
    /// There are two keys or more,
    /// and it is not clear which one counts.
    MoreThanOneKey,
    /// The line is not a key of the expected kind.
    NotAKey,
}

/// What:
/// The words for a key file that cannot be used.
/// Why:
/// Nothing can be opened then,
/// so the person has to know which file to look at and what for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// toString(): string
/// ```
impl fmt::Display for KeyProblem {
    /// Picks the sentence.
    fn fmt(
        &self,
        out: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        let words: &str = match self {
            KeyProblem::NothingInIt => "the key file has no key in it",
            KeyProblem::MoreThanOneKey => "the key file has more than one key in it",
            KeyProblem::NotAKey => {
                "the key file does not hold a key that starts with AGE-SECRET-KEY-PQ-1, or the key is incomplete"
            }
        };
        return out.write_str(words);
    }
}

/// What:
/// Marks the type as an error.
/// Why:
/// Code that passes on any kind of error can then pass on this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class KeyProblem extends Error {}
/// ```
impl std::error::Error for KeyProblem {}

/// What:
/// Why an encrypted file could not be opened.
/// Why:
/// Another key and a broken file need different repairs:
/// the right key,
/// or a backup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpeningProblem = { kind: 'other key' } | { kind: 'damaged'; details: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OpeningProblem {
    /// It was locked with a different key.
    OtherKey,
    /// It is not what was once written.
    Damaged(
        /// What the `age` library says about it.
        String,
    ),
}

/// What:
/// The functions of the whole key.
/// Why:
/// Making,
/// reading and writing it down belong together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TheKey = { newRandom, fromText, toText, forWriting, open };
/// ```
impl TheKey {
    /// What:
    /// Makes a new key from the randomness of the system.
    /// Why:
    /// Each person gets a key of their own at the installation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const key = await generateIdentity();
    /// ```
    pub fn new_random() -> TheKey {
        return TheKey {
            identity: age::pq::Identity::generate(),
        };
    }

    /// What:
    /// Finds the one key in the text of a key file.
    /// Why:
    /// The `age` program writes comments above its keys,
    /// and a key made with it works here as well.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function fromText(text: string): TheKey // throws KeyProblem
    /// ```
    pub fn from_text(text: &str) -> Result<TheKey, KeyProblem> {
        // What:
        // `Option` is either `Some` with a value or `None`,
        // and `&str` is a borrowed piece of `text`.
        // Why:
        // Borrowing means that no second copy of the key is made here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let found: string | undefined;
        // ```
        let mut found: Option<&str> = None;
        for line in text.lines() {
            let content: &str = line.trim();
            if content.is_empty() || content.starts_with('#') {
                continue;
            }
            if found.is_some() {
                return Err(KeyProblem::MoreThanOneKey);
            }
            found = Some(content);
        }
        // What:
        // `let ... else` takes the value out of `Some`,
        // or does what stands behind `else`.
        // Why:
        // From here on there is a line to read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (found === undefined) throw new KeyProblem('nothing in it');
        // ```
        let Some(line) = found else {
            return Err(KeyProblem::NothingInIt);
        };
        // The library's own message is left out,
        // because it could repeat a part of the key.
        let Ok(identity) = age::pq::Identity::from_str(line) else {
            return Err(KeyProblem::NotAKey);
        };
        return Ok(TheKey {
            identity,
        });
    }

    /// What:
    /// The text for the key file:
    /// a comment with the public half,
    /// then the key.
    /// Why:
    /// It looks like the files of the `age` program,
    /// so that program can use it without changes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// toText(): string
    /// ```
    pub fn to_text(&self) -> Zeroizing<String> {
        let public_half: String = self.identity.to_public().to_string();
        let whole: age::secrecy::SecretString = self.identity.to_string();
        return Zeroizing::new(format!(
            "# public key: {public_half}\n{}\n",
            whole.expose_secret()
        ));
    }

    /// What:
    /// Makes a key for another purpose out of this one.
    /// The same purpose always gives the same key.
    /// Why:
    /// The service needs a second key,
    /// and there is still only one to keep and to back up.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// makeAnother(purpose: string) { return createHmac('sha256', this.#identity).update(purpose).digest(); }
    /// ```
    pub fn make_another(
        &self,
        purpose: &str,
    ) -> Zeroizing<Vec<u8>> {
        let whole: age::secrecy::SecretString = self.identity.to_string();
        let mut other: Hmac<Sha256> =
            Hmac::<Sha256>::new_from_slice(whole.expose_secret().as_bytes())
                .expect("this method takes keys of any length");
        other.update(purpose.as_bytes());
        return Zeroizing::new(other.finalize().into_bytes().to_vec());
    }

    /// What:
    /// Gives the public half.
    /// Why:
    /// Code that writes secrets is handed only this.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// forWriting(): KeyForWriting
    /// ```
    pub fn for_writing(&self) -> KeyForWriting {
        return self.for_writing_as(MasterKeyName::this_computer());
    }

    /// What:
    /// The half that can only lock,
    /// with the name of the master key.
    /// Why:
    /// The name becomes a part of the file name of a secret.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// forWritingAs(master: MasterKeyName): KeyForWriting
    /// ```
    pub fn for_writing_as(
        &self,
        master: MasterKeyName,
    ) -> KeyForWriting {
        return KeyForWriting {
            master,
            recipient: self.identity.to_public(),
        };
    }

    /// What:
    /// Opens the contents of one encrypted file.
    /// `&[u8]` is a borrowed run of bytes,
    /// and `Vec<u8>` a list of bytes that belongs to whoever holds it.
    /// Why:
    /// A secret can be any bytes and not only text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// open(encrypted: Uint8Array): Uint8Array // throws OpeningProblem
    /// ```
    pub fn open(
        &self,
        encrypted: &[u8],
    ) -> Result<Zeroizing<Vec<u8>>, OpeningProblem> {
        return match age::decrypt(&self.identity, encrypted) {
            Ok(value) => Ok(Zeroizing::new(value)),
            Err(age::DecryptError::NoMatchingKeys) => Err(OpeningProblem::OtherKey),
            Err(problem) => Err(OpeningProblem::Damaged(problem.to_string())),
        };
    }
}

/// What:
/// The one thing the public half can do.
/// Why:
/// There is no function here that opens anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KeyForWriting = { lock };
/// ```
impl KeyForWriting {
    /// What:
    /// Encrypts a value,
    /// so that only the whole key opens it again.
    /// Why:
    /// The result is what goes into the file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lock(value: Uint8Array): Uint8Array
    /// ```
    pub fn lock(
        &self,
        value: &[u8],
    ) -> Result<Vec<u8>, age::EncryptError> {
        return age::encrypt(&self.recipient, value);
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
/// // the_key.unit.test.ts
/// ```
#[cfg(test)]
#[path = "the_key_tests.rs"]
mod tests;
