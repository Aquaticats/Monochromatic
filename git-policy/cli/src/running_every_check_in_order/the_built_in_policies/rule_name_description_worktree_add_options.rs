//! What:
//!  One `git worktree add` region read into what it names and which tokens are its operands.
//! Why:
//!  The branch's name is an option's value and the worktree's name is an operand,
//!  so Git's own option grammar decides which token is which:
//!  a long option's value may follow after `=`,
//!  a bundled short word such as `-fb` takes the rest of the token or the next one,
//!  and `--` ends the options.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! readAdd({ region: ['-b', 'feat/x', '../x'] }); // { branch: 'feat/x', operands: ['../x'] }
//! ```

use crate::running_every_check_in_order::the_built_in_policies::rule_name_description_text::text_of;
use std::ffi::OsString;

/// What:
///  `const VALUE_LETTERS: &[u8] = b"bB"` are the short options of `git worktree add` that take a value:
///  `-b` names a new branch and `-B` creates or resets one.
///  `&[u8]` is borrowed bytes;
///  the sibling a reader might expect is `&[char]`,
///  which holds characters and not the bytes a command line comes in.
/// Why:
///  The reader below must not take such a value for an operand,
///  because the operand is the worktree's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VALUE_LETTERS = 'bB';
/// ```
const VALUE_LETTERS: &[u8] = b"bB";

/// What:
///  `const VALUE_NAMES: &[&[u8]] = &[b"orphan", b"reason"]` are the long options of `git worktree add` whose value
///  is the next token:
///  `--orphan <name>` and `--reason <string>`.
/// Why:
///  A value given as a separate word would otherwise read as the path,
///  and the policy would judge the reason text instead of the worktree's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VALUE_NAMES = ['orphan', 'reason'] as const;
/// ```
const VALUE_NAMES: &[&[u8]] = &[b"orphan", b"reason"];

/// What:
///  `const ORPHAN_NAME: &[u8] = b"orphan"` is the long option in `VALUE_NAMES` whose value is a new branch's name,
///  as against `--reason`,
///  whose value names nothing.
/// Why:
///  One reading collects both the operands and the branch,
///  and this says which value is the branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ORPHAN_NAME = 'orphan';
/// ```
const ORPHAN_NAME: &[u8] = b"orphan";

/// What:
///  `pub(crate)` `struct AddReading` is what one `git worktree add` region names:
///  its new branch,
///  when an option gives one,
///  and its operands.
///  A `struct` is a record with named fields;
///  `Option<String>` is "owned text or nothing" and `Vec<OsString>` an owned list of owned tokens.
/// Why:
///  One walk reads both,
///  and the value of `-b` is not an operand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AddReading = { branch: string | undefined; operands: OsString[] };
/// ```
pub(crate) struct AddReading {
    /// The new branch an option named,
    /// decoded.
    pub(crate) branch: Option<String>,
    /// The path and the optional commit-ish,
    /// in Git's order.
    pub(crate) operands: Vec<OsString>,
}

/// What:
///  `fn read_a_long_option({ long, tokens, reading })` records or skips one long option and its value.
///  `long` is the text after `--`;
///  `&mut AddReading` lends the record so this call can fill it.
/// Why:
///  `--orphan feat/x` names a branch and `--reason the reason text` names nothing,
///  and neither value is an operand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readALongOption({ long, tokens, reading }): void;
/// ```
pub(crate) fn read_a_long_option<'a>(
    long: &[u8],
    tokens: &mut std::slice::Iter<'a, OsString>,
    reading: &mut AddReading,
) {
    // What: `.position(|byte| ...)` answers the position of the first `=` in the option text, or nothing.
    // Why: A value written after `=` is part of the same token and needs no other token skipped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const equals = long.indexOf('=');
    // ```
    let mut equals: Option<usize> = None;
    for (at, byte) in long.iter().enumerate() {
        if *byte == b'=' {
            equals = Some(at);
            break;
        }
    }
    // What: `match equals { Some(at) => ..., None => ... }` splits the option name from an attached value.
    // Why: The name decides what the token is; the value decides whether a branch was named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = equals === undefined ? long : long.slice(0, equals);
    // const attached = equals === undefined ? undefined : long.slice(equals + 1);
    // ```
    let (name, attached): (&[u8], Option<&[u8]>) = match equals {
        Some(at) => (&long[..at], Some(&long[at + 1..])),
        None => (long, None),
    };
    // What: `.strip_prefix(b"no-")` answers the text without that prefix when it starts with it;
    // `.unwrap_or(name)` keeps the name as it is otherwise.
    // Why: `--no-orphan` is the negation of `--orphan`, and its own value is none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bare = name.startsWith('no-') ? name.slice(3) : name;
    // ```
    let bare: &[u8] = name.strip_prefix(b"no-").unwrap_or(name);
    if !VALUE_NAMES.contains(&bare) {
        return;
    }
    if name != bare {
        // A negated form takes no value.
        return;
    }
    // What: `if let Some(value) = attached` runs only when the value stood after `=`.
    // Why: That value needs no other token skipped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (attached !== undefined) { record(bare, attached); return; }
    // ```
    let value: &[u8] = match attached {
        Some(written_after_the_equals) => written_after_the_equals,
        None => {
            let Some(next) = tokens.next() else {
                return;
            };
            next.as_encoded_bytes()
        }
    };
    if bare == ORPHAN_NAME {
        reading.branch = text_of(value);
    }
}

/// What:
///  `fn read_short_options({ letters, tokens, reading })` skips one short word,
///  bundled or not,
///  and records the value of `-b` or `-B` when it carries one.
/// Why:
///  `-f`,
///  `-fb feat/x` and `-bfeat/x` are one option word to Git,
///  and only the value of `b` or `B` names a branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readShortOptions({ letters, tokens, reading }): void;
/// ```
pub(crate) fn read_short_options<'a>(
    letters: &[u8],
    tokens: &mut std::slice::Iter<'a, OsString>,
    reading: &mut AddReading,
) {
    // What: `.enumerate()` visits each letter of the bundled word with its position.
    // Why: A letter that takes a value ends the word, and its value is the rest of the token or the next one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [position, letter] of letters.entries()) { /* ... */ }
    // ```
    for (position, letter) in letters.iter().enumerate() {
        if !VALUE_LETTERS.contains(letter) {
            continue;
        }
        // What: `&letters[position + 1..]` borrows whatever follows the letter in the same token.
        // Why: `-bfeat/x` carries the name there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rest = letters.slice(position + 1);
        // ```
        let rest: &[u8] = &letters[position + 1..];
        if rest.is_empty() {
            let Some(next) = tokens.next() else {
                return;
            };
            reading.branch = text_of(next.as_encoded_bytes());
            return;
        }
        reading.branch = text_of(rest);
        return;
    }
}
