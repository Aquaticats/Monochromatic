#![cfg(unix)]

//! What:
//!  Controls on the two spellings of the management command word.
//! Why:
//!  The owner renamed `git monochromatic-git-policy-cli <command>` to `git monochromatic-git-policy-cli <command>` and decided the earlier
//!  spelling "still works,
//! with a one-line notice":
//! the same behaviour for every command,
//! and exactly one line more on standard error that names the new spelling.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(plan(['cli-git', 'doctor'])).toEqual(withNotice(plan(['monochromatic-git-policy-cli', 'doctor'])));
//! ```

use super::tests::{
    inputs,
    text,
};
/// The planner and the notice under test.
use super::{
    EARLIER_COMMAND_WORD_NOTICE,
    MANAGEMENT_COMMAND,
    plan_invocation,
};
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::COMMAND_WORD;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::{
    Action,
    with_leading_notice,
};
use crate::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::management_arguments::MANAGEMENT_HELP;
use crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git::ResolutionInputs;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// Every management command the help lists,
///  with the options that make it harmless in an empty repository.
const MANAGEMENT_COMMANDS: &[&[&str]] = &[
    &["--help"],
    &["-h"],
    &["doctor"],
    &["check", "--all"],
    &["fix", "--all"],
    &["check"],
    &["trust"],
    &["untrust"],
    &["status"],
    &["service", "status"],
    &["migrate-to-subvolume", "--help"],
    &["convert-worktree-to-subvolume", "--help"],
    &["migrate-to-subvolume", "--dry-run", "--no-such-option"],
    &["no-such-command"],
];

/// The arguments of one invocation:
///  the repository directory,
///  the command word,
///  then the command.
fn invocation_with(
    directory: &Path,
    word: &str,
    command: &[&str],
) -> Vec<OsString> {
    let mut arguments: Vec<OsString> = vec![
        OsString::from("-C"),
        directory.as_os_str().to_os_string(),
        OsString::from(word),
    ];
    arguments.extend(text(command));
    return arguments;
}

/// The program's own name for the command is the crate's name,
///  and the earlier word is the one the notice retires.
#[test]
fn the_management_word_is_the_crate_name_and_the_earlier_word_is_named() {
    assert_eq!(MANAGEMENT_COMMAND, "monochromatic-git-policy-cli");
    assert_eq!(COMMAND_WORD.earlier, "cli-git");
}

