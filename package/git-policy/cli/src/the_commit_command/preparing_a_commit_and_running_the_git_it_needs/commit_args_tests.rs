//! Controls for the commit argument transforms,
//! including the incumbent's quirks.

use super::*;

/// Builds owned argument lists from string literals.
fn args(items: &[&str]) -> Vec<OsString> {
    return items.iter().map(OsString::from).collect();
}

/// A cluster carrying a value is split into flags and the value token;
/// a pathspec tail is kept verbatim.
#[test]
fn normalise_splits_inline_values_and_keeps_the_tail() {
    assert_eq!(
        normalise_commit_args(&args(&["-amhello"])),
        args(&["-a", "-m", "hello"])
    );
    assert_eq!(
        normalise_commit_args(&args(&["-m", "x"])),
        args(&["-m", "x"])
    );
    assert_eq!(
        normalise_commit_args(&args(&["--message=x"])),
        args(&["--message=x"])
    );
    assert_eq!(
        normalise_commit_args(&args(&["-m", "x", "--", "-mfoo"])),
        args(&["-m", "x", "--", "-mfoo"])
    );
    assert_eq!(normalise_commit_args(&args(&["-mé"])), args(&["-m", "é"]));
}

/// An option whose value is attached (`-S<keyid>`,
/// `-u<mode>`) keeps its value in the same token,
/// even when the value spells a letter that carries a value elsewhere;
/// the tail of such a token is a value and never a cluster of flags.
#[test]
fn normalise_keeps_attached_optional_values_whole() {
    assert_eq!(
        normalise_commit_args(&args(&["-S6ABCDEF"])),
        args(&["-S6ABCDEF"])
    );
    assert_eq!(
        normalise_commit_args(&args(&["-unormal"])),
        args(&["-unormal"])
    );
    assert_eq!(
        normalise_commit_args(&args(&["-aS6ABCDEF"])),
        args(&["-aS6ABCDEF"])
    );
    assert_eq!(
        normalise_commit_args(&args(&["-Sanother", "file.txt"])),
        args(&["-Sanother", "file.txt"])
    );
    assert_eq!(without_all_flag(&args(&["-aunormal"])), args(&["-unormal"]));
    assert_eq!(
        without_all_flag(&args(&["-aS6ABCDEF"])),
        args(&["-S6ABCDEF"])
    );
}

/// Global options that redirect Git are dropped with their values;
/// other globals stay in order.
#[test]
fn split_drops_redirecting_globals_and_keeps_the_rest() {
    let input: Vec<OsString> = args(&[
        "-C",
        "r",
        "-c",
        "a.b=1",
        "--git-dir=g",
        "--bare",
        "commit",
        "-m",
        "x",
    ]);
    let (globals, commit) = split_commit_invocation(&input, 6);
    assert_eq!(globals, args(&["-c", "a.b=1"]));
    assert_eq!(commit, args(&["-m", "x"]));
}

/// `-a` leaves the region,
/// a cluster keeps its other letters,
/// and a value-taking letter stays with its value.
#[test]
fn without_all_flag_removes_only_the_all_letter() {
    assert_eq!(without_all_flag(&args(&["-am", "x"])), args(&["-m", "x"]));
    assert_eq!(
        without_all_flag(&args(&["-a", "-m", "x"])),
        args(&["-m", "x"])
    );
    assert_eq!(without_all_flag(&args(&["--all"])), Vec::<OsString>::new());
    assert_eq!(without_all_flag(&args(&["-aSkey"])), args(&["-Skey"]));
    assert_eq!(without_all_flag(&args(&["-a"])), Vec::<OsString>::new());
}

/// A value-taking option's value is kept even when it spells `--all`,
/// as the incumbent keeps it.
#[test]
fn without_all_flag_keeps_an_all_spelled_as_a_message() {
    assert_eq!(
        without_all_flag(&args(&["-m", "--all"])),
        args(&["-m", "--all"])
    );
}

