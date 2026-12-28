//! What:
//!  Quoting of bytes that are printed inside a shell command for a person to copy and run.
//! Why:
//!  A path or a kernel argument can hold spaces,
//! quotes,
//! `;`,
//! `$(...)` or bytes that are not UTF-8.
//! Printed bare,
//! a pasted command runs whatever follows the separator or substitution,
//! or passes the wrong arguments.
//!
//! What one word is spelled from:
//!  a value of safe characters is printed as it is;
//!  a value with no single quote and no backslash before a backslash,
//!  quote,
//!  tab or line break is one pair of single quotes around the whole value;
//!  a value with no `"`,
//!  `$`,
//!  backquote,
//!  backslash or `!` and no control other than tab or line break is one pair of double quotes;
//!  every other value is a run of three kinds of piece,
//!  in the value's own byte order:
//!  a **literal run**,
//!  which is the value's bytes inside one pair of single quotes,
//!  with a line break kept as the line break itself;
//!  an **escaped run**,
//!  which is `"$(printf '\ooo…')"`,
//!  one three-digit octal escape per byte,
//!  for every byte a shell may not be handed as text
//!  (a control character other than the line break,
//!  and a byte that is not UTF-8);
//!  and one of the two bytes a single quote cannot hold,
//!  `\'` for a single quote and `\\` for a backslash,
//!  written outside any quotes.
//!
//! The shells this form was measured in,
//!  and why these pieces:
//!  bash 5.2.21,
//!  zsh 5.9,
//!  ksh 93u+m/1.0.8,
//!  and fish 3.7.0.
//!  Each of them reads every kind of word to the same bytes through these pieces,
//!  and so do bash 5.3.20,
//!  zsh 5.9.2 and fish 4.9.3 on the owner's workstation
//!  (`worktree/shell_quote_tests.rs`,
//!  `every_shell_reads_every_kind_of_word_to_the_same_bytes`,
//!  which prints each shell's version beside its findings).
//!  Three forms a reader might expect are not here,
//!  and each was measured to fail one of the four:
//!  the ANSI-C form `$'…'` that this module printed until issue 6833 is read by bash,
//!  zsh and ksh and by no fish,
//!  whose own words are `fish: Expected a variable name after this $.` and status 127;
//!  ksh reads a `\xHH` escape in that form as one number of up to four hexadecimal digits,
//!  so `$'a\x09b'` is the character `U+009B` there and not a tab and a `b`;
//!  a command substitution on its own drops every line break at the end of what it writes,
//!  in all four shells,
//!  so a name that ends in one would print as another name;
//!  fish reads a single-quoted run as three characters a POSIX shell reads as two,
//!  because `\\` and `\'` are escapes inside fish's single quotes,
//!  so a backslash is written outside the quotes and never inside them.
//!
//! The line break is the line break itself:
//!  no escape form is read by all four shells,
//!  so a value that holds one prints a command of more than one line,
//!  and the person pasting it pastes every line of it.
//!  Every other control character is escaped,
//!  because a printed `ESC` or carriage return drives the terminal that prints it.
//!
//! The one program the form needs:
//!  `printf`,
//!  which every one of the four shells runs as its own builtin,
//!  so no program outside the shell is started.
//!  fish reads this substitution from 3.4.0 on
//!  (`fish-shell/CHANGELOG.rst`,
//!  "fish 3.4.0",
//!  where `$(cmd)` was given the meaning of `(cmd)` inside double quotes);
//!  in a shell without a `printf` the pasted word writes its escapes as text instead,
//!  which is the wrong name rather than no command.
//!  A NUL byte is no word a program can receive,
//!  so no spelling of one is offered.
//!
//! pwsh 7+:
//!  pwsh reads one single-quoted or double-quoted word as one argument,
//!  and reads a run of pieces side by side as several arguments,
//!  so it reads no `\'`,
//!  no `\\` outside quotes and no `"$(printf ...)"` as part of a word.
//!  The quoter therefore chooses a single-piece spelling whenever one exists for all four shells and pwsh.
//!  pwsh also reads the typographic quotes U+2018 to U+201B as single quotes
//!  and U+201C to U+201E as double quotes
//!  (`CharTraits.cs`,
//!  `IsSingleQuote` and `IsDoubleQuote`,
//!  tag v7.7.1),
//!  so a value holding one of the first four takes the double-quoted spelling when that one works,
//!  one holding one of the last three takes the single-quoted spelling,
//!  and one holding both kinds takes the fallback and its sentence.
//!  The sentence's pwsh single-quoted word doubles each of the first four as it doubles the plain apostrophe.
//!  A value with no common spelling keeps the form bash,
//!  zsh,
//!  ksh and fish read,
//!  and `pwsh_note_for_line` adds one short sentence naming what to type in pwsh
//!  (or that pwsh cannot pass a byte outside UTF-8).
//!  The process keeps only the newest fallback spellings a diagnostic line can need,
//!  so a long-lived service that meets many names does not keep them all.
//!
//! What the four shells are for:
//!  the printed command is for bash,
//!  zsh,
//!  ksh and fish.
//!  `dash` reads these pieces too,
//!  and nothing here is built for it:
//!  whether the wrapper's printed commands are also meant for it is the owner's to decide,
//!  and the open question stands in `doc/handover/questions-for-the-owner.md`
//!  under the heading `Veto open: a printed command is read the same by bash, zsh, ksh and fish`.
//!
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
//! shellQuote({ value: "it's" }); // "'it'\\'s'"
//! shellQuote({ value: "a\tb" }); // "'a'\"$(printf '\\011')\"'b'"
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

