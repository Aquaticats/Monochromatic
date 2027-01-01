//! Controls for the shell quoting:
//! the form chosen for each kind of value,
//! the two builders an operand of a printed command is written through,
//! a round trip through a real shell,
//! for hostile values (a separator,
//! a substitution,
//! quotes,
//! a newline,
//! bytes that are not UTF-8),
//! and the control that asks every kind of word of every real shell the printed command is for.
//!
//! The shells that control measured on the round's rented machine (Ubuntu 24.04),
//! and the versions it found:
//! bash 5.2.21,
//! zsh 5.9,
//! ksh 93u+m/1.0.8,
//! and fish 3.7.0,
//! with `dash` measured beside them and required by nothing.
//! On the owner's workstation it found bash 5.3.20,
//! zsh 5.9.2 and fish 4.9.3.
//! The control prints each version it found and each shell it skipped.

use super::super::what_pwsh_reads_differently_and_the_note_about_it::{
    FALLBACK_SPELLINGS_KEPT,
    pwsh_note_for_line,
    remember_fallback_in,
};
use super::*;
use std::os::unix::ffi::OsStrExt;
use std::process::Command;

/// A value of safe characters is printed as it is,
/// the empty value as two quotes,
/// anything else in single quotes,
/// with each single quote spelled `\'`,
/// and a value that begins with `=` in quotes,
/// because zsh expands such a word as a program's name.
#[test]
fn each_kind_of_value_gets_its_form() {
    assert_eq!(shell_quote(b""), "''");
    assert_eq!(
        shell_quote(b"/mnt/work-1_a.b,c=d:e@f%g+h"),
        "/mnt/work-1_a.b,c=d:e@f%g+h"
    );
    assert_eq!(shell_quote(b"=ab"), "'=ab'");
    for split_by_pwsh in ["-x.env", "-a:b", "ab,", "a,,b", "a,@b", "a,-b.c"] {
        assert_eq!(
            shell_quote(split_by_pwsh.as_bytes()),
            format!("'{split_by_pwsh}'"),
            "pwsh reads the bare word as more than one word, or not at all"
        );
    }
    assert_eq!(shell_quote(b"-rf"), "-rf");
    assert_eq!(
        shell_quote(b"/mnt/work; sudo reboot"),
        "'/mnt/work; sudo reboot'"
    );
    // What: the apostrophe is held inside double quotes, which bash, zsh, ksh, fish and pwsh all read as one word.
    // Why:  the old single-quote escape `'it'\\''s'` is three pieces in a row, and pwsh makes three arguments of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(shellQuote(Buffer.from("it's"))).toBe('"it\\'s"');
    // ```
    assert_eq!(shell_quote(b"it's"), "\"it's\"");
    assert_eq!(shell_quote("naïve dir".as_bytes()), "'naïve dir'");
    assert_eq!(shell_quote(b"$(id)`id`\"x\" \\y"), "'$(id)`id`\"x\" \\y'");
    // What: a backslash before an ordinary character stays inside the single quotes, which fish also keeps literal.
    // Why:  the printed word is one piece, so pwsh reads one word, and fish keeps the backslash before a letter.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(shellQuote(Buffer.from('a\\b'))).toBe("'a\\b'");
    // ```
    assert_eq!(shell_quote(b"a\\b"), "'a\\b'");
    assert_eq!(shell_quote(b"a\\"), "'a'\\\\");
}

/// A control character and a byte that are not text are written by a `printf`,
/// never printed,
/// and a line break is printed as the line break itself.
#[test]
fn controls_are_written_by_a_printf_and_a_line_break_is_printed() {
    // What: the byte kinds, in the order the value holds them: a tab and a line break both sit inside the one pair
    //       of single quotes.
    // Why:  every shell of the five reads a literal tab inside single quotes as a tab, so pwsh reads the word too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(shellQuote(Buffer.from('a\nb\tc'))).toBe("'a\nb\tc'");
    // ```
    assert_eq!(shell_quote(b"a\nb\tc"), "'a\nb\tc'");
    assert_eq!(shell_quote(b"a\x1b[0m"), "'a'\"$(printf '\\033')\"'[0m'");
    assert_eq!(shell_quote(b"work-\xff"), "'work-'\"$(printf '\\377')\"");
    assert_eq!(
        shell_quote(b"a\xc2\x85b"),
        "'a'\"$(printf '\\302\\205')\"'b'"
    );
    assert_eq!(
        shell_quote(b"it's \\ \xff"),
        "'it'\\''s '\\\\' '\"$(printf '\\377')\""
    );
    assert_eq!(shell_quote(b"a\n\n"), "'a\n\n'");
}

