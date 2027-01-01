//! Controls for the compiled-in system configuration path:
//!  the learned path equals what the Git executable prints for itself,
//! one start per executable identity,
//!  a replaced executable is asked again,
//! and a path outside `/etc` is the file the readers look at.
//!  Every control that copies or rewrites a fixture Git hands its body to `run_the_body_in_a_child_of_its_own`,
//!  so it is the only test of the process that writes that file:
//!  the copy is opened for writing in the process that makes it,
//!  a `fork` by another thread of a threaded run duplicates that descriptor into a child
//!  that holds it until its own exec,
//!  and an exec of the same file in that window is refused with `ETXTBSY` (issues 6517 and 6541).
//!  A question that gave nothing is also said in the wrapper's diagnostics (issue 6540).

use super::*;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use crate::reading_what_git_saved_on_disk::reading_git_settings_from_files::configuration_scopes_scan::ScopeEnvironment;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repository_location_without_git::read_layout_with;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::PLUMBING_STEP_CEILING;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git_output;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use std::cell::{
    Cell,
    RefCell,
};

/// Copy the host's Git to `root/name` so the copy is a real ELF executable named as asked.
fn copy_git(
    root: &Path,
    name: &str,
) -> PathBuf {
    let target: PathBuf = root.join(name);
    std::fs::copy(REAL_GIT, &target).expect("fixture");
    return target;
}

/// What the host Git prints for itself when the environment has no override,
/// waited for within the code's own ceiling for that question.
/// Why:
///  The control compares the reader's answer with this one,
///  and a child waited on without an end would hold the whole run when the host is slow.
fn printed_by_git() -> PathBuf {
    let mut command = std::process::Command::new(REAL_GIT);
    command.args(["var", "GIT_CONFIG_SYSTEM"]).env_clear();
    // What: `output_of_within_bound` runs the child on this thread, and the ceiling ends it and says how long it waited.
    // Why: `Command::output` waits with no end; the ceiling is the one the release code gives the same question.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = outputOfWithinBound(command, PLUMBING_STEP_CEILING);
    // ```
    let output = output_of_within_bound(&mut command, PLUMBING_STEP_CEILING)
        .expect("the host Git answers the question about its system configuration file");
    assert!(
        output.status.success(),
        "the host Git ended with {}",
        output.status
    );
    return parse_path_line(output.stdout.as_slice()).expect("an absolute path");
}

/// The learned path is the one Git prints,
/// asked once for an executable and then read from the cache.
#[test]
fn the_learned_path_equals_what_git_prints_and_is_asked_once() {
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_learned_path_equals_what_git_prints_and_is_asked_once",
        || {
            let root = fixture("system-config-learned");
            let git_copy = copy_git(root.as_path(), "git");
            let cache = root.join("xdg").join("monochromatic-git-policy-cli");
            let starts: Cell<usize> = Cell::new(0);
            let counting = |path: &Path| -> Option<Vec<u8>> {
                starts.set(starts.get() + 1);
                return ask_git(path);
            };
            let first = system_config_of(git_copy.as_path(), Some(cache.as_path()), &counting);
            assert_eq!(first, Some(printed_by_git()));
            assert_eq!(starts.get(), 1);
            assert_eq!(
                system_config_of(git_copy.as_path(), Some(cache.as_path()), &counting),
                first
            );
            assert_eq!(starts.get(), 1, "the second read must come from the cache");
            remove(root.as_path());
        },
    );
}

