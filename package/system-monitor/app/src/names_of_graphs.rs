//! What:
//!     How the names of copies and of merged graphs are made and read:
//!     `processor#2` and `merged/1`.
//! Why:
//!     Every other graph has the name the readings give it.
//!     These two kinds exist because a person made them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const isMerged = (name: string): boolean => name.startsWith('merged/');
//! export const nextCopy = ({ original, used }: Args): string => ...;
//! ```

/// All lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type KnownLines } from './known_lines.ts';
/// ```
use crate::known_lines::KnownLines;
/// What:
///     `HashSet` holds each value once,
///     like a `Set`.
/// Why:
///     A new name is one that nothing has yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Set<string>()`.
/// ```
use std::collections::HashSet;

/// How the name of every merged graph begins.
pub const MERGED: &str = "merged/";

/// What stands between the name of a graph and the number of its copy.
const COPY: char = '#';

/// The number of the first copy:
/// the original counts as number 1.
const FIRST_COPY: u32 = 2;

/// Whether this is the name of a merged graph.
pub fn is_merged(name: &str) -> bool {
    return name.starts_with(MERGED);
}

/// What:
///     The name of the original and the number of the copy,
///     or `None` for a name that is not written like that of a copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const originalAndNumber = (name: string): [string, number] | undefined => ...;
/// ```
pub fn original_and_number(name: &str) -> Option<(&str, u32)> {
    // `rsplit_once` cuts at the last `#`, and `?` ends the function with `None` when there is none.
    let (original, digits) = name.rsplit_once(COPY)?;
    // `ok` turns the error for text that is no number into `None`.
    let number: u32 = digits.parse().ok()?;
    // `#02` and `#2` would be two names for one copy.
    if original.is_empty() || number < FIRST_COPY || number.to_string() != digits {
        return None;
    }
    return Some((original, number));
}

/// What:
///     The name of the graph that this one is a copy of,
///     or its own name when it is none.
/// Why:
///     A folder can be called `backup#2`,
///     so a name the readings know is never taken for a copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const originalOf = ({ name, known }: Args): string => ...;
/// ```
pub fn original_of<'a>(
    name: &'a str,
    known: &KnownLines,
) -> &'a str {
    if known.get(name).is_some() || known.count_in(name) > 0 {
        return name;
    }
    return match original_and_number(name) {
        Some((original, _number)) => original,
        None => name,
    };
}

/// What:
///     The first name for a copy that nothing has yet.
///     It is used from now on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nextCopy = ({ original, used }: Args): string => ...;
/// ```
pub fn next_copy(
    original: &str,
    used: &mut HashSet<String>,
) -> String {
    let mut number: u32 = FIRST_COPY;
    // `insert` says whether the name is new.
    while !used.insert(format!("{original}{COPY}{number}")) {
        number += 1;
    }
    return format!("{original}{COPY}{number}");
}

/// The first name for a merged graph that nothing has yet.
/// It is used from now on.
pub fn next_merged(used: &mut HashSet<String>) -> String {
    let mut number: u32 = 1;
    while !used.insert(format!("{MERGED}{number}")) {
        number += 1;
    }
    return format!("{MERGED}{number}");
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "names_of_graphs_tests.rs"]
mod tests;
