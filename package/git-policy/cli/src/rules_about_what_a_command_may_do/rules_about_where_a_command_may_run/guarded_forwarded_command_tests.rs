//! What:
//!  Controls for the guarded decision about the command Git really runs:
//!  a built-in decided without a configuration read,
//!  an alias decided on its expansion,
//!  a chained alias,
//!  and a shell alias or undefined name left to Git.
//! Why:
//!  The word on the command line hid every guarded form from the guard,
//!  and normal use must keep working when the expansion is harmless.

use super::{
    GuardedForwarded,
    decide_guarded_forwarded,
};
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_only::LinkedWorktreeDecision;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::the_guarded_commands::GuardedCommand;
/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::forwarded_command::MAX_ALIAS_EXPANSIONS;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_environment_naming_a_cache_place::isolated_overlay;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::ffi::OsString;
use std::path::Path;
use std::path::PathBuf;

/// A context whose only aliases are the given name and value pairs,
///  read by real Git through its `GIT_CONFIG_*` overlay.
fn context_with_aliases(pairs: &[(&str, &str)]) -> GitContext {
    let mut overlay: Vec<(OsString, OsString)> = isolated_overlay();
    overlay.push((
        OsString::from("GIT_CONFIG_COUNT"),
        OsString::from(pairs.len().to_string()),
    ));
    for (index, (name, value)) in pairs.iter().enumerate() {
        overlay.push((
            OsString::from(format!("GIT_CONFIG_KEY_{index}")),
            OsString::from(format!("alias.{name}")),
        ));
        overlay.push((
            OsString::from(format!("GIT_CONFIG_VALUE_{index}")),
            OsString::from(*value),
        ));
    }
    return GitContext {
        real_git: PathBuf::from(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT),
        overlay,
        global_prefix: Vec::new(),
        common_dir: None,
        step_record: CurrentStepRecord::nothing(),
    };
}

/// Arguments as the wrapper receives them.
fn args(words: &[&str]) -> Vec<OsString> {
    return words.iter().map(OsString::from).collect();
}

/// What:
///  An environment naming no `PATH`,
///  so no executable of the test process answers for an installed command.
/// Why:
///   The guard asks the same search the resolver asks,
///  and a control sets every variable it depends on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noEnvironment = [];
/// ```
fn no_environment() -> Vec<(OsString, OsString)> {
    return Vec::new();
}

/// What:
///  The directory a control's guard starts Git in,
///  when every setting the control sets comes from the configuration overlay.
/// Why:
///   An overlay holds the whole configuration these controls read,
///  so any directory Git can start in answers the same;
///  an absolute one no control moves or deletes keeps each answer the test's own,
///  where a read of the process could answer with another test's fixture or a deleted one.
fn outside_every_repository() -> &'static Path {
    return Path::new("/");
}

/// Decide one invocation and return its decision together with the arguments Git will run.
fn decided(
    pairs: &[(&str, &str)],
    words: &[&str],
) -> GuardedForwarded {
    return decide_guarded_forwarded(
        &context_with_aliases(pairs),
        no_environment().as_slice(),
        args(words).as_slice(),
        Some(outside_every_repository()),
    );
}

/// A built-in word is decided as it always was,
///  with no configuration read,
///  and its arguments are untouched.
#[test]
fn a_builtin_word_is_decided_without_an_alias_lookup() {
    for (words, command) in [
        (
            vec!["reset", "--hard"],
            LinkedWorktreeDecision::NeedsEffectiveTarget(GuardedCommand::ResetHard),
        ),
        (vec!["status", "--short"], LinkedWorktreeDecision::Pass),
        (
            vec!["-C", "dir", "clean", "-fdx"],
            LinkedWorktreeDecision::NeedsEffectiveTarget(GuardedCommand::CleanIgnored),
        ),
    ] {
        let walked: GuardedForwarded = decided(&[], words.as_slice());
        assert_eq!(walked.decision, command, "{words:?}");
        assert_eq!(walked.arguments, args(words.as_slice()), "{words:?}");
    }
}

