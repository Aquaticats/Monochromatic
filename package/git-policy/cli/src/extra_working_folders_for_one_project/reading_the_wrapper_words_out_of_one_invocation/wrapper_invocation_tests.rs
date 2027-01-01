//! What:
//!  Removal of wrapper controls from whole invocations,
//!  by command grammar.
//! Why:
//!  A control that reaches Git fails the command;
//!  a message,
//!  option value or path that spells a control and is removed changes what the command does.
//!  Both are checked
//!      for commands with a ported Git table,
//!  without one,
//!  and with a region Git refuses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(stripWrapperControls(['reset', '--', '--no-enforce-worktree']).args).toEqual(['reset', '--', '--no-enforce-worktree']);
//! ```

/// The function under test,
///  its result types and the argument builder.
use super::{
    RegionReading,
    StrippedInvocation,
    asks_for_the_namespace_help,
    command_region,
    command_word,
    strip_wrapper_controls,
    the_answer_takes_no_lock,
    the_answer_takes_only_an_optional_lock,
};
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::command_options_types::OptionErrorKind;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_test_support::os_arguments;
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::COMMAND_WORD;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments::GlobalOutcome;
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::control_words_for_the_wrapper::{
    CONTROL_SPELLINGS,
    Controls,
    no_controls,
};
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::PolicyId;
use std::ffi::OsString;

/// Strip one invocation written as text.
fn strip(values: &[&str]) -> StrippedInvocation {
    return strip_wrapper_controls(os_arguments(values).as_slice());
}

/// The record of an invocation that only escaped the given policies.
fn escaping(policies: &[PolicyId]) -> Controls {
    let mut controls: Controls = no_controls();
    controls.escaped = policies.to_vec();
    return controls;
}

/// Assert the kept arguments,
///  the recorded controls and the reading of one invocation.
fn assert_stripped(
    values: &[&str],
    kept: &[&str],
    controls: &Controls,
    reading: RegionReading,
) {
    let found: StrippedInvocation = strip(values);
    assert_eq!(found.arguments, os_arguments(kept), "{values:?}");
    assert_eq!(&found.controls, controls, "{values:?}");
    assert_eq!(found.reading, reading, "{values:?}");
}

/// Assert that nothing is removed or recorded.
fn assert_untouched(
    values: &[&str],
    reading: RegionReading,
) {
    assert_stripped(values, values, &no_controls(), reading);
}

/// Each command's own hatch and every general escape are removed from option position of a ported table.
#[test]
fn table_commands_lose_controls_in_option_position() {
    let linked: Controls = escaping(&[PolicyId::LinkedWorktreeOnly]);
    let branch: Controls = escaping(&[PolicyId::BranchWorktreeOnly]);
    let add: Controls = escaping(&[PolicyId::AddExplicit]);
    for (values, kept, controls) in [
        (
            vec!["add", "--no-enforce-bulk-add", "."],
            vec!["add", "."],
            &add,
        ),
        (
            vec!["add", ".", "--no-enforce-add-explicit"],
            vec!["add", "."],
            &add,
        ),
        (
            vec![
                "add",
                "--no-enforce-bulk-add",
                "--no-enforce-add-explicit",
                "-A",
            ],
            vec!["add", "-A"],
            &add,
        ),
        (
            vec!["reset", "--no-enforce-worktree", "--hard"],
            vec!["reset", "--hard"],
            &linked,
        ),
        (
            vec!["reset", "--hard", "--no-enforce-worktree", "--", "file"],
            vec!["reset", "--hard", "--", "file"],
            &linked,
        ),
        (
            vec!["clean", "-fd", "--no-enforce-linked-worktree-only"],
            vec!["clean", "-fd"],
            &linked,
        ),
        (
            vec!["stash", "--no-enforce-worktree", "list"],
            vec!["stash", "list"],
            &linked,
        ),
        (
            vec!["stash", "push", "--no-enforce-worktree", "-m", "note"],
            vec!["stash", "push", "-m", "note"],
            &linked,
        ),
        (
            vec!["switch", "--no-enforce-worktree-branch", "-c", "topic"],
            vec!["switch", "-c", "topic"],
            &branch,
        ),
        (
            vec![
                "checkout",
                "-b",
                "topic",
                "--no-enforce-branch-worktree-only",
            ],
            vec!["checkout", "-b", "topic"],
            &branch,
        ),
        (
            vec!["branch", "--no-enforce-worktree-branch", "topic"],
            vec!["branch", "topic"],
            &branch,
        ),
        // A general escape on a command whose own hatch is another one.
        (
            vec!["add", "--no-enforce-worktree", "file"],
            vec!["add", "file"],
            &linked,
        ),
        (vec!["reset", "--no-enforce-bulk-add"], vec!["reset"], &add),
    ] {
        assert_stripped(
            values.as_slice(),
            kept.as_slice(),
            controls,
            RegionReading::Table,
        );
    }
    let mut keep_going: Controls = escaping(&[PolicyId::RequireRoot]);
    keep_going.keep_going = true;
    for (values, kept) in [
        (
            vec![
                "push",
                "--cli-git-keep-going",
                "--no-enforce-require-root",
                "origin",
            ],
            vec!["push", "origin"],
        ),
        (
            vec![
                "status",
                "--no-enforce-require-root",
                "--short",
                "--cli-git-keep-going",
            ],
            vec!["status", "--short"],
        ),
        (
            vec![
                "config",
                "--cli-git-keep-going",
                "--no-enforce-require-root",
                "list",
            ],
            vec!["config", "list"],
        ),
        (
            vec![
                "--cli-git-keep-going",
                "-C",
                "dir",
                "add",
                "--no-enforce-require-root",
                "file",
            ],
            vec!["-C", "dir", "add", "file"],
        ),
    ] {
        assert_stripped(
            values.as_slice(),
            kept.as_slice(),
            &keep_going,
            RegionReading::Table,
        );
    }
}

