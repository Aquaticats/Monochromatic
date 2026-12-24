//! What:
//!     The text of a filesystem identity,
//!     such as `fs-uuid_1bb3d23e-ec16`:
//!     the mechanism that supplied it,
//!     an underscore and the value.
//! Why:
//!     The text goes into keys that use a colon as separator and into file names,
//!     so it may hold only a few safe characters.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type FsId = string & { readonly __brand: 'FsId' };
//! ```

/// What:
///     `Display` is the trait (an interface a type implements) behind printing a value with `{}`.
///     `Formatter` is the output it writes to.
///     Its sibling `Debug`,
///     printed with `{:?}`,
///     is for developers and can be derived.
/// Why:
///     An identity and its error are both shown to people and written into keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a class defines `toString()`.
/// ```
use std::fmt::{
    Display,
    Formatter,
};
/// What:
///     `FromStr` is the trait behind `text.parse::<FsId>()`.
/// Why:
///     It is the usual Rust way to check text and get the typed value or an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `static parse(text: string): FsId`.
/// ```
use std::str::FromStr;

/// What:
///     The most characters a value may have.
///     `usize` is the whole-number type for sizes and positions;
///     siblings such as `u32` and `u64` would need a cast beside `len()`.
/// Why:
///     Output that is not an identifier at all must not become a key of any length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_VALUE_LENGTH = 512;
/// ```
const MAX_VALUE_LENGTH: usize = 512;

/// What:
///     The mechanism that supplied an identity.
///     The `derive` line writes the usual methods:
///     copying,
///     printing for developers and comparing.
/// Why:
///     Two mechanisms can give the same value for different volumes,
///     so the mechanism is part of the identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FsIdSource = 'fs-uuid' | 'volume-uuid' | 'volume-serial' | 'zfs-fsid' | 'f-fsid' | 'device-number';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FsIdSource {
    /// The UUID Linux `findmnt` prints for a filesystem.
    FsUuid,
    /// The Volume UUID macOS `diskutil` prints.
    VolumeUuid,
    /// The serial number Windows gives a volume when it is formatted.
    VolumeSerial,
    /// The number ZFS stores on a dataset when it creates it,
    /// which the Linux kernel reports as `f_fsid`.
    ZfsFsid,
    /// The `f_fsid` number the Linux kernel gives a filesystem.
    FFsid,
    /// The number the running system gives the device a file is on.
    DeviceNumber,
}

/// Everything a caller can ask of a mechanism.
impl FsIdSource {
    /// What:
    ///     Every mechanism,
    ///     as a fixed-length array (`[T; 6]`,
    ///     where `Vec<T>` would be the growing list).
    /// Why:
    ///     Reading an identity back tries each name in turn.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static readonly ALL = ['fs-uuid', 'volume-uuid', 'volume-serial', 'zfs-fsid', 'f-fsid', 'device-number'] as const;
    /// ```
    pub const ALL: [FsIdSource; 6] = [
        FsIdSource::FsUuid,
        FsIdSource::VolumeUuid,
        FsIdSource::VolumeSerial,
        FsIdSource::ZfsFsid,
        FsIdSource::FFsid,
        FsIdSource::DeviceNumber,
    ];

    /// What:
    ///     The name an identity starts with.
    ///     `&'static str` is text built into the program,
    ///     where `String` would be a fresh copy on every call.
    /// Why:
    ///     These names are also what the TypeScript package writes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get name(): string
    /// ```
    pub fn name(self) -> &'static str {
        // `match` picks the arm of the variant; the compiler refuses a missing one, like an exhaustive `switch`.
        match self {
            FsIdSource::FsUuid => return "fs-uuid",
            FsIdSource::VolumeUuid => return "volume-uuid",
            FsIdSource::VolumeSerial => return "volume-serial",
            FsIdSource::ZfsFsid => return "zfs-fsid",
            FsIdSource::FFsid => return "f-fsid",
            FsIdSource::DeviceNumber => return "device-number",
        }
    }

    /// What:
    ///     Whether the value is stored on the volume itself.
    /// Why:
    ///     The others are given out by the running system and may change at the next start.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get isStable(): boolean
    /// ```
    pub fn is_stable(self) -> bool {
        match self {
            FsIdSource::FsUuid
            | FsIdSource::VolumeUuid
            | FsIdSource::VolumeSerial
            | FsIdSource::ZfsFsid => return true,
            FsIdSource::FFsid | FsIdSource::DeviceNumber => return false,
        }
    }
}

/// What:
///     The error for text that cannot be an identity,
///     holding that text.
///     `String` is owned text;
///     its sibling `&str` only borrows it and could not outlive the input.
/// Why:
///     The message has to show what was refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class InvalidFsId extends Error { constructor(readonly text: string) { ... } }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InvalidFsId {
    /// The refused text.
    text: String,
}

/// The message of the error.
impl Display for InvalidFsId {
    /// What:
    ///     Writes the message into `output`,
    ///     which `&mut` lends for changing.
    ///     `{:?}` prints the text in quotes with line breaks escaped.
    /// Why:
    ///     Refused text is often empty or several lines long,
    ///     which would be invisible or break a log line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// toString() { return `${JSON.stringify(this.text)} cannot name a filesystem`; }
    /// ```
    fn fmt(
        &self,
        output: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        return write!(output, "{:?} cannot name a filesystem", self.text);
    }
}

