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
/// zsh or fish.
/// Why:
/// The value after `=` is quoted by the rules of the shell it was typed in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from './shell_names';
/// ```
use crate::reading_shell_text::shell_names::Shell;

/// What:
/// A function that turns a typed word into the value the shell passes on.
/// Why:
/// The value is wanted as a program would get it,
/// without the quotes typed around it.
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
    let equals: usize = raw.find('=')?;
    let name: &str = &raw[..equals];
    if !is_variable_name(name) {
        return None;
    }
    let value: String = decode_shell_word(shell, &raw[equals + 1..]);
    return Some((name.to_string(), value));
}

/// What:
/// Whether a name may be an environment variable name.
/// Why:
/// Shells accept only letters,
/// digits and underscores,
/// starting with a letter or underscore.
pub fn is_variable_name(name: &str) -> bool {
    let mut characters = name.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == '_') {
        return false;
    }
    return characters
        .all(|character| return character.is_ascii_alphanumeric() || character == '_');
}
