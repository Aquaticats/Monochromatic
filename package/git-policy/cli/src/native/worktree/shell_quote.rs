//! What:
//!  Quoting of bytes that are printed inside a shell command for a person to copy and run.
//! Why:
//!  A path or a kernel argument can hold spaces,
//! quotes,
//! `;`,
//! `$(...)` or bytes that are not UTF-8.
//! Printed bare,
//! a
//!  pasted command runs whatever follows the separator or substitution,
//! or passes the wrong arguments.
//! A value of safe
//!  characters is printed as it is;
//! any other value is wrapped in single quotes (each single quote inside closed,
//!  escaped and opened again);
//! a value with a control character or a byte that is not UTF-8 is spelled in the ANSI-C
//!  form `$'...'` of bash,
//! zsh and ksh with those bytes written as `\xHH` escapes,
//! so the printed text holds no control
//!  character and no line break.
//! The same rules as `package/wg/cli-quicker/src/shell-quote.ts`.
//! The last operand of a command takes one of two builders below,
//! because quoting settles which words reach the program and not what the program does with one
//! that begins with a dash:
//! `operand_after_the_end_of_options` writes the mark a program honours and then the value,
//! and `operand_under_a_dot_slash` writes a relative path with a folder before it,
//! for the program whose own option reader refuses the mark.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! shellQuote({ value: "it's" }); // "'it'\\''s'"
//! operandAfterTheEndOfOptions(bytes); // "-- '-rf'"
//! operandUnderADotSlash(bytes); // "'./-rf'"
//! ```

/// Whether a byte is one a POSIX shell leaves alone in a word.
fn is_bare(byte: u8) -> bool {
    return byte.is_ascii_alphanumeric()
        || matches!(
            byte,
            b'@' | b'%' | b'+' | b'=' | b':' | b',' | b'.' | b'/' | b'_' | b'-'
        );
}

/// Whether a character is a C0 control,
/// DEL or a C1 control.
fn is_control(character: char) -> bool {
    return character.is_control();
}

/// The ANSI-C spelling of one byte.
fn escaped_byte(byte: u8) -> String {
    return format!(
        "\\x{}",
        crate::hexadecimal_of_bytes::hexadecimal_of_byte(byte)
    );
}

/// The ANSI-C spelling of one character.
fn ansi_character(character: char) -> String {
    return match character {
        '\\' => String::from("\\\\"),
        '\'' => String::from("\\'"),
        '\n' => String::from("\\n"),
        '\t' => String::from("\\t"),
        other if is_control(other) => {
            let mut buffer: [u8; 4] = [0; 4];
            other
                .encode_utf8(&mut buffer)
                .bytes()
                .map(escaped_byte)
                .collect()
        }
        other => other.to_string(),
    };
}

/// What:
///  Whether every byte of a value is one a shell reads back unquoted.
/// Why:
///   A value of only bare bytes needs no quotes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// bytes.every((byte) => isBare(byte))
/// ```
fn all_bare(value: &[u8]) -> bool {
    for byte in value {
        if !is_bare(*byte) {
            return false;
        }
    }
    return true;
}

/// What:
///  Quote bytes so a POSIX shell (bash,
/// zsh or ksh for the `$'...'` form) reads them back as one word.
///  `&[u8]` is a borrowed byte view;
/// a path's bytes come from `OsStrExt::as_bytes`.
/// Why:
///   See the module description.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// shellQuote({ value: bytes });
/// ```
pub fn shell_quote(value: &[u8]) -> String {
    if value.is_empty() {
        return String::from("''");
    }
    if all_bare(value) {
        return value.iter().copied().map(char::from).collect();
    }
    let mut spelled: String = String::new();
    let mut needs_ansi: bool = false;
    for chunk in value.utf8_chunks() {
        for character in chunk.valid().chars() {
            needs_ansi = needs_ansi || is_control(character);
            spelled.push_str(ansi_character(character).as_str());
        }
        for byte in chunk.invalid() {
            needs_ansi = true;
            spelled.push_str(escaped_byte(*byte).as_str());
        }
    }
    if needs_ansi {
        return format!("$'{spelled}'");
    }
    let plain: String = String::from_utf8_lossy(value).replace('\'', "'\\''");
    return format!("'{plain}'");
}