/// What:
///  Whether pwsh 7+ reads a character as a single quote.
/// Why:
///  pwsh's `IsSingleQuote` in `CharTraits.cs` at tag v7.7.1 accepts the plain apostrophe
///  and U+2018,
///  U+2019,
///  U+201A and U+201B,
///  and any of them can close a single-quoted string or must be doubled inside one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isPwshSingleQuote = (c: string): boolean => ["'", "\u2018", "\u2019", "\u201a", "\u201b"].includes(c);
/// ```
fn is_pwsh_single_quote(character: char) -> bool {
    return matches!(
        character,
        '\'' | '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}'
    );
}

/// What:
///  Whether pwsh 7+ reads a character as a double quote.
/// Why:
///  pwsh's `IsDoubleQuote` in `CharTraits.cs` at tag v7.7.1 accepts the plain double quote
///  and U+201C,
///  U+201D and U+201E,
///  and any of them can close a double-quoted string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isPwshDoubleQuote = (c: string): boolean => ['"', '\u201c', '\u201d', '\u201e'].includes(c);
/// ```
fn is_pwsh_double_quote(character: char) -> bool {
    return matches!(character, '"' | '\u{201C}' | '\u{201D}' | '\u{201E}');
}

/// What:
///  The escaped run spelling of one byte:
///  a backslash and the byte's value as three octal digits.
/// Why:
///  `printf` reads three octal digits the same in all four shells and in `dash`,
///  where a `\xHH` escape is dash's own text and ksh's own number of any length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const escapedByte = (byte: number): string => `\\${byte.toString(8).padStart(3, '0')}`;
/// ```
fn escaped_byte(byte: u8) -> String {
    return format!("\\{byte:03o}");
}

/// What:
///  Whether every byte of a value is one a shell reads back unquoted,
///  and the value does not begin with `=`,
///  `@` or `,`,
///  and the value is not `--%`.
/// Why:
///   A value of only bare bytes needs no quotes,
///  except one that begins with `=`,
///  which zsh expands as the name of a program in its search path
///  (`=ls` is `/usr/bin/ls` there,
///  and `=ab` is not found at all):
///  measured,
///  `printf '%s' =ab` prints nothing in zsh and the three characters in bash,
///  ksh and fish.
///  pwsh 7.7.1 reads a bare word beginning with `@` as a splat of a variable,
///  so `@ab` passes no word at all,
///  and reads `--%` as its stop-parsing token even inside quotes;
///  a bare word beginning with `,` is read there as a list holding the quoted text,
///  measured `,ab` passing `272c61620027`,
///  so the three are not printed bare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.length > 0 && ![0x3d, 0x40, 0x2c].includes(value[0]) && value !== '--%' && bytes.every((byte) => isBare(byte))
/// ```
fn reads_as_bare(value: &[u8]) -> bool {
    if matches!(value.first(), Some(b'=' | b'@' | b',')) || value == b"--%" {
        return false;
    }
    for byte in value {
        if !is_bare(*byte) {
            return false;
        }
    }
    return true;
}