/// An alias is decided on the command it expands to,
///  and the arguments are the expansion Git will run.
#[test]
fn an_alias_is_decided_on_the_command_it_expands_to() {
    let wiped: GuardedForwarded = decided(&[("wipe", "reset --hard")], &["wipe"]);
    assert_eq!(
        wiped.decision,
        LinkedWorktreeDecision::NeedsEffectiveTarget(GuardedCommand::ResetHard)
    );
    assert_eq!(wiped.arguments, args(&["reset", "--hard"]));
    // An expansion that moves the directory is refused by Git before it runs anything, so the guard leaves it to Git:
    //  no fact of the caller describes a repository the command never runs in.
    let moved: GuardedForwarded = decided(&[("sweep", "-C dir clean -fdx")], &["sweep"]);
    assert_eq!(moved.decision, LinkedWorktreeDecision::Pass);
    assert_eq!(moved.arguments, args(&["sweep"]));
    // A harmless expansion runs, with the expansion as the arguments Git receives.
    let harmless: GuardedForwarded = decided(&[("short", "status --short")], &["short"]);
    assert_eq!(harmless.decision, LinkedWorktreeDecision::Pass);
    assert_eq!(harmless.arguments, args(&["status", "--short"]));
    // A chained alias is followed to the end.
    let chained: GuardedForwarded = decided(&[("a", "b"), ("b", "reset --hard")], &["a"]);
    assert_eq!(
        chained.decision,
        LinkedWorktreeDecision::NeedsEffectiveTarget(GuardedCommand::ResetHard)
    );
    assert_eq!(chained.arguments, args(&["reset", "--hard"]));
}

/// What:
///  The caller's own words follow the alias value into the shell,
///  so both a `!git` alias and a `!git reset` alias are decided on the command that runs.
/// Why:
///  Git appends the caller's words to the value before it starts the shell
///  (`git.c:401` to `git.c:402`),
///  so `git -c 'alias.wipe=!git' wipe reset --hard` and `git -c 'alias.wipe=!git reset' wipe --hard`
///  both run a hard reset;
///  a reading that stopped at the value would decide about a command nobody runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// decideGuardedForwarded({ pairs: [['fixup', '!git']], words: ['fixup', 'reset', '--hard'] })
/// //   => decision 'needs-effective-target: reset-hard', arguments ['fixup', 'reset', '--hard']
/// ```
#[test]
fn a_shell_alias_is_decided_with_the_callers_arguments_after_its_own() {
    for (value, words, command) in [
        (
            "!git",
            vec!["fixup", "reset", "--hard"],
            GuardedCommand::ResetHard,
        ),
        (
            "!git reset",
            vec!["fixup", "--hard"],
            GuardedCommand::ResetHard,
        ),
        (
            "!git clean",
            vec!["fixup", "-fdx"],
            GuardedCommand::CleanIgnored,
        ),
    ] {
        let walked: GuardedForwarded = decided(&[("fixup", value)], words.as_slice());
        assert_eq!(
            walked.decision,
            LinkedWorktreeDecision::NeedsEffectiveTarget(command),
            "{value} {words:?}"
        );
        assert_eq!(
            walked.arguments,
            args(words.as_slice()),
            "{value}: Git receives the caller's own words"
        );
    }
}

/// What the guard cannot read is left to Git and to the shell,
///  and no subcommand at all is still a pass.
#[test]
fn a_shell_alias_and_an_undefined_name_are_left_to_git() {
    for (pairs, words) in [
        // A shell command the plain reading cannot follow, and a command with a global option of its own.
        (vec![("fixup", "!sh -c 'git reset --hard'")], vec!["fixup"]),
        (
            vec![("fixup", "!git -C /elsewhere reset --hard")],
            vec!["fixup"],
        ),
        (vec![], vec!["no-such-subcommand"]),
        (vec![], vec!["lfs", "pull"]),
        // An alias loop is Git's own error, not a guarded form.
        (vec![("a", "b"), ("b", "a")], vec!["a"]),
    ] {
        let walked: GuardedForwarded = decided(pairs.as_slice(), words.as_slice());
        assert_eq!(walked.decision, LinkedWorktreeDecision::Pass, "{words:?}");
        assert_eq!(walked.arguments, args(words.as_slice()), "{words:?}");
    }
    let none: GuardedForwarded = decide_guarded_forwarded(
        &context_with_aliases(&[]),
        no_environment().as_slice(),
        &[],
        Some(outside_every_repository()),
    );
    assert_eq!(none.decision, LinkedWorktreeDecision::Pass);
    assert!(none.arguments.is_empty());
}

/// What:
///  A shell alias that names one plain `git` command is decided on that command,
///  and the caller's own arguments are what Git receives.
/// Why:
///   Git runs the shell with its own executable directory first on `PATH`,
///  so the `git` in that alias is the real Git and this wrapper never sees the command run;
///  the guard has to read it from the value,
///  and handing Git the shell unchanged keeps the environment Git gives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// decideGuardedForwarded({ pairs: [['fixup', '!git reset --hard']], words: ['fixup'] })
/// //   => decision 'needs-effective-target: reset-hard', arguments ['fixup']
/// ```
#[test]
fn a_shell_alias_is_decided_on_the_git_command_it_names() {
    for (value, command) in [
        ("!git reset --hard", GuardedCommand::ResetHard),
        ("!git clean -fdx", GuardedCommand::CleanIgnored),
        ("!git restore --staged .", GuardedCommand::RestoreStaged),
    ] {
        let walked: GuardedForwarded = decided(&[("fixup", value)], &["fixup"]);
        assert_eq!(
            walked.decision,
            LinkedWorktreeDecision::NeedsEffectiveTarget(command),
            "{value}"
        );
        assert_eq!(
            walked.arguments,
            args(&["fixup"]),
            "{value}: Git receives the alias word"
        );
    }
}

