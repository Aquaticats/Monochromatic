//! Controls for the runner entry points:
//!  a command line the readers know starts no Git process and prints what Git prints,
//! the switch brings the process back,
//! a command line the readers do not know still starts Git,
//! and a request's private index is the one read.

use super::*;
/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
/// What:
///  `output_of_within_bound` runs a command this control built and answers its output,
///  waiting on this thread for no longer than the ceiling it is given;
///  at that ceiling it ends the child and answers an error saying how long it waited.
/// Why:
///  A control that ran real Git with no ceiling held the whole suite when Git never answered
///  (issue 6436),
///  and the ceiling it is given here is the crate's own instead of a number typed at the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = outputOfWithinBound(command, ceiling); // throws when the ceiling is reached
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::git_metadata::run_metadata_git;
#[cfg(test)]
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::the_switch_that_turns_the_answers_off::switch_off;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::{
    run_the_body_in_a_child_of_its_own,
    run_the_body_with_an_environment_of_its_own,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::{
    git,
    git_output,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitRequest,
};
use std::path::PathBuf;

/// The variables that make the host's own configuration irrelevant,
/// as the fixtures' Git sees it.
fn hermetic(root: &Path) -> Vec<(OsString, OsString)> {
    return vec![
        (OsString::from("GIT_CONFIG_NOSYSTEM"), OsString::from("1")),
        (
            OsString::from("GIT_CONFIG_GLOBAL"),
            OsString::from(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG),
        ),
        (
            OsString::from("HOME"),
            root.join("no-home").into_os_string(),
        ),
    ];
}

/// A stand-in Git that records each start and runs the real one,
/// and the file it records into.
fn counting_git(root: &Path) -> (PathBuf, PathBuf) {
    let directory = root.join("counting-bin");
    std::fs::create_dir(&directory).expect("directory");
    let program = directory.join("git");
    let count = root.join("count");
    executable(
        program.as_path(),
        format!(
            "#!/bin/sh\nprintf 'start\\n' >> '{}'\nexec {REAL_GIT} \"$@\"\n",
            count.display()
        )
        .as_bytes(),
    );
    return (program, count);
}

/// How many starts the stand-in recorded.
fn starts(count: &Path) -> usize {
    return std::fs::read_to_string(count).map_or(0, |text| {
        return text.lines().count();
    });
}

/// The arguments of a staged listing run in `repo`.
fn listing(repo: &Path) -> Vec<OsString> {
    return [
        "-C",
        repo.to_str().expect("UTF-8"),
        "ls-files",
        "--stage",
        "-z",
        "--full-name",
    ]
    .iter()
    .map(OsString::from)
    .collect();
}

/// A known query starts nothing and equals Git;
/// the switch,
/// an unknown query and a missing Git behave as described.
#[test]
fn known_queries_start_no_process_and_the_switch_restores_it() {
    let root = fixture("repo-read-hook-metadata");
    let repo = repository(root.as_path(), "repo");
    std::fs::write(repo.join("a.txt"), "a\n").expect("a");
    git(repo.as_path(), &["add", "a.txt"]);
    let (program, count) = counting_git(root.as_path());
    let overlay = hermetic(root.as_path());
    let expected = git_output(
        repo.as_path(),
        &["ls-files", "--stage", "-z", "--full-name"],
    );
    let found = run_metadata_git(
        program.as_path(),
        listing(repo.as_path()).as_slice(),
        overlay.as_slice(),
    )
    .expect("answer");
    assert_eq!(found.stdout, expected.stdout);
    assert_eq!(
        starts(count.as_path()),
        0,
        "an in-process answer starts no Git"
    );
    let mut off = overlay.clone();
    off.extend(switch_off());
    let started = run_metadata_git(
        program.as_path(),
        listing(repo.as_path()).as_slice(),
        off.as_slice(),
    )
    .expect("Git runs");
    assert_eq!(started.stdout, expected.stdout);
    assert_eq!(starts(count.as_path()), 1, "the switch starts Git");
    let unknown: Vec<OsString> = ["-C", repo.to_str().expect("UTF-8"), "rev-parse", "HEAD"]
        .iter()
        .map(OsString::from)
        .collect();
    run_metadata_git(program.as_path(), unknown.as_slice(), overlay.as_slice()).expect("Git runs");
    assert_eq!(
        starts(count.as_path()),
        2,
        "a command line the readers do not know starts Git"
    );
    let missing = run_metadata_git(
        Path::new("/nonexistent-directory/git"),
        listing(repo.as_path()).as_slice(),
        overlay.as_slice(),
    );
    assert!(missing.is_ok(), "a known query needs no Git program at all");
    let unstartable = run_metadata_git(
        Path::new("/nonexistent-directory/git"),
        unknown.as_slice(),
        overlay.as_slice(),
    );
    assert!(
        unstartable.is_err(),
        "a query the readers decline reports that Git could not start"
    );
    remove(root.as_path());
}

/// A transaction request reads the private index it names,
/// not the repository's own.
#[test]
fn a_request_reads_its_private_index() {
    let root = fixture("repo-read-hook-request");
    let repo = repository(root.as_path(), "repo");
    std::fs::write(repo.join("a.txt"), "a\n").expect("a");
    git(repo.as_path(), &["add", "a.txt"]);
    let private = root.join("private-index");
    std::fs::copy(repo.join(".git/index"), &private).expect("copy");
    std::fs::write(repo.join("b.txt"), "b\n").expect("b");
    let mut add: std::process::Command = std::process::Command::new(REAL_GIT);
    add.current_dir(repo.as_path())
        .env_clear()
        .env("GIT_INDEX_FILE", &private)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG)
        .args(["add", "b.txt"]);
    // What: the add into the private index runs under `FIXTURE_GIT_BOUND`, so a Git that never answers fails here.
    let added: std::process::Output =
        output_of_within_bound(&mut add, FIXTURE_GIT_BOUND).expect("private add");
    assert!(added.status.success());
    let (program, count) = counting_git(root.as_path());
    // The overlay already names the repository's own index; the request's private index is added later and wins,
    //  as the last assignment does in the child's environment.
    let mut overlay = hermetic(root.as_path());
    overlay.push((
        OsString::from("GIT_INDEX_FILE"),
        repo.join(".git/index").into_os_string(),
    ));
    let context = GitContext {
        real_git: program,
        overlay,
        global_prefix: Vec::new(),
        common_dir: None,
        step_record: CurrentStepRecord::nothing(),
    };
    let mut request = GitRequest::new(
        repo.as_path(),
        &["ls-files", "--stage", "-z", "--full-name"],
    );
    request.index = Some(private.clone());
    let found = run_git(&context, &request).expect("answer");
    let own = git_output(
        repo.as_path(),
        &["ls-files", "--stage", "-z", "--full-name"],
    );
    assert_ne!(
        found.stdout, own.stdout,
        "the private index holds a path the repository's index does not"
    );
    assert!(found.stdout.windows(5).any(|window| {
        return window == b"b.txt";
    }));
    assert_eq!(starts(count.as_path()), 0);
    remove(root.as_path());
}

