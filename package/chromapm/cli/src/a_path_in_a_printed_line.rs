//! What:
//! The two rules that decide how a path is spelled in a line this tool prints:
//! quoted so that a shell reads it as one word inside a command a person pastes
//! (`quoted_for_a_shell`),
//! and shown so that a character nobody can see cannot end the line nor drive the terminal
//! (`shown_in_a_sentence`).
//! Why:
//! Every path here comes from the account:
//! the home folder,
//! the data folder,
//! a worktree,
//! a lock.
//! A folder's name may hold a space,
//! a single quote,
//! a double quote,
//! a line break or a terminal escape,
//! and each of the two places a path is printed has its own grammar to obey:
//! inside a command the shell decides where a word ends,
//! and inside a sentence the reader and the terminal decide where the line ends.
//! Printed bare,
//! a folder named `a space` made `git worktree unlock <the path>` five words,
//! so the pasted command named files that are not there,
//! and a home folder named with a line break turned one sentence into five lines,
//! the second of which read as a line of the tool's own words
//! (measured 2026-12-01 in a throwaway account,
//! `doc/paths-in-the-lines-this-tool-prints-2026-12-01.md`).
//! The escaping of a sentence is the rule `shadow_identity`'s stop line already shows a path by
//! (`path_text`,
//! which is `{:?}` over the path),
//! without the pair of quote characters that delimits a path there,
//! and with no escaping of a backtick,
//! because the backticks of a printed sentence are the delimiters of the commands in it.
//! It is applied to the whole line rather than to a path at the place the path was interpolated,
//! because the place every word of this crate leaves is one function
//! (`notices::say_on` and its two siblings),
//! and a rule that gathered its paths at a hundred interpolations would be a hundred chances to miss one:
//! a path is not the only text that can end a line,
//! and `{error}` carries the operating system's own words as well.
//! So the sentence rule is stated once and applied where a line becomes bytes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // a-path-in-a-printed-line.ts
//! export function quotedForAShell(path: string): string   // one word a POSIX shell reads back, on one line
//! export function shownInASentence(text: string): string   // the text, with every character nobody can see escaped
//! ```

/// Imports `OsStrExt` from `std::os::unix::ffi`,
/// which lends a path's own bytes,
/// so a path holding no valid text is quoted by the same rule as any other.
use std::os::unix::ffi::OsStrExt;
/// Imports the borrowed path type both functions take.
use std::path::Path;

/// What:
/// The bytes a POSIX shell leaves alone in a word:
/// the letters and digits,
/// and `@`,
/// `%`,
/// `+`,
/// `=`,
/// `:`,
/// `,`,
/// `.`,
/// `/`,
/// `_` and `-`.
/// Why:
/// A path of only these bytes is written as it is,
/// which keeps the common path readable,
/// and every other byte is what the two quoting forms below exist for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isBare = (byte: number): boolean => /[A-Za-z0-9@%+=:,./_-]/.test(String.fromCharCode(byte));
/// ```
fn is_bare_in_a_shell(byte: u8) -> bool {
    return byte.is_ascii_alphanumeric() || b"@%+=:,./_-".contains(&byte);
}

/// What:
/// One byte as the ANSI-C quoted form `$'...'` spells it:
/// `\n`,
/// `\t` and `\r` named,
/// a backslash and a single quote escaped,
/// a printable ASCII byte as itself,
/// and every other byte as `\xHH`.
/// Why:
/// A path holding a line break or a terminal escape cannot be spelled inside single quotes on one line,
/// so the printed command would carry the very byte this rule exists to keep out of it;
/// the `$'...'` form keeps the text on one line and reads back byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const escapedInAShell = (byte: number): string => byte === 10 ? '\\n' : byte === 9 ? '\\t' : byte === 13 ? '\\r' : byte === 92 ? '\\\\' : byte === 39 ? "\\'" : byte >= 32 && byte <= 126 ? String.fromCharCode(byte) : `\\x${byte.toString(16).padStart(2, '0')}`;
/// ```
fn escaped_in_a_shell(byte: u8) -> String {
    return match byte {
        b'\n' => String::from("\\n"),
        b'\t' => String::from("\\t"),
        b'\r' => String::from("\\r"),
        b'\\' => String::from("\\\\"),
        b'\'' => String::from("\\'"),
        0x20..=0x7e => char::from(byte).to_string(),
        other => format!("\\x{other:02x}"),
    };
}