/// What:
///  Every spelling made only of forms the shell passes through is decided on the command Git runs,
///  and a chain the reading cannot follow is left to Git.
/// Why:
///  alpha.49's finding M3:
///  a `!` alias whose value names another `!` alias,
///  a value written `! git`,
///  a TAB after `!git`,
///  a bare `!git` whose caller's own words begin with a global option,
///  and a chain past the reading's count were all left unread although each is
///  made only of forms the records call readable,
///  so `git -c 'alias.fixup=! git' fixup --no-pager reset --hard` reset the worktree with no guard notice.
///  A command the reading cannot follow still passes,
///  which is what Git does with an alias the wrapper does not read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// decideGuardedForwarded({ pairs: [['fixup', '!git']], words: ['fixup', '--no-pager', 'reset', '--hard'] })
/// //   => decision 'needs-effective-target: reset-hard'
/// ```
#[test]
fn a_shell_alias_is_decided_in_every_form_the_shell_passes_through() {
    for (pairs, words, command) in [
        (
            vec![("fixup", "!git reset")],
            vec!["fixup", "--hard"],
            GuardedCommand::ResetHard,
        ),
        (
            vec![("fixup", "! git reset")],
            vec!["fixup", "--hard"],
            GuardedCommand::ResetHard,
        ),
        (
            vec![("fixup", "!git\treset")],
            vec!["fixup", "--hard"],
            GuardedCommand::ResetHard,
        ),
        (
            vec![("fixup", "!git")],
            vec!["fixup", "--no-pager", "reset", "--hard"],
            GuardedCommand::ResetHard,
        ),
        // The shell alias that names another shell alias: the command Git finally runs is the inner one.
        (
            vec![("outer", "!git inner"), ("inner", "!git reset")],
            vec!["outer", "--hard"],
            GuardedCommand::ResetHard,
        ),
    ] {
        let walked: GuardedForwarded = decided(pairs.as_slice(), words.as_slice());
        assert_eq!(
            walked.decision,
            LinkedWorktreeDecision::NeedsEffectiveTarget(command),
            "{pairs:?} {words:?}"
        );
        assert_eq!(walked.arguments, args(words.as_slice()), "{pairs:?}");
    }
    // A chain longer than the reading follows names no command, so the guard leaves it to Git.
    let links: usize = MAX_ALIAS_EXPANSIONS + 1;
    let mut names: Vec<String> = Vec::new();
    for index in 0..links {
        names.push(format!("fixturechain{index}"));
    }
    let mut owned: Vec<(String, String)> = Vec::new();
    for index in 0..links {
        let target: String = if index + 1 < links {
            names[index + 1].clone()
        } else {
            String::from("reset --hard")
        };
        owned.push((names[index].clone(), target));
    }
    let mut pairs: Vec<(&str, &str)> = Vec::new();
    for (name, target) in &owned {
        pairs.push((name.as_str(), target.as_str()));
    }
    let walked: GuardedForwarded = decided(pairs.as_slice(), &["fixturechain0"]);
    assert_eq!(walked.decision, LinkedWorktreeDecision::Pass);
    assert_eq!(walked.arguments, args(&["fixturechain0"]));
}