/// A reader that panics is answered by Git instead:
/// the guard returns nothing,
/// and a quiet reader passes through.
#[test]
fn a_panicking_reader_is_left_to_git() {
    fn defective(_state: ()) -> Option<u8> {
        panic!("a reader defect");
    }
    fn answering(_state: ()) -> Option<u8> {
        return Some(7u8);
    }
    fn declining(_state: ()) -> Option<u8> {
        return None;
    }
    assert_eq!(guarded((), defective), None);
    assert_eq!(guarded((), answering), Some(7u8));
    assert_eq!(guarded((), declining), None);
}

/// An environment without `GIT_CONFIG_NOSYSTEM` and without the forward-target variable,
/// as a resident process or a caller
///  that holds only a Git path has it:
/// the readers still learn the system file from the Git the caller names,
/// so they answer.
///  The body runs in a child of its own because it writes the Git it starts:
/// a `fork` by another thread of a threaded run holds that copy's write descriptor until its own `exec`,
/// and an `exec` inside that window is refused with `ETXTBSY`
/// (`doc/troubleshooting/git-policy-cli-a-fixture-git-is-refused-with-etxtbsy.md`,
/// issues 6517 and 6540).
#[test]
fn a_caller_that_names_only_its_git_still_gets_in_process_answers() {
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_caller_that_names_only_its_git_still_gets_in_process_answers",
        || {
            let root = fixture("repo-read-hook-named-git");
            let repo = repository(root.as_path(), "repo");
            std::fs::write(repo.join("a.txt"), "a\n").expect("a");
            git(repo.as_path(), &["add", "a.txt"]);
            let named_git = root.join("bin").join("git");
            std::fs::create_dir(named_git.parent().expect("parent")).expect("bin");
            std::fs::copy(REAL_GIT, &named_git).expect("an executable named git");
            let cache = root.join("cache");
            let overlay: Vec<(OsString, OsString)> = vec![
                (
                    OsString::from("GIT_CONFIG_GLOBAL"),
                    OsString::from(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG),
                ),
                (
                    OsString::from("HOME"),
                    root.join("no-home").into_os_string(),
                ),
                (
                    OsString::from("XDG_CACHE_HOME"),
                    cache.clone().into_os_string(),
                ),
            ];
            let context = GitContext {
                real_git: named_git.clone(),
                overlay: overlay.clone(),
                global_prefix: Vec::new(),
                common_dir: None,
                step_record: CurrentStepRecord::nothing(),
            };
            let request = GitRequest::new(
                repo.as_path(),
                &["ls-files", "--stage", "-z", "--full-name"],
            );
            let expected = git_output(
                repo.as_path(),
                &["ls-files", "--stage", "-z", "--full-name"],
            );
            // What:     the wrapper's own lines about this request; `take_lines_written` empties this thread's list.
            // Why:      a failure that says only "no answer came" leaves the reader without the start error or the
            //           ceiling that cost it (issue 6540).
            let _ = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written();
            // What:     the readers' answer, or a failure carrying every line the wrapper wrote while it declined.
            // Why:      `try_request` answers `None` for a start the system refused and for a wait the ceiling ended
            //           alike, and only those lines tell the two apart.
            let Some(found) = try_request(&context, &request) else {
                let written: Vec<String> = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written();
                let said: String = if written.is_empty() {
                    String::from("the wrapper wrote no line saying why")
                } else {
                    written.join("\n")
                };
                panic!(
                    "the readers answer nothing for `git ls-files` in {} although the caller named only its Git: {said}",
                    repo.display()
                );
            };
            assert_eq!(found.stdout, expected.stdout);
            let learned = std::fs::read_dir(cache.join("monochromatic-git-policy-cli"))
                .expect("the cache directory")
                .count();
            assert_eq!(
                learned, 1,
                "the system file path was asked of the named Git once and recorded"
            );
            let metadata = run_metadata_git(
                named_git.as_path(),
                listing(repo.as_path()).as_slice(),
                overlay.as_slice(),
            )
            .expect("answer");
            assert_eq!(metadata.stdout, expected.stdout);
            remove(root.as_path());
        },
    );
}

