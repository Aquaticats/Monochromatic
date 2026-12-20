//! Controls for the Git version check:
//!  the `git version` parser,
//!  the message,
//!  and the answer of a real `git version` run through a fixture executable that prints a chosen release.

use super::*;
/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::path::PathBuf;
use std::sync::OnceLock;

/// The release lines `git version` prints,
///  with the release each one carries.
#[test]
fn release_numbers_are_read_from_plain_and_suffixed_output() {
    assert_eq!(parse_git_version(b"git version 2.56.0\n"), Some((2, 56, 0)));
    assert_eq!(
        parse_git_version(b"git version 2.56.0.windows.1\n"),
        Some((2, 56, 0))
    );
    assert_eq!(
        parse_git_version(b"git version 2.56.0-rc1\n"),
        Some((2, 56, 0))
    );
    assert_eq!(
        parse_git_version(b"git version 2.56.0a\n"),
        Some((2, 56, 0))
    );
    assert_eq!(parse_git_version(b"git version 2.55.9\n"), Some((2, 55, 9)));
    assert_eq!(
        parse_git_version(b"git version 10.0.12 extra\n"),
        Some((10, 0, 12))
    );
}

/// Output that is not a `git version` line,
///  or whose numbers are missing or not numeric,
///  is refused.
#[test]
fn unreadable_version_output_is_refused() {
    assert_eq!(parse_git_version(b""), None);
    assert_eq!(parse_git_version(b"version 2.56.0\n"), None);
    assert_eq!(parse_git_version(b"git version 2.56\n"), None);
    assert_eq!(parse_git_version(b"git version x.56.0\n"), None);
    assert_eq!(parse_git_version(b"git version 2.56.x\n"), None);
    assert_eq!(parse_git_version(b"git version \n"), None);
    assert_eq!(parse_git_version(&[0xff, 0xfe, 0x00]), None);
}

/// The minimum is the release the test image's Git has now,
/// and it is inclusive:
/// that release and every later one draw no warning,
/// every earlier one does.
#[test]
fn the_minimum_is_inclusive() {
    assert_eq!(MINIMUM_GIT_VERSION, (2, 56, 0));
    assert!((2, 56, 0) >= MINIMUM_GIT_VERSION);
    assert!((2, 57, 0) >= MINIMUM_GIT_VERSION);
    assert!((3, 0, 0) >= MINIMUM_GIT_VERSION);
    assert!((2, 55, 9) < MINIMUM_GIT_VERSION);
    assert!((2, 50, 0) < MINIMUM_GIT_VERSION);
}

/// The message for a Git whose release cannot be read names the Git that was asked,
/// what it reported,
/// and the remedy;
/// it does not claim a release is too old.
#[test]
fn the_unreadable_message_names_the_git_and_the_remedy() {
    let context: GitContext = git_context();
    let message: String = unsupported_message(&context, "an unreadable version \"hello\"");
    assert!(message.contains("/usr/bin/git"));
    assert!(message.contains("an unreadable version"));
    assert!(message.contains("Point the wrapper at a working Git"));
    assert!(!message.contains("or newer"));
}

/// Build a fixture Git that answers `git version` with `line` and exits with success.
#[cfg(unix)]
fn fake_git(
    name: &str,
    line: &str,
) -> (PathBuf, GitContext) {
    let root: PathBuf = fixture(name);
    let path: PathBuf = root.join("git");
    executable(
        path.as_path(),
        format!("#!/bin/sh\necho '{line}'\n").as_bytes(),
    );
    let context: GitContext = GitContext {
        real_git: path.clone(),
        overlay: crate::the_real_git_and_the_stand_ins_a_control_starts::fixture_environment_naming_a_cache_place::isolated_overlay(),
        global_prefix: Vec::new(),
        common_dir: None,
        step_record: CurrentStepRecord::nothing(),
    };
    return (root, context);
}

/// A real `git version` run through the production runner reports the release it prints,
/// and the minimum itself is accepted.
#[test]
#[cfg(unix)]
fn a_supported_release_is_accepted() {
    let (root, context): (PathBuf, GitContext) =
        fake_git("git-version-supported", "git version 2.56.0");
    assert_eq!(ask_git_version(&context), Ok(MINIMUM_GIT_VERSION));
    remove(root.as_path());
}

/// A release before the minimum is not refused:
/// the check answers with the release the Git reported,
/// so the command runs as usual,
/// and the warning names what was found.
#[test]
#[cfg(unix)]
fn an_older_release_is_accepted() {
    let (root, context): (PathBuf, GitContext) =
        fake_git("git-version-older", "git version 2.54.0");
    assert_eq!(ask_git_version(&context), Ok((2, 54, 0)));
    remove(root.as_path());
}

/// The warning for an older Git names the Git that was found,
/// the release it reported,
/// the release the wrapper was tested with,
/// and that the command continues;
/// a Git at or above the minimum draws none.
#[test]
fn an_older_release_draws_a_warning_that_names_both_releases() {
    let context: GitContext = git_context();
    let warning: String =
        older_git_warning(&context, (2, 54, 0)).expect("2.54.0 is older than the minimum");
    assert!(warning.contains("/usr/bin/git"), "{warning}");
    assert!(warning.contains("2.54.0"), "{warning}");
    assert!(
        warning.contains(
            format!(
                "{}.{}.{}",
                MINIMUM_GIT_VERSION.0, MINIMUM_GIT_VERSION.1, MINIMUM_GIT_VERSION.2
            )
            .as_str()
        ),
        "{warning}"
    );
    assert!(warning.contains("continues"), "{warning}");
    assert!(warning.ends_with('\n'), "{warning}");
    assert_eq!(older_git_warning(&context, MINIMUM_GIT_VERSION), None);
    assert_eq!(
        older_git_warning(
            &context,
            (MINIMUM_GIT_VERSION.0, MINIMUM_GIT_VERSION.1 + 1, 0)
        ),
        None
    );
    assert_eq!(
        older_git_warning(&context, (MINIMUM_GIT_VERSION.0 + 1, 0, 0)),
        None
    );
}

