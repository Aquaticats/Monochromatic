//! What:
//!     Windows paths held as text,
//!     comparing without regard to letter case.
//! Why:
//!     The rule logic runs on Linux in tests,
//!     and Windows treats paths such as `C:\Games` and `c:\games` as the same folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class WindowsPath {
//!   constructor(readonly text: string) {}
//! }
//! ```

/// What:
///     `serde::{ Deserialize, Serialize }` are the traits that turn `WindowsPath` into its
///     stored text and build it back;
///     `#[serde(transparent)]` keeps the JSON a bare string.
/// Why:
///     The stored rules file is JSON,
///     and every path in it is a `WindowsPath` written as the path text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.stringify` and `JSON.parse` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// What:
///     `std::fmt::{ Display, Formatter }` is Rust's trait for writing a value as text
///     and the buffer it writes into.
///     Its sibling `Debug` is for developers and prints escaped text.
/// Why:
///     A path is shown to people in messages and logs.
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
///     `std::hash::{ Hash, Hasher }` is the trait that lets a value be a key in a hash map
///     and the object that receives the value's numbers.
/// Why:
///     Two paths equal without regard to case must also give the same hash,
///     so a map keyed by a path finds the same entry through either spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Map` hashes keys itself.
/// ```
use std::hash::{
    Hash,
    Hasher,
};

/// What:
///     `WindowsPath` is one Windows path stored as its original text.
///     Its sibling `String` is the bare owned text,
///     and `&str` only borrows text and could not outlive the caller.
/// Why:
///     Comparing paths without regard to letter case needs a type whose equality and hash both ignore case,
///     while the original spelling is kept for display.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WindowsPath {
///   #text: string;
///   constructor(text: string) { this.#text = text; }
/// }
/// ```
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(transparent)]
pub struct WindowsPath(
    /// The original text as it was given.
    String,
);

/// The comparison and display operations of a Windows path.
impl WindowsPath {
    /// What:
    ///     `WindowsPath::new` wraps one path text without changing it.
    ///     `&str` borrows the caller's text,
    ///     where `String` would own a fresh copy.
    /// Why:
    ///     Callers build a path from a typed command,
    ///     a stored file or a refusal record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static from(text: string): WindowsPath
    /// ```
    pub fn new(text: &str) -> Self {
        // `Self(...)` builds the single-field wrapper; `.to_string()` copies borrowed text into OWNED text
        // because the path must outlive the caller's slice.
        return Self(text.to_string());
    }

    /// What:
    ///     `as_str` lends the original text without copying it.
    /// Why:
    ///     Callers show the path in a message or write it to Windows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// toString(): string
    /// ```
    pub fn as_str(&self) -> &str {
        // `&self.0` borrows the inner text read-only.
        return &self.0;
    }

    /// What:
    ///     `file_name` returns the last non-empty part of the path.
    ///     `Option<&str>` is either borrowed text or nothing;
    ///     its siblings are `Result<&str, Error>` for a described failure and `&str` for a value always present.
    /// Why:
    ///     An update keeps the same file name while version folders may change.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fileName(): string | undefined
    /// ```
    pub fn file_name(&self) -> Option<&str> {
        // `.split(['\\', '/'])` breaks the text at either Windows separator.
        // `Option<&str>` starts empty with `None`; each non-empty piece replaces the last one,
        // which drops empty pieces from doubled or trailing separators without a closure.
        let mut last_part: Option<&str> = None;
        for part in self.0.split(['\\', '/']) {
            if !part.is_empty() {
                // `Some(part)` wraps the borrowed piece as the current last part.
                last_part = Some(part);
            }
        }
        return last_part;
    }

    /// What:
    ///     `is_in_folder` says whether this file sits anywhere under `folder`.
    /// Why:
    ///     `C:\Games2\a.exe` must not count as inside `C:\Games`,
    ///     so whole path parts are compared rather than string prefixes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isInFolder(folder: WindowsPath): boolean
    /// ```
    pub fn is_in_folder(
        &self,
        folder: &WindowsPath,
    ) -> bool {
        // `mut` because `next()` moves this reading position forward.
        let mut own_parts = self.parts();
        let mut folder_has_a_part: bool = false;
        for folder_part in folder.parts() {
            folder_has_a_part = true;
            // `let ... else` leaves when this path has fewer parts than the folder.
            let Some(own_part) = own_parts.next() else {
                return false;
            };
            if !same_part(own_part, folder_part) {
                return false;
            }
        }
        // What is in the folder has at least one more part than the folder.
        return folder_has_a_part && own_parts.next().is_some();
    }

    /// What:
    ///     `parts` walks over the names between the separators,
    ///     from either end,
    ///     without copying them.
    ///     `impl DoubleEndedIterator` is some type that gives one name after another
    ///     and can start at the end too.
    /// Why:
    ///     The service compares paths thousands of times for one stopped connection,
    ///     and a new text for every name made that take seconds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// *parts(): Generator<string>
    /// ```
    fn parts(&self) -> impl DoubleEndedIterator<Item = &str> {
        return self
            .0
            .split(['\\', '/'])
            .filter(|part| return !part.is_empty());
    }