/// What:
///  A shell alias the caller moved into with `-C` is decided on the command the shell runs,
///  so an installed `git-<word>` below the directory the caller moved into hides nothing.
/// Why:
///  The owner's rule is that no invocation discards the person's data;
///  with `sub/bin/git-fixturewipe` present and `PATH` naming `bin` relative,
///  `git -C sub fixtureouter` runs `fixturewipe` from the top of the working tree,
///  where `bin` holds no program,
///  and the alias expands to `reset --hard`;
///  a guard that searched `sub/bin` found that program,
///  read the alias as an installed command,
///  and passed the invocation straight to Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// decideGuardedForwarded({ pairs: [['fixtureouter', '!git fixturewipe'], ['fixturewipe', 'reset --hard']],
///   words: ['-C', 'sub', 'fixtureouter'], env: { PATH: 'bin:/usr/bin:/bin' } })
/// //   => decision 'needs-effective-target: reset-hard', arguments ['-C', 'sub', 'fixtureouter']
/// ```
#[test]
fn a_shell_alias_the_caller_moved_into_is_decided_where_git_runs_it() {
    let root: PathBuf = fixture("guard-shell-run-directory");
    git(
        root.as_path(),
        &["init", "--quiet", "--initial-branch=main", "."],
    );
    let directory: PathBuf = root.join("sub/bin");
    std::fs::create_dir_all(directory.as_path()).expect("program directory");
    executable(
        directory.join("git-fixturewipe").as_path(),
        b"#!/bin/sh\necho external\n",
    );
    let environment: Vec<(OsString, OsString)> =
        vec![(OsString::from("PATH"), OsString::from("bin:/usr/bin:/bin"))];
    let walked: GuardedForwarded = decide_guarded_forwarded(
        &context_with_aliases(&[
            ("fixtureouter", "!git fixturewipe"),
            ("fixturewipe", "reset --hard"),
        ]),
        environment.as_slice(),
        &args(&["-C", "sub", "fixtureouter"]),
        Some(root.as_path()),
    );
    assert_eq!(
        walked.decision,
        LinkedWorktreeDecision::NeedsEffectiveTarget(GuardedCommand::ResetHard),
        "the guard read the command the shell runs"
    );
    assert_eq!(
        walked.arguments,
        args(&["-C", "sub", "fixtureouter"]),
        "Git receives the caller's own words"
    );
    remove(root.as_path());
}

/// What:
///  A `!` alias's shell runs at the top of the working tree,
///  so the decision carries that directory and not the one the caller stands in.
/// Why:
///  Git changes to the top of the working tree before it starts the shell of a `!` alias
///  (`git.c:388` to `git.c:407`),
///  so `git -c 'alias.shellcfg=!git config' shellcfg --file ../../named.config ...`
///  names one file from the caller's directory and another from the shell's.
///  A guard that resolved that relative path from the caller's directory judged a write
///  to `below/../..` while Git wrote the top's `../..`,
///  which is how a write to the configuration every worktree shares went through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // cwd `<root>/below`; decideGuardedForwarded({ pairs: [['shellcfg', '!git config']], words: [...] })
/// //   => { decision: 'shared-remote', shellDirectory: root }
/// ```
#[test]
fn a_shell_alias_carries_the_directory_git_runs_its_shell_in() {
    let root: PathBuf = fixture("guard-shell-directory");
    git(
        root.as_path(),
        &["init", "--quiet", "--initial-branch=main", "."],
    );
    let below: PathBuf = root.join("below");
    std::fs::create_dir_all(below.as_path()).expect("directory below the worktree root");
    let walked: GuardedForwarded = decide_guarded_forwarded(
        &context_with_aliases(&[("shellcfg", "!git config")]),
        no_environment().as_slice(),
        &args(&[
            "-c",
            "alias.shellcfg=!git config",
            "shellcfg",
            "--file",
            "../../named.config",
            "remote.origin.url",
            "https://example.invalid/through-a-shell-alias.git",
        ]),
        Some(below.as_path()),
    );
    assert!(
        matches!(walked.decision, LinkedWorktreeDecision::SharedRemote(_)),
        "the shell alias's write was not decided at all"
    );
    assert_eq!(
        walked.shell_directory.as_deref(),
        Some(root.as_path()),
        "the decision does not carry the directory the shell runs in"
    );
    remove(root.as_path());
}

/// What:
///  A command the caller names itself,
///  and one an ordinary alias expands to,
///  run where the caller's `-C` chain ends,
///  so neither carries a shell's directory.
/// Why:
///  The relative paths of those commands are read from the caller's directory,
///  and a decision that carried a shell's directory would refuse a write to a file of the command's own,
///  or name the wrong shared file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // decideGuardedForwarded({ words: ['config', '--file', 'named.config', ...] }).shellDirectory === undefined
/// ```
#[test]
fn a_command_the_caller_names_carries_no_shell_directory() {
    for (pairs, words) in [
        (
            vec![],
            vec![
                "config",
                "--file",
                "named.config",
                "remote.origin.url",
                "https://example.invalid/named.git",
            ],
        ),
        (
            vec![("cfg", "config")],
            vec![
                "cfg",
                "--file",
                "named.config",
                "remote.origin.url",
                "https://example.invalid/named.git",
            ],
        ),
    ] {
        let walked: GuardedForwarded = decided(pairs.as_slice(), words.as_slice());
        assert!(
            matches!(walked.decision, LinkedWorktreeDecision::SharedRemote(_)),
            "{words:?} was not decided at all"
        );
        assert_eq!(
            walked.shell_directory, None,
            "{words:?} carries a shell directory"
        );
    }
}
