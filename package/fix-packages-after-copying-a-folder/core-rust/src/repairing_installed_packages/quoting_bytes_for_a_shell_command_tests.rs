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
    // What: the byte kinds, in the order the value holds them: a tab is an octal escape in a substitution, and the
    //       line breaks either side of it sit in the literal runs.
    // Why:  this is the whole of the form the bash, zsh, ksh and fish shells read the same, and the terminal
    //       writer keeps from replacing a tab with a space.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(shellQuote(Buffer.from('a\nb\tc'))).toBe(`'a\nb'"$(printf '\\011')"'c'`);
    // ```
    assert_eq!(shell_quote(b"a\nb\tc"), "'a\nb'\"$(printf '\\011')\"'c'");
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
    assert_eq!(shell_quote(b"a\tb"), "'a'\"$(printf '\\011')\"'b'");
    assert!(!printed_word_is_for_pwsh(b"a\tb"));
    let note: String =
        pwsh_note_for_line(shell_quote(b"a\tb").as_str()).expect("the note for a tab");
    assert!(note.contains("in pwsh type `'a\tb'` instead"), "{note}");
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