/// What:
///  The bytes with each run of digits that is a live pool number,
///  a live count or a process start time
///  replaced by one `#`,
///  on the lines the ZFS route prints.
/// Why:
///  The doctor's ZFS route numbers that move between two runs are the clone dataset properties,
///  the pool's dataset counts and the holder processes' start times;
///  every other digit and every non-digit byte stays comparable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const masked = zfsLines(bytes).map((line) => maskLiveNumbers(line));
/// ```
fn masked_zfs_numbers(bytes: &[u8]) -> Vec<u8> {
    // What: The property labels whose following number is read live from the pool.
    // Why:  `used`, `referenced`, `logicalreferenced` and `written` move as another process writes a clone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const PROPERTY_LABELS = ['`used` ', '`referenced` ', '`logicalreferenced` ', '`written` '];
    // ```
    const PROPERTY_LABELS: &[&[u8]] = &[
        b"`used` ",
        b"`referenced` ",
        b"`logicalreferenced` ",
        b"`written` ",
    ];
    // What: The phrases after a count the live pool or process table reports.
    // Why:  A clone or worktree another session adds or removes changes these counts between two runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const LIVE_COUNTS = [' encrypted dataset(s)', ' clone(s)', ' dataset(s)', ' report entries)', ' namespace(s) hold'];
    // ```
    const LIVE_COUNTS: &[&[u8]] = &[
        b" encrypted dataset(s)",
        b" clone(s)",
        b" dataset(s)",
        b" report entries)",
        b" namespace(s) hold",
    ];
    // What: The words that start a holder process's start time.
    // Why:  That time is computed from the live clock and uptime, so its milliseconds move between runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const RUN_SINCE = 'which has run since ';
    // ```
    const RUN_SINCE: &[u8] = b"which has run since ";
    let mut masked: Vec<u8> = Vec::with_capacity(bytes.len());
    // What: One line of the answer including its line feed.
    // Why:  The ZFS route prints one line per check or clone, so the route's prefix decides whether a number is live.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of bytes.splitInclusive('\n')) { ... }
    // ```
    for line in bytes.split_inclusive(|byte| return *byte == b'\n') {
        if !line.starts_with(b"zfs: ") {
            masked.extend_from_slice(line);
            continue;
        }
        // What: Whether this point of the line is inside a holder process's start-time text.
        // Why:  The timestamp ends at its trailing `Z`, and every number between is its digits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let inRunSince = false;
        // ```
        let mut in_run_since: bool = false;
        let mut index: usize = 0;
        while index < line.len() {
            let byte: u8 = line[index];
            if !byte.is_ascii_digit() {
                masked.push(byte);
                if line[..index + 1].ends_with(RUN_SINCE) {
                    in_run_since = true;
                }
                if byte == b'Z' {
                    in_run_since = false;
                }
                index += 1;
                continue;
            }
            // What: The first index after this run of digits.
            // Why:  One marker replaces the whole run so two numbers of different lengths compare equal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let runEnd = index + 1; while (/\d/.test(line[runEnd])) runEnd++;
            // ```
            let mut run_end: usize = index + 1;
            while run_end < line.len() && line[run_end].is_ascii_digit() {
                run_end += 1;
            }
            let before: &[u8] = &line[..index];
            let after: &[u8] = &line[run_end..];
            // What: Whether this digit run follows a live pool property, precedes a live count or is a start time.
            // Why:  Only those numbers move by themselves; every other number stays in the comparison.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const live = PROPERTY_LABELS.some((label) => before.endsWith(label)) || LIVE_COUNTS.some((phrase) => after.startsWith(phrase)) || inRunSince;
            // ```
            let follows_a_property: bool = PROPERTY_LABELS
                .iter()
                .any(|label| return before.ends_with(label));
            let precedes_a_count: bool = LIVE_COUNTS
                .iter()
                .any(|phrase| return after.starts_with(phrase));
            if follows_a_property || precedes_a_count || in_run_since {
                masked.push(b'#');
            } else {
                masked.extend_from_slice(&line[index..run_end]);
            }
            index = run_end;
        }
    }
    return masked;
}

/// What:
///  The answer with the live numbers on ZFS route lines replaced by one marker each.
/// Why:
///  The doctor's ZFS route reads pool numbers and process start times
///  which move between two runs on one machine,
///  while every other byte of the answer is the command word's to compare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutLiveZfsNumbers = (action) =>
///   action.kind === 'ExitBytes' ? { ...action, stderr: maskNumbersOnZfsLines(action.stderr) } : action;
/// ```
fn without_live_zfs_numbers(action: Action) -> Action {
    // What: The doctor's byte answer, whose standard error holds the live route section.
    // Why:  The other management commands carry text and no ZFS route, so only this shape needs masking.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (action.kind !== 'ExitBytes') return action;
    // ```
    match action {
        Action::ExitBytes {
            code,
            stdout,
            stderr,
        } => {
            return Action::ExitBytes {
                code,
                stdout,
                stderr: masked_zfs_numbers(stderr.as_slice()),
            };
        }
        other => return other,
    }
}

/// The new word answers every command exactly as the earlier word does,
///  and the earlier word adds one notice line before the same output.
#[test]
fn the_earlier_word_does_the_same_as_the_new_word_plus_one_notice_for_every_command() {
    let root: PathBuf = fixture("command-word-every-command");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let resolution: ResolutionInputs = inputs(root.as_path());
    for &command in MANAGEMENT_COMMANDS {
        let current: Action = plan_invocation(
            invocation_with(repo.as_path(), COMMAND_WORD.current, command).as_slice(),
            &[],
            &resolution,
        );
        let earlier: Action = plan_invocation(
            invocation_with(repo.as_path(), COMMAND_WORD.earlier, command).as_slice(),
            &[],
            &resolution,
        );
        // What: the answer's standard error, whichever of the two exit shapes it is in.
        // Why:  a command that only finishes hands back bytes, which the entry writes as bytes, so the doctor's
        //       answer is `ExitBytes` where the other management commands still say text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const said = 'stdout' in current ? current.stderr : new TextDecoder().decode(current.stderr);
        // ```
        let said: String = match &current {
            Action::Exit {
                stderr,
                ..
            } => stderr.clone(),
            Action::ExitBytes {
                stderr,
                ..
            } => String::from_utf8_lossy(stderr.as_slice()).into_owned(),
            other => panic!(
                "the management namespace is answered by the wrapper: {command:?}: {other:?}"
            ),
        };
        assert!(
            !said.contains(EARLIER_COMMAND_WORD_NOTICE),
            "the new word gives no notice: {command:?}: {said}"
        );
        assert_eq!(
            without_live_zfs_numbers(earlier),
            with_leading_notice(
                without_live_zfs_numbers(current),
                Some(EARLIER_COMMAND_WORD_NOTICE)
            ),
            "{command:?}"
        );
    }
    remove(root.as_path());
}