/// Marks the type as an error,
/// so `?` can turn it into a caller's error type.
impl std::error::Error for InvalidFsId {}

/// What:
///     A checked identity.
///     The text inside is private,
///     so the functions of this file are the only way to make one.
/// Why:
///     Holding an `FsId` proves that the text was checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FsId = string & { readonly __brand: 'FsId' };
/// ```
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct FsId(
    /// The checked text.
    String,
);

/// Making an identity and reading its text.
impl FsId {
    /// What:
    ///     Builds an identity from what a mechanism printed,
    ///     without the spaces around it and in lowercase.
    ///     `Result<FsId, InvalidFsId>` is either the value or the error;
    ///     Rust has no `throw`.
    /// Why:
    ///     Programs differ in letter case and end with a line break.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static fromOutput(source: FsIdSource, output: string): FsId // throws InvalidFsId
    /// ```
    pub(crate) fn from_output(
        source: FsIdSource,
        output: &str,
    ) -> Result<FsId, InvalidFsId> {
        let value: String = output.trim_matches(is_space).to_lowercase();
        if !is_safe_value(&value) {
            // `Err(...)` is the failure side of `Result`, in place of `throw`.
            return Err(InvalidFsId {
                text: value,
            });
        }
        // `Ok(...)` is the success side.
        return Ok(FsId(format!("{}_{value}", source.name())));
    }

    /// What:
    ///     The mechanism the text starts with.
    ///     `into_iter().find` is `Array.find`;
    ///     it gives `Option`,
    ///     a value or nothing.
    /// Why:
    ///     Looking a volume up goes by the mechanism that named it.
    ///     The fallback is never met,
    ///     because only checked text is ever inside;
    ///     it names the one mechanism that is refused for not lasting.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get source(): FsIdSource
    /// ```
    pub fn source(&self) -> FsIdSource {
        // `split_once` cuts at the first underscore, which no mechanism name holds.
        // `.map` changes a present value; `and_then` may also drop it.
        return self
            .0
            .split_once('_')
            .and_then(|(name, _)| {
                return FsIdSource::ALL
                    .into_iter()
                    .find(|source| return source.name() == name);
            })
            .unwrap_or(FsIdSource::DeviceNumber);
    }

    /// What:
    ///     Lends the text without copying it.
    /// Why:
    ///     Callers compare it and write it into keys.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// id as string
    /// ```
    pub fn as_str(&self) -> &str {
        return &self.0;
    }
}

/// Printing an identity with `{}`.
impl Display for FsId {
    /// Writes the text as it is.
    fn fmt(
        &self,
        output: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        return output.write_str(&self.0);
    }
}

/// Reading an identity back from stored text.
impl FromStr for FsId {
    /// The error type `parse` gives.
    type Err = InvalidFsId;

    /// What:
    ///     Accepts exactly the text an identity prints,
    ///     and changes nothing about it.
    /// Why:
    ///     A stored key in another letter case was not written by this package.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function assertFsId(value: string): asserts value is FsId
    /// ```
    fn from_str(text: &str) -> Result<FsId, InvalidFsId> {
        // `split_once` cuts at the first underscore, which no mechanism name and no safe value holds.
        // `if let Some(...)` runs the block only when there was one.
        // `.map(FsIdSource::name)` makes the list of the five names.
        if let Some((name, value)) = text.split_once('_')
            && FsIdSource::ALL.map(FsIdSource::name).contains(&name)
            && is_safe_value(value)
        {
            return Ok(FsId(text.to_string()));
        }
        return Err(InvalidFsId {
            text: text.to_string(),
        });
    }
}

/// What:
///     Whether a character counts as space around a value.
///     Rust's own list has U+0085,
///     an old line break,
///     where the JavaScript list has U+FEFF,
///     the byte order mark some Windows programs print first.
/// Why:
///     The TypeScript package trims with the JavaScript list,
///     and both must accept the same output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isSpace = (character: string) => character.trim() === '';
/// ```
fn is_space(character: char) -> bool {
    return character == '\u{feff}' || (character.is_whitespace() && character != '\u{85}');
}

/// What:
///     Whether a value holds one to 512 lowercase ASCII letters,
///     digits,
///     dots and hyphens,
///     and is not a lone hyphen.
/// Why:
///     Programs print a lone hyphen for "none".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isSafeValue = (value: string) => value !== '-' && /^[a-z0-9.-]{1,512}$/.test(value);
/// ```
fn is_safe_value(value: &str) -> bool {
    return !value.is_empty()
        && value.len() <= MAX_VALUE_LENGTH
        && value != "-"
        && value.chars().all(is_safe_character);
}

/// What:
///     Whether a character may stand in a value.
///     `matches!` is true when it fits one of the patterns,
///     and `'a'..='z'` is a range with both ends.
/// Why:
///     These are safe in a key with colons,
///     in a file name and in a shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isSafeCharacter = (character: string) => /^[a-z0-9.-]$/.test(character);
/// ```
fn is_safe_character(character: char) -> bool {
    return matches!(character, 'a'..='z' | '0'..='9' | '.' | '-');
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "identity_text_tests.rs"]
mod tests;
