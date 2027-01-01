//! What:
//! Splits text into words,
//! and keeps a quoted space inside its word.
//! Why:
//! The options of `sudo` and `env` are followed word by word,
//! and splitting at every space would cut `'a b'` in two.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type WordToken = { start: number; end: number; raw: string };
//! function tokenizeWords(shell: Shell, text: string): WordToken[];
//! ```

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh,
/// fish or pwsh.
/// Why:
/// In fish,
/// text between `{` and `}` is one word even with spaces in it,
/// and in bash and zsh it is not.
/// PowerShell has quotes and escapes of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from './shell_names.ts';
/// ```
use crate::reading_shell_text::shell_names::Shell;

/// What:
/// One whitespace-separated word of shell text,
/// with its byte range in the text it came from.
/// Why:
/// Environment prefixes and `sudo` options are read by position,
/// and quoted spaces must not split a word.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WordToken {
    /// Where the word starts in the text that was split.
    pub start: usize,
    /// The byte after the word.
    pub end: usize,
    /// The word as it was typed,
    /// with its quotes.
    pub raw: String,
}

/// What:
/// Splits text into words.
/// A space inside quotes,
/// inside brackets or behind a backslash stays in its word.
/// Why:
/// The options of `sudo` can have quoted values,
/// and the grammar gives a command only as one piece.
pub fn tokenize_words(
    shell: Shell,
    text: &str,
) -> Vec<WordToken> {
    // What:
    // `as_bytes` shows the same text as bytes.
    // `&[u8]` is a list of bytes that is only lent;
    // its sibling `Vec<u8>` owns its bytes.
    // Why:
    // Everything that ends a word or keeps it going is a single byte,
    // and a byte can be reached by its position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes: Uint8Array = new TextEncoder().encode(text);
    // ```
    let bytes: &[u8] = text.as_bytes();
    // What:
    // `Vec::new()` makes an empty list that can grow,
    // and `mut` says that the variable will change.
    // Why:
    // The words are added to it one by one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tokens: WordToken[] = [];
    // ```
    let mut tokens: Vec<WordToken> = Vec::new();
    // What:
    // `usize` is the whole number that positions and lengths use;
    // its siblings `u32` and `u64` would have to be converted at every use.
    // Why:
    // It is the position of the byte that is looked at next.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let index = 0;
    // ```
    let mut index: usize = 0;
    while index < bytes.len() {
        // A blank between words belongs to none of them.
        if is_blank(bytes[index]) {
            index += 1;
            continue;
        }
        let start: usize = index;
        // The word goes on until a blank that nothing protects.
        while index < bytes.len() && !is_blank(bytes[index]) {
            index = after_one_piece(shell, bytes, index);
        }
        // What:
        // `text[start..index]` lends the text from `start` up to `index`,
        // and `to_string` copies it.
        // Why:
        // The word is kept longer than the text it was cut from.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // tokens.push({ start, end: index, raw: text.slice(start, index) });
        // ```
        tokens.push(WordToken {
            start,
            end: index,
            raw: text[start..index].to_string(),
        });
    }
    return tokens;
}

/// What:
/// Gives the position after one piece of a word:
/// a quoted part,
/// a bracketed part,
/// an escaped byte or a single byte.
/// Why:
/// A blank inside such a piece is skipped along with it,
/// so it never ends the word.
fn after_one_piece(
    shell: Shell,
    bytes: &[u8],
    index: usize,
) -> usize {
    if shell == Shell::Pwsh {
        return after_one_pwsh_piece(bytes, index);
    }
    let byte: u8 = bytes[index];
    // What:
    // `get` asks for a byte that may not be there,
    // and `copied` takes the byte itself instead of a loan of it.
    // `Option<u8>` is a byte or `None`.
    // Why:
    // `$` only matters together with what follows it,
    // and nothing may follow it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const next: number | undefined = bytes[index + 1];
    // ```
    let next: Option<u8> = bytes.get(index + 1).copied();
    // What:
    // `b'\\'` is the number of one byte,
    // written as its character.
    // Why:
    // A backslash protects the byte behind it;
    // `min` keeps the position inside the text when there is none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (byte === '\\'.charCodeAt(0)) return Math.min(index + 2, bytes.length);
    // ```
    if byte == b'\\' {
        return (index + 2).min(bytes.len());
    }
    // In plain single quotes a backslash protects nothing.
    if byte == b'\'' {
        return after_quotes(bytes, index + 1, b'\'', false);
    }
    if byte == b'"' {
        return after_quotes(bytes, index + 1, b'"', true);
    }
    // What:
    // `Some(b'\'')` is "there is a next byte, and it is a quote".
    // Why:
    // `$'...'` looks like single quotes,
    // but a backslash does protect a quote in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (byte === dollar && next === quote) return afterQuotes(bytes, index + 2, quote, true);
    // ```
    if byte == b'$' && next == Some(b'\'') {
        return after_quotes(bytes, index + 2, b'\'', true);
    }
    // `$(...)` runs a command of its own,
    // and the blanks between its words are not ours.
    if byte == b'$' && next == Some(b'(') {
        return after_brackets(bytes, index + 2, b'(', b')');
    }
    // Only fish keeps a blank between curly brackets in one word.
    if shell == Shell::Fish && byte == b'{' {
        return after_brackets(bytes, index + 1, b'{', b'}');
    }
    return index + 1;
}