/// A `git version` answer that cannot be read is refused and shows what was printed.
#[test]
#[cfg(unix)]
fn an_unreadable_answer_is_refused() {
    let (root, context): (PathBuf, GitContext) = fake_git("git-version-unreadable", "hello");
    let refusal: String = ask_git_version(&context).expect_err("unreadable output must be refused");
    assert!(refusal.contains("an unreadable version"));
    assert!(refusal.contains("hello"));
    remove(root.as_path());
}

/// A Git that cannot start is refused,
///  naming the failure,
///  and nothing is guessed.
#[test]
fn a_missing_git_is_refused() {
    let root: PathBuf = fixture("git-version-missing");
    let context: GitContext = GitContext {
        real_git: root.join("no-such-git"),
        overlay: Vec::new(),
        global_prefix: Vec::new(),
        common_dir: None,
        step_record: CurrentStepRecord::nothing(),
    };
    let refusal: String = ask_git_version(&context).expect_err("a missing Git must be refused");
    assert!(refusal.contains("nothing ("));
    remove(root.as_path());
}

/// Asks made by the counting fixture,
///  so the controls can prove how many Git processes were run.
static ASKS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// A version answer that counts its calls and reports a supported release.
fn counting_supported(_context: &GitContext) -> Result<(u64, u64, u64), String> {
    ASKS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    return Ok(MINIMUM_GIT_VERSION);
}

/// The first answer is kept,
///  so later dependent steps in the same process never ask Git again.
#[test]
fn the_answer_is_asked_once_and_then_reused() {
    let cell: OnceLock<Result<(u64, u64, u64), String>> = OnceLock::new();
    let context: GitContext = git_context();
    let before: usize = ASKS.load(std::sync::atomic::Ordering::SeqCst);
    assert_eq!(
        check_once(&cell, &context, counting_supported),
        Ok(MINIMUM_GIT_VERSION)
    );
    assert_eq!(
        check_once(&cell, &context, counting_supported),
        Ok(MINIMUM_GIT_VERSION)
    );
    assert_eq!(ASKS.load(std::sync::atomic::Ordering::SeqCst) - before, 1);
}

/// A refusal is kept as well,
///  so an unsupported Git is reported the same way every time.
#[test]
fn a_refusal_is_reused_without_asking_again() {
    fn refused(context: &GitContext) -> Result<(u64, u64, u64), String> {
        return Err(unsupported_message(context, "version 2.55.0"));
    }
    let cell: OnceLock<Result<(u64, u64, u64), String>> = OnceLock::new();
    let context: GitContext = git_context();
    let first: Result<(u64, u64, u64), String> = check_once(&cell, &context, refused);
    let second: Result<(u64, u64, u64), String> = check_once(&cell, &context, counting_supported);
    assert_eq!(first, second);
    assert!(first.expect_err("refused").contains("version 2.55.0"));
}

/// The process-wide check answers what Git reports,
/// not a constant:
/// it equals a direct query of the same Git.
#[test]
fn the_process_check_answers_what_git_reports() {
    let context: GitContext = git_context();
    let direct: Result<GitRelease, String> = ask_git_version(&context);
    let checked: Result<GitRelease, String> = check_git_version(&context);
    assert_eq!(checked, direct);
    // What: the release the host Git reported, which the process-wide check agreed with.
    // Why:  the floor assertion below is about this machine's Git, so its own release must be read before asking it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const release: [number, number, number] = direct.ok ?? throw new Error('the host Git reports a readable release');
    // ```
    let release: GitRelease = direct.expect("the host Git reports a readable release");
    // What: whether this machine's Git is older than the release the wrapper was tested with.
    // Why:  the wrapper accepts an older Git with a warning, so the floor this control proves can only be checked where Git is not older.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (release[0] < minimum[0] || (release[0] === minimum[0] && release[1] < minimum[1])) {
    // ```
    if release < MINIMUM_GIT_VERSION {
        // What: a line naming what this machine's Git reports and the release this control needs.
        // Why:  the control passes without claiming the floor was checked, and the line tells a reader why.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(`GIT VERSION CONTROL NOT RUN: the_process_check_answers_what_git_reports (the host Git reports ${release.join('.')}, older than ${MINIMUM_GIT_VERSION.join('.')} minimum this control proves)`);
        // ```
        eprintln!(
            "GIT VERSION CONTROL NOT RUN: the_process_check_answers_what_git_reports (the host Git reports {}.{}.{}, older than the {}.{}.{} minimum this control proves)",
            release.0,
            release.1,
            release.2,
            MINIMUM_GIT_VERSION.0,
            MINIMUM_GIT_VERSION.1,
            MINIMUM_GIT_VERSION.2,
        );
        // What: end this control now that it named what the machine lacks.
        // Why:  the assertion below needs a host Git at or above the minimum, which this one is not.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return;
    }
    assert!(checked.expect("the host Git is supported") >= MINIMUM_GIT_VERSION);
}