/// Hostile values come back from a real shell as exactly one word with exactly the original bytes.
#[test]
fn a_real_shell_reads_each_hostile_value_back_unchanged() {
    let values: [&[u8]; 8] = [
        b"/mnt/work; echo injected",
        b"/mnt/$(echo injected)",
        b"`echo injected`",
        b"it's \"quoted\"",
        b"two  spaces\tand a tab",
        b"line one\nline two",
        b"work-\xff-\xfe",
        b"--delete=rootflags=\"subvol=@my root,compress=zstd\"",
    ];
    for value in values {
        let quoted: String = shell_quote(value);
        let script: String = format!("printf '%s\\0' {quoted}");
        // What: a `Command` names the program and the words it is started with, and a `mut` binding lets the bound below
        //       fill its streams in before it runs.
        // Why:  the shell is started through the same ceiling every other shell of this file is given.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = new Command('bash');
        // command.arg('-c').arg(script);
        // ```
        let mut command: Command = Command::new("bash");
        command.arg("-c").arg(script.as_str());
        // What: `output_of_within_bound(&mut command, WORDS_CEILING)` starts the shell, ends it at this file's ceiling,
        //       and answers its ending and both of its streams.
        // Why:  a bare `.output()` waits with no end, and a shell that never answers would hold the whole run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const output = outputOfWithinBound(command, WORDS_CEILING);
        // ```
        let output = monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound(
            &mut command,
            WORDS_CEILING,
        )
        .expect("bash runs within the ceiling");
        assert!(output.status.success(), "{quoted}");
        let words: Vec<&[u8]> = output
            .stdout
            .split(|byte: &u8| {
                return *byte == 0;
            })
            .collect();
        assert_eq!(
            words.len(),
            2,
            "one word and the empty tail after the last NUL: {quoted}"
        );
        assert_eq!(words[0], value, "{quoted}");
        assert_eq!(std::ffi::OsStr::from_bytes(words[0]).as_bytes(), value);
    }
}