/// What:
/// Gives the position after the closing quote,
/// or the end of the text when there is none.
/// Why:
/// The kinds of quotes differ only in the closing byte
/// and in whether a backslash protects it.
fn after_quotes(
    bytes: &[u8],
    first_inside: usize,
    closing: u8,
    backslash_protects: bool,
) -> usize {
    let mut index: usize = first_inside;
    while index < bytes.len() && bytes[index] != closing {
        // A protected byte is stepped over with its backslash,
        // so a protected quote does not end the part.
        let protects: bool = backslash_protects && bytes[index] == b'\\' && index + 1 < bytes.len();
        index += if protects { 2 } else { 1 };
    }
    return (index + 1).min(bytes.len());
}

/// What:
/// Gives the position after the bracket that closes the first one,
/// or the end of the text when there is none.
/// Why:
/// Brackets can hold further brackets,
/// so the first closing one may belong to an inner pair.
fn after_brackets(
    bytes: &[u8],
    first_inside: usize,
    opening: u8,
    closing: u8,
) -> usize {
    let mut index: usize = first_inside;
    // How many brackets are open at this point.
    let mut depth: usize = 1;
    while index < bytes.len() && depth > 0 {
        if bytes[index] == opening {
            depth += 1;
        } else if bytes[index] == closing {
            depth -= 1;
        }
        index += 1;
    }
    return index;
}

/// What:
/// Gives the position after one piece of a PowerShell word.
/// Why:
/// PowerShell escapes with a backtick,
/// doubles a quote inside quotes,
/// and may hold expressions whose blanks are not separators.
fn after_one_pwsh_piece(
    bytes: &[u8],
    index: usize,
) -> usize {
    let byte: u8 = bytes[index];
    if byte == b'`' {
        return (index + 2).min(bytes.len());
    }
    if byte == b'\'' {
        let mut place: usize = index + 1;
        while place < bytes.len() {
            if bytes[place] != b'\'' {
                place += 1;
                continue;
            }
            if bytes.get(place + 1) == Some(&b'\'') {
                place += 2;
                continue;
            }
            return place + 1;
        }
        return bytes.len();
    }
    if byte == b'"' {
        return after_pwsh_double_quotes(bytes, index + 1);
    }
    let starts_expression: bool = matches!(byte, b'$' | b'@')
        && matches!(bytes.get(index + 1), Some(b'(') | Some(b'{'))
        || byte == b'(';
    if byte == b'$' && bytes.get(index + 1) == Some(&b'{') {
        return after_brackets(bytes, index + 2, b'{', b'}');
    }
    if starts_expression {
        let open: u8 = if byte == b'$' || byte == b'@' {
            bytes[index + 1]
        } else {
            b'('
        };
        let close: u8 = if open == b'{' { b'}' } else { b')' };
        return after_brackets(bytes, index + 2, open, close);
    }
    if byte == b'{' {
        return after_brackets(bytes, index + 1, b'{', b'}');
    }
    if byte == b'[' {
        return after_brackets(bytes, index + 1, b'[', b']');
    }
    return index + 1;
}

/// What:
/// Gives the position after the closing double quote of PowerShell.
/// Why:
/// A backtick protects the byte behind it,
/// and `$(...)` inside the quotes is stepped over as a piece.
fn after_pwsh_double_quotes(
    bytes: &[u8],
    first_inside: usize,
) -> usize {
    let mut place: usize = first_inside;
    while place < bytes.len() {
        if bytes[place] == b'`' {
            place += 2;
            continue;
        }
        if bytes[place] == b'$' && bytes.get(place + 1) == Some(&b'(') {
            place = after_brackets(bytes, place + 2, b'(', b')');
            continue;
        }
        if bytes[place] == b'"' {
            return place + 1;
        }
        place += 1;
    }
    return bytes.len();
}

/// What:
/// Whether a byte separates words.
/// Why:
/// The final Enter is taken off a line before it gets here,
/// so only a space and a tab are left to do that.
fn is_blank(byte: u8) -> bool {
    return byte == b' ' || byte == b'\t';
}
