//! Binary-level controls for a word that names no command:
//!  the wrapper hands real Git the caller's word with autocorrection switched off,
//!  so the command Git guessed never runs and the person still reads Git's own suggestion.
//!
//! Why this matters:
//!  `help.autocorrect` makes Git run the command it guessed for a mistyped word
//!  (`help_unknown_cmd` in `help.c`),
//!  so `git rset --hard` ran a hard reset that no guard was asked about.
//!  Each control is differential:
//!  real Git started directly,
//!  in a repository of its own with the same setting,
//!  is the positive control that the setting really runs the guess and discards the edit;
//!  the wrapper must leave the edit standing and print Git's own error and suggestion.
//!
//! The words these controls assert on are real Git 2.56.1's own:
//!  `git: 'rset' is not a git command. See 'git --help'.`,
//!  a blank line,
//!  `The most similar command is` and a tab then `reset`.
//!  The capture they were copied from is quoted,
//!  with the section that holds it,
//!  in `doc/a-mistyped-word-never-runs-a-guessed-command-2026-12-03.md`.
//!  That section shows each arm's standard error and exit status as the run printed them.

use crate::support_fixture_directories::{
    fixture,
    remove,
};
use crate::support_fixture_service::Fixture;
use crate::support_native_git_command::direct;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_wrapped,
    stderr_of,
};
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};

/// The committed content of the tracked file,
///  which the edit is written on top of.
const BASELINE: &[u8] = b"BASE\n";

/// The tracked file content a person has not committed,
///  which the guessed reset would throw away.
const USER_DATA: &[u8] = b"USER DATA\n";

/// Git's setting that decides what a mistyped command does.
const AUTOCORRECTION_SETTING: &str = "help.autocorrect";

/// Git's spelling that runs the guessed command at once.
const IMMEDIATE: &str = "immediate";

/// Git's numeric spelling,
///  in tenths of a second,
///  that waits and then runs the guessed command.
const THREE_TENTHS: &str = "3";

/// The part of Git's answer that says the word names no command.
const NOT_A_COMMAND: &str = "'rset' is not a git command";

/// The line Git prints before the command it guessed.
const SUGGESTION_LEAD: &str = "The most similar command is";

/// The command Git guessed for the mistyped word.
const GUESSED_COMMAND: &str = "reset";

/// What:
///  Make a repository with one commit holding `tracked.txt`,
///  and then overwrite that file without staging it.
/// Why:
///  The state is a person's uncommitted edit that the guessed command would discard;
///  the committed baseline proves the file was there before the edit.
fn repository_with_an_edit(
    fixture: &Fixture,
    name: &str,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new(name));
    std::fs::write(repo.join("tracked.txt"), BASELINE).expect("baseline file");
    git(fixture, repo.as_path(), &["add", "--", "tracked.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=baseline"],
    );
    std::fs::write(repo.join("tracked.txt"), USER_DATA).expect("the person's work");
    return repo;
}

/// The tracked file of a repository,
///  as it is on disk.
fn tracked(repo: &Path) -> Vec<u8> {
    return std::fs::read(repo.join("tracked.txt")).expect("tracked file");
}

/// Write Git's autocorrection setting into a repository's own configuration.
fn set_autocorrection(
    fixture: &Fixture,
    repo: &Path,
    value: &str,
) {
    git(fixture, repo, &["config", AUTOCORRECTION_SETTING, value]);
}

/// What:
///  Run real Git directly in `repo` with `arguments`,
///  and read what its caller saw.
/// Why:
///  The direct run is the positive control:
///  it proves the repository's setting reaches Git and discards the edit,
///  so a wrapper run that leaves the edit standing is a difference the wrapper made.
fn run_direct(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
) -> Observed {
    return observe(direct(fixture).current_dir(repo).args(arguments), b"");
}

/// What:
///  Assert that real Git ran the command it guessed for `rset`,
///  and that the person's edit is gone because of it.
/// Why:
///  Without this arm a wrapper run could pass for a reason other than autocorrection:
///  the setting might not have reached Git,
///  or the edit might never have been written.
fn the_guess_ran_and_discarded_the_edit(
    direct_run: &Observed,
    repo: &Path,
) {
    assert_eq!(
        direct_run.code,
        Some(0),
        "real Git did not run the guessed command: {}",
        stderr_of(direct_run)
    );
    assert_eq!(
        tracked(repo),
        BASELINE,
        "real Git did not discard the edit, so this fixture never reached the state"
    );
    assert!(
        stderr_of(direct_run).contains("Continuing"),
        "real Git did not say it continued with the guessed command: {}",
        stderr_of(direct_run)
    );
}