/// A replaced executable has another identity,
/// so its path is asked again,
/// and a Git whose prefix is not `/usr` is believed:
/// the path is whatever that executable says,
/// not `/etc/gitconfig`.
#[test]
fn a_replaced_executable_is_asked_again_and_another_prefix_is_believed() {
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_replaced_executable_is_asked_again_and_another_prefix_is_believed",
        || {
            let root = fixture("system-config-replaced");
            let git_copy = copy_git(root.as_path(), "git");
            let cache = root.join("xdg").join("monochromatic-git-policy-cli");
            let elsewhere = root.join("opt").join("etc").join("gitconfig");
            let from_prefix = |_: &Path| -> Option<Vec<u8>> {
                return Some(format!("{}\n", elsewhere.display()).into_bytes());
            };
            assert_eq!(
                system_config_of(git_copy.as_path(), Some(cache.as_path()), &from_prefix),
                Some(elsewhere.clone())
            );
            // Appending a byte changes the size and times, so the identity differs.
            let mut bytes = std::fs::read(&git_copy).expect("read");
            bytes.push(0);
            std::fs::write(&git_copy, bytes).expect("rewrite");
            let asked: Cell<bool> = Cell::new(false);
            // What: the reason the second ask gives nothing, kept for the assertion below.
            // Why: an unknown answer alone cannot tell a refused start from a path that is not the one Git prints.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const refusal: { reason?: string } = {};
            // ```
            let refusal: RefCell<Option<String>> = RefCell::new(None);
            let host = |path: &Path| -> Option<Vec<u8>> {
                asked.set(true);
                // What: `Ok` is the bytes Git printed and `Err` is the reason it printed nothing.
                // Why: both arms answer the reader, and the failure arm leaves the reason this control reports.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // try { return askGitVarExplaining(path, 'GIT_CONFIG_SYSTEM'); } catch (error) { refusal.reason = String(error); return undefined; }
                // ```
                match ask_git_var_explaining(path, "GIT_CONFIG_SYSTEM") {
                    Ok(stdout) => return Some(stdout),
                    Err(reason) => {
                        refusal.replace(Some(reason));
                        return None;
                    }
                }
            };
            let second = system_config_of(git_copy.as_path(), Some(cache.as_path()), &host);
            let why: Option<String> = refusal.take();
            if second.is_none() {
                panic!(
                    "the second ask gave nothing: {}",
                    why.as_deref()
                        .unwrap_or("no ask was made, so the executable's identity was not read")
                );
            }
            assert_eq!(second, Some(printed_by_git()));
            assert!(asked.get(), "the stale entry must not be trusted");
            remove(root.as_path());
        },
    );
}

/// Output that is not one absolute path,
/// an executable without an identity,
/// and a failed start are unknown.
#[test]
fn unknown_answers_are_none() {
    run_the_body_in_a_child_of_its_own(module_path!(), "unknown_answers_are_none", || {
        for refused in [
            "",
            "\n",
            "relative/gitconfig\n",
            "/two\n/lines\n",
            "/no/newline",
            "/nul\0byte\n",
        ] {
            assert_eq!(parse_path_line(refused.as_bytes()), None, "{refused:?}");
        }
        let root = fixture("system-config-unknown");
        let script = root.join("git");
        std::fs::write(&script, "#!/bin/sh\n").expect("script");
        let never = |_: &Path| -> Option<Vec<u8>> {
            panic!("a script has no identity, so Git is never asked");
        };
        assert_eq!(system_config_of(script.as_path(), None, &never), None);
        let git_copy = copy_git(root.as_path(), "named-git");
        let failing = |_: &Path| -> Option<Vec<u8>> {
            return None;
        };
        // Only an executable named `git` has an identity.
        assert_eq!(system_config_of(git_copy.as_path(), None, &failing), None);
        // An executable with an identity whose start fails is unknown too.
        let named = copy_git(root.as_path(), "git-dir");
        let subdirectory = root.join("bin");
        std::fs::create_dir(&subdirectory).expect("directory");
        std::fs::rename(&named, subdirectory.join("git")).expect("move");
        assert_eq!(
            system_config_of(subdirectory.join("git").as_path(), None, &failing),
            None
        );
        remove(root.as_path());
    });
}

/// A question that gives nothing says why:
/// a start the host refused names the program and the refusal,
/// and an exit that is not a success names the status and Git's own words.
#[test]
fn a_question_that_gives_nothing_says_why() {
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_question_that_gives_nothing_says_why",
        || {
            let root = fixture("system-config-question-refusal");
            let not_a_program = root.join("git");
            std::fs::write(&not_a_program, "not a program\n").expect("fixture");
            let refused = ask_git_var_explaining(not_a_program.as_path(), "GIT_CONFIG_SYSTEM")
                .expect_err("a file that is not a program is refused");
            assert!(
                refused.contains(not_a_program.display().to_string().as_str()),
                "the refusal names the program: {refused}"
            );
            assert!(
                refused.contains("GIT_CONFIG_SYSTEM"),
                "the refusal names the question: {refused}"
            );
            let failing = root.join("failing-git");
            executable(
                failing.as_path(),
                b"#!/bin/sh\necho 'no system configuration' >&2\nexit 3\n",
            );
            let ended = ask_git_var_explaining(failing.as_path(), "GIT_CONFIG_SYSTEM")
                .expect_err("a Git that ends badly gives nothing");
            assert!(
                ended.contains("ended with"),
                "the refusal names the ending: {ended}"
            );
            assert!(
                ended.contains("no system configuration"),
                "the refusal carries Git's own words: {ended}"
            );
            remove(root.as_path());
        },
    );
}

