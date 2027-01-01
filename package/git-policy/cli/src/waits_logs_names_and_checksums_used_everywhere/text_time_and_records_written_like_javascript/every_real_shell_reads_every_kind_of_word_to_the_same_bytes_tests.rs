//! The control that asks every real shell for every kind of word,
//! and the values it asks them for,
//! each written into a log line as its bytes' hexadecimal digits.
//!
//! It stands beside the hexadecimal reader its log lines are written with,
//! because the file that prints a word byte for byte may not sit in the library the quoter goes into,
//! and a file the placement data places in `fix-packages-after-copying-a-folder` may name no program file
//! (`doc/planning/cli-git-source-layout-target-tree.md`,
//! section "Tests that name a higher crate").

use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes;
use monochromatic_quoting_a_word_for_every_shell::shell_quotes::printed_word_is_for_pwsh;
use monochromatic_quoting_a_word_for_every_shell::what_pwsh_reads_differently_and_the_note_about_it::pwsh_note_for_line;
use monochromatic_quoting_a_word_for_every_shell::shell_quotes::shell_quote;
use monochromatic_quoting_a_word_for_every_shell::shell_quotes::shell_quote_on_one_line;
use monochromatic_quoting_a_word_for_every_shell::shell_quotes::WORDS_CEILING;
use std::process::Command;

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
    ("beginning with a dash and holding a period", b"-x.env"),
    ("beginning with a dash and holding a colon", b"-a:b"),
    ("a comma between letters", b"a,b"),
    ("a comma at the end", b"ab,"),
    ("two commas", b"a,,b"),
    ("a comma before an at sign", b"a,@b"),
    ("a comma before a dash", b"a,-b.c"),
    ("beginning with an equals sign", b"=ab"),
    ("beginning with an at sign", b"@ab"),
    ("an exclamation mark", b"a!b"),
    ("a percent sign", b"a%b"),
    ("a tilde", b"~"),
    ("a star", b"star * and ? glob"),
    ("a semicolon", b"half; id"),
    ("an ampersand", b"a&b"),
    ("letters outside ASCII", "naïve".as_bytes()),
    ("an apostrophe with a dollar sign", b"it's$x"),
    ("an apostrophe with a double quote", b"it's \"q\""),
    ("a stop-parsing token", b"--%"),
    ("a typographic single quote U+2018", "a\u{2018}b".as_bytes()),
    ("a typographic single quote U+2019", "a\u{2019}b".as_bytes()),
    ("a typographic single quote U+201A", "a\u{201A}b".as_bytes()),
    ("a typographic single quote U+201B", "a\u{201B}b".as_bytes()),
    ("a typographic double quote U+201C", "a\u{201C}b".as_bytes()),
    ("a typographic double quote U+201D", "a\u{201D}b".as_bytes()),
    ("a typographic double quote U+201E", "a\u{201E}b".as_bytes()),
    (
        "John’s “list”",
        "John\u{2019}s \u{201C}list\u{201D}".as_bytes(),
    ),
    (
        "a plain apostrophe beside a typographic single quote",
        "it's\u{2019}".as_bytes(),
    ),
    (
        "a plain apostrophe beside a typographic double quote",
        "it's\u{201C}q\u{201D}".as_bytes(),
    ),
];

