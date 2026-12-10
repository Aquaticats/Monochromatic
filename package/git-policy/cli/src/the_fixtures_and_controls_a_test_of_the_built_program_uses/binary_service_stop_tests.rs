//! What:
//!  The built executable's `service stop` word,
//!  run as a person runs it:
//!  `git monochromatic-git-policy-cli service stop` in a worktree whose service answers nothing,
//!  the sentence the help gives it,
//!  and the usage line a stray word is refused with.
//! Why:
//!  The wrapper's promise is about the program a caller runs as `git`,
//!  and this word's four answers are promises about that program:
//!  a worktree with no service is nothing to stop,
//!  the help names the word beside the three others,
//!  and a fifth word is refused with the whole grammar.
//!  A control of the library alone would pass on an executable that never reached it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const seen = runWrapped(fixture, repo, ['monochromatic-git-policy-cli', 'service', 'stop']); // { code: 0, stdout: 'No commit service answers ...', stderr: '' }
//! ```

use crate::support_fixture_directories::{
    fixture,
    remove,
};
use crate::support_fixture_service::Fixture;
use crate::support_running_a_command_and_reading_the_answer::{
    repository,
    run_wrapped,
};
use std::ffi::OsStr;
use std::path::PathBuf;

/// What:
///  A worktree whose commit service answers is asked to leave,
///  and a second run of the word finds nothing to stop.
/// Why:
///  The two sentences are the word's first two answers,
///  read from the program a person runs:
///  the fixture gives each wrapped command a commit service of its own
///  (`service_runtime` in `binary_support.rs`),
///  so the first run asks that service to leave and the second finds it gone.
///  A library control alone would pass on an executable that never reached the plan,
///  and this one also proves the word ends a service that another command started.
#[test]
fn the_stop_word_asks_the_worktrees_service_to_leave_and_then_finds_nothing() {
    let fixture: Fixture = fixture("binary-service-stop");
    // `repository` is one repository with an empty commit on `main`, made by real Git in this fixture.
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    // What: `instance_of` is the 32 hexadecimal digits of this worktree's Git directory, which is what the command
    //      names in its sentence.
    // Why:  The control compares the whole line, so the instance is read the way the command reads it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const instance = instanceOf(join(repo, '.git'));
    // ```
    let instance: String =
        git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of(
            repo.join(".git").as_path(),
        );
    // What: `run_wrapped` runs the built executable as `git monochromatic-git-policy-cli` inside the fixture, under
    //      the bound one fixture command is given, and the fixture starts its own commit service for that run.
    // Why:  A control that started the library's plan would pass on an executable that never reached it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const asked = runWrapped(fixture, repo, ['monochromatic-git-policy-cli', 'service', 'stop']);
    // ```
    let asked = run_wrapped(
        &fixture,
        repo.as_path(),
        &["monochromatic-git-policy-cli", "service", "stop"],
    );
    assert_eq!(
        asked.code,
        Some(0),
        "a service that left is not a failure: {}",
        String::from_utf8_lossy(&asked.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&asked.stdout),
        format!(
            "The commit service of this worktree (instance {instance}) was asked to leave and has left.\n"
        ),
        "the command says the service was asked and left"
    );
    assert_eq!(
        String::from_utf8_lossy(&asked.stderr),
        "",
        "nothing is asked of the person"
    );
    // What: the second run reaches the same worktree, whose service the first run ended.
    // Why:  The fixture keeps no second service for a worktree it has already served,
    //      so this run meets an address nothing answers on, which is the word's second answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const again = runWrapped(fixture, repo, ['monochromatic-git-policy-cli', 'service', 'stop']);
    // ```
    let again = run_wrapped(
        &fixture,
        repo.as_path(),
        &["monochromatic-git-policy-cli", "service", "stop"],
    );
    assert_eq!(
        again.code,
        Some(0),
        "nothing to stop is not a failure: {}",
        String::from_utf8_lossy(&again.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&again.stdout),
        format!(
            "No commit service answers for this worktree (instance {instance}), so there was nothing to stop.\n"
        ),
        "the second run finds nothing to stop"
    );
    assert_eq!(String::from_utf8_lossy(&again.stderr), "");
    remove(&fixture);
}

/// What:
///  The help gives `service stop` its own sentence,
///  beside the three words the namespace had.
/// Why:
///  A word the grammar takes and the help never explains is a word a person cannot find,
///  and the sentence must say what the word does and what it does to a service that is not there.
#[test]
fn the_help_gives_the_stop_word_its_own_sentence() {
    let fixture: Fixture = fixture("binary-service-stop-help");
    // `repository` is one repository with an empty commit, so the run stands in a worktree as a person's does.
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    let seen = run_wrapped(
        &fixture,
        repo.as_path(),
        &["monochromatic-git-policy-cli", "--help"],
    );
    let said: String = String::from_utf8_lossy(&seen.stdout).into_owned();
    assert_eq!(seen.code, Some(0), "the help is not a failure");
    assert!(
        said.contains("\n           stop: ask this worktree's commit service"),
        "the help gives stop its own sentence: {said}"
    );
    assert!(
        said.contains("does not answer or does not leave"),
        "it says what the word does to a service that will not leave: {said}"
    );
    assert!(
        said.contains("an address nothing answers on is nothing to stop"),
        "and that an address nothing answers on is nothing to stop: {said}"
    );
    remove(&fixture);
}

/// What:
///  A fifth word is refused with the namespace's whole grammar,
///  which names `stop` and the three words it stands beside.
/// Why:
///  The usage text is where a person learns which words exist,
///  and a refusal that named three of four would send them looking for a word the program has.
#[test]
fn a_fifth_word_is_refused_with_the_whole_grammar() {
    let fixture: Fixture = fixture("binary-service-stop-refused");
    // `repository` is one repository with an empty commit on `main`, made by real Git in this fixture.
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    let seen = run_wrapped(
        &fixture,
        repo.as_path(),
        &["monochromatic-git-policy-cli", "service", "stop", "now"],
    );
    let refused: String = String::from_utf8_lossy(&seen.stderr).into_owned();
    assert_eq!(
        seen.code,
        Some(2),
        "an unknown word is a usage error: {refused}"
    );
    assert!(
        refused.contains(
            "service (status | stop | settle-earlier-batches | stop-units-of-removed-worktrees)"
        ),
        "the usage names all four words: {refused}"
    );
    remove(&fixture);
}