/// What:
///  `fn words_of(printed)` asks a real shell for the words of a printed command text,
///  with a ceiling of this control's own rather than the harness's.
/// Why:
///   A builder's whole job is the words a program receives,
///  so the control compares those words with the mark and the value rather than with a typed string.
///  `bash` is started through `output_of_within_bound`,
/// which ends it at the ceiling and leaves no child of this test binary unowned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wordsOf = (printed: string): Buffer[] => bashOutput(['-c', `printf '%s\\0' ${printed}`]);
/// ```
fn words_of(printed: &str) -> Vec<Vec<u8>> {
    // What: `format!` builds the small script that asks a shell to write each word followed by a NUL byte.
    // Why:  splitting that output at the NUL bytes is the words a program would be handed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = `printf '%s\\0' ${printed}`;
    // ```
    let script: String = format!("printf '%s\\0' {printed}");
    // What: a `Command` is the handle for a program to start, its program and its arguments put in before it runs.
    // Why:  the words have to be read back from a shell rather than from the printer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command('bash', ['-c', script]);
    // ```
    let mut command: Command = Command::new("bash");
    // What: `.arg` adds one word to the command; it returns a borrow of the same command.
    // Why:  `-c` makes the next word the script, as every shell's own line does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.arg('-c').arg(script);
    // ```
    command.arg("-c").arg(script.as_str());
    let output = monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound(
        &mut command,
        WORDS_CEILING,
    )
    .expect("bash runs within the ceiling");
    assert!(
        output.status.success(),
        "{printed} is no command text bash reads: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let mut words: Vec<Vec<u8>> = Vec::new();
    for word in output.stdout.split(|byte: &u8| {
        return *byte == 0;
    }) {
        if word.is_empty() {
            continue;
        }
        words.push(word.to_vec());
    }
    return words;
}

/// The mark and the quoted value are the two words a shell hands the program,
/// for a value that begins with a dash and for one that does not,
/// and every awkward value reaches it whole.
#[test]
fn the_end_of_options_mark_and_the_value_are_the_two_words_a_program_reads() {
    let plain: String = operand_after_the_end_of_options(b"../topic");
    assert_eq!(plain, "-- ../topic");
    assert_eq!(
        words_of(plain.as_str()),
        vec![b"--".to_vec(), b"../topic".to_vec()]
    );
    let dashed: String = operand_after_the_end_of_options(b"-rf");
    assert_eq!(dashed, "-- -rf");
    assert_eq!(
        words_of(dashed.as_str()),
        vec![b"--".to_vec(), b"-rf".to_vec()]
    );
    let spaced: String = operand_after_the_end_of_options(b"a path with a space");
    assert_eq!(
        words_of(spaced.as_str()),
        vec![b"--".to_vec(), b"a path with a space".to_vec()]
    );
    let broken: String = operand_after_the_end_of_options(b"work-\xff");
    assert_eq!(
        words_of(broken.as_str()),
        vec![b"--".to_vec(), b"work-\xff".to_vec()]
    );
}

/// The folder stands in front of the value,
/// so the word a program reads begins with a byte that is never an option,
/// and an absolute path keeps the form it had.
#[test]
fn a_dot_slash_puts_a_folder_in_front_of_every_value() {
    let dashed: String = operand_under_a_dot_slash(b"-rf");
    assert_eq!(dashed, "./-rf");
    assert_eq!(words_of(dashed.as_str()), vec![b"./-rf".to_vec()]);
    let absolute: String = operand_under_a_dot_slash(b"/work/someone/.claude/worktrees/-rf");
    assert_eq!(absolute, "/work/someone/.claude/worktrees/-rf");
    let spaced: String = operand_under_a_dot_slash(b"-a path with a space");
    assert_eq!(spaced, "'./-a path with a space'");
    assert_eq!(
        words_of(spaced.as_str()),
        vec![b"./-a path with a space".to_vec()]
    );
    let broken: String = operand_under_a_dot_slash(b"-work-\xff");
    assert_eq!(words_of(broken.as_str()), vec![b"./-work-\xff".to_vec()]);
}

/// What:
///  A name with an apostrophe and nothing double quotes expand is one double-quoted word all five shells read,
///  while a name with an apostrophe and a dollar sign takes the fallback spelling and the pwsh sentence.
/// Why:
///  the form is chosen by what each shell does with the bytes,
///  and the test pins both branches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(shellQuote(Buffer.from("it's"))).toBe('"it\'s"');
/// expect(printedWordIsForPwsh(Buffer.from("it's$x"))).toBe(false);
/// ```
#[test]
fn an_apostrophe_uses_double_quotes_when_double_quotes_are_literal_and_the_note_names_pwsh_otherwise()
 {
    // What: the common double-quoted word for an apostrophe with only literal characters.
    // Why:  bash, zsh, ksh, fish and pwsh all read it as the same one word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(shellQuote(Buffer.from("it's"))).toBe('"it\'s"');
    // ```
    assert_eq!(shell_quote(b"it's"), "\"it's\"");
    assert!(printed_word_is_for_pwsh(b"it's"));
    assert_eq!(shell_quote(b"a\tb"), "'a\tb'");
    assert!(printed_word_is_for_pwsh(b"a\tb"));
    assert_eq!(shell_quote(b"a\\b"), "'a\\b'");
    assert!(printed_word_is_for_pwsh(b"a\\b"));
    assert_eq!(shell_quote(b"a\\\\b"), "'a'\\\\\\\\'b'");
    assert!(!printed_word_is_for_pwsh(b"a\\\\b"));
    assert!(!printed_word_is_for_pwsh(b"--%"));
    assert_eq!(shell_quote(b",ab"), "',ab'");
    assert!(printed_word_is_for_pwsh(b",ab"));
    // What: the fallback word for an apostrophe and a dollar sign, which no common spelling holds.
    // Why:  pwsh is told to type its own spelling, with the apostrophe doubled inside single quotes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const printed = shellQuote(Buffer.from("a's$note_check")); const note = pwshNoteForLine(printed);
    // ```
    let printed: String = shell_quote(b"a's$note_check");
    assert!(!printed_word_is_for_pwsh(b"a's$note_check"));
    let note: String = pwsh_note_for_line(printed.as_str()).expect("the note for a fallback word");
    assert!(note.contains("Not for pwsh"), "{note}");
    assert!(
        note.contains("in pwsh type `'a''s$note_check'` instead"),
        "{note}"
    );
    // What: the fallback spelling of a byte that is not UTF-8 has no pwsh spelling at all.
    // Why:  pwsh hands a native program text and cannot carry a byte outside UTF-8, so the note says so.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const impossible = shellQuote(Buffer.from([0x6e, 0xfe])); expect(pwshNoteForLine(impossible)).toContain('cannot pass this name');
    // ```
    let impossible: String = shell_quote(b"n-\xfe-note");
    assert!(!printed_word_is_for_pwsh(b"n-\xfe-note"));
    let impossible_note: String =
        pwsh_note_for_line(impossible.as_str()).expect("the note for a non-UTF-8 word");
    assert!(
        impossible_note.contains("Not for pwsh, which cannot pass this name."),
        "{impossible_note}"
    );
}

/// What:
///  The typographic quotes pwsh reads as quotes take the other common spelling when the value has one kind,
///  both kinds take the fallback with a sentence doubling every pwsh single quote,
///  and a plain apostrophe beside a typographic one counts as a single quote there.
/// Why:
///  pwsh's `IsSingleQuote` and `IsDoubleQuote` at tag v7.7.1 read U+2018 to U+201B and U+201C to U+201E as quotes;
///  a name like `John’s “list”` is ordinary and its printed word must still be read back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(shellQuote(Buffer.from('a\u2019b'))).toBe('"a\u2019b"');
/// expect(shellQuote(Buffer.from('a\u201cb'))).toBe("'a\u201cb'");
/// expect(noteFor(shellQuote(Buffer.from('John\u2019s \u201clist\u201d')))).toContain("in pwsh type `'John\u2019\u2019s \u201clist\u201d'` instead");
/// ```
#[test]
fn typographic_quotes_take_the_other_common_spelling_and_both_kinds_take_the_note() {
    // What: each of the four single quote characters pwsh reads alone in a name takes the double-quoted spelling.
    // Why:  none of them closes a double-quoted string, while each ends or doubles in a single-quoted one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const c of ['\u2018', '\u2019', '\u201a', '\u201b']) expect(shellQuote(Buffer.from(`a${c}b`))).toBe(`"a${c}b"`);
    // ```
    for character in ['\u{2018}', '\u{2019}', '\u{201A}', '\u{201B}'] {
        let value: String = format!("a{character}b");
        assert_eq!(shell_quote(value.as_bytes()), format!("\"a{character}b\""));
        assert!(printed_word_is_for_pwsh(value.as_bytes()));
    }
    // What: each of the three double quote characters pwsh reads alone in a name takes the single-quoted spelling.
    // Why:  none of them closes a single-quoted string, while each ends a double-quoted one in pwsh.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const c of ['\u201c', '\u201d', '\u201e']) expect(shellQuote(Buffer.from(`a${c}b`))).toBe(`'a${c}b'`);
    // ```
    for character in ['\u{201C}', '\u{201D}', '\u{201E}'] {
        let value: String = format!("a{character}b");
        assert_eq!(shell_quote(value.as_bytes()), format!("'a{character}b'"));
        assert!(printed_word_is_for_pwsh(value.as_bytes()));
    }
    // What: a name with one of each kind takes the fallback and a sentence naming the doubled pwsh word.
    // Why:  neither common spelling is safe in pwsh when both kinds appear.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const printed = shellQuote(Buffer.from('John\u2019s \u201clist\u201d'));
    // expect(printed).toBe("'John\u2019s \u201clist\u201d'");
    // expect(pwshNoteForLine(printed)).toContain("in pwsh type `'John\u2019\u2019s \u201clist\u201d'` instead");
    // ```
    let both: String = String::from("John\u{2019}s \u{201C}list\u{201D}");
    let printed_both: String = shell_quote(both.as_bytes());
    assert_eq!(printed_both, "'John\u{2019}s \u{201C}list\u{201D}'");
    assert!(!printed_word_is_for_pwsh(both.as_bytes()));
    let note_both: String =
        pwsh_note_for_line(printed_both.as_str()).expect("the note for both kinds");
    assert!(
        note_both.contains("in pwsh type `'John\u{2019}\u{2019}s \u{201C}list\u{201D}'` instead"),
        "{note_both}"
    );
    // What: a plain apostrophe beside a typographic single quote is still a single quote, so the name takes double quotes.
    // Why:  pwsh reads both characters as quotes, and neither is a double quote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(shellQuote(Buffer.from("it's\u2019"))).toBe('"it\'s\u2019"');
    // ```
    let mixed: String = String::from("it's\u{2019}");
    assert_eq!(shell_quote(mixed.as_bytes()), "\"it's\u{2019}\"");
    assert!(printed_word_is_for_pwsh(mixed.as_bytes()));
    // What: a fallback word holding all four typographic single quotes has each of them doubled in the pwsh word.
    // Why:  pwsh reads the first four as single quotes just as it reads the plain apostrophe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = 'a\u2018\u2019\u201a\u201b$';
    // expect(pwshSingleQuoted(Buffer.from(text))).toBe(`'${[...text].map((c) => c === '$' ? c : c + c).join('')}'`);
    // ```
    let singles: String = String::from("a\u{2018}\u{2019}\u{201A}\u{201B}$");
    let printed_singles: String = shell_quote(singles.as_bytes());
    assert!(!printed_word_is_for_pwsh(singles.as_bytes()));
    let note_singles: String = pwsh_note_for_line(printed_singles.as_str())
        .expect("the note for all four typographic single quotes");
    assert!(
        note_singles.contains(
            "in pwsh type `'a\u{2018}\u{2018}\u{2019}\u{2019}\u{201A}\u{201A}\u{201B}\u{201B}$'` instead"
        ),
        "{note_singles}"
    );
}

/// What:
///  The fallback registry keeps the newest `FALLBACK_SPELLINGS_KEPT` words,
///  moving a repeated word to the newest end and dropping a word quoted and never printed with the oldest ones.
/// Why:
///  The commit service lives for days and may write about many names,
///  and every diagnostic line is searched for every word in the registry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entries = []; remember(entries, buffer("a's$never"), "'a'\\''s$never'");
/// for (let n = 0; n < FALLBACK_SPELLINGS_KEPT + 5; n++) remember(entries, buffer(`a's$${n}`), `'a'\\''s$${n}'`);
/// expect(entries.length).toBe(FALLBACK_SPELLINGS_KEPT); expect(entries.map(([s]) => s)).not.toContain("'a'\\''s$never'");
/// ```
#[test]
fn the_fallback_registry_keeps_only_the_newest_words_a_line_can_need() {
    // What: a word quoted and never printed, followed by more fallback words than the registry keeps.
    // Why:  the oldest words, printed or never printed, must leave so the list stays bounded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries: [string, string?][] = []; rememberFallbackIn(entries, Buffer.from("a's$never"), "'a'\\''s$never'");
    // ```
    let never_printed: &[u8] = b"a's$never";
    let never_printed_word: &str = "'a'\\''s$never'";
    let mut entries: Vec<(String, Option<String>)> = Vec::new();
    remember_fallback_in(&mut entries, never_printed, never_printed_word);
    // What: more new fallback words than the list holds.
    // Why:  this proves the list does not grow without an end and drops the oldest word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let n = 0; n < FALLBACK_SPELLINGS_KEPT + 5; n++) rememberFallbackIn(entries, Buffer.from(`a's$${n}`), `'a'\\''s$${n}'`);
    // ```
    for number in 0..FALLBACK_SPELLINGS_KEPT + 5 {
        let value: String = format!("a's${number}");
        let spelling: String = format!("'a'\\''s${number}'");
        remember_fallback_in(&mut entries, value.as_bytes(), spelling.as_str());
    }
    assert_eq!(entries.len(), FALLBACK_SPELLINGS_KEPT);
    assert!(
        !entries
            .iter()
            .any(|entry| return entry.0 == never_printed_word),
        "the never-printed word left with the oldest words: {entries:?}"
    );
    let newest: String = format!("'a'\\''s${}'", FALLBACK_SPELLINGS_KEPT + 4);
    assert_eq!(
        entries.last().map(|entry| return entry.0.as_str()),
        Some(newest.as_str())
    );
    // What: the oldest word still kept, repeated on a new line.
    // Why:  a repeated spelling becomes the newest so the line being built still finds it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const oldest = entries[0][0]; rememberFallbackIn(entries, bufferFrom(oldest), oldest);
    // expect(entries.at(-1)[0]).toBe(oldest); expect(entries.length).toBe(FALLBACK_SPELLINGS_KEPT);
    // ```
    let oldest: String = entries.first().expect("a kept word").0.clone();
    let oldest_value: String = format!("a's${}", 5);
    remember_fallback_in(&mut entries, oldest_value.as_bytes(), oldest.as_str());
    assert_eq!(entries.len(), FALLBACK_SPELLINGS_KEPT);
    assert_eq!(
        entries.last().map(|entry| return entry.0.as_str()),
        Some(oldest.as_str())
    );
}

/// What:
///  A word quoted for a line that must stay one line of printable characters
///  writes a line break and a tab through `printf` as it does a carriage return and a byte outside UTF-8,
///  and leaves `shell_quote`'s own spellings alone.
/// Why:
///  Chromapm prints one-line sentences with commands in them,
///  so a line break or a tab in a word there must stay printable and on that line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(shellQuoteOnOneLine(Buffer.from("a\\nb"))).toBe("'a'\"$(printf '\\012')\"'b'");
/// expect(shellQuote(Buffer.from("a\\nb\\tc"))).toBe("'a\nb\tc'");
/// ```
#[test]
fn a_word_on_one_line_writes_a_line_break_and_a_tab_through_printf() {
    assert_eq!(shell_quote_on_one_line(b""), "''");
    assert_eq!(
        shell_quote_on_one_line(b"/mnt/work-1_a.b,c=d:e@f%g+h"),
        "/mnt/work-1_a.b,c=d:e@f%g+h"
    );
    assert_eq!(shell_quote_on_one_line(b"it's"), "\"it's\"");
    assert_eq!(shell_quote_on_one_line(b"-x.env"), "'-x.env'");
    assert_eq!(
        shell_quote_on_one_line(b"a\nb"),
        "'a'\"$(printf '\\012')\"'b'"
    );
    assert_eq!(
        shell_quote_on_one_line(b"a\tb"),
        "'a'\"$(printf '\\011')\"'b'"
    );
    assert_eq!(
        shell_quote_on_one_line(b"a\n"),
        "'a'\"$(printf '\\012')\""
    );
    assert_eq!(shell_quote_on_one_line(b"a\rb"), shell_quote(b"a\rb"));
    assert_eq!(
        shell_quote_on_one_line(b"a\x1b[0m"),
        shell_quote(b"a\x1b[0m")
    );
    assert_eq!(
        shell_quote_on_one_line(b"work-\xff"),
        shell_quote(b"work-\xff")
    );
    let values: [&[u8]; 5] = [
        b"a\nb",
        b"a\tb",
        b"a\rb",
        b"a\x1b[0m",
        b"work-\xff",
    ];
    for value in values {
        let quoted: String = shell_quote_on_one_line(value);
        assert!(
            quoted
                .as_bytes()
                .iter()
                .all(|byte| return *byte >= 0x20 && *byte <= 0x7e),
            "the one-line form {quoted:?} of {value:?} holds only printable ASCII"
        );
    }
    // What: the shared spelling of a value with a line break and a tab, which must not change.
    // Why:  the one-line function is added beside this one and takes no rule away from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(shellQuote(Buffer.from("a\nb\tc"))).toBe("'a\nb\tc'");
    // ```
    assert_eq!(shell_quote(b"a\nb\tc"), "'a\nb\tc'");
}