/// What:
///  The single-quoted spelling of a value when bash,
///  zsh,
///  ksh,
///  fish and pwsh 7+ all read it to the value's own bytes.
/// Why:
///   Single quotes are literal in all five shells,
///  except that fish reads a backslash before a backslash,
///  a single quote,
///  a line break or a tab as an escape,
///  and pwsh reads the plain apostrophe and U+2018 to U+201B as single quotes that end or double.
///  A value with none of those five and no backslash before one of the four fish escapes
///  can therefore be one pair of single quotes everywhere,
///  including a literal tab or line break and a typographic double quote,
///  so a name with an ordinary backslash needs no shell-specific sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const singleQuotedReadByAll = (value: Buffer): string | undefined => {
///   const text = decodeUtf8(value); if (text === undefined) return undefined;
///   if ([...text].some((c) => isPwshSingleQuote(c))) return undefined;
///   if ([...text].some((c) => c !== '\n' && c !== '\t' && isControl(c))) return undefined;
///   for (let i = 0; i < text.length; i++) if (text[i] === '\\' && (i + 1 === text.length || "\\'\n\t".includes(text[i + 1]))) return undefined;
///   return `'${text}'`;
/// };
/// ```
fn single_quoted_word_read_by_all(value: &[u8]) -> Option<String> {
    // What: the value as UTF-8 text, or nothing when a byte is not UTF-8 and must be written by printf.
    // Why:  a single-quoted pwsh string is text and cannot carry a byte outside UTF-8.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text: string; try { text = value.toString('utf8'); } catch { return undefined; }
    // ```
    let text: &str = match std::str::from_utf8(value) {
        Ok(decoded) => decoded,
        Err(_) => return None,
    };
    // What: whether the value holds a quote character pwsh reads as a single quote.
    // Why:  each shell holds a single quote differently,
    //       so no single pair of quotes carries a plain or typographic single quote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ([...text].some((c) => isPwshSingleQuote(c))) return undefined;
    // ```
    for character in text.chars() {
        if is_pwsh_single_quote(character) {
            return None;
        }
    }
    // What: every character that is a control other than a tab or a line break fails the form.
    // Why:  an ESC or carriage return printed raw drives the terminal that prints the command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const character of text) if (character !== '\n' && character !== '\t' && isControl(character)) return undefined;
    // ```
    for character in text.chars() {
        if character == '\n' || character == '\t' {
            continue;
        }
        if is_control(character) {
            return None;
        }
    }
    // What: the bytes of the text, read only to look at the byte after each backslash.
    // Why:  fish gives a backslash before a backslash,
    //  a quote,
    //  a line break or a tab the meaning of an escape,
    //  while the other four keep it literal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = Buffer.from(text, 'utf8');
    // ```
    let bytes: &[u8] = text.as_bytes();
    // What: where the scan stands in the bytes.
    // Why:  the byte after a backslash is the one that decides whether fish reads the run differently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let at = 0;
    // ```
    let mut at: usize = 0;
    while at < bytes.len() {
        if bytes[at] == b'\\' {
            let next: &u8 = bytes.get(at + 1)?;
            if matches!(*next, b'\\' | b'\'' | b'\n' | b'\t') {
                return None;
            }
        }
        at += 1;
    }
    // What: one pair of single quotes around the whole text.
    // Why:  every shell of the five reads this run to exactly the value's bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `'${text}'`;
    // ```
    return Some(format!("'{text}'"));
}

/// What:
///  The double-quoted spelling of a value when bash,
///  zsh,
///  ksh,
///  fish and pwsh 7+ all read it to the value's own bytes.
/// Why:
///  A value with an apostrophe or a typographic single quote cannot be one single-quoted run in pwsh,
///  and a double-quoted run holds those literally in all five shells.
///  The characters the five shells expand or escape inside double quotes
///  (`"`,
///  typographic double quotes U+201C to U+201E in pwsh,
///  `$`,
///  backquote,
///  backslash,
///  and `!` where bash and zsh expand history in an interactive shell)
///  and a control other than a tab or a line break keep this form away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const doubleQuotedReadByAll = (value: Buffer): string | undefined => {
///   const text = decodeUtf8(value); if (text === undefined) return undefined;
///   for (const c of text) { if (isPwshDoubleQuote(c) || '$`\\!'.includes(c)) return undefined; if (c !== '\n' && c !== '\t' && isControl(c)) return undefined; }
///   return `"${text}"`;
/// };
/// ```
fn double_quoted_word_read_by_all(value: &[u8]) -> Option<String> {
    // What: the value as UTF-8 text, or nothing when a byte is not UTF-8.
    // Why:  a double-quoted pwsh string is text and cannot hold a byte outside UTF-8.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text: string; try { text = value.toString('utf8'); } catch { return undefined; }
    // ```
    let text: &str = match std::str::from_utf8(value) {
        Ok(decoded) => decoded,
        Err(_) => return None,
    };
    for character in text.chars() {
        // What: whether this character closes a double-quoted word in pwsh or is expanded or treated as an escape in any of the five.
        // Why:  the form is only common when every character inside the quotes is literal in every shell.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (isPwshDoubleQuote(character) || '$`\\!'.includes(character)) return undefined;
        // ```
        if is_pwsh_double_quote(character) || matches!(character, '$' | '`' | '\\' | '!') {
            return None;
        }
        if character == '\n' || character == '\t' {
            continue;
        }
        if is_control(character) {
            return None;
        }
    }
    // What: one pair of double quotes around the whole text.
    // Why:  every shell of the five reads this run to exactly the value's bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `"${text}"`;
    // ```
    return Some(format!("\"{text}\""));
}

