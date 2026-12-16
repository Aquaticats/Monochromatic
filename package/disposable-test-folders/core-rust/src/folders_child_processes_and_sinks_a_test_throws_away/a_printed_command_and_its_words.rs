//! What:
//!  The values a control prints inside a command a person is told to paste,
//!  and the parser that reads such a command back as the words a shell would give the program.
//! Why:
//!  A path with a space,
//! a quote,
//! a `$`,
//! a backquote,
//! a line break,
//! a leading dash,
//! a `;` or a byte that is not UTF-8 must reach the program as one word,
//! and comparing the printed text with a typed string would prove only that the
//!  printer prints what the printer prints.
//!  So a control reads the command text the line printed and asks this parser for its words,
//!  which is the same reading a shell does,
//!  and never starts the command.
//! Never part of the release executable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // testing/aPrintedCommandAndItsWords.ts
//! export const HOSTILE_VALUES: readonly Buffer[] = [...];
//! export const HOSTILE_BYTES: readonly Buffer[] = [...];
//! export function theWords(printed: string): Buffer[]; // throws on live shell syntax
//! export function commandsALinePrints(line: string): string[];
//! ```

/// The awkward values every printed command is tried with,
/// each one a text a path or a branch name may legally hold.
///  A space splits a word,
///  a quote or a backquote ends one quoting or starts a substitution,
///  `$( )` runs a command,
///  `;` ends the command,
///  a line break ends the line,
///  and a leading dash is read as an option.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOSTILE_VALUES: readonly string[] = ['a path with a space', "it's", ...];
/// ```
pub(crate) const HOSTILE_VALUES: &[&str] = &[
    "a path with a space",
    "it's",
    "a \"double\" quote",
    "a $dollar $(id) sign",
    "a line\nbreak",
    "-rf",
    "half; id",
    "star * and ? glob",
];

/// The value a line cannot be read back from,
/// and the word it still makes:
/// a backquote inside a printed command begins a command substitution for a shell and a code span for a reader,
/// so a line that prints one closes its own backticks in a place a control cannot find without guessing,
/// and the quoting of the word itself is what a control proves instead
/// (`a_value_with_a_backquote_is_one_word` in the parser's own controls).
///
/// The same in the bytes a path may hold and a text cannot,
/// which a shell reads back only through the escaped run the quoter writes,
/// `"$(printf '\ooo…')"`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOSTILE_BYTES: readonly Buffer[] = [Buffer.from([0x77, 0x6f, 0x72, 0x6b, 0x2d, 0xff])];
/// ```
pub(crate) const HOSTILE_BYTES: &[&[u8]] =
    &[b"work-\xff", b"it's \xff", b"a space \xc3\x28 not utf8"];

/// What:
///  One value a control prints.
/// Some values are bytes that are no text at all.
/// Why:
///   A path is bytes,
/// a branch name or a remote name is a text,
/// and a control tries both through the same printer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AValue = { bytes: Buffer; text: string | undefined };
/// ```
pub fn every_value() -> Vec<Vec<u8>> {
    let mut values: Vec<Vec<u8>> = Vec::new();
    for text in HOSTILE_VALUES {
        values.push(text.as_bytes().to_vec());
    }
    for bytes in HOSTILE_BYTES {
        values.push(bytes.to_vec());
    }
    return values;
}

/// What:
///  The path one value makes,
/// from its bytes.
/// Why:
///   A path is the one thing every printed command of this crate names,
/// and a path may hold any byte but NUL.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathOf = (bytes: Buffer): string => bytes.toString('latin1'); // the bytes, not a decoded text
/// ```
pub fn path_of(bytes: &[u8]) -> std::path::PathBuf {
    use std::os::unix::ffi::OsStrExt;
    return std::path::PathBuf::from(std::ffi::OsStr::from_bytes(bytes));
}

/// What:
///  The commands one printed line presents,
///  each the text between two backticks.
/// Why:
///   Every line of this crate that tells a person to run something puts the command in backticks,
/// so a control takes the command from the line it read rather than from a command it composed itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commandsALinePrints = (line: string): string[] => [...line.matchAll(/`([^`]*)`/g)].map((m) => m[1]);
/// ```
pub fn commands_a_line_prints(line: &str) -> Vec<String> {
    let mut commands: Vec<String> = Vec::new();
    let mut parts = line.split('`');
    // What: the first part before the first backtick is prose, so it is dropped and every other part alternates command and prose.
    // Why:  a command is the piece between one backtick and the next, and reading it from the line is what makes a control
    //       judge the bytes the person actually pastes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // parts.shift(); for (let i = 0; i < parts.length; i += 2) commands.push(parts[i]);
    // ```
    parts.next();
    let mut take_command: bool = true;
    for part in parts {
        if take_command {
            commands.push(String::from(part));
        }
        take_command = !take_command;
    }
    return commands;
}

