//! Root-level folder labels shared by the folder picker and Search.
//!
//! What:
//! `letter_key` buckets a root-level track by its first ASCII letter or the `#` catch-all,
//! and `root_level_folder_label` returns the displayed label of that bucket.
//! Why:
//! the folder picker and Search name the virtual folder of a loose track the same way,
//! so both call these functions instead of keeping separate copies.

/// What:
///      `const LETTER_GROUP: u8 = 1;`.
///  Sort-group tag for the A-Z letter pages.
/// Why:
///       Letter pages sort after folder pages,
///  before the catch-all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LETTER_GROUP = 1;
/// ```
const LETTER_GROUP: u8 = 1;

/// What:
///      `const CATCH_ALL_GROUP: u8 = 2;`.
///  Sort-group tag for the `#` page.
/// Why:
///       The catch-all sorts last,
///  after every A-Z letter page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CATCH_ALL_GROUP = 2;
/// ```
const CATCH_ALL_GROUP: u8 = 2;

/// What:
///      `const CATCH_ALL_LABEL: &str = "#";`.
///  The label of the catch-all page.
/// Why:
///       One spot defines the catch-all caption,
///  shared by the key and any test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CATCH_ALL_LABEL = "#";
/// ```
const CATCH_ALL_LABEL: &str = "#";

/// What:
///      `pub fn letter_key(name: &str) -> (u8, String)`.
///  The page key for a root-level track (one with no folder):
///  a `(group, label)` pair using the first letter.
/// Why:
///       Fixed A-Z buckets plus a `#` catch-all,
///  so a flat folder is browsable by first letter without exploding into one page per distinct character.
///  The folder picker and Search both call it so their labels cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function letterKey(name: string): [number, string] { ... }
/// ```
pub fn letter_key(name: &str) -> (u8, String) {
    // What:     `match name.chars().next() { ... }`. `name.chars()` iterates the string's
    //           Unicode characters; `.next()` pulls the first as `Option<char>` (`Some(c)`
    //           or `None` for an empty string).
    // Why:      The first character decides the letter bucket.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const c = [...name][0]; // may be undefined
    // ```
    match name.chars().next() {
        // What:     `Some(c) if c.is_ascii_alphabetic() => (LETTER_GROUP, c.to_ascii_uppercase().to_string())`.
        //           A match arm with a GUARD (`if ...`): taken only when the first char is
        //           one of the 26 English letters a-z/A-Z. `c.to_ascii_uppercase()` returns
        //           the uppercase `char` (identity for A-Z); `.to_string()` makes an owned
        //           one-character `String`.
        // Why:      Case-fold so `a` and `A` share the `A` page; non-letters fall through
        //           to the catch-all arm below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (/[a-z]/i.test(c)) return [LETTER_GROUP, c.toUpperCase()];
        // ```
        Some(c) if c.is_ascii_alphabetic() => {
            return (LETTER_GROUP, c.to_ascii_uppercase().to_string());
        }
        // What:     `_ => (CATCH_ALL_GROUP, CATCH_ALL_LABEL.to_string())`. The wildcard `_`
        //           matches everything else: a digit, symbol, CJK or accented/non-English
        //           letter, or an empty name. `.to_string()` copies the `&str` constant
        //           into an owned `String`.
        // Why:      Everything that is not a plain English letter lands on `#`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [CATCH_ALL_GROUP, CATCH_ALL_LABEL];
        // ```
        _ => return (CATCH_ALL_GROUP, CATCH_ALL_LABEL.to_string()),
    }
}

/// What:
///      `pub fn root_level_folder_label(display_name: &str) -> String`.
///  The name of the virtual folder that a root-level track sits in:
/// its first letter in upper case for an ASCII letter,
/// otherwise `#`.
/// Why:
///       The picker lists loose files in virtual folders named by their rail letter.
/// Search names the folder of a loose track result the same way,
/// so opening it selects the page that shows it (the polish review finding LS1:
/// Search said `Unfiled` while the picker said `A`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rootLevelFolderLabel = (name: string) => /^[a-z]/i.test(name) ? name[0].toUpperCase() : "#";
/// ```
pub fn root_level_folder_label(display_name: &str) -> String {
    return letter_key(display_name).1;
}