/// What:
/// Whether one byte is a character a reader cannot see or cannot trust:
/// a C0 control,
/// DEL,
/// a C1 control,
/// or a byte that is no text at all.
/// Why:
/// Those are exactly the bytes that end a line,
/// move the cursor,
/// repaint the line,
/// or read as part of the next sentence,
/// so they are the ones the escaped form is for.
/// A line separator and a paragraph separator are added because a reader's program may break the display at
/// them even though a terminal does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const needsAnEscape = (character: string): boolean => /[\u0000-\u001f\u007f-\u009f\u2028\u2029]/.test(character);
/// ```
fn needs_an_escape(character: char) -> bool {
    return character.is_control() || character == '\u{2028}' || character == '\u{2029}';
}

/// What:
/// One character as a sentence spells it:
/// a line break,
/// a carriage return and a tab named,
/// every other character nobody can see as `\u{..}`,
/// and everything else as itself.
/// Why:
/// A sentence keeps the text readable as the text it is,
/// so only the characters that would end the line or drive the terminal are changed.
/// What is left as it is,
/// and why:
/// a backslash,
/// because a printed line carries commands whose own spelling is the shell's business,
/// and one of those spellings (`$'...'`) is made of backslashes that belong to the shell's grammar
/// and not to the sentence around it;
/// a backtick,
/// because the backticks of a printed sentence delimit the commands in it.
/// So a sentence's shown form is not one a reader can read back byte for byte:
/// a path holding a backslash and an `n` reads like one holding a line break,
/// and a path holding a backtick still ends the span it stands in.
/// Neither is what this rule is for,
/// which is that no character nobody can see reaches the terminal or ends the line,
/// and the report of this round records both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shownCharacter = (character: string): string => character === '\n' ? '\\n' : character === '\r' ? '\\r' : character === '\t' ? '\\t' : needsAnEscape(character) ? `\\u{${character.codePointAt(0)!.toString(16)}}` : character;
/// ```
fn shown_character(character: char) -> String {
    return match character {
        '\n' => String::from("\\n"),
        '\r' => String::from("\\r"),
        '\t' => String::from("\\t"),
        other if needs_an_escape(other) => format!("\\u{{{:x}}}", u32::from(other)),
        other => other.to_string(),
    };
}

/// What:
/// A path as one word a POSIX shell reads back as exactly that path,
/// printed on one line.
/// Why:
/// A path printed inside a command a person pastes has to arrive as one argument:
/// a space would split it,
/// a quote would end the quoting earlier than the reader thinks,
/// a `;`,
/// a `$( )` or a backquote would run something else,
/// and a line break would end the command.
/// A path of bare bytes is written as it is;
/// any other path is written inside single quotes,
/// with each single quote of it closed,
/// escaped and opened again,
/// which is the form every POSIX shell reads;
/// and a path holding a byte nobody can see,
/// or a byte that is no text,
/// is written in the `$'...'` form that bash,
/// zsh and ksh read,
/// because no single-quoted spelling of it stays on one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function quotedForAShell(path: string): string {
///   const bytes = Buffer.from(path, 'latin1');
///   if (bytes.length === 0) return "''";
///   if ([...bytes].every(isBare)) return path;
///   if ([...bytes].some((byte) => byte < 0x20 || byte > 0x7e)) return `$'${[...bytes].map(escapedInAShell).join('')}'`;
///   return `'${path.replaceAll("'", "'\\''")}'`;
/// }
/// ```
pub fn quoted_for_a_shell(path: &Path) -> String {
    let bytes: &[u8] = path.as_os_str().as_bytes();
    // What: the empty path, which is one word a shell reads as nothing.
    // Why: an empty word has to be quoted or a command would lose the argument altogether.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (bytes.length === 0) return "''";
    // ```
    if bytes.is_empty() {
        return String::from("''");
    }
    // What: whether every byte of the path is one a shell leaves alone.
    // Why: that is the only case the path is printed as a person wrote it.
    let bare: bool = bytes.iter().all(|byte| return is_bare_in_a_shell(*byte));
    if bare {
        // What: the path's bytes as text, which is safe here because a bare byte is ASCII.
        // Why: the common path stays readable in the sentence around the command.
        return String::from_utf8_lossy(bytes).to_string();
    }
    // What: whether the path's bytes are text a single-quoted word can hold on one line:
    //  valid UTF-8 with no control byte among them.
    // Why: a character nobody can see has no spelling inside single quotes that stays on one line, and a byte
    //  that is no text at all cannot stand in a text this program prints, so those two are what the
    //  `$'...'` form is for. Every other path, including one of another script's characters, keeps the form
    //  every POSIX shell reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const holdsNoUnseeableByte = isWellFormedText(bytes) && ![...bytes].some((byte) => byte < 0x20 || byte === 0x7f);
    // ```
    let readable: bool = std::str::from_utf8(bytes).is_ok()
        && !bytes
            .iter()
            .any(|byte| return *byte < 0x20 || *byte == 0x7f);
    if readable {
        // What: the path inside single quotes, with each single quote closed, escaped and opened again.
        // Why: inside single quotes a shell reads every byte literally, so only the quote itself needs this.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `'${text.replaceAll("'", "'\\''")}'`;
        // ```
        let plain: String = String::from_utf8_lossy(bytes).replace('\'', "'\\''");
        return format!("'{plain}'");
    }
    // What: every byte of the path as the `$'...'` form spells it, joined into one form.
    // Why: a line break or a terminal escape inside the printed command would end the line the command is on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `$'${[...bytes].map(escapedInAShell).join('')}'`;
    // ```
    let mut spelled: String = String::from("$'");
    for byte in bytes {
        spelled.push_str(escaped_in_a_shell(*byte).as_str());
    }
    spelled.push('\'');
    return spelled;
}