/// What:
///  The command of one printed line that begins with `opening`,
///  as the line printed it,
///  from that word to the backtick that closes it.
/// Why:
///   A line names two or three commands and a control judges one,
/// and asking for it by the words it opens with keeps the control from naming the rest of the text;
/// reading to the closing backtick is what makes the control judge the bytes a person copies.
///  A value that itself holds a backtick makes the line's backticks ambiguous to a reader,
/// which a control cannot mend and the report of the round records,
/// so this takes the first closing backtick and stops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commandOf = (line: string, opening: string): string => {
///   const start = line.indexOf(opening);
///   const end = line.indexOf('`', start + opening.length);
///   return line.slice(start, end);
/// };
/// ```
pub fn command_of(
    line: &str,
    opening: &str,
) -> String {
    let Some(start) = line.find(opening) else {
        panic!("the line {line:?} prints no command that opens with {opening:?}");
    };
    let Some(end) = line[start..].find('`') else {
        panic!("the command that opens with {opening:?} is never closed in {line:?}");
    };
    return String::from(&line[start..start + end]);
}

/// What:
///  The words a POSIX shell gives a program for one printed command text,
///  with every quoting form removed and nothing run.
/// Why:
///   The printed text is the whole of what a person pastes,
/// so its words are what the program receives;
/// a parser that refuses the shell's own syntax is what makes "the text holds no live command,
/// `;` or backquote beyond the one form the quoter writes" a fact a control can assert rather than a reading of the
/// printer.
///  That one form is the escaped run `"$(printf '\ooo…')"`,
/// which is read here and evaluated nowhere,
/// because it is how the quoter writes a control character or a byte that is not UTF-8,
/// and any other `$(` is refused:
///  it would run.
///
/// # Errors
/// The command text holds a shell construct outside any quoting,
/// which the parser does not evaluate and a shell would.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWords(printed: string): Buffer[]; // throws on an unquoted metacharacter
/// ```
pub fn the_words(printed: &str) -> Result<Vec<Vec<u8>>, String> {
    let bytes: &[u8] = printed.as_bytes();
    let mut words: Vec<Vec<u8>> = Vec::new();
    let mut word: Vec<u8> = Vec::new();
    let mut a_word_has_begun: bool = false;
    let mut at: usize = 0;
    while at < bytes.len() {
        let byte: u8 = bytes[at];
        if byte == b' ' || byte == b'\t' {
            if a_word_has_begun {
                words.push(std::mem::take(&mut word));
                a_word_has_begun = false;
            }
            at += 1;
        } else if byte == b'\'' {
            a_word_has_begun = true;
            at += 1;
            loop {
                let Some(found) = bytes.get(at) else {
                    return Err(String::from("a single quote is never closed"));
                };
                at += 1;
                if *found == b'\'' {
                    break;
                }
                word.push(*found);
            }
        } else if byte == b'"' {
            a_word_has_begun = true;
            at += 1;
            loop {
                let Some(found) = bytes.get(at) else {
                    return Err(String::from("a double quote is never closed"));
                };
                if *found == b'"' {
                    at += 1;
                    break;
                }
                if *found == b'\\' {
                    let Some(escaped) = bytes.get(at + 1) else {
                        return Err(String::from("a backslash ends the text"));
                    };
                    if matches!(*escaped, b'\\' | b'"' | b'$' | b'`' | b'\n') {
                        word.push(*escaped);
                        at += 2;
                        continue;
                    }
                }
                if *found == b'$' && bytes.get(at + 1) == Some(&b'(') {
                    let (escaped, after) = the_escaped_run(bytes, at)?;
                    word.extend_from_slice(escaped.as_slice());
                    at = after;
                    continue;
                }
                word.push(*found);
                at += 1;
            }
        } else if byte == b'\\' {
            let Some(escaped) = bytes.get(at + 1) else {
                return Err(String::from("a backslash ends the text"));
            };
            word.push(*escaped);
            a_word_has_begun = true;
            at += 2;
        } else if byte.is_ascii_alphanumeric() || b"_@%+=:,./-".contains(&byte) {
            word.push(byte);
            a_word_has_begun = true;
            at += 1;
        } else {
            return Err(format!(
                "the command holds `{}` outside any quoting, which a shell reads as syntax",
                char::from(byte)
            ));
        }
    }
    if a_word_has_begun {
        words.push(word);
    }
    return Ok(words);
}