/// What:
///  The end-of-options mark and then the operand as one word,
/// for a program that reads `--` as "no word after this one is an option":
///  the pair a printed command ends its options with,
/// so a value beginning with a dash reaches the program as the name it is.
/// Why:
///  `git worktree remove --force -rf` is read by Git as the options `-f` and `-f`,
/// and `git worktree remove --force -- -rf` names a worktree called `-rf`.
///  A control in `shell_quote_tests.rs` shows the two words a shell reads from one builder's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const operandAfterTheEndOfOptions = (value: Buffer): string => `-- ${shellQuote(value)}`;
/// ```
pub fn operand_after_the_end_of_options(value: &[u8]) -> String {
    // What: `format!` joins the mark, one space and the quoted operand; `{}` inserts the quoting as it comes.
    // Why:  the two parts a printed command needs are made in one place, so no sentence writes the mark of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `-- ${shellQuote(value)}`;
    // ```
    return format!("-- {}", shell_quote(value));
}

/// What:
///  The operand as one word that a program's own option reader cannot take for an option,
/// because the word begins with `./`:
///  the form for a program that refuses the end-of-options mark.
/// Why:
///  The wrapper's own commands refuse `--` (`convert-worktree-to-subvolume: unknown option --`,
/// and `settle-worktree-clone-record: a -- separator has nothing after it in this command`),
/// so a slot or a path that begins with a dash needs a relative path whose first bytes are a folder.
///  `./` names the folder the command runs in,
/// and a value that begins with anything but a dash keeps the form it had,
/// so an absolute path the wrapper canonicalized is printed as it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const operandUnderADotSlash = (value: Buffer): string => shellQuote(Buffer.concat([Buffer.from('./'), value]));
/// ```
pub fn operand_under_a_dot_slash(value: &[u8]) -> String {
    // What: the same bytes, quoted for a shell.
    // Why:  the form this function answers has to be one word a shell reads back as the path, and it is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quoted = shellQuote(value);
    // ```
    let quoted: String = shell_quote(value);
    // What: whether the value's own first byte is a dash, which is the only case a folder in front of it changes.
    // Why:  the quoting may put a quote or a `$'` in front of the value, so the value's bytes are what the program
    //       reads as its word's first byte; an absolute path already begins with `/`, and a name that begins with
    //       anything else is no option.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (value[0] !== 0x2d) return quoted;
    // ```
    if value.first() != Some(&b'-') {
        return quoted;
    }
    // What: a fresh buffer holding the two bytes `./` and then every byte of the value.
    // Why:  the quoting reads one byte view, and the folder has to stand in front of the value before it quotes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let prefixed = Buffer.from('./'); prefixed = Buffer.concat([prefixed, value]);
    // ```
    let mut prefixed: Vec<u8> = Vec::with_capacity(value.len() + 2);
    // What: `.push` adds one byte to the end of the growing list (a `Vec<u8>`, the sibling of `[u8; N]` and of `&[u8]`).
    // Why:  the two bytes of the folder must come first, and the value's own bytes after them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // prefixed.push(0x2e); prefixed.push(0x2f);
    // ```
    prefixed.push(b'.');
    prefixed.push(b'/');
    // What: `.extend_from_slice` copies every byte of the borrowed view onto the end of the list.
    // Why:  the quoting then reads one buffer holding the folder and the value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // prefixed = Buffer.concat([prefixed, value]);
    // ```
    prefixed.extend_from_slice(value);
    return shell_quote(prefixed.as_slice());
}

/// Shell quoting controls stay out of the release executable.
#[cfg(test)]
#[path = "shell_quote_tests.rs"]
mod tests;