/// What:
///  The cache place the readers record in,
///  and the home the answer's scope reads,
///  are the caller's,
///  even where this process names a `HOME` of its own.
/// Why:
///  `attempt` built one list from this process's entries and then appended the caller's,
///  and `cache_directory` answers with the first entry of a name,
///  so a caller's `HOME` lost to this process's own:
///  the wrapper then recorded where the system configuration file is under the account's home cache,
///  which every session shares and which outlives the run (issue 6571).
///  `HOME` is the name every process has,
///  so this control sees that order whatever place the run names for `XDG_CACHE_HOME`.
/// Gotcha:
///  The body runs in a child,
///  because the home it gives this process would reach every other test of a threaded run.
#[test]
fn the_cache_place_a_request_names_wins_over_the_one_this_process_names() {
    // What: the home this process is given, and the home the request's own variables name.
    // Why:  two folders of this test's fixtures make a write to either one visible and neither of them the account's home.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const processHome = fixture('request-names-its-own-home-process'); const callerHome = fixture('request-names-its-own-home-caller');
    // ```
    let process_home: PathBuf = fixture("request-names-its-own-home-process");
    let caller_home: PathBuf = fixture("request-names-its-own-home-caller");
    // What: the one variable the child is given, and the one name the child is told nothing of.
    // Why:  the readers take `XDG_CACHE_HOME` before `HOME`, so a place this run named would hide the order this control is about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = [['HOME', processHome]]; const cleared = ['XDG_CACHE_HOME'];
    // ```
    let named: [(&str, &std::ffi::OsStr); 1] = [("HOME", process_home.as_os_str())];
    let cleared: [&str; 1] = ["XDG_CACHE_HOME"];
    // What: the body, run in a child whose `HOME` is the first folder above.
    // Why:  a control cannot change what its own process names, and a threaded run would give the change to every other test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runTheBodyWithAnEnvironmentOfItsOwn(modulePath(), 'the_cache_place_a_request_names_wins_over_the_one_this_process_names', named, cleared, () => { /* the body below */ });
    // ```
    run_the_body_with_an_environment_of_its_own(
        module_path!(),
        "the_cache_place_a_request_names_wins_over_the_one_this_process_names",
        named.as_slice(),
        cleared.as_slice(),
        || {
            let root = fixture("repo-read-hook-request-names-its-own-home");
            let repo = repository(root.as_path(), "repo");
            std::fs::write(repo.join("a.txt"), "a\n").expect("a");
            git(repo.as_path(), &["add", "a.txt"]);
            // What: the variables the request names: a global configuration file that is not there, and its own home.
            // Why:  the home is what this control is about, and the global configuration file is what keeps this
            //       account's own settings out of an answer that now reads its home.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const overlay = [['GIT_CONFIG_GLOBAL', FIXTURE_GLOBAL_CONFIG], ['HOME', callerHome]];
            // ```
            let overlay: Vec<(OsString, OsString)> = vec![
                (
                    OsString::from("GIT_CONFIG_GLOBAL"),
                    OsString::from(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG),
                ),
                (OsString::from("HOME"), caller_home.clone().into_os_string()),
            ];
            let context = GitContext {
                real_git: PathBuf::from(REAL_GIT),
                overlay,
                global_prefix: Vec::new(),
                common_dir: None,
                step_record: CurrentStepRecord::nothing(),
            };
            let request = GitRequest::new(
                repo.as_path(),
                &["ls-files", "--stage", "-z", "--full-name"],
            );
            // What: the readers' answer for that request.
            // Why:  the answer is not this control's subject, but a request that ran nothing would leave the
            //       recording below unproven.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const found = tryRequest(context, request); assert(found);
            // ```
            let found = try_request(&context, &request);
            assert!(
                found.is_some(),
                "the readers answer `git ls-files` in {} although the caller named only its own home",
                repo.display()
            );
            // What: the paths below the two cache places a process with either home would record in.
            // Why:  the figures alone are the assertion, because a name under the account's home cache is nothing a
            //       control may print.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const underCaller = pathsBelow(callerHome.join('.cache/monochromatic-git-policy-cli'), []).length;
            // const underProcess = pathsBelow(processHome.join('.cache/monochromatic-git-policy-cli'), []).length;
            // ```
            let under_caller: usize = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_test_support::paths_below(
                caller_home
                    .join(".cache")
                    .join("monochromatic-git-policy-cli")
                    .as_path(),
                &[],
            )
            .len();
            let under_process: usize = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_test_support::paths_below(
                process_home
                    .join(".cache")
                    .join("monochromatic-git-policy-cli")
                    .as_path(),
                &[],
            )
            .len();
            assert_eq!(
                under_caller, 1,
                "the request's own home is where the readers recorded what they learned about the real Git, and they recorded one fact there ({under_caller} paths under it)"
            );
            assert_eq!(
                under_process, 0,
                "nothing is recorded under the home this process names, where a caller's own `HOME` lost ({under_process} paths under it)"
            );
            remove(root.as_path());
        },
    );
}