/// What:
///  The bytes one escaped run stands for,
///  read from the `$` of the text `$(printf '\ooo…')`,
///  and the place just after its closing `)`.
/// Why:
///  The run is the one piece of a printed word a shell would run,
/// so it is read here rather than evaluated,
/// and any other command substitution is refused instead of being guessed at.
///
/// # Errors
/// The text at `at` is not that form,
/// or holds a byte outside an octal escape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theEscapedRun = (bytes: Buffer, at: number): [Buffer, number] => decodeOctalRun(bytes.slice(at));
/// ```
fn the_escaped_run(
    bytes: &[u8],
    at: usize,
) -> Result<(Vec<u8>, usize), String> {
    /// The words the quoter writes between the dollar and the escapes,
    /// and the quote that begins them.
    const OPENING: &[u8] = b"$(printf '";
    if bytes.get(at..at + OPENING.len()) != Some(OPENING) {
        return Err(String::from(
            "the command holds a command substitution this parser does not read, and a shell would run it",
        ));
    }
    // What: the bytes the run's escapes stand for, and where the reader has reached.
    // Why:  the run is read once, from its opening words to the quote that closes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const spelled: number[] = []; let cursor = at + OPENING.length;
    // ```
    let mut spelled: Vec<u8> = Vec::new();
    let mut cursor: usize = at + OPENING.len();
    loop {
        let Some(byte) = bytes.get(cursor) else {
            return Err(String::from("an escaped run is never closed"));
        };
        if *byte == b'\'' {
            if bytes.get(cursor + 1) != Some(&b')') {
                return Err(String::from(
                    "an escaped run closes its quote but not its substitution",
                ));
            }
            return Ok((spelled, cursor + 2));
        }
        if *byte != b'\\' {
            return Err(format!(
                "an escaped run holds `{}` where the quoter writes an octal escape",
                char::from(*byte)
            ));
        }
        let (Some(high), Some(middle), Some(low)) = (
            bytes.get(cursor + 1),
            bytes.get(cursor + 2),
            bytes.get(cursor + 3),
        ) else {
            return Err(String::from("an octal escape is not three digits"));
        };
        let Some(value) = octal(*high, *middle, *low) else {
            return Err(String::from("an octal escape is not three digits"));
        };
        spelled.push(value);
        cursor += 4;
    }
}

/// What:
///  The byte three octal digits spell.
/// Why:
///   The escaped run writes every byte it stands for as three octal digits,
/// and a control has to read them back to compare them with the bytes it built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const octal = (high: number, middle: number, low: number): number | undefined => parseInt(String.fromCharCode(high, middle, low), 8);
/// ```
fn octal(
    high: u8,
    middle: u8,
    low: u8,
) -> Option<u8> {
    let high_digit: u8 = char::from(high).to_digit(8)? as u8;
    let middle_digit: u8 = char::from(middle).to_digit(8)? as u8;
    let low_digit: u8 = char::from(low).to_digit(8)? as u8;
    return Some(high_digit * 64 + middle_digit * 8 + low_digit);
}

/// What:
///  The words of one printed command as a list of the words a control expects,
///  compared byte for byte.
/// Why:
///   One assertion says the whole set:
/// the program,
/// every option,
/// and each value as exactly one word with exactly the bytes the control handed in.
///
/// # Errors
/// The command presents a word this control did not expect,
/// or the text holds shell syntax outside any quoting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordsAre(command: string, expected: Buffer[]): void; // throws naming both lists
/// ```
pub fn expect_words(
    command: &str,
    expected: &[Vec<u8>],
) -> Result<(), String> {
    let found: Vec<Vec<u8>> = the_words(command)?;
    if found != expected {
        return Err(format!(
            "the command {command:?} reads as {found:?}, and the control expected {expected:?}"
        ));
    }
    return Ok(());
}

// What: this file declares no `tests` module of its own, and this is why.
// Why:  the controls belong with the program, so the reason is written where a reader looks for them and
//       no doc comment is left standing over nothing.
//       Their subject is the parser above; they read every awkward value back through a real shell with
//       the quoting a printed command is written in, and that quoting belongs to the program's own repair
//       folder, which this crate may not name. So they stayed with the program's tests, beside the file
//       that holds the quoting they read
//       (`package/git-policy/cli/src/native/testing/the_words_a_printed_command_holds_tests.rs`).
//
// In TS you'd write (pseudocode):
// ```ts
// // no `describe()` here: see the program's test of the printed command.
// ```