/// `--no-enforce-only` is removed only from option position of `git commit`,
///  and is remembered separately.
#[test]
fn commit_hatch_is_removed_by_position() {
    let mut escaped: Controls = no_controls();
    escaped.commit_only_escaped = true;
    assert_stripped(
        &["commit", "--no-enforce-only", "-m", "message", "file"],
        &["commit", "-m", "message", "file"],
        &escaped,
        RegionReading::Table,
    );
    assert_stripped(
        &["commit", "-m", "--no-enforce-only", "--no-enforce-only"],
        &["commit", "-m", "--no-enforce-only"],
        &escaped,
        RegionReading::Table,
    );
    // The hatch as a message, as an attached value and as a path is the caller's text.
    for values in [
        vec!["commit", "-m", "--no-enforce-only", "--", "file"],
        vec!["commit", "--message=--no-enforce-only", "file"],
        vec!["commit", "-m", "x", "--", "--no-enforce-only"],
        vec!["commit", "-F", "--no-enforce-only"],
    ] {
        assert_untouched(values.as_slice(), RegionReading::Table);
    }
    // On another command the commit hatch is not a control at all: Git refuses it.
    let other: StrippedInvocation = strip(&["add", "--no-enforce-only", "file"]);
    assert_eq!(
        other.arguments,
        os_arguments(&["add", "--no-enforce-only", "file"])
    );
    assert!(
        matches!(other.reading, RegionReading::Refused(_)),
        "{other:?}"
    );
}

/// A control spelled as an option value,
///  as a message or after `--` is never removed.
#[test]
fn values_and_paths_spelling_a_control_are_kept() {
    for values in [
        vec!["reset", "--", "--no-enforce-worktree"],
        vec![
            "reset",
            "--hard",
            "--",
            "--no-enforce-worktree",
            "--cli-git-keep-going",
        ],
        vec!["add", "--", "--no-enforce-bulk-add"],
        vec!["add", "--pathspec-from-file", "--no-enforce-bulk-add"],
        vec!["add", "--pathspec-from-file=--cli-git-keep-going"],
        vec!["commit", "-m", "--cli-git-keep-going", "file"],
        vec!["push", "-o", "--cli-git-keep-going"],
        vec!["push", "--repo", "--no-enforce-require-root"],
        vec!["clean", "-e", "--no-enforce-worktree"],
        vec!["stash", "push", "-m", "--no-enforce-worktree"],
        vec!["checkout", "-b", "--no-enforce-worktree-branch"],
        vec!["status", "--", "--cli-git-keep-going"],
        vec!["-C", "--cli-git-keep-going", "add", "file"],
    ] {
        assert_untouched(values.as_slice(), RegionReading::Table);
    }
}