    /// What:
    ///     `compared_segments` breaks the path into non-empty parts,
    ///     each in lowercase.
    ///     `Vec<String>` is a growable owned list,
    ///     where `&[String]` would borrow and `[String; N]` has a fixed length.
    /// Why:
    ///     Every path comparison works on whole parts and ignores letter case.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// comparedSegments(): string[]
    /// ```
    pub(crate) fn compared_segments(&self) -> Vec<String> {
        // An owned list starts empty; `Vec::new()` is its constructor.
        let mut segments: Vec<String> = Vec::new();
        for part in self.parts() {
            // `.collect()` puts the single letters together into one new String.
            segments.push(compared_letters(part).collect());
        }
        return segments;
    }

    /// What:
    ///     `comparison_key` joins the lowercase parts back into one text key.
    ///     `String` is owned text,
    ///     where `&str` would borrow from a temporary list.
    /// Why:
    ///     Equality,
    ///     ordering and hashing can share one canonical spelling.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// comparisonKey(): string { return this.comparedSegments().join('\\'); }
    /// ```
    pub(crate) fn comparison_key(&self) -> String {
        // `.join("\\")` makes one string with a backslash between parts.
        return self.compared_segments().join("\\");
    }

    /// The part count used to choose the deepest folder rule.
    pub(crate) fn part_count(&self) -> usize {
        // `count()` walks to the end and gives a `usize`,
        // the type of every length,
        // not `u32` or `i64`.
        return self.parts().count();
    }
}

/// What:
///     `compared_letters` gives the letters of one name in the form in which names are compared:
///     small,
///     and the Greek `ς` at the end of a word as the `σ` it is.
///     `impl Iterator<Item = char>` is some type that gives one letter after another.
/// Why:
///     Windows takes `Σ`,
///     `σ` and `ς` for the same letter in a file name.
///     Equality,
///     order and hashing all use this,
///     so they never disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function* comparedLetters(part: string): Generator<string>
/// ```
fn compared_letters(part: &str) -> impl Iterator<Item = char> {
    // `flat_map` because a few letters become two when they are made small.
    return part.chars().flat_map(char::to_lowercase).map(|letter| {
        return if letter == 'ς' { 'σ' } else { letter };
    });
}

/// What:
///     `same_part` says whether two names are the same for Windows.
/// Why:
///     Names of plain English letters,
///     nearly all there are,
///     are compared byte by byte,
///     which is much faster than letter by letter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function samePart(first: string, second: string): boolean
/// ```
fn same_part(
    first: &str,
    second: &str,
) -> bool {
    if first.is_ascii() && second.is_ascii() {
        return first.eq_ignore_ascii_case(second);
    }
    return compared_letters(first).eq(compared_letters(second));
}

/// Two paths are equal when every part matches without regard to letter case,
/// and either separator spelling is accepted.
impl PartialEq for WindowsPath {
    /// Compares name by name from the end,
    /// where two different programs mostly differ at once.
    fn eq(
        &self,
        other: &WindowsPath,
    ) -> bool {
        // `.rev()` walks from the last part to the first.
        let mut own_parts = self.parts().rev();
        let mut other_parts = other.parts().rev();
        loop {
            // `match` on a pair looks at both sides at the same time.
            match (own_parts.next(), other_parts.next()) {
                (None, None) => return true,
                (Some(own), Some(theirs)) if same_part(own, theirs) => {}
                _ => return false,
            }
        }
    }
}

/// Marks `WindowsPath` as totally equal for `==` and `Eq`.
impl Eq for WindowsPath {}

/// Paths order by their canonical lowercase key,
/// so sets and maps are deterministic.
impl PartialOrd for WindowsPath {
    /// Hands ordering to the canonical key.
    fn partial_cmp(
        &self,
        other: &WindowsPath,
    ) -> Option<std::cmp::Ordering> {
        // `Some(...)` wraps the ordering when two keys compare; `None` is unused here because paths always order.
        // Its sibling `Err(...)` carries a described failure.
        return Some(self.cmp(other));
    }
}

/// Paths have one total order,
/// which lets them be sorted and used as map keys.
impl Ord for WindowsPath {
    /// Compares the canonical lowercase keys.
    fn cmp(
        &self,
        other: &WindowsPath,
    ) -> std::cmp::Ordering {
        // `.cmp` returns `Ordering`, a three-case value: less, equal or greater.
        return self.comparison_key().cmp(&other.comparison_key());
    }
}

/// Equal paths must hash alike,
/// so hashing uses the same canonical key.
impl Hash for WindowsPath {
    /// Feeds the canonical lowercase key into the hasher.
    fn hash<H: Hasher>(
        &self,
        state: &mut H,
    ) {
        // `&mut` lends the hasher for writing; `Hash::hash` changes its running number.
        self.comparison_key().hash(state);
    }
}

/// Shows the path in the spelling the caller gave.
impl Display for WindowsPath {
    /// Writes the original text as it is.
    fn fmt(
        &self,
        output: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        // `&self.0` lends the inner owned text.
        return output.write_str(&self.0);
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "windows_path_tests.rs"]
mod tests;