/// What:
///  The spelling pwsh 7+ alone reads for a value that has no common spelling,
///  or nothing when pwsh cannot carry the value at all.
/// Why:
///  The person at pwsh is told what to type in place of the printed word.
///  pwsh's single-quoted string is literal and doubles each plain or typographic single quote,
///  so every printable UTF-8 text with a tab or line break has one;
///  a byte outside UTF-8 and a control other than those two have none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pwshSingleQuoted = (value: Buffer): string | undefined => {
///   const text = decodeUtf8(value); if (text === undefined || text === '--%') return undefined;
///   if ([...text].some((c) => c !== '\n' && c !== '\t' && isControl(c))) return undefined;
///   return `'${[...text].map((c) => isPwshSingleQuote(c) ? c + c : c).join('')}'`;
/// };
/// ```
fn pwsh_single_quoted_word(value: &[u8]) -> Option<String> {
    // What: the value as UTF-8 text, or nothing when a byte is not UTF-8.
    // Why:  pwsh hands a native program text, never a byte that is not UTF-8.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text: string; try { text = value.toString('utf8'); } catch { return undefined; }
    // ```
    let text: &str = match std::str::from_utf8(value) {
        Ok(decoded) => decoded,
        Err(_) => return None,
    };
    // What: whether the value is exactly pwsh's stop-parsing token.
    // Why:  pwsh drops a word that is `--%` even when it is quoted, so no spelling passes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (text === '--%') return undefined;
    // ```
    if text == "--%" {
        return None;
    }
    for character in text.chars() {
        if character == '\n' || character == '\t' {
            continue;
        }
        if is_control(character) {
            return None;
        }
    }
    // What: the text inside one pair of single quotes, with every plain or typographic single quote doubled.
    // Why:  pwsh reads that as the value's own characters, with no expansion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quoted = [...text].map((c) => isPwshSingleQuote(c) ? c + c : c).join('');
    // return `'${quoted}'`;
    // ```
    let mut quoted: String = String::from("'");
    for character in text.chars() {
        if is_pwsh_single_quote(character) {
            quoted.push(character);
        }
        quoted.push(character);
    }
    quoted.push('\'');
    return Some(quoted);
}

/// What:
///  Whether the spelling `shell_quote` answers for a value is read by pwsh 7+ to the value's own bytes.
/// Why:
///  A control asks pwsh only for the words whose common spelling is for it,
///  and asks the fallback sentence for the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const printedWordIsForPwsh = (value: Buffer): boolean => value.length === 0 || readsAsBare(value) || (value.toString('latin1') !== '--%' && (singleQuotedReadByAll(value) !== undefined || doubleQuotedReadByAll(value) !== undefined));
/// ```
pub fn printed_word_is_for_pwsh(value: &[u8]) -> bool {
    if value.is_empty() || reads_as_bare(value) {
        return true;
    }
    if value == b"--%" {
        return false;
    }
    return single_quoted_word_read_by_all(value).is_some()
        || double_quoted_word_read_by_all(value).is_some();
}

/// What:
///  The most fallback spellings the process keeps.
/// Why:
///   A diagnostic line's sentence names the fallback words that line holds.
///  The wrapper's own messages name at most five paths before counting the rest
///  (`how_many_paths_a_message_names.rs`)
///  and one command line quotes at most three command words beside them
///  (`clearing_words` in `stale_ref_lock_message.rs`),
///  so sixteen holds every word a line of this program needs to name,
///  while bounding memory and search in a commit service that runs for days and meets many names.
///  A word quoted and never printed is dropped with the oldest words as newer ones arrive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FALLBACK_SPELLINGS_KEPT = 16;
/// ```
const FALLBACK_SPELLINGS_KEPT: usize = 16;