/// The scope built from the child's variables learns the path of the Git the forward target names,
/// and reads that file.
#[test]
fn the_scope_reads_the_file_the_git_names() {
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_scope_reads_the_file_the_git_names",
        || {
            let root = fixture("system-config-scope");
            let git_copy = copy_git(root.as_path(), "git");
            let variables: Vec<(OsString, OsString)> = vec![
                (
                    OsString::from(FORWARD_TARGET_VARIABLE),
                    git_copy.clone().into_os_string(),
                ),
                (
                    OsString::from("XDG_CACHE_HOME"),
                    root.join("cache").into_os_string(),
                ),
                (OsString::from("HOME"), root.join("home").into_os_string()),
            ];
            // What: the scope a caller builds, which learns the path before it hands it over.
            // Why:  a reader that asked would start the Git this control counts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const scope = ScopeEnvironment.fromVariables(variables, systemDefaultFor(variables));
            // ```
            let scope = ScopeEnvironment::from_variables(
                variables.as_slice(),
                crate::reading_what_git_saved_on_disk::asking_the_real_git_which_settings_files_it_reads::git_system_config::system_default_for(variables.as_slice()),
            );
            assert_eq!(scope.system_default, Some(printed_by_git()));
            assert!(!scope.unresolvable);
            assert_eq!(
                scope.labelled_files().first().map(|(label, file)| {
                    return (*label, file.clone());
                }),
                Some(("system", printed_by_git()))
            );
            // Without the target the path is unknown, and the scope says so instead of assuming `/etc/gitconfig`.
            // What: the same scope where nothing names a Git, so nothing learns a path.
            // Why:  the gate in the asker refuses before it asks, and the scope says it cannot settle the file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const unknown = ScopeEnvironment.fromVariables([['HOME', home]], systemDefaultFor([['HOME', home]]));
            // ```
            let unknown_variables: Vec<(OsString, OsString)> =
                vec![(OsString::from("HOME"), root.join("home").into_os_string())];
            let unknown = ScopeEnvironment::from_variables(
                unknown_variables.as_slice(),
                crate::reading_what_git_saved_on_disk::asking_the_real_git_which_settings_files_it_reads::git_system_config::system_default_for(
                    unknown_variables.as_slice(),
                ),
            );
            assert!(unknown.unresolvable);
            // With the system file removed or replaced, nothing needs to be learned.
            // What: the scope where `GIT_CONFIG_NOSYSTEM` says no system file is read.
            // Why:  the asker's gate closes, so a caller learns nothing and the scope is still resolvable.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const removed = ScopeEnvironment.fromVariables([['GIT_CONFIG_NOSYSTEM', '1']], systemDefaultFor([...]));
            // ```
            let removed_variables: Vec<(OsString, OsString)> =
                vec![(OsString::from("GIT_CONFIG_NOSYSTEM"), OsString::from("1"))];
            let removed = ScopeEnvironment::from_variables(
                removed_variables.as_slice(),
                crate::reading_what_git_saved_on_disk::asking_the_real_git_which_settings_files_it_reads::git_system_config::system_default_for(
                    removed_variables.as_slice(),
                ),
            );
            assert!(!removed.unresolvable);
            // What: the scope where `GIT_CONFIG_SYSTEM` replaces the compiled-in file.
            // Why:  the asker's gate closes here too, and the scope is resolvable from the variables alone.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const replaced = ScopeEnvironment.fromVariables([['GIT_CONFIG_SYSTEM', '/replaced']], systemDefaultFor([...]));
            // ```
            let replaced_variables: Vec<(OsString, OsString)> = vec![(
                OsString::from("GIT_CONFIG_SYSTEM"),
                OsString::from("/replaced"),
            )];
            let replaced = ScopeEnvironment::from_variables(
                replaced_variables.as_slice(),
                crate::reading_what_git_saved_on_disk::asking_the_real_git_which_settings_files_it_reads::git_system_config::system_default_for(
                    replaced_variables.as_slice(),
                ),
            );
            assert!(!replaced.unresolvable);
            remove(root.as_path());
        },
    );
}

