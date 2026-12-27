//! What:
//! Writes a value as one word of a shell.
//! Why:
//! A value with quotes,
//! spaces,
//! dollar signs or line ends has to reach the program byte for byte.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function quoteValue(shell: Shell, value: string): string;
//! ```

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh,
/// fish or pwsh.
/// Why:
/// The same value is written as `$'...'` for bash and zsh and with backslashes for fish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from './shell_names.ts';
/// ```
use crate::reading_shell_text::shell_names::Shell;

/// What:
/// The signs that PowerShell takes for single quotes.
/// Why:
/// Each of them is doubled in a value,
/// so none of them ends it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SINGLE_QUOTES } from './pwsh_quotes_and_shapes_left_as_typed.ts';
/// ```
use crate::reading_shell_text::pwsh_quotes_and_shapes_left_as_typed::SINGLE_QUOTES;

/// What:
/// Writes a value as one shell word for the shell the line runs in.
/// Why:
/// Bash and zsh accept `$'...'`,
/// which spells newline and quote escapes without breaking the line;
/// fish has no such form,
/// so an escaped unquoted word is used,
/// which fish reads back byte for byte.
/// PowerShell keeps every character literal inside single quotes,
/// with a doubled quote for one quote.
pub fn quote_value(
    shell: Shell,
    value: &str,
) -> String {
    // fish has no `$'...'`,
    // so it needs a way of its own.
    if shell == Shell::Fish {
        return quote_fish_word(value);
    }
    // PowerShell expands nothing inside single quotes.
    if shell == Shell::Pwsh {
        return quote_pwsh_word(value);
    }
    // What:
    // `chars()` goes through the characters of the text,
    // and `all` is true when the named function says yes to each.
    // Why:
    // A simple value such as `0` then looks in the history as a person would have typed it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (value !== '' && [...value].every(isPosixSafe)) return value;
    // ```
    if !value.is_empty() && value.chars().all(is_posix_safe) {
        return value.to_string();
    }
    return quote_ansi_c_word(value);
}

/// What:
/// Whether bash or zsh reads this character inside an assignment value as itself.
/// Why:
/// A plain value such as `0` stays readable in the line and history,
/// while spaces and punctuation are quoted.
fn is_posix_safe(character: char) -> bool {
    // What:
    // `matches!` is true when the value is one of those on the right,
    // where `|` means "or".
    // Why:
    // Only characters that are known to be safe are let through,
    // so one that was forgotten gets quotes and not a wrong meaning.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return /^[A-Za-z0-9_\-./:@%+,]$/.test(character);
    // ```
    return character.is_ascii_alphanumeric()
        || matches!(
            character,
            '_' | '-' | '.' | '/' | ':' | '@' | '%' | '+' | ','
        );
}

/// What:
/// The bash and zsh spelling `$'...'`.
/// Why:
/// `$` is literal inside it,
/// backslashes are escaped,
/// and a newline stays `\n` in the history.
fn quote_ansi_c_word(value: &str) -> String {
    // What:
    // `String::from` makes a text that can grow out of fixed text.
    // Why:
    // The word is put together here,
    // starting with its opening quote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let out = "$'";
    // ```
    let mut out: String = String::from("$'");
    for character in value.chars() {
        // These have a short code,
        // or would end the quotes.
        match character {
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            // What:
            // `other` is a name for whatever came this far,
            // and the `if` behind it adds a condition.
            // Why:
            // Control characters such as Escape would act on the terminal when the history is shown,
            // so they are written as numbers.
            other if other.is_control() => {
                // What:
                // `as u32` gives the number of the character.
                // Why:
                // The codes that follow are written with that number.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const code = character.codePointAt(0);
                // ```
                let code: u32 = other as u32;
                // `\x` stands for one byte,
                // and above 127 a character takes more than one.
                if code <= 0x7f {
                    // What:
                    // `format!` makes a text from a pattern,
                    // and `{code:02x}` puts the number there with two hexadecimal digits.
                    // Why:
                    // Without the leading zero,
                    // a digit that follows in the value would be read as part of the code.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // out += `\\x${code.toString(16).padStart(2, '0')}`;
                    // ```
                    out.push_str(&format!("\\x{code:02x}"));
                } else {
                    out.push_str(&format!("\\u{code:04x}"));
                }
            }
            other => out.push(other),
        }
    }
    out.push('\'');
    return out;
}

/// What:
/// The fish spelling:
/// an escaped unquoted word,
/// or `''` for the empty value.
/// Why:
/// Fish reads `\n`,
/// `\t`,
/// `\r` and backslash-escaped punctuation in an unquoted word back to the exact bytes.
fn quote_fish_word(value: &str) -> String {
    // A word of no characters has to be written as a pair of quotes,
    // or there would be no word at all.
    if value.is_empty() {
        return String::from("''");
    }
    let mut out: String = String::new();
    for character in value.chars() {
        match character {
            // fish reads these back outside quotes.
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            other if is_fish_safe(other) => out.push(other),
            // A backslash makes fish take any other character as it is.
            other => {
                out.push('\\');
                out.push(other);
            }
        }
    }
    return out;
}

/// What:
/// Whether fish needs no backslash before this character.
/// Why:
/// Keeping letters,
/// digits and path punctuation readable is enough;
/// everything else is escaped.
fn is_fish_safe(character: char) -> bool {
    // As in bash and zsh,
    // only characters known to be safe are let through.
    return character.is_ascii_alphanumeric()
        || matches!(character, '_' | '-' | '.' | '/' | ':' | '+' | ',');
}

/// What:
/// A value as one PowerShell word.
/// Why:
/// A plain value such as `0` stays readable;
/// everything else sits in single quotes,
/// where PowerShell runs nothing and expands nothing.
fn quote_pwsh_word(value: &str) -> String {
    if value.is_empty() {
        return String::from("''");
    }
    let readable: bool = value.chars().all(|character| {
        return character.is_ascii_alphanumeric()
            || matches!(
                character,
                '_' | '-' | '.' | '/' | ':' | '+' | ',' | '=' | '@' | '%'
            );
    });
    if readable {
        return value.to_string();
    }
    let mut out: String = String::from("'");
    for character in value.chars() {
        out.push(character);
        // What: every kind of single quote is written twice.
        // Why: PowerShell reads two of them as one that belongs to the text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (SINGLE_QUOTES.includes(character)) out += character;
        // ```
        if SINGLE_QUOTES.contains(&character) {
            out.push(character);
        }
    }
    out.push('\'');
    return out;
}