/// What:
///  Assert that the wrapper answered with Git's own "no such command" error,
///  named the command it guessed,
///  and left the person's edit standing.
/// Why:
///  A mistake and not a refusal:
///  the person learns the word Git guessed,
///  and nothing of their work is discarded.
fn the_wrapper_answered_without_running_the_guess(
    observed: &Observed,
    repo: &Path,
) {
    assert_eq!(
        tracked(repo),
        USER_DATA,
        "the wrapper ran the guessed command and discarded the edit: {}",
        stderr_of(observed)
    );
    assert_ne!(
        observed.code,
        Some(0),
        "the wrapper reported success for a word that names no command: {}",
        stderr_of(observed)
    );
    assert!(
        observed.stdout.is_empty(),
        "the wrapper printed a guessed command's answer: {}",
        String::from_utf8_lossy(&observed.stdout)
    );
    let words: String = stderr_of(observed);
    assert!(words.contains(NOT_A_COMMAND), "{words}");
    assert!(words.contains(SUGGESTION_LEAD), "{words}");
    assert!(words.contains(GUESSED_COMMAND), "{words}");
}

/// What:
///  One arm of the state:
///  a repository of its own,
///  a setting of its own,
///  and the same `rset --hard` through real Git and through the wrapper.
/// Why:
///  Both spellings the state has run the same guessed command,
///  and the difference between them is only how Git is told to wait,
///  so one body keeps the two arms from drifting apart.
fn one_arm(
    fixture: &Fixture,
    name: &str,
    setting: &str,
) {
    let control_name: String = format!("{name}-control");
    let control: PathBuf = repository_with_an_edit(fixture, control_name.as_str());
    set_autocorrection(fixture, control.as_path(), setting);
    let direct_run: Observed = run_direct(fixture, control.as_path(), &["rset", "--hard"]);
    the_guess_ran_and_discarded_the_edit(&direct_run, control.as_path());
    let guarded_name: String = format!("{name}-wrapper");
    let guarded: PathBuf = repository_with_an_edit(fixture, guarded_name.as_str());
    set_autocorrection(fixture, guarded.as_path(), setting);
    let observed: Observed = run_wrapped(fixture, guarded.as_path(), &["rset", "--hard"]);
    the_wrapper_answered_without_running_the_guess(&observed, guarded.as_path());
}

/// What:
///  The state's first spelling:
///  `help.autocorrect=immediate` in the repository's configuration.
/// Why:
///  Git 2.56.1 ran `reset --hard` at once for this setting with nothing in front of it,
///  and the wrapper must not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // real Git: tracked.txt becomes BASE; the wrapper: tracked.txt stays USER DATA
/// ```
#[test]
fn a_mistyped_word_is_never_corrected_into_a_discarding_form() {
    let fixture: Fixture = fixture("autocorrection-immediate");
    one_arm(&fixture, "immediate", IMMEDIATE);
    remove(&fixture);
}

/// What:
///  The person's own `-c` on the command line,
///  which the state names beside the repository's setting.
/// Why:
///  The wrapper's setting must follow every global option the caller wrote
///  (Git applies the last `-c` it reads),
///  so a caller's own `-c help.autocorrect=immediate` must not win over it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // wrapper: git -c help.autocorrect=immediate rset --hard  =>  the edit stays
/// ```
#[test]
fn a_callers_own_autocorrection_option_never_runs_the_guess() {
    let fixture: Fixture = fixture("autocorrection-caller-option");
    let control: PathBuf = repository_with_an_edit(&fixture, "option-control");
    let option: String = format!("{AUTOCORRECTION_SETTING}={IMMEDIATE}");
    let direct_arguments: [&str; 4] = ["-c", option.as_str(), "rset", "--hard"];
    let direct_run: Observed = run_direct(&fixture, control.as_path(), &direct_arguments);
    the_guess_ran_and_discarded_the_edit(&direct_run, control.as_path());
    let guarded: PathBuf = repository_with_an_edit(&fixture, "option-wrapper");
    let observed: Observed = run_wrapped(&fixture, guarded.as_path(), &direct_arguments);
    the_wrapper_answered_without_running_the_guess(&observed, guarded.as_path());
    remove(&fixture);
}

/// What:
///  The state's second spelling:
///  a numeric `help.autocorrect`,
///  which waits its tenths of a second and then runs the guess.
/// Why:
///  The setting's other spelling must be measured,
///  not assumed:
///  Git 2.56.1 ran `reset --hard` after 0.3 seconds for `help.autocorrect=3`,
///  and the wrapper must not run it at any setting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // real Git: waits 0.3 s, then tracked.txt becomes BASE; the wrapper: tracked.txt stays USER DATA
/// ```
#[test]
fn a_numeric_autocorrection_setting_never_runs_the_guess() {
    let fixture: Fixture = fixture("autocorrection-numeric");
    one_arm(&fixture, "numeric", THREE_TENTHS);
    remove(&fixture);
}
