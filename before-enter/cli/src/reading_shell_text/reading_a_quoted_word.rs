//! What:
//! Decodes quoted shell words written by the program or by a person for a condition.
//! Why:
//! Values written by the program use `$'...'` for bash and zsh and escaped words for fish;
//! a person may type quotes and backslashes the shell would remove.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function decodeShellWord(shell: Shell, raw: string): string;
//! ```

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh,
/// fish or pwsh.
/// Why:
/// fish has escapes of its own,
/// so the shell decides which reader runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from './shell_names.ts';
/// ```
use crate::reading_shell_text::shell_names::Shell;

/// What:
/// Turns a word as it was typed into the value the shell would pass on.
/// Why:
/// A condition on a variable is about its value,
/// and the quotes around it are not part of that.
pub fn decode_shell_word(
    shell: Shell,
    raw: &str,
) -> String {
    if shell == Shell::Fish {
        return decode_fish_word(raw);
    }
    if shell == Shell::Pwsh {
        return decode_pwsh_word(raw);
    }
    return decode_posix_word(shell, raw);
}

/// What:
/// Reads a word of bash or zsh:
/// single quotes,
/// double quotes,
/// `$'...'` and backslashes,
/// also mixed in one word.
/// Why:
/// This program writes values as `$'...'`,
/// and a person may type any of these.
fn decode_posix_word(
    shell: Shell,
    raw: &str,
) -> String {
    // What:
    // `as_bytes` shows the same text as bytes,
    // and `&[u8]` is a lent list of them.
    // Why:
    // Every quote and backslash is a single byte,
    // so the next step can be chosen by looking at a byte and the one behind it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes: Uint8Array = new TextEncoder().encode(raw);
    // ```
    let bytes: &[u8] = raw.as_bytes();
    // What:
    // `String::new()` is an empty text that can grow;
    // its sibling `&str` is lent and cannot.
    // Why:
    // The value is put together here piece by piece.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let out = '';
    // ```
    let mut out: String = String::new();
    let mut index: usize = 0;
    while index < bytes.len() {
        // What:
        // `Option<&u8>` is a lent byte,
        // or `None` at the end of the word.
        // Why:
        // `$` and a backslash mean something only together with the byte behind them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const next: number | undefined = bytes[index + 1];
        // ```
        let next: Option<&u8> = bytes.get(index + 1);
        if bytes[index] == b'\'' {
            index += 1;
            // What:
            // `&mut index` lends the position so that the function can move it on,
            // and `&mut out` lets it add to the value.
            // `b""` is an empty list of bytes.
            // Why:
            // Nothing is escaped in single quotes,
            // so the list of bytes a backslash protects is empty.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // ({ index, out } = copyQuoted({ raw, index, closing: "'", protectedBytes: '', out }));
            // ```
            copy_quoted(raw, &mut index, b'\'', b"", &mut out);
            continue;
        }
        if bytes[index] == b'"' {
            index += 1;
            // In double quotes a backslash protects only these;
            // before anything else it is an ordinary character.
            copy_quoted(raw, &mut index, b'"', b"\"$`\\\n", &mut out);
            continue;
        }
        if bytes[index] == b'$' && next == Some(&b'\'') {
            index += 2;
            decode_ansi_c_body(shell, raw, &mut index, &mut out);
            continue;
        }
        if bytes[index] == b'\\' {
            index += 1;
            if next == Some(&b'\n') {
                // A backslash at the end of a line joins it to the next one.
                index += 1;
            } else if next.is_some() {
                out.push(next_char(raw, &mut index));
            }
            continue;
        }
        out.push(next_char(raw, &mut index));
    }
    return out;
}

/// What:
/// Copies a quoted part up to its closing quote and steps over that.
/// `protectable` lists the bytes that lose a backslash in front of them.
/// Why:
/// The quotes of every shell work this way and differ only in that list.
fn copy_quoted(
    raw: &str,
    index: &mut usize,
    closing: u8,
    protectable: &[u8],
    out: &mut String,
) {
    let bytes: &[u8] = raw.as_bytes();
    // What:
    // `*index` is the number behind the loan.
    // Why:
    // `index` belongs to the caller,
    // who goes on from wherever this function stops.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (state.index < bytes.length && bytes[state.index] !== closing) {
    // ```
    while *index < bytes.len() && bytes[*index] != closing {
        // What:
        // `let Some(escaped) = ...` inside `if` is true when there is a next byte,
        // and names it.
        // Why:
        // A backslash is dropped only before a byte from the list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const escaped = bytes[index + 1];
        // if (bytes[index] === backslash && escaped !== undefined && protectable.includes(escaped)) {
        // ```
        if bytes[*index] == b'\\'
            && let Some(escaped) = bytes.get(*index + 1)
            && protectable.contains(escaped)
        {
            *index += 2;
            // An escaped line end joins the lines and leaves nothing behind.
            if *escaped != b'\n' {
                out.push(char::from(*escaped));
            }
            continue;
        }
        out.push(next_char(raw, index));
    }
    // The closing quote is missing when the line is not finished.
    if *index < bytes.len() {
        *index += 1;
    }
}

