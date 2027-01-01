//! What:
//! Reads `NAME=value` and says which names a shell accepts.
//! Why:
//! Conditions and changes both look at the variables typed in front of a command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function parseAssignment(shell: Shell, raw: string): [name: string, value: string] | undefined;
//! function isVariableName(name: string): boolean;
//! ```

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh,
/// fish or pwsh.
/// Why:
/// The value after `=` is quoted by the rules of the shell it was typed in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from './shell_names.ts';
/// ```
use crate::reading_shell_text::shell_names::Shell;

/// What:
/// A function that turns a typed word into the value the shell passes on.
/// Why:
/// The value is wanted as a program would get it,
/// without the quotes typed around it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { decodeShellWord } from './reading_a_quoted_word.ts';
/// ```
use crate::reading_shell_text::reading_a_quoted_word::decode_shell_word;

/// What:
/// Reads `NAME=value` from one shell word,
/// returning the name and the value the shell would pass.
/// Why:
/// A typed variable keeps its typed text,
/// and a condition compares against its value rather than its quoting.
pub fn parse_assignment(
    shell: Shell,
    raw: &str,
) -> Option<(String, String)> {
    // PowerShell puts an `env` argument for one variable in quotes,
    // so the word is read before its `=` is looked for.
    if shell == Shell::Pwsh {
        let decoded: String = decode_shell_word(shell, raw);
        let equals: usize = decoded.find('=')?;
        let name: &str = &decoded[..equals];
        if !is_variable_name(name) {
            return None;
        }
        return Some((name.to_string(), decoded[equals + 1..].to_string()));
    }
    // What:
    // `find` gives the position of the first `=`.
    // The `?` ends this function with `None` when there is none.
    // Why:
    // A word without `=` is no assignment,
    // and that answer is all the caller needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const equals = raw.indexOf('=');
    // if (equals === -1) return undefined;
    // ```
    let equals: usize = raw.find('=')?;
    // What:
    // `&raw[..equals]` lends the text before that position.
    // Why:
    // It is only looked at for now,
    // so nothing is copied.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = raw.slice(0, equals);
    // ```
    let name: &str = &raw[..equals];
    // `--color=auto` has an `=` as well,
    // but no shell takes `--color` for a variable.
    if !is_variable_name(name) {
        return None;
    }
    let value: String = decode_shell_word(shell, &raw[equals + 1..]);
    // What:
    // Values in round brackets are given back together,
    // and `to_string` copies the lent name.
    // Why:
    // The pair is kept after the typed line is gone,
    // so it has to own both texts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [name, value];
    // ```
    return Some((name.to_string(), value));
}

/// What:
/// Whether a name may be an environment variable name.
/// Why:
/// Shells accept only letters,
/// digits and underscores,
/// starting with a letter or underscore.
pub fn is_variable_name(name: &str) -> bool {
    // What:
    // `chars()` hands out the characters one after another,
    // and `next()` takes the first.
    // Why:
    // The first character follows a stricter rule than the rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [first, ...characters] = name;
    // ```
    let mut characters = name.chars();
    // An empty name is no name.
    let Some(first) = characters.next() else {
        return false;
    };
    // A digit may stand anywhere but at the start.
    if !(first.is_ascii_alphabetic() || first == '_') {
        return false;
    }
    return characters
        // What:
        // `|character| ...` is a small function without a name,
        // like an arrow function.
        // Why:
        // What `next()` did not take yet is checked here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return characters.every((character) => /[A-Za-z0-9_]/.test(character));
        // ```
        .all(|character| return character.is_ascii_alphanumeric() || character == '_');
}