/// Without a ported table only the tokens directly after the subcommand are examined.
#[test]
fn untabled_commands_lose_leading_controls_only() {
    let mut keep_going: Controls = escaping(&[PolicyId::RequireRoot]);
    keep_going.keep_going = true;
    assert_stripped(
        &[
            "merge",
            "--no-enforce-require-root",
            "--cli-git-keep-going",
            "topic",
        ],
        &["merge", "topic"],
        &keep_going,
        RegionReading::LeadingOnly,
    );
    for spelling in CONTROL_SPELLINGS {
        let found: StrippedInvocation = strip(&["fetch", spelling.flag, "origin"]);
        assert_eq!(
            found.arguments,
            os_arguments(&["fetch", "origin"]),
            "{}",
            spelling.flag
        );
    }
    // Behind any other token the grammar is unknown, so the token stays and Git judges it.
    for values in [
        vec!["log", "-n", "--cli-git-keep-going"],
        vec!["log", "--grep", "--no-enforce-require-root"],
        vec!["merge", "topic", "--cli-git-keep-going"],
        vec!["rm", "--", "--no-enforce-require-root"],
        vec!["fetch"],
    ] {
        assert_untouched(values.as_slice(), RegionReading::LeadingOnly);
    }
}

/// `git worktree add` and `git worktree move` also lose the controls directly after their second word.
#[test]
fn worktree_opt_out_is_removed_after_either_word() {
    let mut skipped: Controls = no_controls();
    skipped.skip_worktree_copy = true;
    for (values, kept) in [
        (
            vec!["worktree", "--no-worktree-copy", "add", "../topic"],
            vec!["worktree", "add", "../topic"],
        ),
        (
            vec![
                "worktree",
                "add",
                "--no-worktree-copy",
                "-b",
                "topic",
                "../topic",
            ],
            vec!["worktree", "add", "-b", "topic", "../topic"],
        ),
        (
            vec!["worktree", "move", "--no-worktree-copy", "a", "b"],
            vec!["worktree", "move", "a", "b"],
        ),
        (
            vec![
                "worktree",
                "--no-worktree-copy",
                "add",
                "--no-worktree-copy",
                "../topic",
            ],
            vec!["worktree", "add", "../topic"],
        ),
        (
            vec!["--no-worktree-copy", "worktree", "add", "../topic"],
            vec!["worktree", "add", "../topic"],
        ),
    ] {
        assert_stripped(
            values.as_slice(),
            kept.as_slice(),
            &skipped,
            RegionReading::LeadingOnly,
        );
    }
    // Behind an option of `add`, behind another second word, and on another command's second word it stays.
    for values in [
        vec!["worktree", "add", "-b", "--no-worktree-copy", "../topic"],
        vec!["worktree", "add", "../topic", "--no-worktree-copy"],
        vec!["worktree", "remove", "--no-worktree-copy", "../topic"],
        vec!["worktree", "list", "add", "--no-worktree-copy"],
        vec!["remote", "add", "--no-worktree-copy", "origin"],
        vec!["worktree"],
        vec!["worktree", "add"],
    ] {
        assert_untouched(values.as_slice(), RegionReading::LeadingOnly);
    }
}

/// A region Git refuses keeps its tokens except leading controls,
///  and carries Git's refusal.
#[test]
fn refused_regions_report_the_refusal() {
    let found: StrippedInvocation = strip(&[
        "add",
        "--cli-git-keep-going",
        "--no-such-option",
        "--no-enforce-bulk-add",
        ".",
    ]);
    assert_eq!(
        found.arguments,
        os_arguments(&["add", "--no-such-option", "--no-enforce-bulk-add", "."])
    );
    assert!(found.controls.keep_going);
    assert_eq!(found.controls.escaped, Vec::<PolicyId>::new());
    match found.reading {
        RegionReading::Refused(error) => {
            assert_eq!(error.kind, OptionErrorKind::UnknownOption);
            assert_eq!(error.token, 1);
        }
        other => panic!("expected a refusal, got {other:?}"),
    }
    let help: StrippedInvocation = strip(&["commit", "--help"]);
    assert_eq!(help.arguments, os_arguments(&["commit", "--help"]));
    match help.reading {
        RegionReading::Refused(error) => assert_eq!(error.kind, OptionErrorKind::HelpRequested),
        other => panic!("expected a refusal, got {other:?}"),
    }
}