/// What:
///  The fallback spellings this process has printed,
///  each with the spelling pwsh alone reads for the same bytes or nothing when pwsh cannot carry it.
/// Why:
///   A printed command line is built in many places,
///  and the final line a person reads adds one short sentence naming what to type in pwsh
///  when any word of it has no common spelling.
///  The registry lets that final line find the fallback words the quoter actually printed,
///  keeping only the newest words so a long-lived process does not grow without an end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fallbackSpellings = new Map<string, string | undefined>();
/// ```
static FALLBACK_SPELLINGS: std::sync::OnceLock<std::sync::Mutex<Vec<(String, Option<String>)>>> =
    std::sync::OnceLock::new();

/// What:
///  Remember one fallback spelling and the spelling pwsh alone reads for its value,
///  keeping only the newest `FALLBACK_SPELLINGS_KEPT` words.
/// Why:
///  The line writer reads the registry to say what the person at pwsh should type instead,
///  and the commit service runs for days,
///  so the list must not keep every name the process ever quoted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rememberFallback = (value: Buffer, spelling: string): void => {
///   fallbackSpellings.delete(spelling); fallbackSpellings.set(spelling, pwshSingleQuoted(value));
///   while (fallbackSpellings.size > FALLBACK_SPELLINGS_KEPT) fallbackSpellings.delete(fallbackSpellings.keys().next().value);
/// };
/// ```
fn remember_fallback(
    value: &[u8],
    spelling: &str,
) {
    // What: the registry, made on the first fallback spelling.
    // Why:  no command that prints only common spellings starts a lock or keeps a list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const registry = fallbackSpellings; // already a Map here
    // ```
    let registry: &std::sync::Mutex<Vec<(String, Option<String>)>> =
        FALLBACK_SPELLINGS.get_or_init(|| return std::sync::Mutex::new(Vec::new()));
    // What: the list behind the lock, or the list a panicking holder left.
    // Why:  one panic while holding the lock must not make every later printed command fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = registry; // JS has no poisoned lock
    // ```
    let mut entries = match registry.lock() {
        Ok(entries) => entries,
        Err(poisoned) => poisoned.into_inner(),
    };
    remember_fallback_in(&mut entries, value, spelling);
}

/// What:
///  Add one spelling and its pwsh word to a list,
///  moving a repeated spelling to the newest place and dropping the oldest beyond the bound.
/// Why:
///  The registry needs the newest words a line can name,
///  and a test can drive this list without the process-wide lock or other controls' words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rememberIn = (entries: [string, string?][], value: Buffer, spelling: string) => {
///   const at = entries.findIndex(([s]) => s === spelling); if (at >= 0) entries.splice(at, 1);
///   entries.push([spelling, pwshSingleQuoted(value)]);
///   while (entries.length > FALLBACK_SPELLINGS_KEPT) entries.shift();
/// };
/// ```
fn remember_fallback_in(
    entries: &mut Vec<(String, Option<String>)>,
    value: &[u8],
    spelling: &str,
) {
    // What: drop an older copy of the same spelling, so the repeated word stands at the newest end.
    // Why:  a word written on the latest line must stay while the line is built, even if it was first seen days earlier.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = entries.findIndex(([s]) => s === spelling); if (at >= 0) entries.splice(at, 1);
    // ```
    if let Some(at) = entries.iter().position(|entry| return entry.0 == spelling) {
        entries.remove(at);
    }
    // What: the spelling and pwsh's own single-quoted word for the same bytes.
    // Why:  the line writer needs both, and the answer for a word outside UTF-8 is nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // entries.push([spelling, pwshSingleQuoted(value)]);
    // ```
    entries.push((String::from(spelling), pwsh_single_quoted_word(value)));
    // What: drop the oldest entries while the list holds more than a line can need.
    // Why:  the service lives for days and may write about many names, so memory and search stay bounded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (entries.length > FALLBACK_SPELLINGS_KEPT) entries.shift();
    // ```
    while entries.len() > FALLBACK_SPELLINGS_KEPT {
        entries.remove(0);
    }
}

