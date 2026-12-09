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
    // What: `'it'`, then the escaped quote `\\'`, then `'s'`, so the text holds two quotes side by side.
    // Why:  the closing quote of one run and the opening quote of the next stand either side of the escaped quote,
    //       and a reader who expects one quote there would edit the form of the text and not the form of the word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(shellQuote(Buffer.from("it's"))).toBe("'it'\\''s'");
    // ```
    assert_eq!(shell_quote(b"it's"), "'it'\\''s'");
    assert_eq!(shell_quote("naïve dir".as_bytes()), "'naïve dir'");
    assert_eq!(
        shell_quote(b"$(id)`id`\"x\" \\y"),
        "'$(id)`id`\"x\" '\\\\'y'"
    );
    // What: a backslash is written outside the quotes, because fish reads `\\` and `\'` inside single quotes as escapes.
    // Why:  the printed word then holds no backslash a shell of the four reads differently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(shellQuote(Buffer.from('a\\b'))).toBe("'a'\\\\'b'");
    // ```
    assert_eq!(shell_quote(b"a\\b"), "'a'\\\\'b'");
    assert_eq!(shell_quote(b"a\\"), "'a'\\\\");
}

/// A control character and a byte that are not text are written by a `printf`,
/// never printed,
/// and a line break is printed as the line break itself.
#[test]
fn controls_are_written_by_a_printf_and_a_line_break_is_printed() {
    // What: the byte kinds, in the order the value holds them: a tab is an octal escape in a substitution, and the
    //       line breaks either side of it sit in the literal runs.
    // Why:  this is the whole of the form the four shells read the same, and the two exact strings are what a reader
    //       compares the module's doc with.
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

/// What:
///  The ceiling each shell of these controls is given.
/// Why:
///   A `printf` of a few bytes answers in milliseconds,
/// and a shell that has not answered in this long is a child the harness would otherwise hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORDS_CEILING = Duration.seconds(20);
/// ```
pub(crate) const WORDS_CEILING: std::time::Duration = std::time::Duration::from_secs(20);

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
    let absolute: String = operand_under_a_dot_slash(b"/home/someone/.claude/worktrees/-rf");
    assert_eq!(absolute, "/home/someone/.claude/worktrees/-rf");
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
///  `fn through_a_shell(printed)` runs one printed command text in a real shell,
///  with the same ceiling `words_of` gives its own shell.
/// Why:
///  The whitespace between the mark and the value is the shell's business,
///  so the control that proves Git reads the operand runs the text a person would paste.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const throughAShell = (printed: string) => bashOutput(['-c', printed]);
/// ```
fn through_a_shell(printed: &str) -> std::process::Output {
    let mut command: Command = Command::new("bash");
    command.arg("-c").arg(printed);
    return monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound(
        &mut command,
        WORDS_CEILING,
    )
    .expect("bash runs within the ceiling");
}

/// A worktree whose folder begins with a dash is read by Git as options without the mark,
/// and as the folder with it,
/// so the builder is the whole difference between the sentence and what the pasted line does.
///  The repository and the worktree are this control's own,
/// under a fixture it removes afterwards.
#[test]
fn real_git_reads_the_operand_the_mark_names_rather_than_the_option_it_looks_like() {
    let root: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("shell-quote-operand");
    let repository: std::path::PathBuf = root.join("real");
    crate::testing::test_support::fixture_git_commands::with_no_account_setting::git(
        root.as_path(),
        &["init", "--quiet", "real"],
    );
    crate::testing::test_support::fixture_git_commands::with_no_account_setting::git(
        repository.as_path(),
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message",
            "one",
            "--no-verify",
        ],
    );
    crate::testing::test_support::fixture_git_commands::with_no_account_setting::git(
        repository.as_path(),
        &["worktree", "add", "--quiet", "--detach", "--", "-rf"],
    );
    let folder: std::path::PathBuf = repository.join("-rf");
    assert!(
        folder.exists(),
        "the fixture worktree stands at {}",
        folder.display()
    );
    // What: the same sentence the crate prints before the mend, with the operand left bare.
    // Why:  this is the line whose reading the mark changes, and it must be read as options.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bare = `cd ${shellQuote(repo)} && git worktree remove --force -rf`;
    // ```
    let bare: String = format!(
        "cd {} && git worktree remove --force -rf",
        shell_quote(repository.as_os_str().as_bytes())
    );
    let read_as_options = through_a_shell(bare.as_str());
    assert!(
        !read_as_options.status.success(),
        "bare, Git refuses the word as an option: {}",
        String::from_utf8_lossy(read_as_options.stderr.as_slice())
    );
    assert!(
        String::from_utf8_lossy(read_as_options.stderr.as_slice()).contains("unknown switch"),
        "bare, Git reads the word as an option: {}",
        String::from_utf8_lossy(read_as_options.stderr.as_slice())
    );
    assert!(folder.exists(), "the bare line removed nothing");
    // What: the sentence the crate prints after the mend, whose operand goes through the builder.
    // Why:  the worktree the sentence names is the one Git must remove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marked = `cd ${shellQuote(repo)} && git worktree remove --force ${operandAfterTheEndOfOptions(Buffer.from('-rf'))}`;
    // ```
    let marked: String = format!(
        "cd {} && git worktree remove --force {}",
        shell_quote(repository.as_os_str().as_bytes()),
        operand_after_the_end_of_options(b"-rf")
    );
    let removed = through_a_shell(marked.as_str());
    assert!(
        removed.status.success(),
        "with the mark, Git removes the worktree: {}",
        String::from_utf8_lossy(removed.stderr.as_slice())
    );
    assert!(
        !folder.exists(),
        "the worktree the printed command named is gone"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

//region The control that asks every real shell for every kind of word

/// What:
///  One kind of word the quoter can meet,
///  named in the words the issue names it by,
///  with one value of it.
/// Why:
///   The form is only as good as the bytes a shell hands the program,
///  so each kind stands here with a value a later reader can try in their own shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KINDS: readonly [string, Buffer][] = [['plain', Buffer.from('work-1_a.b')], ['a space', Buffer.from('a b')], ...];
/// ```
const KINDS: &[(&str, &[u8])] = &[
    ("plain", b"work-1_a.b"),
    ("a space", b"a b"),
    ("a single quote", b"it's"),
    ("a double quote", b"a \"double\" quote"),
    ("a backslash", b"a\\backslash"),
    ("a backslash at the end", b"a\\"),
    ("two backslashes", b"a\\\\b"),
    ("a dollar sign", b"a $dollar $(id)"),
    ("a backtick", b"a `id` b"),
    ("a quote of each kind", b"it's \"q\" \\ $x `bt`"),
    ("a tab", b"a\tb"),
    ("a line break inside", b"a\nb"),
    ("a line break at the end", b"a\n"),
    ("two line breaks at the end", b"a\n\n"),
    ("a byte that is not UTF-8", b"work-\xff"),
    ("a byte that is not UTF-8 between text", b"a\xff\xfeb"),
    ("a C1 control", b"a\xc2\x85b"),
    ("empty", b""),
    ("beginning with a dash", b"-rf"),
    ("beginning with an equals sign", b"=ab"),
];

/// The shells the printed command is for:
///  the four the issue names.
///  The control fails while one of them reads any word to bytes other than the value's bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHELLS_THE_PRINTED_COMMAND_IS_FOR = ['bash', 'zsh', 'ksh', 'fish'];
/// ```
const SHELLS_THE_PRINTED_COMMAND_IS_FOR: &[&str] = &["bash", "zsh", "ksh", "fish"];

/// The shells measured beside those four and required by nothing.
///  `dash` is here because a person whose `/bin/sh` is `dash` reads the printed form differently;
/// whether the printed command is also for that shell is the owner's to decide
/// under the heading `Veto open: a printed command is read the same by bash, zsh, ksh and fish`
/// of `doc/handover/questions-for-the-owner.md`.
///  The control prints what it read and fails on none of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHELLS_MEASURED_BESIDE_THEM = ['dash'];
/// ```
const SHELLS_MEASURED_BESIDE_THEM: &[&str] = &["dash"];

/// What:
///  `fn every_measured_value()` is the kinds above and then one word for each byte from 1 to 127,
///  each word holding that byte in its first place.
/// Why:
///  A byte a shell reads specially is the whole class a form can get wrong,
///  and the first place of a word is where zsh reads `=` as a program's name,
///  and where a glob or an expansion begins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const everyMeasuredValue = (): [string, Buffer][] => [...KINDS, ...bytes(1, 127).map((b) => [`a word beginning with byte ${b}`, Buffer.concat([Buffer.from([b]), Buffer.from('ab')])])];
/// ```
fn every_measured_value() -> Vec<(String, Vec<u8>)> {
    // What: the list every shell is asked for, one entry per value with the name its log line carries.
    // Why:  the kinds come first so a reader sees them before the sweep.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const values: [string, Buffer][] = [];
    // ```
    let mut values: Vec<(String, Vec<u8>)> = Vec::new();
    for (name, value) in KINDS {
        values.push((String::from(*name), value.to_vec()));
    }
    for byte in 1..=127u8 {
        // What: the byte and then `ab`, which is the word whose first place the shell has to leave alone.
        // Why:  one word per byte is what makes "every byte a shell reads specially" a list a control covers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const word = Buffer.concat([Buffer.from([byte]), Buffer.from('ab')]);
        // ```
        let mut word: Vec<u8> = Vec::with_capacity(3);
        word.push(byte);
        word.extend_from_slice(b"ab");
        values.push((format!("a word beginning with byte {byte}"), word));
    }
    return values;
}

/// What:
///  `fn version_of(shell)` is the first line the shell prints for `--version`,
///  and `None` where no such program is installed here.
/// Why:
///  The control names the version it measured beside each finding,
///  and a shell a machine does not have is named as skipped rather than failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const versionOf = (shell: string): string | undefined => firstLine(execFileSync(shell, ['--version']));
/// ```
fn version_of(shell: &str) -> Option<String> {
    // What: the shell's own answer to `--version`, which is the release each of the four prints on its first line.
    // Why:  a version is what makes a finding about a shell reproducible.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command(shell, ['--version']);
    // ```
    let mut command: Command = Command::new(shell);
    command.arg("--version");
    let answer = monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound(
        &mut command,
        WORDS_CEILING,
    );
    // What: the answer, or `None` where the program is not on this machine at all.
    // Why:  a missing shell is a shell to name as skipped, not a finding about the form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = tryRun(command);
    // ```
    let output = match answer {
        Ok(output) => output,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return None,
        Err(error) => return Some(format!("(no version line: {error})")),
    };
    // What: the first line either stream holds.
    // Why:  a version line is for a reader, and ksh writes its own to standard error with a status that is not zero,
    //       so the streams are read together and the status says nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = `${output.stdout}${output.stderr}`;
    // ```
    let mut both: Vec<u8> = output.stdout.clone();
    both.extend_from_slice(output.stderr.as_slice());
    let text: String = String::from_utf8_lossy(both.as_slice()).into_owned();
    // What: the first line that holds anything.
    // Why:  a shell's own complaint about the word is the only other line such a run prints, and it is named as one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of text.split('\n')) { if (line.trim() !== '') return line.trim(); }
    // return '(no version line)';
    // ```
    for line in text.lines() {
        let trimmed: &str = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        // What: whether the line is the shell's own complaint about `--version`, as `dash` answers it.
        // Why:  `dash` has no version word at all, so its complaint is no version, and the release of such a shell is
        //       read from the machine's own package records.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (trimmed.startsWith(`${shell}: `)) return '(no version line of its own)';
        // ```
        if trimmed.starts_with(format!("{shell}: ").as_str()) {
            return Some(String::from("(no version line of its own)"));
        }
        return Some(String::from(trimmed));
    }
    return Some(String::from("(no version line)"));
}

/// What:
///  `fn bytes_a_shell_hands_a_program(shell, printed)` runs one printed word in one real shell,
///  which writes the one word a program would receive followed by a NUL byte.
/// Why:
///   A printed command's whole job is the word the program reads,
///  so the control compares those bytes with the value rather than with a typed string,
///  and one NUL byte after the word is what tells a word that ends in a line break from one that lost it.
///  The shell is started through `output_of_within_bound`,
///  which ends it at the ceiling and leaves no child of this test binary unowned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytesAShellHandsAProgram = (shell: string, printed: string): Output => run(shell, ['-c', `printf '%s\\0' ${printed}`]);
/// ```
fn bytes_a_shell_hands_a_program(
    shell: &str,
    printed: &str,
) -> std::io::Result<std::process::Output> {
    // What: the script `printf` runs, which writes the printed word and then one NUL.
    // Why:  the NUL is what makes the reading exact: it is a byte no value can hold, so everything before it is the word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = `printf '%s\\0' ${printed}`;
    // ```
    let script: String = format!("printf '%s\\0' {printed}");
    // What: the shell's own command handle, given the script the way that shell reads one.
    // Why:  `-c` is every shell's word for "this text is the command", and fish reads the same from `--command`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command(shell);
    // ```
    let mut command: Command = Command::new(shell);
    if shell == "fish" {
        // What: fish's `--no-config` and `--command`, so no start-up file of this account reaches the measurement.
        // Why:  a user's `config.fish` could set an abbreviation or a function that changes what the line means.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.arg('--no-config').arg('--command').arg(script);
        // ```
        command
            .arg("--no-config")
            .arg("--command")
            .arg(script.as_str());
    } else {
        command.arg("-c").arg(script.as_str());
    }
    return monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound(
        &mut command,
        WORDS_CEILING,
    );
}

/// What:
///  `fn hexadecimal_of(bytes)` is the bytes as hexadecimal digits,
///  for a log line a reader can compare byte for byte.
/// Why:
///  A log that printed the bytes as text would hide exactly the byte a shell read wrongly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hexadecimalOf = (bytes: Buffer): string => bytes.toString('hex');
/// ```
fn hexadecimal_of(bytes: &[u8]) -> String {
    return crate::foundation::hexadecimal_of_bytes::hexadecimal_of_bytes(bytes);
}

/// What:
///  Every kind of word the quoter can print,
///  and every byte from 1 to 127 in a word's first place,
///  each read by every real shell this machine has:
///  the four shells the printed command is for must give the program the value's own bytes,
///  and `dash` is measured beside them and asserted about nowhere.
/// Why:
///   The form the module prints is only as good as the shell's own reading of it,
///  and issue 6833 was filed because nobody had asked fish for the word the wrapper printed.
///  A shell this machine does not have is named as skipped,
///  so a machine without `ksh` still runs the control and says what it could not ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [shell, required] of [...forThePrintedCommand, ...measuredBeside]) {
///   const version = versionOf(shell); if (version === undefined) { console.log(`skipped ${shell}`); continue; }
///   for (const [name, value] of everyMeasuredValue()) {
///     const printed = shellQuote(value);
///     const got = run(shell, `printf '%s\\0' ${printed}`);
///     if (required && !got.equals(Buffer.concat([value, Buffer.from([0])]))) failures.push([shell, name, printed, got]);
///   }
/// }
/// expect(failures).toEqual([]);
/// ```
#[test]
fn every_shell_reads_every_kind_of_word_to_the_same_bytes() {
    // What: every value the control asks each shell for, once, so the log names what each finding below is about.
    // Why:  a finding names its value's bytes, and a reader who was not here needs that list to read them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const values = everyMeasuredValue();
    // ```
    let values: Vec<(String, Vec<u8>)> = every_measured_value();
    println!("values measured: {}", values.len());
    for (name, value) in &values {
        println!("value {name}: {}", hexadecimal_of(value.as_slice()));
    }
    // What: the findings, one line each, for the four shells the printed command is for.
    // Why:  a finding has to be printed as well as asserted, so a red run's log is the table a reader compares.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failures: string[] = [];
    // ```
    let mut failures: Vec<String> = Vec::new();
    // What: the shells this machine could not be asked, which the control names rather than failing on.
    // Why:  the issue asks the control to say which shells it skipped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const skipped: string[] = [];
    // ```
    let mut skipped: Vec<String> = Vec::new();
    for shell in SHELLS_THE_PRINTED_COMMAND_IS_FOR
        .iter()
        .chain(SHELLS_MEASURED_BESIDE_THEM.iter())
        .copied()
    {
        // What: whether this shell's findings are the control's to fail on, which the four are and `dash` is not.
        // Why:  `dash` is measured so the owner's question about it rests on real bytes, not so its reading is required.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const required = SHELLS_THE_PRINTED_COMMAND_IS_FOR.includes(shell);
        // ```
        let required: bool = SHELLS_THE_PRINTED_COMMAND_IS_FOR.contains(&shell);
        // What: the version this shell prints, or `None` where the machine has no such program.
        // Why:  each finding is about one release of one shell.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const version = versionOf(shell);
        // ```
        let Some(version) = version_of(shell) else {
            println!("skipped {shell}: no such program on this machine");
            skipped.push(String::from(shell));
            continue;
        };
        println!(
            "shell {shell} {version} ({})",
            if required {
                "the printed command is for it"
            } else {
                "measured beside the four"
            }
        );
        // What: how many of the values this shell read to the value's own bytes.
        // Why:  one number per shell is the shortest way to read a log whose kinds are a hundred lines long.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let agreed = 0;
        // ```
        let mut agreed: usize = 0;
        for (name, value) in &values {
            // What: the word the module prints for this value, which is what a person would paste.
            // Why:  the control has to measure the printer's answer rather than a form this test wrote.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const printed = shellQuote(value);
            // ```
            let printed: String = shell_quote(value.as_slice());
            // What: the value's own bytes and then the NUL byte `printf` writes after the word.
            // Why:  a word that lost its last line break, or gained one, differs from this list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const meant = Buffer.concat([value, Buffer.from([0])]);
            // ```
            let mut meant: Vec<u8> = value.clone();
            meant.push(0);
            let answer = bytes_a_shell_hands_a_program(shell, printed.as_str());
            let finding: Option<String> = match answer {
                Ok(output) if output.status.success() && output.stdout == meant => {
                    agreed += 1;
                    None
                }
                Ok(output) => Some(format!(
                    "disagreed {shell} {version} [{name}] printed={printed:?} got={} meant={} status={} said={}",
                    hexadecimal_of(output.stdout.as_slice()),
                    hexadecimal_of(value.as_slice()),
                    output.status,
                    String::from_utf8_lossy(output.stderr.as_slice()).trim()
                )),
                Err(error) => Some(format!(
                    "disagreed {shell} {version} [{name}] printed={printed:?} could not run: {error}"
                )),
            };
            // What: whether this value is one of the named kinds rather than one of the hundred and twenty-eight
            //       sweep words, which the table below writes out in full.
            // Why:  the table is the record a reader compares against the module's doc, and the sweep is proven by
            //       the count each shell prints after it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const inTheTable = values.indexOf([name, value]) < KINDS.length;
            // ```
            let in_the_table: bool = !name.starts_with("a word beginning with byte ");
            match finding {
                None => {
                    if in_the_table {
                        println!(
                            "read {shell} {version} [{name}] printed={printed:?} bytes={}",
                            hexadecimal_of(value.as_slice())
                        );
                    }
                }
                Some(line) => {
                    println!("{line}");
                    if required {
                        failures.push(line);
                    }
                }
            }
        }
        println!("agreed {shell} {version}: {agreed} of {}", values.len());
    }
    assert!(
        failures.is_empty(),
        "{} word(s) a shell of the four read as other bytes:\n{}",
        failures.len(),
        failures.join("\n")
    );
    println!("skipped: {skipped:?}");
}

//endregion