/// Without a subcommand there is no region;
///  the layout describes the kept arguments.
#[test]
fn invocations_without_a_command_have_no_region() {
    for (values, kept, outcome, prefix_len) in [
        (vec![], vec![], GlobalOutcome::NoCommand, 0),
        (
            vec!["--cli-git-keep-going"],
            vec![],
            GlobalOutcome::NoCommand,
            0,
        ),
        (
            vec!["--cli-git-keep-going", "--version"],
            vec!["--version"],
            GlobalOutcome::Query,
            0,
        ),
        (
            vec!["--no-pager", "--no-such-option", "add"],
            vec!["--no-pager", "--no-such-option", "add"],
            GlobalOutcome::InvalidOption,
            1,
        ),
        (
            vec!["--cli-git-keep-going", "-C"],
            vec!["-C"],
            GlobalOutcome::MissingValue,
            0,
        ),
    ] {
        let found: StrippedInvocation = strip(values.as_slice());
        assert_eq!(found.arguments, os_arguments(kept.as_slice()), "{values:?}");
        assert_eq!(found.layout.outcome, outcome, "{values:?}");
        assert_eq!(found.layout.prefix_len, prefix_len, "{values:?}");
        assert_eq!(found.reading, RegionReading::NoCommand, "{values:?}");
    }
    // With a subcommand the layout points at it in the kept arguments.
    let found: StrippedInvocation = strip(&[
        "--cli-git-keep-going",
        "-C",
        "dir",
        "status",
        "--cli-git-keep-going",
    ]);
    assert_eq!(found.arguments, os_arguments(&["-C", "dir", "status"]));
    assert_eq!(found.layout.outcome, GlobalOutcome::Command);
    assert_eq!(found.layout.prefix_len, 2);
}

/// Arguments that are not UTF-8 keep their bytes and positions around removed controls.
#[cfg(unix)]
#[test]
fn undecodable_arguments_are_kept_unchanged() {
    use std::os::unix::ffi::OsStringExt;
    let path: OsString = OsString::from_vec(vec![b'f', 0xfe, 0xff]);
    let arguments: Vec<OsString> = vec![
        OsString::from("add"),
        OsString::from("--no-enforce-bulk-add"),
        path.clone(),
        OsString::from("--"),
        path.clone(),
    ];
    let found: StrippedInvocation = strip_wrapper_controls(arguments.as_slice());
    assert_eq!(
        found.arguments,
        vec![
            OsString::from("add"),
            path.clone(),
            OsString::from("--"),
            path,
        ]
    );
    assert_eq!(found.controls.escaped, vec![PolicyId::AddExplicit]);
}

/// The command word and its region are read after the global options,
///  without the word itself.
#[test]
fn the_command_word_and_its_region_follow_the_global_options() {
    for (values, word, region) in [
        (vec!["status"], "status", vec![]),
        (
            vec!["status", "--short", "file"],
            "status",
            vec!["--short", "file"],
        ),
        (
            vec!["-C", "dir", "--no-pager", "commit", "-m", "x"],
            "commit",
            vec!["-m", "x"],
        ),
        (
            vec!["--cli-git-keep-going", "worktree", "add", "../topic"],
            "worktree",
            vec!["add", "../topic"],
        ),
        (
            vec!["-C", "dir", "reset", "--no-enforce-worktree", "--hard"],
            "reset",
            vec!["--hard"],
        ),
    ] {
        let stripped: StrippedInvocation = strip(values.as_slice());
        assert_eq!(command_word(&stripped), word.as_bytes(), "{values:?}");
        assert_eq!(
            command_region(&stripped),
            os_arguments(region.as_slice()).as_slice(),
            "{values:?}"
        );
    }
}

/// What:
///  `#[test] fn takes_the_namespace_help_in_either_spelling_of_its_word_and_its_flag` proves that the four spellings of the
///  namespace's help question are all the question.
/// Why:
///  This answer decides whether the wrapper's start makes its pass over the repository's Git directories,
///  so a spelling that answered `false` would put back the walk of 5,093 directory reads that asking for help does not need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('takes the question in either spelling', () => { for (const w of ['monochromatic-git-policy-cli', 'cli-git']) for (const f of ['--help', '-h']) expect(asksForTheNamespaceHelp([w, f])).toBe(true); });
/// ```
#[test]
fn takes_the_namespace_help_in_either_spelling_of_its_word_and_its_flag() {
    // What: The outer loop walks both spellings of the namespace word,
    //  the inner one both help flags,
    //  and `assert!` fails the control with the words that broke it.
    // Why:  Four spellings reach one answer,
    //  and a control naming one of them would pass while another answered `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const namespace of [COMMAND_WORD.current, COMMAND_WORD.earlier])
    //   for (const flag of HELP_FLAGS)
    //     expect(asksForTheNamespaceHelp([namespace, flag])).toBe(true);
    // ```
    for namespace in [COMMAND_WORD.current, COMMAND_WORD.earlier] {
        for flag in ["--help", "-h"] {
            assert!(
                asks_for_the_namespace_help(os_arguments(&[namespace, flag]).as_slice()),
                "{} {} is the namespace's help question",
                namespace,
                flag
            );
        }
    }
}

