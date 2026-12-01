//! Controls for the shell quoting:
//! the form chosen for each kind of value,
//! the two builders an operand of a printed command is written through,
//! and a round trip through a real shell for
//!  hostile values (a separator,
//! a substitution,
//! quotes,
//! a newline,
//! bytes that are not UTF-8).

use super::*;
use std::os::unix::ffi::OsStrExt;
use std::process::Command;

/// A value of safe characters is printed as it is,
/// the empty value as two quotes,
/// and anything else in single quotes
///  with each single quote spelled `'\''`.
#[test]
fn each_kind_of_value_gets_its_form() {
    assert_eq!(shell_quote(b""), "''");
    assert_eq!(
        shell_quote(b"/mnt/work-1_a.b,c=d:e@f%g+h"),
        "/mnt/work-1_a.b,c=d:e@f%g+h"
    );
    assert_eq!(
        shell_quote(b"/mnt/work; sudo reboot"),
        "'/mnt/work; sudo reboot'"
    );
    assert_eq!(shell_quote(b"it's"), "'it'\\''s'");
    assert_eq!(shell_quote("naïve dir".as_bytes()), "'naïve dir'");
    assert_eq!(shell_quote(b"$(id)`id`\"x\" \\y"), "'$(id)`id`\"x\" \\y'");
}

/// Control characters and bytes that are not UTF-8 are spelled as escapes in the ANSI-C form,
/// never printed.
#[test]
fn controls_and_invalid_bytes_are_escaped_in_the_ansi_c_form() {
    assert_eq!(shell_quote(b"a\nb\tc"), "$'a\\nb\\tc'");
    assert_eq!(shell_quote(b"a\x1b[0m"), "$'a\\x1b[0m'");
    assert_eq!(shell_quote(b"work-\xff"), "$'work-\\xff'");
    assert_eq!(shell_quote("a\u{85}b".as_bytes()), "$'a\\xc2\\x85b'");
    assert_eq!(shell_quote(b"it's \\ \xff"), "$'it\\'s \\\\ \\xff'");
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
        let output = Command::new("bash")
            .arg("-c")
            .arg(script)
            .output()
            .expect("bash runs");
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
    let output =
        crate::captured_child_run_to_its_end::output_of_within_bound(&mut command, WORDS_CEILING)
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
const WORDS_CEILING: std::time::Duration = std::time::Duration::from_secs(20);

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
/// so the word a program reads begins with a byte that is never
/// an option,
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
    return crate::captured_child_run_to_its_end::output_of_within_bound(
        &mut command,
        WORDS_CEILING,
    )
    .expect("bash runs within the ceiling");
}

/// A worktree whose folder begins with a dash is read by Git as options without the mark and as the folder
/// with it,
/// so the builder is the whole difference between the sentence and what the pasted line does.
///  The repository and the worktree are this control's own,
/// under a fixture it removes afterwards.
#[test]
fn real_git_reads_the_operand_the_mark_names_rather_than_the_option_it_looks_like() {
    let root: std::path::PathBuf = crate::test_support::fixture("shell-quote-operand");
    let repository: std::path::PathBuf = root.join("real");
    crate::test_support::git(root.as_path(), &["init", "--quiet", "real"]);
    crate::test_support::git(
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
    crate::test_support::git(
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
    crate::test_support::remove(root.as_path());
}