/// What:
///  The one short sentence a printed line adds when it holds a fallback word,
///  naming what to type in pwsh instead,
///  or nothing when the line holds no fallback word or already states the sentence.
/// Why:
///   The four shells the printed command is for are bash,
///  zsh,
///  ksh and fish,
///  and pwsh reads the fallback spelling differently;
///  the person at pwsh reads which shell it is not for and the word to type there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pwshNoteForLine = (line: string): string | undefined => {
///   if (line.includes('Not for pwsh')) return undefined;
///   const found = [...fallbackSpellings].filter(([spelling]) => line.includes(spelling));
///   if (found.length === 0) return undefined;
///   if (found.some(([, word]) => word === undefined)) return 'Not for pwsh, which cannot pass this name.';
///   const words = [...new Set(found.map(([, word]) => word))].map((word) => `\`${word}\``).join(' or ');
///   return `Not for pwsh; in pwsh type ${words} instead.`;
/// };
/// ```
pub fn pwsh_note_for_line(line: &str) -> Option<String> {
    // What: whether the line already carries the sentence, so a second writer adds it once.
    // Why:  a line may pass through more than one writer, and the sentence is said once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (line.includes('Not for pwsh')) return undefined;
    // ```
    if line.contains("Not for pwsh") {
        return None;
    }
    // What: the registry, or nothing before any fallback spelling was printed.
    // Why:  a process that printed only common spellings has no fallback word to name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const registry = fallbackSpellings; if (registry === undefined) return undefined;
    // ```
    let registry = FALLBACK_SPELLINGS.get()?;
    // What: the registered spellings, or the list a panicking holder left.
    // Why:  a poisoned lock still holds every spelling the process printed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = registry;
    // ```
    let entries = match registry.lock() {
        Ok(entries) => entries,
        Err(poisoned) => poisoned.into_inner(),
    };
    // What: the spellings longest first, so a longer word is found before a word it contains.
    // Why:  one fallback spelling may be a prefix of another, and the longer one names the whole word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ordered = [...entries].sort((a, b) => b[0].length - a[0].length);
    // ```
    let mut ordered: Vec<&(String, Option<String>)> = entries.iter().collect();
    ordered.sort_by(|left, right| return right.0.len().cmp(&left.0.len()));
    // What: the line with each found spelling blanked out, so a shorter spelling inside it is not found again.
    // Why:  each fallback word is named once, and its own characters do not hide or repeat another word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let remaining = line;
    // ```
    let mut remaining: String = String::from(line);
    // What: the pwsh words to type, each once, in the order found.
    // Why:  the sentence names the replacement for every fallback word the line holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const replacements: string[] = [];
    // ```
    let mut replacements: Vec<String> = Vec::new();
    // What: whether one found fallback word has no spelling pwsh can carry.
    // Why:  the sentence then says pwsh cannot pass the name rather than naming a replacement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let impossible = false;
    // ```
    let mut impossible: bool = false;
    for entry in ordered {
        let spelling: &str = entry.0.as_str();
        // What: each place in the line this spelling still stands.
        // Why:  one command may name the same awkward path twice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (remaining.includes(spelling)) { ... }
        // ```
        while remaining.contains(spelling) {
            let Some(index) = remaining.find(spelling) else {
                break;
            };
            // What: the same length of spaces, so the found word cannot be found again.
            // Why:  a second scan of the shorter words must not match inside this one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // remaining = remaining.slice(0, index) + ' '.repeat(spelling.length) + remaining.slice(index + spelling.length);
            // ```
            let blank: String = " ".repeat(spelling.len());
            remaining.replace_range(index..index + spelling.len(), blank.as_str());
            match &entry.1 {
                Some(word) => {
                    if !replacements.contains(word) {
                        replacements.push(word.clone());
                    }
                }
                None => impossible = true,
            }
        }
    }
    if impossible {
        return Some(String::from("Not for pwsh, which cannot pass this name."));
    }
    if replacements.is_empty() {
        return None;
    }
    // What: each pwsh word in backticks, joined as alternatives.
    // Why:  the person reads the exact word to type in place of the printed one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = replacements.map((word) => `\`${word}\``).join(' or ');
    // ```
    let words: String = replacements
        .iter()
        .map(|word| return format!("`{word}`"))
        .collect::<Vec<String>>()
        .join(" or ");
    // What: the one sentence the printed line adds.
    // Why:  it states the command is not for pwsh and names what to type there instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `Not for pwsh; in pwsh type ${words} instead.`;
    // ```
    return Some(format!("Not for pwsh; in pwsh type {words} instead."));
}