/// What:
///  `#[test] fn reads_the_question_behind_a_global_option` proves that a global option before the namespace word does not
///  hide it,
///  which is the spelling a launcher uses when it asks in a folder that is not this process's own.
/// Why:
///  A prefix the reader did not see through would make the walk run again for the one question that must not pay it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reads the question behind a global option', () => { expect(asksForTheNamespaceHelp(['-C', '/x', COMMAND_WORD.current, '--help'])).toBe(true); });
/// ```
#[test]
fn reads_the_question_behind_a_global_option() {
    // What: Git's own "change to this folder" option,
    //  its value,
    //  the namespace word and the help flag.
    // Why:  `git -C <folder> monochromatic-git-policy-cli --help` is the same question as the bare one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = ['-C', '/x', COMMAND_WORD.current, '--help'];
    // ```
    let args: Vec<OsString> = os_arguments(&["-C", "/x", COMMAND_WORD.current, "--help"]);
    assert!(asks_for_the_namespace_help(args.as_slice()),);
}

/// What:
///  `#[test] fn refuses_every_word_that_is_not_the_question` walks the invocations that must keep the pass over the
///  repository:
///  Git's own help,
///  the namespace's commands,
///  a namespace command's own help,
///  a word after the namespace help flag,
///  the namespace word alone,
///  a word before it that is no global option,
///  and an ordinary Git command.
/// Why:
///  A `true` here would skip the pass for an invocation that reads the repository,
///  which is the one outcome this answer must never give.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('is false for every other invocation', () => { for (const args of cases) expect(asksForTheNamespaceHelp(args)).toBe(false); });
/// ```
#[test]
fn refuses_every_word_that_is_not_the_question() {
    // What: `&[&[&str]]` is a borrowed list of borrowed lists of words,
    //  one real invocation per entry,
    //  each written the way a person types it;
    //  the sibling `Vec<Vec<String>>` would own and copy them for nothing.
    // Why:  One walk over every case keeps a case from being added to one branch and forgotten in another.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cases: readonly (readonly string[])[] = [ ['--help'], [COMMAND_WORD.current, 'check', '--all'], ... ];
    // ```
    let cases: &[&[&str]] = &[
        // Git's own help, which the wrapper forwards to Git and which therefore reads the repository.
        &["--help"],
        // The namespace's `check`, which reads the repository.
        &[COMMAND_WORD.current, "check", "--all"],
        // The namespace's `doctor`, which reads the repository.
        &[COMMAND_WORD.current, "doctor"],
        // A namespace command followed by the help flag: the grammar answers the command's own help, not the namespace's.
        &[COMMAND_WORD.current, "doctor", "--help"],
        // The namespace word alone, which the grammar refuses without touching a repository.
        &[COMMAND_WORD.current],
        // A word after the help flag, which the grammar refuses.
        &[COMMAND_WORD.current, "--help", "extra"],
        // A word before the namespace word that is no global option, so the layout names no command.
        &["not-a-namespace-word", COMMAND_WORD.current, "--help"],
        // Git's own `check` and `fix`, which are no Git commands: their words are the namespace's command words, so the
        // grammar alone would answer help for them and only the namespace word tells them apart from the question.
        &["check", "--help"],
        &["fix", "--help"],
        // An ordinary Git command.
        &["commit", "--message", "x"],
    ];
    // What: `for words in cases` yields each case as a borrowed list,
    //  and `*words` reads what the borrowed reference points at,
    //  which is the `&[&str]` the fixture helper takes.
    // Why:  Every case must answer `false`,
    //  and the message names the one that did not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const words of cases) expect(asksForTheNamespaceHelp(words), JSON.stringify(words)).toBe(false);
    // ```
    for words in cases {
        assert!(
            !asks_for_the_namespace_help(os_arguments(*words).as_slice()),
            "{:?} is not the namespace's help question",
            words
        );
    }
}