/// What:
///  A reader that is handed nothing starts no Git,
///  even where the variables name one,
///  and the caller that learns the path does start it.
/// Why:
///  This is the whole delivery of the call change:
///  the scope reader stops starting Git,
///  so a scope built with nothing is unresolvable without a child of any kind.
///  The cache place is the proof:
///  a start stores the answer it learned there,
///  and the fixture gives a cache directory of its own that nothing else writes in.
///  A reader that asked would leave the entry the second half of the control reads.
///  The body runs in a child of its own because it copies the host's Git,
///  and a copy opened for writing by this process can be refused `ETXTBSY` by another
///  thread's fork in a threaded run (issues 6517 and 6541).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scope = ScopeEnvironment.fromVariables(variables, undefined);
/// expect(cacheIsEmpty(cache)); expect(scope.unresolvable).toBe(true);
/// expect(systemDefaultFor(variables)).toEqual(printedByGit()); expect(cacheIsEmpty(cache)).toBe(false);
/// ```
#[test]
fn the_reader_that_is_handed_nothing_starts_no_git() {
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_reader_that_is_handed_nothing_starts_no_git",
        || {
            let root = fixture("system-config-reader-starts-nothing");
            let git_copy = copy_git(root.as_path(), "git");
            let cache: PathBuf = root.join("cache");
            let variables: Vec<(OsString, OsString)> = vec![
                (
                    OsString::from(FORWARD_TARGET_VARIABLE),
                    git_copy.clone().into_os_string(),
                ),
                (
                    OsString::from("XDG_CACHE_HOME"),
                    cache.clone().into_os_string(),
                ),
                (OsString::from("HOME"), root.join("home").into_os_string()),
            ];
            // What: the scope a reader builds from the variables alone.
            // Why:  no caller learned a path here, so the reader must ask nothing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const scope = ScopeEnvironment.fromVariables(variables, undefined);
            // ```
            let scope = ScopeEnvironment::from_variables(variables.as_slice(), None);
            assert!(scope.system_default.is_none());
            assert!(
                scope.unresolvable,
                "a scope whose system file nothing learned cannot be settled"
            );
            assert!(
                !cache.exists()
                    || std::fs::read_dir(cache.as_path())
                        .expect("the cache folder")
                        .next()
                        .is_none(),
                "the reader started the Git the variables name"
            );
            // What: what a caller learns before it builds the same scope.
            // Why:  the ask stores its answer in the cache, which is what the line above proves did not happen.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const learned = systemDefaultFor(variables);
            // ```
            let learned: Option<PathBuf> =
                crate::reading_what_git_saved_on_disk::asking_the_real_git_which_settings_files_it_reads::git_system_config::system_default_for(variables.as_slice());
            assert_eq!(learned, Some(printed_by_git()));
            assert!(
                std::fs::read_dir(cache.as_path())
                    .expect("the cache folder")
                    .next()
                    .is_some(),
                "the caller's ask left no answer in the cache place"
            );
            remove(root.as_path());
        },
    );
}