/// What:
///  A cluster whose value is not text keeps that value's bytes,
///  and still loses `-a`.
/// Why:
///  `git commit -am<message>` with a message that is not UTF-8 must reach Git as `-m <message>`,
///  so neither the value nor the `-a` the private index already applied survives wrongly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(withoutAllFlag([Buffer.from('-amnote-\xff')])).toEqual(['-m', Buffer.from('note-\xff')]);
/// ```
#[test]
fn a_cluster_whose_value_is_not_text_keeps_the_value_bytes() {
    let cluster: OsString = crate::safe_file_saving::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::os_from_path_bytes(b"-amnote-\xff");
    let value: OsString = crate::safe_file_saving::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::os_from_path_bytes(b"note-\xff");
    assert_eq!(
        without_all_flag(&[cluster]),
        vec![OsString::from("-m"), value]
    );
}

/// After the pathspec separator,
/// every token stays,
/// even `-a`.
#[test]
fn without_all_flag_keeps_everything_after_the_separator() {
    assert_eq!(
        without_all_flag(&args(&["-m", "x", "--", "-a"])),
        args(&["-m", "x", "--", "-a"])
    );
}

/// The explicit-path removal drops the last occurrence of each pathspec that is a path,
/// so the message the person typed stays even when it spells a pathspec:
/// native Git reads `git commit a.txt -m a.txt` as the path `a.txt` and the message `a.txt`.
#[test]
fn explicit_removal_keeps_a_message_that_equals_a_pathspec() {
    assert_eq!(
        private_explicit_commit_args(&args(&["a.txt", "-m", "a.txt"]), &args(&["a.txt"])),
        args(&["-m", "a.txt"])
    );
    assert_eq!(
        private_explicit_commit_args(&args(&["-m", "a.txt", "a.txt"]), &args(&["a.txt"])),
        args(&["-m", "a.txt"])
    );
    assert_eq!(
        private_explicit_commit_args(
            &args(&["a.txt", "-m", "a.txt", "a.txt"]),
            &args(&["a.txt", "a.txt"])
        ),
        args(&["-m", "a.txt"])
    );
}

/// Git reads every unambiguous prefix of a long option,
/// so an abbreviated `--message` still takes the next token as its value and a value that spells
///  `-o` or `--only` is never removed as that flag.
#[test]
fn an_abbreviated_value_option_takes_the_next_token() {
    assert!(takes_next_token(OsStr::new("--mess")));
    assert!(takes_next_token(OsStr::new("--auth")));
    assert!(!takes_next_token(OsStr::new("--mess=hello")));
    assert!(!takes_next_token(OsStr::new("--no-message")));
    assert!(!takes_next_token(OsStr::new("--n")));
    assert_eq!(
        private_explicit_commit_args(&args(&["--mess", "-o", "--", "a.txt"]), &args(&["a.txt"])),
        args(&["--mess", "-o"])
    );
    assert_eq!(
        private_explicit_commit_args(&args(&["--mess", "a.txt", "a.txt"]), &args(&["a.txt"])),
        args(&["--mess", "a.txt"])
    );
}

/// The pathspec-file controls,
/// the separator and `--only` never reach the real commit.
#[test]
fn explicit_removal_drops_pathspec_file_controls_and_only() {
    assert_eq!(
        private_explicit_commit_args(
            &args(&["--pathspec-from-file=f", "--pathspec-file-nul", "-m", "x"]),
            &[],
        ),
        args(&["-m", "x"])
    );
    assert_eq!(
        private_explicit_commit_args(&args(&["--pathspec-from-file", "f", "-m", "x"]), &[]),
        args(&["-m", "x"])
    );
    assert_eq!(
        private_explicit_commit_args(&args(&["-m", "x", "--only", "--", "a"]), &args(&["a"])),
        args(&["-m", "x"])
    );
}

/// A message that spells a pathspec-file control stays:
/// the value of an option is the person's text,
/// never the control it spells.
#[test]
fn a_message_that_spells_a_pathspec_file_control_stays() {
    assert_eq!(
        private_explicit_commit_args(&args(&["-m", "--pathspec-from-file=x"]), &[]),
        args(&["-m", "--pathspec-from-file=x"])
    );
    assert_eq!(
        private_explicit_commit_args(&args(&["-m", "--pathspec-file-nul"]), &[]),
        args(&["-m", "--pathspec-file-nul"])
    );
}