/// What:
///  `#[test] fn takes_every_answer_that_touches_no_lock` walks the invocations whose whole answer takes no lock of the
///  repository,
///  and requires each to skip the pass over its lock files.
/// Why:
///  This answer decides whether the wrapper's start walks the Git directories and reads the record folder,
///  which in this repository is 1,756,015 records and about 1.2 s of every Git command (issue 6923):
///  a spelling that answered `false` puts that cost back on a command that can gain nothing from it,
///  and one that answered `true` for a command that does take a lock would leave a killed command's lock standing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('takes every answer that touches no lock', () => { for (const args of taken) expect(theAnswerTakesNoLock(args)).toBe(true); });
/// ```
#[test]
fn takes_every_answer_that_touches_no_lock() {
    // What: A borrowed list of real invocations, one per entry,
    //  each written the way a person types it,
    //  and every one of them an answer that writes no index, reference, `HEAD`, `packed-refs`, shallow file or reftable
    //  list.
    // Why:  One walk over the cases keeps the two groups of the answer
    //  (Git's own global queries and the read-only subcommands) checked by one control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const taken: readonly (readonly string[])[] = [ ['--version'], ['rev-parse', 'HEAD'], ... ];
    // ```
    let taken: &[&[&str]] = &[
        // The namespace's own help question, in either spelling of its word and its flag, whose answer is a constant.
        &[COMMAND_WORD.current, "--help"],
        &[COMMAND_WORD.earlier, "-h"],
        // Git's own global queries: Git answers each of them before it reads a repository, so none writes a file.
        &["--version"],
        &["-v"],
        &["--help"],
        &["-h"],
        &["--exec-path"],
        &["--html-path"],
        &["--man-path"],
        &["--info-path"],
        &["--list-cmds=builtins"],
        // The same question behind Git's own folder change, which is how a launcher asks it.
        &["-C", "/x", "--version"],
        // The namespace's help question behind that change, which must reach its own answer the same way.
        &["-C", "/x", COMMAND_WORD.current, "--help"],
        // Every word of the read-only list, with an argument a person would give it.
        &["blame", "file.txt"],
        &["cat-file", "-t", "HEAD"],
        &["for-each-ref"],
        &["grep", "needle"],
        &["log", "--oneline"],
        &["ls-tree", "HEAD"],
        &["merge-base", "HEAD", "HEAD"],
        &["rev-list", "--count", "HEAD"],
        &["rev-parse", "HEAD"],
        &["show", "HEAD"],
        &["version"],
        // A read-only word behind Git's own options, which Git's reading leaves in front of the subcommand.
        &["--no-optional-locks", "rev-parse", "HEAD"],
        // Only a global option disables the optional index write of status.
        &["--no-optional-locks", "status", "--short"],
        &["-C", "/x", "--no-optional-locks", "status"],
        &["--no-optional-locks", "-C", "/x", "status", "--", "path"],
        // A read-only word with the wrapper's own escape hatch in front of it, which is removed before Git's reading.
        &["--no-enforce-worktree", "rev-parse", "HEAD"],
    ];
    // What: `for words in taken` yields each case as a borrowed list, and `*words` reads what the reference points at.
    // Why:  Every case must answer `true`, and the message names the one that did not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const words of taken) expect(theAnswerTakesNoLock(words), JSON.stringify(words)).toBe(true);
    // ```
    for words in taken {
        assert!(
            the_answer_takes_no_lock(os_arguments(*words).as_slice(), &[]),
            "{:?} takes no lock of the repository, so its answer needs no pass over them",
            words
        );
    }
}