/// What:
/// A path as a sentence shows it:
/// every character a reader cannot see escaped,
/// a byte that is no text as `\xHH`,
/// and every other character as it is.
/// Why:
/// A sentence is prose a person reads,
/// so the path has to stay readable as the path it is while no character of it may end the line,
/// move the cursor or repaint what stands beside it.
/// The rule is the one `shadow_identity`'s stop line shows a path by,
/// without the quotes that line keeps around the path,
/// and it is the crate's one rule for a printed sentence:
/// the notice writer shows the line it was handed,
/// and every sentence about a path goes through that writer,
/// so a path and the words beside it cannot be shown two different ways.
/// A line of prose is shown by passing it as a path,
/// which is what `notices` does and why this takes a path rather than a text:
/// the two would otherwise be two rules that could drift apart.
/// What it leaves as it is,
/// and why:
/// a backslash,
/// a backtick,
/// and a character no terminal acts on but a reader cannot see either,
/// such as a soft hyphen,
/// are shown as they are.
/// A printed line carries commands whose own spelling is the shell's business,
/// so a rule that escaped every backslash of a line would change the commands in it;
/// and the backticks of a line are what delimit the commands in it,
/// so escaping them would end those spans itself.
/// The cost is that the shown form is not one a reader can read back byte for byte,
/// and that a path holding a backtick still ends the backticked span it stands in:
/// the report of this round records both,
/// and neither is a character a terminal acts on or a byte that ends a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function shownInASentence(path: string): string {
///   let shown = '';
///   for (const character of path) shown += shownCharacter(character);
///   return shown;
/// }
/// ```
pub fn shown_in_a_sentence(path: &Path) -> String {
    let bytes: &[u8] = path.as_os_str().as_bytes();
    let mut shown: String = String::new();
    // What: the path's bytes read in chunks of text and chunks that are no text.
    // Why: a character is escaped as one character, and a byte that is no text at all has no character to escape.
    for chunk in bytes.utf8_chunks() {
        for character in chunk.valid().chars() {
            shown.push_str(shown_character(character).as_str());
        }
        for byte in chunk.invalid() {
            // What: one byte that is no text, as the two characters a backslash and an `x` and two digits.
            // Why: a lossy copy would name a different file, and the byte still has to be shown.
            shown.push_str(format!("\\x{byte:02x}").as_str());
        }
    }
    return shown;
}

/// The controls of the two rules.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "a_path_in_a_printed_line_tests.rs"]
mod a_path_in_a_printed_line_tests;