/// What:
/// Reads what stands between `$'` and its closing quote,
/// and steps over that quote.
/// Why:
/// Here a backslash starts a code,
/// such as `\n` for a line end,
/// and this is the form the program itself writes.
fn decode_ansi_c_body(
    shell: Shell,
    raw: &str,
    index: &mut usize,
    out: &mut String,
) {
    let bytes: &[u8] = raw.as_bytes();
    while *index < bytes.len() {
        if bytes[*index] == b'\'' {
            *index += 1;
            return;
        }
        if bytes[*index] != b'\\' {
            out.push(next_char(raw, index));
            continue;
        }
        *index += 1;
        // What:
        // `let Some(...) = ... else` takes the byte out when there is one,
        // and runs the block when there is none.
        // Why:
        // A backslash at the very end protects nothing and is kept.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const escape = bytes[index];
        // if (escape === undefined) { out += '\\'; return; }
        // ```
        let Some(escape) = bytes.get(*index) else {
            out.push('\\');
            return;
        };
        *index += 1;
        // What:
        // `match` picks the first line whose left side fits,
        // and `b'0'..=b'7'` fits every byte from `0` to `7`.
        // Why:
        // Each letter behind the backslash stands for one character or starts a number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (escape) { case 'n': out += '\n'; break; /* ... */ }
        // ```
        match escape {
            b'n' => out.push('\n'),
            b't' => out.push('\t'),
            b'r' => out.push('\r'),
            b'a' => out.push('\x07'),
            b'b' => out.push('\x08'),
            b'e' | b'E' => out.push('\x1b'),
            b'f' => out.push('\x0c'),
            b'v' => out.push('\x0b'),
            b'\\' | b'\'' | b'"' | b'?' => out.push(char::from(*escape)),
            // These differ only in how many digits may follow.
            b'x' => push_hex_escape(shell, raw, index, 2, out),
            b'u' => push_hex_escape(shell, raw, index, 4, out),
            b'U' => push_hex_escape(shell, raw, index, 8, out),
            b'0'..=b'7' => {
                // The first digit is part of the number,
                // so the reading starts one byte back.
                *index -= 1;
                let code: u32 = read_number(raw, index, 3, 8).unwrap_or(0);
                out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
            }
            _ => {
                // bash keeps a backslash it has no use for,
                // and zsh drops it.
                if shell == Shell::Bash {
                    out.push('\\');
                }
                // The byte may be the first of a longer character,
                // so the step over it is taken back and the whole character is read.
                *index -= 1;
                out.push(next_char(raw, index));
            }
        }
    }
}

/// What:
/// Adds the character whose number follows `\x`,
/// `\u` or `\U`.
/// `limit` is how many digits may follow.
/// Why:
/// Without a digit there is no number,
/// and then the letter itself is all that is left to add.
fn push_hex_escape(
    shell: Shell,
    raw: &str,
    index: &mut usize,
    limit: usize,
    out: &mut String,
) {
    // The letter stands right before the digits.
    let letter: char = char::from(raw.as_bytes()[*index - 1]);
    // What:
    // `and_then` goes on only when there is a number,
    // and `char::from_u32` gives `None` for a number that is no character.
    // Why:
    // Every way to fail ends in the same place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const code = readNumber(raw, index, limit, 16);
    // const character = code === undefined ? undefined : String.fromCodePoint(code);
    // ```
    let character: Option<char> = read_number(raw, index, limit, 16).and_then(char::from_u32);
    if let Some(found) = character {
        out.push(found);
        return;
    }
    // bash keeps the backslash here too.
    if shell == Shell::Bash {
        out.push('\\');
    }
    out.push(letter);
}

/// What:
/// Reads a number of at most `limit` digits and steps over them.
/// `base` is 16 for hexadecimal and 8 for octal digits.
/// Why:
/// The codes for characters are written in both.
fn read_number(
    raw: &str,
    index: &mut usize,
    limit: usize,
    base: u32,
) -> Option<u32> {
    let start: usize = *index;
    while *index - start < limit
        && raw
            .as_bytes()
            .get(*index)
            .is_some_and(|byte| return char::from(*byte).is_digit(base))
    {
        *index += 1;
    }
    // What:
    // `from_str_radix` reads digits of a base and fails when there are none;
    // `.ok()` turns that failure into `None`.
    // Why:
    // The caller decides what stands there instead of a number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = Number.parseInt(raw.slice(start, index), base);
    // return Number.isNaN(value) ? undefined : value;
    // ```
    return u32::from_str_radix(&raw[start..*index], base).ok();
}