/// The notice is one line,
///  names the new spelling and the earlier one,
///  and ends with a line feed.
#[test]
fn the_notice_is_one_line_that_names_both_spellings() {
    assert_eq!(
        EARLIER_COMMAND_WORD_NOTICE.matches('\n').count(),
        1,
        "{EARLIER_COMMAND_WORD_NOTICE:?}"
    );
    assert!(EARLIER_COMMAND_WORD_NOTICE.ends_with('\n'));
    assert!(
        EARLIER_COMMAND_WORD_NOTICE.contains(&format!("git {}", COMMAND_WORD.current)),
        "{EARLIER_COMMAND_WORD_NOTICE}"
    );
    assert!(
        EARLIER_COMMAND_WORD_NOTICE.contains(&format!("git {}", COMMAND_WORD.earlier)),
        "{EARLIER_COMMAND_WORD_NOTICE}"
    );
}

/// Help through either word shows the same text,
///  and that text spells the command with the new word only.
#[test]
fn help_names_the_new_word_only() {
    let root: PathBuf = fixture("command-word-help");
    let resolution: ResolutionInputs = inputs(root.as_path());
    for word in [COMMAND_WORD.current, COMMAND_WORD.earlier] {
        match plan_invocation(text(&[word, "--help"]).as_slice(), &[], &resolution) {
            Action::Exit {
                code,
                stdout,
                ..
            } => {
                assert_eq!(code, 0);
                assert_eq!(stdout, MANAGEMENT_HELP);
            }
            other => panic!("help is answered by the wrapper: {other:?}"),
        }
    }
    assert!(MANAGEMENT_HELP.contains(&format!("git {} <command>", COMMAND_WORD.current)));
    assert!(
        !MANAGEMENT_HELP.contains(&format!("git {} ", COMMAND_WORD.earlier)),
        "{MANAGEMENT_HELP}"
    );
    remove(root.as_path());
}

/// Global options before the word and wrapper controls before it do not hide either spelling.
#[test]
fn global_options_do_not_hide_either_word() {
    let root: PathBuf = fixture("command-word-globals");
    let resolution: ResolutionInputs = inputs(root.as_path());
    for word in [COMMAND_WORD.current, COMMAND_WORD.earlier] {
        for before in [
            vec!["--no-pager"],
            vec!["-c", "a.b=c"],
            vec!["--cli-git-keep-going"],
        ] {
            let mut arguments: Vec<&str> = before;
            arguments.push(word);
            arguments.push("--help");
            match plan_invocation(text(arguments.as_slice()).as_slice(), &[], &resolution) {
                Action::Exit {
                    code,
                    stdout,
                    ..
                } => {
                    assert_eq!(
                        (code, stdout.as_str()),
                        (0, MANAGEMENT_HELP),
                        "{arguments:?}"
                    );
                }
                other => panic!("{arguments:?} must be answered by the wrapper: {other:?}"),
            }
        }
    }
    remove(root.as_path());
}

/// A word that merely starts with either spelling is a Git command and is forwarded,
///  not taken for the management word.
#[test]
fn a_longer_word_is_not_the_management_word() {
    let root: PathBuf = fixture("command-word-prefix");
    let resolution: ResolutionInputs = inputs(root.as_path());
    for word in [
        "monochromatic-git-policy-cli-x",
        "cli-git-x",
        "cli-gi",
        "monochromatic-git-policy-cl",
    ] {
        let planned: Action = plan_invocation(
            text(&["-C", ".", word, "--help"]).as_slice(),
            &[],
            &resolution,
        );
        assert!(
            !matches!(&planned, Action::Exit { stdout, .. } if stdout == MANAGEMENT_HELP),
            "{word}: {planned:?}"
        );
    }
    remove(root.as_path());
}