/// What:
///  The pieces one word is spelled from,
///  built in the value's own byte order:
///  a run of characters waiting to be single-quoted,
///  a run of bytes waiting to be escaped,
///  and the text spelled so far.
/// Why:
///  Two bytes of a value need no run (`'` and `\`),
///  and a run that ends must be closed before the next piece begins,
///  so each of the three kinds is appended here rather than in the quoting loop.
struct SpelledWord {
    /// The text spelled so far,
    /// which is the answer once the value is finished.
    text: String,
    /// The characters of the literal run that is still open,
    /// which are text by construction.
    literal: String,
    /// The bytes of the escaped run that is still open.
    escaped: Vec<u8>,
}

impl SpelledWord {
    /// What:
    ///  An empty spelling.
    /// Why:
    ///  The quoting loop fills it one character of the value at a time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const spelled = { text: '', literal: '', escaped: [] };
    /// ```
    fn new() -> Self {
        return Self {
            text: String::new(),
            literal: String::new(),
            escaped: Vec::new(),
        };
    }

    /// What:
    ///  Write the open literal run into the text and empty it.
    /// Why:
    ///  A run is only a run while the pieces after it are of its own kind,
    ///  and every other piece begins with this one closed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (literal !== '') { text += `'${literal}'`; literal = ''; }
    /// ```
    fn close_the_literal_run(&mut self) {
        if self.literal.is_empty() {
            return;
        }
        // What: the run's characters inside one pair of single quotes, which every shell reads as themselves.
        // Why:  this is the piece a space, a `$`, a backtick, a quote-free byte of text or a line break crosses in.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.text += `'${self.literal}'`; self.literal = '';
        // ```
        self.text.push('\'');
        self.text.push_str(self.literal.as_str());
        self.text.push('\'');
        self.literal.clear();
    }

    /// What:
    ///  Write the open escaped run into the text and empty it,
    ///  as one substitution whose `printf` spells each byte in octal.
    /// Why:
    ///  The substitution is what all four shells read these bytes through,
    ///  and its double quotes keep the shell from splitting on a tab or a space.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (escaped.length > 0) { text += `"$(printf '${escaped.map(escape).join('')}')"`; escaped = []; }
    /// ```
    fn close_the_escaped_run(&mut self) {
        if self.escaped.is_empty() {
            return;
        }
        // What: the run's bytes as three-digit octal escapes, one per byte, in the order the value holds them.
        // Why:  `printf` reads each escape as exactly one byte, whatever byte follows the escape.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const payload = self.escaped.map(escapedByte).join('');
        // ```
        let payload: String = self
            .escaped
            .iter()
            .copied()
            .map(escaped_byte)
            .collect::<String>();
        // What: the substitution around that payload, inside the double quotes that stop the shell splitting it.
        // Why:  this is the form all four shells read the same, and `printf` is a builtin of each of them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.text += `"$(printf '${payload}')"`; self.escaped = [];
        // ```
        self.text
            .push_str(format!("\"$(printf '{payload}')\"").as_str());
        self.escaped.clear();
    }

    /// What:
    ///  Add one character of the value to the literal run.
    /// Why:
    ///   A space,
    ///  a `$`,
    ///  a backtick,
    ///  a line break or a character of text reaches a shell unchanged inside single quotes,
    ///  so it is the character itself in the run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spelled.closeTheEscapedRun(); spelled.literal += text;
    /// ```
    fn literal_text(
        &mut self,
        text: &str,
    ) {
        self.close_the_escaped_run();
        self.literal.push_str(text);
    }

    /// What:
    ///  Add one byte to the escaped run.
    /// Why:
    ///  A control character or a byte that is not UTF-8 cannot be printed as text,
    ///  and `printf` writes it from its octal escape.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spelled.closeTheLiteralRun(); spelled.escaped.push(byte);
    /// ```
    fn escaped_byte(
        &mut self,
        byte: u8,
    ) {
        self.close_the_literal_run();
        self.escaped.push(byte);
    }

    /// What:
    ///  End the word with one byte written outside every quote,
    ///  which is `\'` or `\\`.
    /// Why:
    ///   A single quote cannot be held inside a single-quoted run,
    ///  and fish reads a backslash inside one as an escape of its own,
    ///  so both are written where a backslash quotes the byte after it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spelled.closeBothRuns(); spelled.text += `\\${byte}`;
    /// ```
    fn outside_the_quotes(
        &mut self,
        byte: u8,
    ) {
        self.close_the_literal_run();
        self.close_the_escaped_run();
        // What: the backslash and then the byte as text, which every shell reads as that one byte.
        // Why:  this is the only place a backslash stands in the printed word.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.text += `\\${String.fromCharCode(byte)}`;
        // ```
        self.text.push('\\');
        self.text.push(char::from(byte));
    }