/// Selection controls go away once the private index already holds the choice.
#[test]
fn selection_removal_drops_selection_controls() {
    assert_eq!(
        private_selection_commit_args(&args(&["--patch", "-m", "x", "a"]), &args(&["a"])),
        args(&["-m", "x"])
    );
    assert_eq!(
        private_selection_commit_args(&args(&["-i", "-m", "x"]), &[]),
        args(&["-m", "x"])
    );
}

/// The real commit arguments depend on the mode and on whether selection ran privately.
#[test]
fn resolve_chooses_the_arguments_by_mode() {
    let input: Vec<OsString> = args(&["--patch", "-m", "x", "a"]);
    assert_eq!(
        resolve_private_commit_args(&input, &args(&["a"]), TransactionMode::ExplicitPath, false),
        args(&["--patch", "-m", "x"])
    );
    assert_eq!(
        resolve_private_commit_args(&input, &args(&["a"]), TransactionMode::Index, true),
        args(&["-m", "x"])
    );
    assert_eq!(
        resolve_private_commit_args(&input, &args(&["a"]), TransactionMode::Index, false),
        input
    );
}

/// Only a `--` in option position ends the options:
/// as the value of `-m`,
/// `--message` or a cluster ending in `m` it is a
///  message,
/// and a value attached to its option or a letter that takes it attached leaves the next token in option position.
#[test]
fn the_separator_is_read_in_option_position_only() {
    assert_eq!(
        separator_index(&args(&["-m", "--", "--", "a.txt"])),
        Some(2)
    );
    assert_eq!(
        separator_index(&args(&["--message", "--", "--", "a.txt"])),
        Some(2)
    );
    assert_eq!(
        separator_index(&args(&["--mess", "--", "--", "a.txt"])),
        Some(2)
    );
    assert_eq!(separator_index(&args(&["-qm", "--", "--"])), Some(2));
    assert_eq!(separator_index(&args(&["-m", "--"])), None);
    assert_eq!(separator_index(&args(&["-m--", "--", "a.txt"])), Some(1));
    assert_eq!(
        separator_index(&args(&["--message=--", "--", "a.txt"])),
        Some(1)
    );
    assert_eq!(separator_index(&args(&["-S", "--", "a.txt"])), Some(1));
    assert_eq!(separator_index(&args(&["-u", "--", "a.txt"])), Some(1));
    assert_eq!(separator_index(&args(&["-a", "x", "--"])), Some(2));
    assert_eq!(separator_index(&args(&[])), None);
}

/// The value of an option is never read as a cluster of options,
/// and never ends the options.
#[test]
fn a_value_that_looks_like_a_cluster_or_a_separator_is_kept_whole() {
    assert_eq!(
        normalise_commit_args(&args(&["-m", "-cut", "--", "-mfoo"])),
        args(&["-m", "-cut", "--", "-mfoo"])
    );
    // The message `--` is a value; the cluster after it is in option position, and the tail after the real separator is verbatim.
    assert_eq!(
        normalise_commit_args(&args(&["-m", "--", "-amx", "--", "-amx"])),
        args(&["-m", "--", "-a", "-m", "x", "--", "-amx"])
    );
}

/// A message that is `--` stays,
/// while the separator,
/// `-o` and the pathspec the index already holds go;
/// text equal to `-o` after
///  the separator or as a value is not the option.
#[test]
fn the_private_commit_arguments_drop_the_typed_separator_and_nothing_else() {
    assert_eq!(
        private_explicit_commit_args(&args(&["-o", "-m", "--", "--", "a.txt"]), &args(&["a.txt"])),
        args(&["-m", "--"])
    );
    assert_eq!(
        private_explicit_commit_args(&args(&["-m", "-o", "--", "a.txt"]), &args(&["a.txt"])),
        args(&["-m", "-o"])
    );
    assert_eq!(
        private_explicit_commit_args(
            &args(&["--only", "--message=x", "--", "-o"]),
            &args(&["-o"])
        ),
        args(&["--message=x"])
    );
    assert_eq!(
        private_explicit_commit_args(&args(&["--message=x"]), &[]),
        args(&["--message=x"])
    );
}
