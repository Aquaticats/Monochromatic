//! Controls for the parser a control reads a printed command with:
//! it agrees with a real shell on every awkward value the quoting handles,
//! and it refuses the syntax a shell would run.

use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::a_printed_command_and_its_words::{
    command_of,
    commands_a_line_prints,
    every_value,
    the_words,
};
/// What:
///  `finished_within_at` runs work of a control on a thread of its own under a deadline it states,
///  and `FIXTURE_GIT_BOUND` is the span the test-folders library gives one command a control builds.
/// Why:
///  A shell this control starts would otherwise hold the run when it never answers;
///  the placement data gives this file to the test-folders library,
///  so both names come from that library and neither from the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { finishedWithinAt, FIXTURE_GIT_BOUND } from 'monochromatic-disposable-test-folders';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::finished_within_at;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_ceiling_a_control_gives_a_child_or_a_command::FIXTURE_GIT_BOUND;
use std::process::Command;
/// `Duration` is a span of time,
/// which is the type of the bound below.
use std::time::Duration;

/// What:
///  How long the `bash` of this file may take to print one quoted word before the crate's own wait ends it.
/// Why:
///  The shell of a `printf` answers in milliseconds,
///  and a shell that never answers would hold the whole run;
///  the value is the span this crate gives one command a control builds (`FIXTURE_GIT_BOUND`),
///  which its own file sizes on the longest disk stall a trivial command showed on this host,
///  4.74 s.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const THE_SHELL_ANSWERS_WITHIN = FIXTURE_GIT_BOUND;
/// ```
const THE_SHELL_ANSWERS_WITHIN: Duration = FIXTURE_GIT_BOUND;

/// What:
///  The bytes a real `bash` hands a program for one quoted word,
///  through `printf`,
///  which runs nothing of the value.
/// Why:
///   The parser is only as good as its agreement with the shell a person pastes into,
/// and this is that shell's own reading of the same text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fromBash = (quoted: string): Buffer => execFileSync('bash', ['-c', `printf '%s\\0' ${quoted}`]);
/// ```
fn from_bash(quoted: &str) -> Vec<u8> {
    let script: String = format!("printf '%s\\0' {quoted}");
    // What: a `Command` names the program and the words it is started with, and a `mut` binding lets the bound below
    //       fill its streams in before it runs.
    // Why:  the shell is started through the crate's own wait so a shell that never answers ends at a bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command('bash');
    // command.arg('-c').arg(script);
    // ```
    let mut command: Command = Command::new("bash");
    command.arg("-c").arg(script.as_str());
    // What: `finished_within_at(THE_SHELL_ANSWERS_WITHIN, move || return command.output())` runs the shell on a thread
    //       of its own under this test-folders library's span for one command a control builds, and answers its ending
    //       and both of its streams.
    // Why:  a bare `.output()` waits with no end, and a shell that never answers would hold the whole run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ran = finishedWithinAt(THE_SHELL_ANSWERS_WITHIN, () => command.output());
    // ```
    let ran: std::process::Output =
        finished_within_at(THE_SHELL_ANSWERS_WITHIN, move || return command.output())
            .expect("bash answers within the span one command a control builds")
            .expect("bash starts");
    assert!(
        ran.status.success(),
        "{script}: {}",
        String::from_utf8_lossy(ran.stderr.as_slice())
    );
    // What: the output without the NUL that ends the one word, because the parser's word list has no such tail.
    // Why:  `printf '%s\0'` writes the word and then a NUL, and the tail after it is the empty remainder of the split.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ran.stdout.subarray(0, ran.stdout.length - 1);
    // ```
    assert_eq!(ran.stdout.last(), Some(&0), "{script} wrote no NUL");
    return ran.stdout[..ran.stdout.len() - 1].to_vec();
}

/// Every awkward value the quoting handles comes back from a real shell as the same bytes the parser reads.
#[test]
fn the_parser_reads_the_words_a_real_shell_reads() {
    for value in every_value() {
        let quoted: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(value.as_slice());
        let printed: String = format!("printf '%s\\0' {quoted}");
        let words: Vec<Vec<u8>> = the_words(printed.as_str()).expect("the printed text parses");
        assert_eq!(words.len(), 3, "{printed}: {words:?}");
        assert_eq!(words[0], b"printf".to_vec(), "{printed}");
        assert_eq!(words[1], b"%s\\0".to_vec(), "{printed}");
        assert_eq!(words[2], value, "{printed}");
        assert_eq!(from_bash(quoted.as_str()), value, "{quoted}");
    }
}

/// The value a line cannot be read back from is still one word with exactly its own bytes.
#[test]
fn a_value_with_a_backquote_is_one_word() {
    let value: &[u8] = b"a `id` b";
    let quoted: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(value);
    let words: Vec<Vec<u8>> = the_words(quoted.as_str()).expect("the quoted value parses");
    assert_eq!(words, vec![value.to_vec()], "{quoted}");
    assert_eq!(from_bash(quoted.as_str()), value.to_vec(), "{quoted}");
}

/// A value is one word and not several:
/// the same list holds one entry for it.
#[test]
fn a_value_the_quoter_handles_is_one_word() {
    for value in every_value() {
        let quoted: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(value.as_slice());
        let words: Vec<Vec<u8>> = the_words(quoted.as_str()).expect("the quoted value parses");
        assert_eq!(words, vec![value.clone()], "{quoted}");
    }
}

/// The parser refuses every shell construct a printed command may not hold,
/// including a command substitution of any other program,
/// whose one read form is the quoter's own escaped run.
#[test]
fn the_parser_refuses_what_a_shell_would_run() {
    for printed in [
        "rm --recursive $(id)",
        "rm --recursive `id`",
        "rm --recursive a; id",
        "rm --recursive a|id",
        "rm --recursive a&id",
        "rm --recursive $HOME",
        // What: a substitution inside double quotes, which is where the quoter writes its own escaped run.
        // Why:  reading this as the text `$(id)` is what a parser that trusts double quotes would do, and the shell
        //       would run it instead.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(theWords('rm --recursive "$(id)"')).toThrow();
        // ```
        "rm --recursive \"$(id)\"",
        // What: the quoter's opening words followed by an escape that is not three octal digits.
        // Why:  the one form is read exactly, so a near miss is refused rather than guessed at.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(theWords('rm --recursive "x$(printf \'\\xff\')"')).toThrow();
        // ```
        "rm --recursive \"x$(printf '\\xff')\"",
        // What: the form a release older than this one printed.
        // Why:  a printed command has to be read by the shells the quoter's doc names, and this form is not.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(theWords("rm --recursive $'work-\\xff'")).toThrow();
        // ```
        "rm --recursive $'work-\\xff'",
    ] {
        let refused = the_words(printed);
        assert!(refused.is_err(), "{printed} was read as {refused:?}");
    }
}

/// A line's commands are the text between its backticks,
/// in the order it prints them.
#[test]
fn the_commands_of_a_line_are_the_text_between_its_backticks() {
    let line: &str = "run `rm --recursive 'a b'`, and `git worktree remove 'a b'` when it refuses";
    let commands: Vec<String> = commands_a_line_prints(line);
    assert_eq!(commands.len(), 2, "{commands:?}");
    assert_eq!(commands[0], "rm --recursive 'a b'");
    assert_eq!(commands[1], "git worktree remove 'a b'");
    assert_eq!(
        command_of(line, "git worktree remove"),
        "git worktree remove 'a b'".to_string()
    );
}