    /// What:
    ///  The finished text,
    ///  with the last open run written.
    /// Why:
    ///  A value's last piece is a run as often as not,
    ///  and a run is written when the piece after it ends it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spelled.closeBothRuns(); return spelled.text;
    /// ```
    fn finish(mut self) -> String {
        self.close_the_literal_run();
        self.close_the_escaped_run();
        return self.text;
    }
}

/// What:
///  Quote bytes so bash,
///  zsh,
///  ksh and fish read them back as one word with the same bytes.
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
        // What: two single quotes, which every shell of the five reads as one empty word.
        // Why:  an empty word must reach the program as an argument, not disappear.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return "''";
        // ```
        return String::from("''");
    }
    if reads_as_bare(value) {
        // What: the value's bytes as text, which is the word itself; a value of bare bytes is all ASCII.
        // Why:  a caller that prints a path like `../topic` reads best with no quotes in the way.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return value.toString('latin1');
        // ```
        return value.iter().copied().map(char::from).collect();
    }
    // What: whether the value is pwsh's stop-parsing token, which no pwsh quote makes a word.
    // Why:  it must take the fallback sentence so the person at pwsh is told the command is not for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const notStopParsingToken = value.toString('latin1') !== '--%';
    // ```
    let not_stop_parsing_token: bool = value != b"--%";
    if not_stop_parsing_token {
        if let Some(word) = single_quoted_word_read_by_all(value) {
            // What: the whole value inside one pair of single quotes, which all five shells read the same.
            // Why:  a plain printable name keeps the spelling the old form gave it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return word;
            // ```
            return word;
        }
        if let Some(word) = double_quoted_word_read_by_all(value) {
            // What: the whole value inside one pair of double quotes, which all five shells read the same.
            // Why:  a name with an apostrophe can reach pwsh this way without an escape it does not read.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return word;
            // ```
            return word;
        }
    }
    // What: the word being spelled, one piece at a time, in the value's own byte order.
    // Why:  the three pieces a word is made of have to be written in that order and only once each run ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const spelled = SpelledWord.new();
    // ```
    let mut spelled: SpelledWord = SpelledWord::new();
    for chunk in value.utf8_chunks() {
        for character in chunk.valid().chars() {
            if character == '\'' {
                spelled.outside_the_quotes(b'\'');
                continue;
            }
            if character == '\\' {
                spelled.outside_the_quotes(b'\\');
                continue;
            }
            // What: the character's own UTF-8 bytes, in a buffer of four (the most one character takes).
            // Why:  a character that is not the line break and is a control character must be escaped,
            //       and one that is text goes into the literal run as its own bytes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const bytes = Buffer.from(character, 'utf8');
            // ```
            let mut buffer: [u8; 4] = [0; 4];
            let text: &str = character.encode_utf8(&mut buffer);
            if character != '\n' && is_control(character) {
                for byte in text.as_bytes() {
                    spelled.escaped_byte(*byte);
                }
                continue;
            }
            spelled.literal_text(text);
        }
        for byte in chunk.invalid() {
            spelled.escaped_byte(*byte);
        }
    }
    // What: the old POSIX and fish spelling, used for a word no common spelling carries.
    // Why:  it still reaches bash, zsh, ksh and fish as the value's bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fallback = spelled.finish();
    // ```
    let fallback: String = spelled.finish();
    remember_fallback(value, fallback.as_str());
    return fallback;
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
    // Why:  the quoting may put a quote or a `$(` in front of the value, so the value's bytes are what the program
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

/// How long a control gives a real shell it starts to read the words it was handed.
/// Why:
///  A `printf` of a few bytes answers in milliseconds,
///  and a shell that has not answered in this long is a child the harness would otherwise hold.
///  It stands here rather than in the sidecar because a control of the program starts a real shell through this
///  file too,
///  and a `#[cfg(test)]` module of a dependency is not compiled when the depending crate builds its tests:
///  the switch a depending crate's controls ask for is the one that compiles this line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORDS_CEILING = Duration.seconds(20);
/// ```
#[cfg(any(test, feature = "test-only-switches"))]
pub const WORDS_CEILING: std::time::Duration = std::time::Duration::from_secs(20);

/// Shell quoting controls stay out of the release executable.
#[cfg(test)]
#[path = "quoting_bytes_for_a_shell_command_tests.rs"]
pub(crate) mod tests;