/// What:
/// Reads the character at a position and moves the position behind it.
/// Why:
/// A character can be up to four bytes long,
/// and a position inside one ends the program at the next look.
fn next_char(
    raw: &str,
    index: &mut usize,
) -> char {
    // What:
    // `chars().next()` is the first character of what is left,
    // and `unwrap_or` gives `\u{fffd}`,
    // the sign for a broken character,
    // when nothing is left.
    // Why:
    // Callers look before they call,
    // so that sign never shows up in a value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const character = String.fromCodePoint(raw.codePointAt(index) ?? 0xfffd);
    // ```
    let character: char = raw[*index..].chars().next().unwrap_or('\u{fffd}');
    *index += character.len_utf8();
    return character;
}

/// What:
/// Reads a word of fish:
/// single quotes,
/// double quotes and backslashes,
/// also mixed in one word.
/// Why:
/// fish reads `\n` as a line end outside quotes and as a backslash with an `n` inside them,
/// which bash and zsh do not.
fn decode_fish_word(raw: &str) -> String {
    let bytes: &[u8] = raw.as_bytes();
    let mut out: String = String::new();
    let mut index: usize = 0;
    while index < bytes.len() {
        if bytes[index] == b'\'' {
            index += 1;
            // In fish a single quote can be protected inside single quotes.
            copy_quoted(raw, &mut index, b'\'', b"\\'", &mut out);
            continue;
        }
        if bytes[index] == b'"' {
            index += 1;
            copy_quoted(raw, &mut index, b'"', b"\\$\"\n", &mut out);
            continue;
        }
        if bytes[index] != b'\\' {
            out.push(next_char(raw, &mut index));
            continue;
        }
        index += 1;
        match bytes.get(index) {
            Some(b'n') => out.push('\n'),
            Some(b't') => out.push('\t'),
            Some(b'r') => out.push('\r'),
            // Anything else stands for itself,
            // and it may be longer than one byte.
            Some(_) => {
                out.push(next_char(raw, &mut index));
                continue;
            }
            // Nothing follows the last backslash of an unfinished line.
            None => continue,
        }
        // The letters `n`,
        // `t` and `r` were only looked at so far.
        index += 1;
    }
    return out;
}

/// What:
/// Reads a word of PowerShell:
/// single quotes with doubled quotes,
/// double quotes with backtick escapes,
/// and backticks outside quotes.
/// Why:
/// Backslash is an ordinary character in PowerShell,
/// and `$` inside double quotes starts an expansion,
/// so the text behind it is data here and not a value.
fn decode_pwsh_word(raw: &str) -> String {
    let bytes: &[u8] = raw.as_bytes();
    let mut out: String = String::new();
    let mut index: usize = 0;
    while index < bytes.len() {
        if bytes[index] == b'\'' {
            index += 1;
            copy_pwsh_single_quoted(raw, &mut index, &mut out);
            continue;
        }
        if bytes[index] == b'"' {
            index += 1;
            copy_pwsh_double_quoted(raw, &mut index, &mut out);
            continue;
        }
        if bytes[index] == b'`' {
            index += 1;
            push_backticked(raw, &mut index, &mut out);
            continue;
        }
        out.push(next_char(raw, &mut index));
    }
    return out;
}

/// What:
/// Copies the inside of a PowerShell single-quoted part.
/// Why:
/// Two single quotes give one quote,
/// and nothing else is special there.
fn copy_pwsh_single_quoted(
    raw: &str,
    index: &mut usize,
    out: &mut String,
) {
    let bytes: &[u8] = raw.as_bytes();
    while *index < bytes.len() {
        if bytes[*index] != b'\'' {
            out.push(next_char(raw, index));
            continue;
        }
        if bytes.get(*index + 1) == Some(&b'\'') {
            out.push('\'');
            *index += 2;
            continue;
        }
        *index += 1;
        return;
    }
}

/// What:
/// Copies the inside of a PowerShell double-quoted part.
/// Why:
/// A backtick escapes the character behind it,
/// and a doubled double quote gives one,
/// while `$` stays as typed,
/// because this reader cannot expand it.
fn copy_pwsh_double_quoted(
    raw: &str,
    index: &mut usize,
    out: &mut String,
) {
    let bytes: &[u8] = raw.as_bytes();
    while *index < bytes.len() {
        if bytes[*index] == b'`' {
            *index += 1;
            push_backticked(raw, index, out);
            continue;
        }
        if bytes[*index] != b'"' {
            out.push(next_char(raw, index));
            continue;
        }
        if bytes.get(*index + 1) == Some(&b'"') {
            out.push('"');
            *index += 2;
            continue;
        }
        *index += 1;
        return;
    }
}

/// What:
/// Adds the character behind a backtick,
/// with the escapes PowerShell names.
/// Why:
/// `` `n `` is a line end and `` ` `` followed by a line end joins two lines,
/// while any other character stands for itself.
fn push_backticked(
    raw: &str,
    index: &mut usize,
    out: &mut String,
) {
    let Some(escaped) = raw[*index..].chars().next() else {
        out.push('`');
        return;
    };
    *index += escaped.len_utf8();
    match escaped {
        'n' => out.push('\n'),
        't' => out.push('\t'),
        'r' => out.push('\r'),
        '\n' => {}
        other => out.push(other),
    }
}