/// What:
///  `#[test] fn keeps_the_pass_for_every_answer_that_may_take_a_lock` walks the invocations whose answer may take a lock
///  or meet one,
///  and requires each to keep the pass.
/// Why:
///  A `true` here skips the one place a killed command's lock is cleared,
///  so a command that takes a lock would meet its own dead predecessor and wait a minute for a process that will never
///  let go:
///  the state a kill leaves is the reason the pass exists.
///  The words below are the ones Git's own commands write with (measured on a stat-dirty index under
///  `strace --follow-forks`,
///  `git status --short` opened `.git/index.lock` and `git commit` also `.git/HEAD.lock`,
///  `.git/refs/heads/main.lock`,
///  `.git/packed-refs.lock` and `.git/MERGE_RR.lock`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('keeps the pass for every answer that may take a lock', () => { for (const args of kept) expect(theAnswerTakesNoLock(args)).toBe(false); });
/// ```
#[test]
fn keeps_the_pass_for_every_answer_that_may_take_a_lock() {
    // What: A borrowed list of real invocations that write or may write, one per entry.
    // Why:  Every one of them must answer `false`, and the message names the one that did not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept: readonly (readonly string[])[] = [ ['add', 'a.txt'], ['status', '--short'], ... ];
    // ```
    let kept: &[&[&str]] = &[
        // Ordinary status still takes the index lock. A directory, a configuration
        // value or a path spelled like the global flag never turns it off.
        &["status", "--short", "--untracked-files=no"],
        &["-C", "--no-optional-locks", "-C", "..", "status"],
        &["-c", "key.name=--no-optional-locks", "status"],
        &["--git-dir", "--no-optional-locks", "status"],
        &["status", "--", "--no-optional-locks"],
        &["add", "a.txt"],
        &["--no-optional-locks", "add", "a.txt"],
        // A commit takes the index lock, `HEAD`, the branch's reference and the rerere list.
        &["commit", "--message", "x"],
        // A command with a form that writes: `symbolic-ref HEAD refs/heads/x` writes `HEAD`, and the argument list alone
        //  does not tell the read form from the write one.
        &["symbolic-ref", "HEAD"],
        // A command with a form that writes: `describe --dirty` takes the index lock where `describe` does not.
        &["describe", "--always"],
        &["describe", "--dirty"],
        // The commands whose locks a killed run leaves most often.
        &["checkout", "main"],
        &["switch", "main"],
        &["merge", "--no-edit", "main"],
        &["reset", "--hard"],
        &["stash"],
        &["rm", "a.txt"],
        &["mv", "a.txt", "b.txt"],
        &["fetch"],
        &["push"],
        &["branch", "topic"],
        &["tag", "v1"],
        &["update-index", "--refresh"],
        // A namespace command that reads the repository.
        &[COMMAND_WORD.current, "check"],
        // A value-taking global option with no value: Git must render its own error.
        &["-C"],
        // A global option Git 2.56.0 does not recognise: it is no subcommand and no query.
        &["--not-a-git-option", "rev-parse", "HEAD"],
        // A list that names no word at all.
        &[],
    ];
    // What: `for words in kept` yields each case as a borrowed list, and `*words` reads what the reference points at.
    // Why:  Every case must answer `false`, and the message names the one that did not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const words of kept) expect(theAnswerTakesNoLock(words), JSON.stringify(words)).toBe(false);
    // ```
    for words in kept {
        assert!(
            !the_answer_takes_no_lock(os_arguments(*words).as_slice(), &[]),
            "{:?} may take a lock or meet one, so its answer keeps the pass",
            words
        );
    }
}