/// The shells the printed command is for:
///  the four the issue names.
///  The control fails while one of them reads any word to bytes other than the value's bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHELLS_THE_PRINTED_COMMAND_IS_FOR = ['bash', 'zsh', 'ksh', 'fish'];
/// ```
const SHELLS_THE_PRINTED_COMMAND_IS_FOR: &[&str] = &["bash", "zsh", "ksh", "fish", "pwsh"];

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
    if shell == "pwsh" {
        // What: pwsh's start switches and its `--command`, so no profile reaches the measurement and the script is what it reads.
        // Why:  a profile could set an alias or a variable, and pwsh's `-c` means a command only to some programs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.arg('-NoLogo').arg('-NoProfile').arg('-Command').arg(script);
        // ```
        command
            .arg("-NoLogo")
            .arg("-NoProfile")
            .arg("-Command")
            .arg(script.as_str());
    } else if shell == "fish" {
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
    return hexadecimal_of_bytes(bytes);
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
///  A shell the printed command is for that this machine does not have fails the control,
///  naming the shell and how to get it;
///  a shell measured beside them that is absent is only named as skipped.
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
            // What: a required shell that is absent is a failure naming the shell and how to get it.
            // Why:  a gate that skips a shell it is for can stay green while nobody ever asked it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (required) failures.push(`missing ${shell}: install it ...`); else { console.log(`skipped ${shell}`); skipped.push(shell); }
            // ```
            if required {
                let line: String = format!(
                    "missing {shell}: the control every_shell_reads_every_kind_of_word_to_the_same_bytes needs the shell {shell}, which is not on PATH; install fish, ksh and zsh from the system packages, and pwsh with `pants --no-pantsd run //:chromapm.install`"
                );
                println!("{line}");
                failures.push(line);
            } else {
                println!("skipped {shell}: no such program on this machine");
                skipped.push(String::from(shell));
            }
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
            // What: whether pwsh has no common spelling for this word, so the printed text says the command is not for it.
            // Why:  the control asks pwsh to read each word whose common spelling is for it, and asks the note for the rest.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const forPwsh = printedWordIsForPwsh(value);
            // ```
            let for_pwsh: bool = printed_word_is_for_pwsh(value.as_slice());
            if shell == "pwsh" && !for_pwsh {
                let note: String = match pwsh_note_for_line(printed.as_str()) {
                    Some(note) => note,
                    None => panic!("no note names what to type in pwsh for {printed:?}"),
                };
                println!("not for pwsh [{name}] printed={printed:?} note={note:?}");
                continue;
            }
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
        // What: how many values the one-line spelling handed this shell as the value's own bytes.
        // Why:  the same loop is run for the form whose caller needs a line with no control byte in it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let agreedOnOneLine = 0;
        // ```
        let mut agreed_on_one_line: usize = 0;
        for (name, value) in &values {
            // What: the one-line spelling of this value.
            // Why:  fish reads no one-line spelling of a line break at the end of a word,
            //       so the word has the form fish refuses, and the other shells read it whole.
            if value.ends_with(b"\n") && shell == "fish" {
                continue;
            }
            let printed_one_line: String = shell_quote_on_one_line(value.as_slice());
            assert!(
                printed_one_line
                    .chars()
                    .all(|character| return !character.is_control()),
                "the one-line form {printed_one_line:?} of {name} holds no control character"
            );
            let for_pwsh_one_line: bool = printed_word_is_for_pwsh(value.as_slice())
                && !value
                    .iter()
                    .any(|byte| return matches!(*byte, b'\n' | b'\t'));
            if shell == "pwsh" && !for_pwsh_one_line {
                let note: String = match pwsh_note_for_line(printed_one_line.as_str()) {
                    Some(note) => note,
                    None => panic!("no note names what to type in pwsh for {printed_one_line:?}"),
                };
                println!(
                    "not for pwsh on one line [{name}] printed={printed_one_line:?} note={note:?}"
                );
                continue;
            }
            let mut meant_one_line: Vec<u8> = value.clone();
            meant_one_line.push(0);
            let answer_one_line = bytes_a_shell_hands_a_program(shell, printed_one_line.as_str());
            let finding_one_line: Option<String> = match answer_one_line {
                Ok(output) if output.status.success() && output.stdout == meant_one_line => {
                    agreed_on_one_line += 1;
                    None
                }
                Ok(output) => Some(format!(
                    "disagreed on one line {shell} {version} [{name}] printed={printed_one_line:?} got={} meant={} status={} said={}",
                    hexadecimal_of(output.stdout.as_slice()),
                    hexadecimal_of(value.as_slice()),
                    output.status,
                    String::from_utf8_lossy(output.stderr.as_slice()).trim()
                )),
                Err(error) => Some(format!(
                    "disagreed on one line {shell} {version} [{name}] printed={printed_one_line:?} could not run: {error}"
                )),
            };
            match finding_one_line {
                None => {}
                Some(line) => {
                    println!("{line}");
                    if required {
                        failures.push(line);
                    }
                }
            }
        }
        println!(
            "agreed on one line {shell} {version}: {agreed_on_one_line} of {}",
            values
                .iter()
                .filter(|(_, value)| return shell != "fish" || !value.ends_with(b"\n"))
                .count()
        );
    }
    assert!(
        failures.is_empty(),
        "{} word(s) a shell of the four read as other bytes:\n{}",
        failures.len(),
        failures.join("\n")
    );
    println!("skipped: {skipped:?}");
}
