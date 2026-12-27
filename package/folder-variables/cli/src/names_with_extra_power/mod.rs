//! What:
//! Names whose values can run code or lead a connection somewhere else.
//! Why:
//! A downloaded project must not open either door through a wildcard,
//! while a person who wants it can still allow one name letter by letter.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { NAMES_THAT_RUN_CODE } from './names_that_run_code';
//! import { NAMES_THAT_LEAD_CONNECTIONS } from './names_that_lead_connections';
//! ```

/// Import the whole-text pattern type.
/// What:
/// `Pattern` is a regex that must fit a whole name.
/// Why:
/// The check asks whether the name was written as one literal text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Pattern } from '@monochromatic-dev/pattern-for-the-whole-text-core-rust';
/// ```
use monochromatic_pattern_for_the_whole_text::patterns_for_the_whole_text::Pattern;

/// Names that make a program run other code.
pub mod names_that_run_code;

/// Names that make a language runtime load or run code.
pub mod names_that_run_code_in_languages;

/// More names that make a tool run other code.
pub mod names_that_run_code_by_tools;

/// Names that lead a connection somewhere else.
pub mod names_that_lead_connections;

/// What a sensitive name does.
/// Why:
/// The message says which door a wildcard would open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Door = 'code' | 'connection';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Door {
    /// The value can make a program load code that runs.
    Code,
    /// The value can send a connection to another place.
    Connection,
}

/// What:
/// One variable name,
/// or a family of names,
/// with what it does.
/// Why:
/// The list carries its own explanation beside each entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListedName = { shape: 'exact' | 'prefix' | 'suffix'; text: string; what: string; door: Door };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct ListedName {
    /// How the name is matched:
    /// exact,
    /// or a prefix or suffix.
    pub shape: Shape,
    /// The name or its fixed part.
    pub text: &'static str,
    /// What the variable does,
    /// in plain words.
    pub what: &'static str,
    /// Which door it opens.
    pub door: Door,
}

/// How a listed name matches a variable name.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Shape {
    /// The whole name is exactly this text.
    Exact,
    /// The name begins with this text.
    Prefix,
    /// The name ends with this text.
    Suffix,
}

/// What:
/// Finds what a name does when it is one of the sensitive names.
/// Why:
/// A sensitive name must be written letter by letter,
/// and the message says why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatItIs(name: string): { door: Door; what: string } | undefined
/// ```
pub fn what_it_is(name: &str) -> Option<(Door, &'static str)> {
    for listed in names_that_run_code::LISTED {
        if fits(listed, name) {
            return Some((Door::Code, listed.what));
        }
    }
    for listed in names_that_run_code_in_languages::LISTED {
        if fits(listed, name) {
            return Some((Door::Code, listed.what));
        }
    }
    for listed in names_that_run_code_by_tools::LISTED {
        if fits(listed, name) {
            return Some((Door::Code, listed.what));
        }
    }
    for listed in names_that_lead_connections::LISTED {
        if fits(listed, name) {
            return Some((Door::Connection, listed.what));
        }
    }
    return None;
}

/// What:
/// Whether a listed entry covers a name.
/// Why:
/// The three shapes are checked in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fits = (listed: ListedName, name: string) =>
///   listed.shape === 'exact' ? name === listed.text : listed.shape === 'prefix' ? name.startsWith(listed.text) : name.endsWith(listed.text);
/// ```
fn fits(
    listed: &ListedName,
    name: &str,
) -> bool {
    return match listed.shape {
        Shape::Exact => name == listed.text,
        Shape::Prefix => name.starts_with(listed.text),
        Shape::Suffix => name.ends_with(listed.text),
    };
}

/// What:
/// Whether a name pattern names one sensitive variable letter by letter.
/// Why:
/// `.*` and `LD_.*` must not open a sensitive door,
/// while the exact text `LD_PRELOAD` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namesItLetterByLetter = (pattern: Pattern, name: string) => pattern.literalText() === name;
/// ```
pub fn names_it_letter_by_letter(
    pattern: &Pattern,
    name: &str,
) -> bool {
    return pattern.literal_text().as_deref() == Some(name);
}

/// What:
/// Whether a variable name is a shell variable name that can be set.
/// Why:
/// Only names of letters,
/// digits and underscores can be set as shell variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAShellName = (name: string) => /^[A-Za-z_][A-Za-z0-9_]*$/.test(name);
/// ```
pub fn is_a_shell_name(name: &str) -> bool {
    let mut characters = name.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == '_') {
        return false;
    }
    for character in characters {
        if !(character.is_ascii_alphanumeric() || character == '_') {
            return false;
        }
    }
    return true;
}

/// What:
/// Makes an exact entry.
/// Why:
/// The lists stay one entry per line and easy to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const exact = (text: string, what: string): ListedName => ({ shape: 'exact', text, what, door });
/// ```
pub const fn exact(
    text: &'static str,
    what: &'static str,
    door: Door,
) -> ListedName {
    return ListedName {
        shape: Shape::Exact,
        text,
        what,
        door,
    };
}

/// What:
/// Makes an entry for a family of names that begins with one text.
/// Why:
/// A registry or endpoint family has a suffix only the person knows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prefix = (text: string, what: string): ListedName => ({ shape: 'prefix', text, what, door });
/// ```
pub const fn prefix(
    text: &'static str,
    what: &'static str,
    door: Door,
) -> ListedName {
    return ListedName {
        shape: Shape::Prefix,
        text,
        what,
        door,
    };
}

/// What:
/// Makes an entry for names that end with one text.
/// Why:
/// Cloud SDKs share an ending for endpoint overrides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const suffix = (text: string, what: string): ListedName => ({ shape: 'suffix', text, what, door });
/// ```
pub const fn suffix(
    text: &'static str,
    what: &'static str,
    door: Door,
) -> ListedName {
    return ListedName {
        shape: Shape::Suffix,
        text,
        what,
        door,
    };
}