/// What:
///  A content decision that is handed nothing starts no Git,
///  even where the variables name one,
///  and the caller that learns the attributes path does start it.
/// Why:
///  This is what the attributes half of the call change delivers:
///  the conversion builder reads a `SystemAttributes` it was handed and asks nothing,
///  so the decision inside the command's blocking job starts no child.
///  The cache place is the proof again:
///  a start stores the answer it learned there,
///  and the fixture gives a cache directory of its own.
///  The body runs in a child of its own because it copies the host's Git,
///  and a copy opened for writing by this process can be refused `ETXTBSY` by another
///  thread's fork in a threaded run (issues 6517 and 6541).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment = ConversionEnvironment.fromVariables(variables, undefined);
/// expect(cacheIsEmpty(cache)).toBe(true); expect(environment.systemAttributes).toBe('unknown');
/// expect(systemAttributesDefaultFor(variables)).not.toBeUndefined(); expect(cacheIsEmpty(cache)).toBe(false);
/// ```
#[test]
fn the_content_decision_that_is_handed_nothing_starts_no_git() {
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_content_decision_that_is_handed_nothing_starts_no_git",
        || {
            let root = fixture("system-attributes-decision-starts-nothing");
            let git_copy = copy_git(root.as_path(), "git");
            let cache: PathBuf = root.join("cache");
            let variables: Vec<(OsString, OsString)> = vec![
                (
                    OsString::from(FORWARD_TARGET_VARIABLE),
                    git_copy.clone().into_os_string(),
                ),
                (
                    OsString::from("XDG_CACHE_HOME"),
                    cache.clone().into_os_string(),
                ),
                (OsString::from("HOME"), root.join("home").into_os_string()),
            ];
            // What: the content decision's environment built from the variables alone.
            // Why:  nothing learned the attributes path here, so the decision must ask nothing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const environment = ConversionEnvironment.fromVariables(variables, undefined);
            // ```
            let environment =
                crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content_attribute_sources::ConversionEnvironment::from_variables(
                    variables.as_slice(),
                    None,
                    None,
                );
            assert_eq!(
                environment.system_attributes,
                crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content_attribute_sources::SystemAttributes::Unknown,
                "a decision whose attributes path nothing learned cannot settle it"
            );
            assert!(
                !cache.exists()
                    || std::fs::read_dir(cache.as_path())
                        .expect("the cache folder")
                        .next()
                        .is_none(),
                "the content decision started the Git the variables name"
            );
            // What: what a caller learns before it builds the same environment.
            // Why:  the ask stores its answer in the cache, which the line above proves did not happen.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const learned = systemAttributesDefaultFor(variables);
            // ```
            let learned: Option<PathBuf> =
                crate::reading_what_git_saved_on_disk::asking_the_real_git_which_settings_files_it_reads::git_system_config::system_attributes_default_for(
                    variables.as_slice(),
                );
            assert!(
                learned.is_some(),
                "the host Git names a system attributes file"
            );
            assert_eq!(
                crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content_attribute_sources::system_attributes_from(
                    variables.as_slice(),
                    learned.clone()
                ),
                crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content_attribute_sources::SystemAttributes::File(
                    learned.expect("a path")
                ),
                "the path the caller learned is the one the decision reads"
            );
            assert!(
                std::fs::read_dir(cache.as_path())
                    .expect("the cache folder")
                    .next()
                    .is_some(),
                "the caller's ask left no answer in the cache place"
            );
            remove(root.as_path());
        },
    );
}

/// A system file outside `/etc` that carries a decisive key makes the readers decline;
/// the same repository with a clean file there is answered,
/// so the file that is read is the one the scope names.
#[test]
fn a_system_file_outside_etc_is_the_one_the_readers_check() {
    let root = fixture("system-config-outside-etc");
    let repo = repository(root.as_path(), "repo");
    let system = root.join("opt").join("etc").join("gitconfig");
    std::fs::create_dir_all(system.parent().expect("parent")).expect("directories");
    let scope = ScopeEnvironment {
        home: Some(root.join("no-home")),
        system_default: Some(system.clone()),
        global: Some(PathBuf::from("/nonexistent-global-config")),
        ..ScopeEnvironment::default()
    };
    std::fs::write(&system, "[core]\n\tbare = true\n").expect("system");
    assert!(
        read_layout_with(repo.as_path(), &[], &scope).is_none(),
        "a system file that sets core.bare must be declined"
    );
    std::fs::write(&system, "[user]\n\tname = Someone\n").expect("system");
    assert!(
        read_layout_with(repo.as_path(), &[], &scope).is_some(),
        "a plain system file is answered"
    );
    let real = git_output(repo.as_path(), &["rev-parse", "--git-dir"]);
    assert!(real.status.success());
    remove(root.as_path());
}

/// A question that gives nothing is said in the wrapper's diagnostics:
/// the line names the program,
/// the question and the refusal.
#[test]
fn a_question_that_gives_nothing_is_said_in_the_diagnostics() {
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_question_that_gives_nothing_is_said_in_the_diagnostics",
        || {
            let root = fixture("system-config-question-reported");
            let not_a_program = root.join("git");
            std::fs::write(&not_a_program, "not a program\n").expect("fixture");
            // What: the lines this thread wrote, emptied first so the read below holds this question's alone.
            // Why: a reason that is discarded leaves a caller's failure naming no cause (issue 6540).
            let _ = take_lines_written();
            assert_eq!(
                ask_git_var(not_a_program.as_path(), "GIT_CONFIG_SYSTEM"),
                None
            );
            let said: Vec<String> = take_lines_written();
            assert_eq!(said.len(), 1, "one question says one line: {said:?}");
            assert!(
                said[0].contains(not_a_program.display().to_string().as_str()),
                "the line names the program: {said:?}"
            );
            assert!(
                said[0].contains("git var GIT_CONFIG_SYSTEM"),
                "the line names the question: {said:?}"
            );
            assert!(
                said[0].contains("gave no answer"),
                "the line says what happened: {said:?}"
            );
            remove(root.as_path());
        },
    );
}
