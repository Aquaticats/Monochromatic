//! What:
//!  Direct controls of the clap word grammar and refusal messages.
//! Why:
//!  The wrapper forwards arbitrary words,
//!  including empty words,
//!  hyphens and a leading separator,
//!  while missing or empty program words print the TypeScript usage sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const [program, ...args] = process.argv.slice(2);
//! if (program === undefined || program.length === 0) throw new Error(usage);
//! ```

use monochromatic_empty_home as _;

/// Import the parser,
/// invocation choice and message helper under test.
///
/// What:
///  `parse_btrfs_host_command_words` returns the typed choice;
///  `BtrfsHostCommandInvocation` names its two cases;
///  `usage_message` returns the exact refusal sentence.
/// Why:
///  these are the public CLI surface the binary and follow-up bindings use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [program, ...args] = process.argv.slice(2);
/// ```
use git_policy_cli_container_tests::btrfs_host_command_cli::{
    BtrfsHostCommandInvocation,
    parse_btrfs_host_command_words,
    usage_message,
};
/// Import the refusal type to compare its message.
///
/// What:
///  `BtrfsHostCommandError` is the error enum parsing returns;
///  the sibling comparing display text only would miss the channel.
/// Why:
///  the usage test checks both the choice and the message method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(usage);
/// ```
use git_policy_cli_container_tests::btrfs_host_command_error::{
    BtrfsHostCommandError,
    start_failure,
};

/// No words at all is the usage refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parse_words([]) // { kind: 'usage' }
/// ```
#[test]
fn no_words_is_the_usage_invocation() {
    // What: parse an empty word list.
    // Why:  the TypeScript throws usage when no program word exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words: string[] = [];
    // ```
    let words: Vec<String> = Vec::new();
    // What: check the parsed result is the usage choice.
    // Why:  an empty list has no program to run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(parse(words)).toEqual({ kind: 'usage' });
    // ```
    assert_eq!(
        parse_btrfs_host_command_words(words.as_slice()),
        Ok(BtrfsHostCommandInvocation::Usage)
    );
}

/// One empty program word is the usage refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parse_words(['']) // { kind: 'usage' }
/// ```
#[test]
fn empty_program_word_is_the_usage_invocation() {
    // What: parse one empty word.
    // Why:  the TypeScript checks `program.length === 0`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = [''];
    // ```
    let words: Vec<String> = vec![String::new()];
    // What: check the result is the usage choice.
    // Why:  an empty program cannot start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(parse(words)).toEqual({ kind: 'usage' });
    // ```
    assert_eq!(
        parse_btrfs_host_command_words(words.as_slice()),
        Ok(BtrfsHostCommandInvocation::Usage)
    );
}

/// The first ordinary word is the program and every following word is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parse_words(['cargo', 'nextest', '--', 'filter', '']) // program cargo, arguments kept
/// ```
#[test]
fn program_and_hyphen_words_are_kept_unchanged() {
    // What: build words with flags, separator, empty text and non-ASCII text.
    // Why:  clap must not consume flags or a separator meant for the child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = ['cargo', 'nextest', '-q', '--offline', '--', 'filter with spaces', '', 'é😀'];
    // ```
    let words: Vec<String> = vec![
        String::from("cargo"),
        String::from("nextest"),
        String::from("-q"),
        String::from("--offline"),
        String::from("--"),
        String::from("filter with spaces"),
        String::new(),
        String::from("é😀"),
    ];
    // What: parse and check the program word and exact argument list.
    // Why:  the child must receive every word unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(parse(words)).toEqual({ kind: 'run', program: 'cargo', args: words.slice(1) });
    // ```
    assert_eq!(
        parse_btrfs_host_command_words(words.as_slice()),
        Ok(BtrfsHostCommandInvocation::Run {
            program: String::from("cargo"),
            argument_words: vec![
                String::from("nextest"),
                String::from("-q"),
                String::from("--offline"),
                String::from("--"),
                String::from("filter with spaces"),
                String::new(),
                String::from("é😀"),
            ],
        })
    );
}

/// A leading separator is the program word because the TypeScript never parses flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parse_words(['--', 'one']) // program '--', arguments ['one']
/// ```
#[test]
fn leading_separator_is_kept_as_the_program_word() {
    // What: put `--` as the first word and one following word.
    // Why:  clap's own escape handling would otherwise consume the leading `--`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = ['--', 'one'];
    // ```
    let words: Vec<String> = vec![String::from("--"), String::from("one")];
    // What: check the first word stayed as the program.
    // Why:  the deployed TypeScript would try to spawn `--`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(parse(words)).toEqual({ kind: 'run', program: '--', args: ['one'] });
    // ```
    assert_eq!(
        parse_btrfs_host_command_words(words.as_slice()),
        Ok(BtrfsHostCommandInvocation::Run {
            program: String::from("--"),
            argument_words: vec![String::from("one")],
        })
    );
}

/// A help word is forwarded rather than answered by clap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parse_words(['--help', 'x']) // program '--help', arguments ['x']
/// ```
#[test]
fn help_word_is_forwarded_as_the_program_word() {
    // What: put `--help` first and one following word.
    // Why:  clap's help flag is disabled because the TypeScript has no help option.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = ['--help', 'x'];
    // ```
    let words: Vec<String> = vec![String::from("--help"), String::from("x")];
    // What: check `--help` stayed a program word.
    // Why:  the wrapper treats every word as a child program or argument.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(parse(words)).toEqual({ kind: 'run', program: '--help', args: ['x'] });
    // ```
    assert_eq!(
        parse_btrfs_host_command_words(words.as_slice()),
        Ok(BtrfsHostCommandInvocation::Run {
            program: String::from("--help"),
            argument_words: vec![String::from("x")],
        })
    );
}

/// Refusal messages match the TypeScript usage and Node spawn sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Error('usage: native-test-host-btrfs.ts <program> [words...]').message;
/// ```
#[test]
fn refusal_messages_match_the_typescript_sentences() {
    // What: read the usage sentence and compare it with the helper.
    // Why:  the captured usage case compares this exact text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(BtrfsHostCommandError.Usage.message()).toBe(usage);
    // ```
    assert_eq!(
        BtrfsHostCommandError::Usage.message(),
        String::from("usage: run_btrfs_host_tests <program> [words...]")
    );
    assert_eq!(
        usage_message(),
        "usage: run_btrfs_host_tests <program> [words...]"
    );
    // What: build a failed start from a missing-path operating system error.
    // Why:  Node reports the start refusal as `spawn <program> ENOENT`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error = Object.assign(new Error(), { code: 'ENOENT' });
    // ```
    let missing: std::io::Error = std::io::Error::from_raw_os_error(2);
    // What: check the built refusal sentence.
    // Why:  the captured rejection cases compare this line byte for byte.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(startFailure('prog', missing).message).toBe('spawn prog ENOENT');
    // ```
    assert_eq!(
        start_failure("prog", &missing).message(),
        String::from("spawn prog ENOENT")
    );
    // What: check a permission denial maps to Node's EACCES word.
    // Why:  the not-executable fixture captures this refusal sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(startFailure('prog', permissionDenied).message).toBe('spawn prog EACCES');
    // ```
    let denied: std::io::Error = std::io::Error::from_raw_os_error(13);
    assert_eq!(
        start_failure("prog", &denied).message(),
        String::from("spawn prog EACCES")
    );
    assert_eq!(start_failure("prog", &denied).name(), "Error");
}