/// What:
///  `#[test] fn ordinary_status_and_diff_ask_only_for_the_optional_index_lock` requires ordinary `status` and
///  `diff` to be the invocations that ask only for Git's optional `index.lock`,
///  with the global option or a disabling environment value making them ask for no lock at all,
///  and every command that must take a lock staying outside that answer.
/// Why:
///  A status or diff with optional locks enabled goes on when it cannot take `index.lock`,
///  so its start may judge only its own index lock,
///  while an option or environment value that disables the optional lock takes no lock at all,
///  and every other command keeps the full pass that finds the lock it would stop on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theAnswerTakesOnlyAnOptionalLock(['status', '--short'], [])).toBe(true);
/// expect(theAnswerTakesOnlyAnOptionalLock(['--no-optional-locks', 'status'], [])).toBe(false);
/// expect(theAnswerTakesOnlyAnOptionalLock(['add', 'a.txt'], [])).toBe(false);
/// ```
#[test]
fn ordinary_status_and_diff_ask_only_for_the_optional_index_lock() {
    // Ordinary status and diff in every spelling whose global options leave their optional index lock enabled.
    for words in [
        &["status"][..],
        &["status", "--short", "--untracked-files=no"],
        &["-C", "repo", "status"],
        &["--no-enforce-worktree", "status", "--short"],
        &["-c", "key.name=--no-optional-locks", "status"],
        &["--git-dir", "--no-optional-locks", "status"],
        &["status", "--", "--no-optional-locks"],
        &["-C", "--no-optional-locks", "-C", "..", "status"],
        &["diff"],
        &["diff", "HEAD"],
        &["diff", "--cached"],
        &["-C", "repo", "diff"],
    ] {
        assert!(
            the_answer_takes_only_an_optional_lock(os_arguments(words).as_slice(), &[]),
            "{words:?} asks only for Git's optional index lock"
        );
    }
    // Invocations whose answer takes no lock or must take one never ask only for the optional index lock.
    for words in [
        &["--no-optional-locks", "status", "--short"][..],
        &["--no-optional-locks", "diff"],
        &["add", "a.txt"],
        &["--no-optional-locks", "add", "a.txt"],
        &["rev-parse", "HEAD"],
        &["--version"],
        &["commit", "--message", "x"],
        &["-C"],
    ] {
        assert!(
            !the_answer_takes_only_an_optional_lock(os_arguments(words).as_slice(), &[]),
            "{words:?} does not ask only for Git's optional index lock"
        );
    }
    // The environment disables status's or diff's optional index lock only for one recognized false value.
    let key = OsString::from("GIT_OPTIONAL_LOCKS");
    let status = os_arguments(&["status", "--short"]);
    let diff = os_arguments(&["diff"]);
    assert!(the_answer_takes_only_an_optional_lock(
        &status,
        &[(key.clone(), OsString::from("1"))]
    ));
    assert!(the_answer_takes_only_an_optional_lock(
        &diff,
        &[(key.clone(), OsString::from("1"))]
    ));
    assert!(!the_answer_takes_only_an_optional_lock(
        &status,
        &[(key.clone(), OsString::from("0"))]
    ));
    assert!(!the_answer_takes_only_an_optional_lock(
        &diff,
        &[(key.clone(), OsString::from("0"))]
    ));
    assert!(the_answer_takes_only_an_optional_lock(
        &status,
        &[
            (key.clone(), OsString::from("?")),
            (key, OsString::from("1"))
        ]
    ));
    let key = OsString::from("GIT_OPTIONAL_LOCKS");
    assert!(the_answer_takes_only_an_optional_lock(
        &diff,
        &[
            (key.clone(), OsString::from("?")),
            (key, OsString::from("1"))
        ]
    ));
}

/// What:
///  Only a read-only command that can take the optional index lock can use the environment to skip this pass.
/// Why:
///  A background query can suppress the index refresh with a Git boolean.
///  Ambiguous or invalid settings must keep the pass for a possible writer.
#[test]
fn optional_locks_from_the_environment_only_exempt_a_read_only_command() {
    let key = OsString::from("GIT_OPTIONAL_LOCKS");
    let status = os_arguments(&["-C", "repo", "status", "--short"]);
    let diff = os_arguments(&["diff"]);
    for value in ["0", "00", "0x0", "false", "NO", "oFf", ""] {
        let environment = [(key.clone(), OsString::from(value))];
        assert!(the_answer_takes_no_lock(&status, &environment), "{value:?}");
        assert!(the_answer_takes_no_lock(&diff, &environment), "{value:?}");
        for words in [
            &["add", "file"][..],
            &["commit"],
            &["update-index", "--refresh"],
        ] {
            assert!(!the_answer_takes_no_lock(
                &os_arguments(words),
                &environment
            ));
        }
    }
    for value in ["1", "true", "YES", "on", "?", "0 ", "officer"] {
        let environment = [(key.clone(), OsString::from(value))];
        assert!(
            !the_answer_takes_no_lock(&status, &environment),
            "{value:?}"
        );
        assert!(!the_answer_takes_no_lock(&diff, &environment), "{value:?}");
        assert!(the_answer_takes_only_an_optional_lock(&diff, &environment));
        let explicit_status = os_arguments(&["--no-optional-locks", "status"]);
        assert!(the_answer_takes_no_lock(&explicit_status, &environment));
        let explicit_diff = os_arguments(&["--no-optional-locks", "diff"]);
        assert!(the_answer_takes_no_lock(&explicit_diff, &environment));
    }
    let other = [(
        OsString::from("GIT_OPTIONAL_LOCKS_EXTRA"),
        OsString::from("0"),
    )];
    assert!(!the_answer_takes_no_lock(&status, &other));
    assert!(!the_answer_takes_no_lock(&diff, &other));
    let duplicate = [
        (key.clone(), OsString::from("0")),
        (key, OsString::from("1")),
    ];
    assert!(!the_answer_takes_no_lock(&status, &duplicate));
}
