//! What:
//!  Controls for the Git child environment additions,
//!  checked against real Git.
//! Why:
//!  The overlay must append after exactly the entries Git 2.56.0 reads and must
//!      never change what Git reports for a caller's malformed variables.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(lockfilePidOverlay([])).toEqual([['GIT_CONFIG_COUNT', '1'], ...]);
//! ```

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::control_home;
/// Import the functions under test and native string types.
use super::{
    ASKPASS_REQUIRE_FORCE,
    ASKPASS_REQUIRE_VARIABLE,
    ASKPASS_VARIABLE,
    CHILD_SET_PREFIX,
    COUNT_VARIABLE,
    FORWARD_TARGET_VARIABLE,
    NO_ANSWER_PROGRAM,
    SSH_ASKPASS_VARIABLE,
    TERMINAL_PROMPT_VARIABLE,
    child_environment_overlay,
    environment_with_overlay,
    invocation_overlay,
    lockfile_pid_overlay,
    never_prompt_overlay,
    no_prompt_overlay,
    service_child_overlay,
    ssh_no_answer_overlay,
};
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
/// What:
///  `FIXTURE_GIT_BOUND` is the crate's own ceiling for one query of real Git a control makes:
///  sixty seconds,
///  sized from the longest disk stall one `fsync` of a trivial command showed on this host,
///  4.74 s (`the_fixtures_a_git_policy_test_starts/fixture_git_query_bounds.rs` names the measurement).
/// Why:
///  A bound this control picked would be a number of its own,
///  and the crate already states this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QUERY_BOUND = FIXTURE_GIT_BOUND; // 60 s
/// ```
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use std::ffi::OsString;
use std::path::Path;
use std::process::Command;

/// What:
///  Build an owned environment list from text pairs.
/// Why:
///  `pub(super)` lets the sibling count controls in `child_environment_count_tests.rs` reuse it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function environment(pairs: [string, string][]): [string, string][] { return pairs; }
/// ```
pub(crate) fn environment(pairs: &[(&str, &str)]) -> Vec<(OsString, OsString)> {
    let mut result: Vec<(OsString, OsString)> = Vec::<(OsString, OsString)>::new();
    for (name, value) in pairs {
        result.push((OsString::from(name), OsString::from(value)));
    }
    return result;
}

/// The three variables appended at one index.
fn appended(index: u64) -> Vec<(OsString, OsString)> {
    return environment(&[
        (COUNT_VARIABLE, (index + 1).to_string().as_str()),
        (
            format!("GIT_CONFIG_KEY_{index}").as_str(),
            "core.lockfilePid",
        ),
        (format!("GIT_CONFIG_VALUE_{index}").as_str(), "true"),
    ]);
}

/// With no numbered configuration the entry is appended at index zero.
#[test]
fn overlay_appends_after_existing_entries() {
    assert_eq!(lockfile_pid_overlay(&[]), appended(0));
    assert_eq!(
        lockfile_pid_overlay(environment(&[(COUNT_VARIABLE, "")]).as_slice()),
        appended(0)
    );
    assert_eq!(
        lockfile_pid_overlay(
            environment(&[
                (COUNT_VARIABLE, " 2"),
                ("GIT_CONFIG_KEY_0", "user.name"),
                ("GIT_CONFIG_VALUE_0", "A"),
                ("GIT_CONFIG_KEY_1", "core.lockfilePid"),
                ("GIT_CONFIG_VALUE_1", "false"),
            ])
            .as_slice()
        ),
        appended(2)
    );
}

/// A last entry that already reads true,
///  in any key or value case,
///  adds nothing.
#[test]
fn overlay_is_idempotent_when_the_last_entry_is_true() {
    for (key, value) in [
        ("core.lockfilePid", "true"),
        ("CORE.LOCKFILEPID", "TRUE"),
        ("core.lockfilepid", "Yes"),
        ("Core.LockfilePid", "on"),
        ("core.lockfilePid", "1"),
    ] {
        let pairs: Vec<(OsString, OsString)> = environment(&[
            (COUNT_VARIABLE, "2"),
            ("GIT_CONFIG_KEY_0", "core.lockfilePid"),
            ("GIT_CONFIG_VALUE_0", "false"),
            ("GIT_CONFIG_KEY_1", key),
            ("GIT_CONFIG_VALUE_1", value),
        ]);
        assert_eq!(
            lockfile_pid_overlay(pairs.as_slice()),
            Vec::<(OsString, OsString)>::new(),
            "{key}={value}"
        );
    }
    let nested: Vec<(OsString, OsString)> = appended(0);
    assert_eq!(
        lockfile_pid_overlay(nested.as_slice()),
        Vec::<(OsString, OsString)>::new()
    );
}

/// Only the last matching entry decides;
///  other keys and non-true spellings do not suppress the append.
#[test]
fn overlay_appends_when_the_effective_entry_is_not_true() {
    for (first, last) in [
        ("true", "false"),
        ("true", "no"),
        ("true", "0"),
        ("true", ""),
        ("true", "truthy"),
        ("true", "2"),
    ] {
        let pairs: Vec<(OsString, OsString)> = environment(&[
            (COUNT_VARIABLE, "2"),
            ("GIT_CONFIG_KEY_0", "core.lockfilePid"),
            ("GIT_CONFIG_VALUE_0", first),
            ("GIT_CONFIG_KEY_1", "core.lockfilePid"),
            ("GIT_CONFIG_VALUE_1", last),
        ]);
        assert_eq!(
            lockfile_pid_overlay(pairs.as_slice()),
            appended(2),
            "{last:?}"
        );
    }
    let other_key: Vec<(OsString, OsString)> = environment(&[
        (COUNT_VARIABLE, "1"),
        ("GIT_CONFIG_KEY_0", "core.lockfilePidX"),
        ("GIT_CONFIG_VALUE_0", "true"),
    ]);
    assert_eq!(lockfile_pid_overlay(other_key.as_slice()), appended(1));
    // An entry beyond the declared count is not read by Git and must not count.
    let beyond: Vec<(OsString, OsString)> = environment(&[
        (COUNT_VARIABLE, "0"),
        ("GIT_CONFIG_KEY_0", "core.lockfilePid"),
        ("GIT_CONFIG_VALUE_0", "true"),
    ]);
    assert_eq!(lockfile_pid_overlay(beyond.as_slice()), appended(0));
}

/// Values Git itself rejects are left for Git to report:
///  nothing is added.
#[test]
fn overlay_leaves_malformed_numbered_configuration_untouched() {
    for pairs in [
        environment(&[(COUNT_VARIABLE, "x")]),
        environment(&[(COUNT_VARIABLE, "-1")]),
        environment(&[(COUNT_VARIABLE, "2147483648")]),
        // Declared entries that are missing make Git fail with "missing config key/value".
        environment(&[(COUNT_VARIABLE, "1")]),
        environment(&[(COUNT_VARIABLE, "1"), ("GIT_CONFIG_KEY_0", "a.b")]),
        environment(&[(COUNT_VARIABLE, "1"), ("GIT_CONFIG_VALUE_0", "v")]),
        environment(&[
            (COUNT_VARIABLE, "2147483647"),
            ("GIT_CONFIG_KEY_0", "core.lockfilePid"),
            ("GIT_CONFIG_VALUE_0", "false"),
        ]),
    ] {
        assert_eq!(
            lockfile_pid_overlay(pairs.as_slice()),
            Vec::<(OsString, OsString)>::new(),
            "{pairs:?}"
        );
    }
}

/// The complete overlay ends with the forward-target marker carrying the exact path bytes.
#[test]
fn child_overlay_adds_the_forward_target_marker() {
    let overlay: Vec<(OsString, OsString)> =
        child_environment_overlay(&[], Path::new("/usr/bin/git"));
    let mut expected: Vec<(OsString, OsString)> = appended(0);
    expected.push((
        OsString::from(FORWARD_TARGET_VARIABLE),
        OsString::from("/usr/bin/git"),
    ));
    assert_eq!(overlay, expected);
    let already_true: Vec<(OsString, OsString)> = appended(0);
    assert_eq!(
        child_environment_overlay(already_true.as_slice(), Path::new("relative/git")),
        vec![(
            OsString::from(FORWARD_TARGET_VARIABLE),
            OsString::from("relative/git")
        )]
    );
}

/// A non-UTF-8 real-Git path is carried into the marker without any decoding.
#[cfg(unix)]
#[test]
fn forward_target_marker_preserves_non_utf8_paths() {
    use std::os::unix::ffi::OsStringExt;
    let raw: OsString = OsString::from_vec(b"/opt/g\xff/git".to_vec());
    let overlay: Vec<(OsString, OsString)> =
        child_environment_overlay(appended(0).as_slice(), Path::new(&raw));
    assert_eq!(
        overlay,
        vec![(OsString::from(FORWARD_TARGET_VARIABLE), raw)]
    );
}

/// Real Git applies the overlay,
///  and an explicit caller `-c` still wins over it.
#[test]
fn native_git_reads_the_overlay_and_explicit_configuration_wins() {
    let inherited: Vec<(OsString, OsString)> = environment(&[
        (COUNT_VARIABLE, "1"),
        ("GIT_CONFIG_KEY_0", "core.lockfilePid"),
        ("GIT_CONFIG_VALUE_0", "false"),
    ]);
    let overlay: Vec<(OsString, OsString)> = lockfile_pid_overlay(inherited.as_slice());
    for (extra, expected) in [
        (Vec::<&str>::new(), "true\n"),
        (vec!["-c", "core.lockfilePid=false"], "false\n"),
    ] {
        let mut command: Command = Command::new("/usr/bin/git");
        command
            .env_clear()
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG)
            .current_dir("/");
        for (name, value) in &inherited {
            command.env(name, value);
        }
        for (name, value) in &overlay {
            command.env(name, value);
        }
        command
            .args(extra)
            .args(["config", "--get", "core.lockfilepid"]);
        // What: one query of real Git runs under `FIXTURE_GIT_BOUND`, so a Git that never answers fails this control here.
        let output: std::process::Output = output_of_within_bound(&mut command, FIXTURE_GIT_BOUND)
            .expect("native Git overlay probe");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&output.stdout), expected);
    }
}

/// Every caller variable survives,
/// in order,
/// ahead of the overlay's entries.
#[test]
fn an_overlaid_environment_keeps_the_callers_variables_and_appends_the_overlay() {
    let caller = environment(&[
        ("HOME", control_home("user", "")),
        ("PATH", "/usr/bin"),
        ("SSH_AUTH_SOCK", "/run/agent"),
    ]);
    let overlay = environment(&[("CLI_GIT_NATIVE_FORWARD_TARGET", "/usr/bin/git")]);
    assert_eq!(
        environment_with_overlay(caller.as_slice(), overlay.as_slice()),
        environment(&[
            ("HOME", control_home("user", "")),
            ("PATH", "/usr/bin"),
            ("SSH_AUTH_SOCK", "/run/agent"),
            ("CLI_GIT_NATIVE_FORWARD_TARGET", "/usr/bin/git"),
        ])
    );
}

/// A name the overlay sets keeps only the overlay's value,
/// wherever the caller had it.
#[test]
fn an_overlaid_environment_replaces_a_name_the_overlay_sets() {
    let caller = environment(&[
        ("GIT_CONFIG_COUNT", "1"),
        ("HOME", control_home("user", "")),
        ("GIT_CONFIG_COUNT", "7"),
    ]);
    let overlay = environment(&[
        ("GIT_CONFIG_COUNT", "2"),
        ("GIT_CONFIG_KEY_1", "core.lockfilePid"),
    ]);
    assert_eq!(
        environment_with_overlay(caller.as_slice(), overlay.as_slice()),
        environment(&[
            ("HOME", control_home("user", "")),
            ("GIT_CONFIG_COUNT", "2"),
            ("GIT_CONFIG_KEY_1", "core.lockfilePid"),
        ])
    );
}

/// Without an overlay the caller's environment is returned unchanged;
/// without a caller environment,
/// the overlay alone.
#[test]
fn an_overlaid_environment_with_an_empty_side_is_the_other_side() {
    let caller = environment(&[("HOME", control_home("user", ""))]);
    assert_eq!(environment_with_overlay(caller.as_slice(), &[]), caller);
    assert_eq!(environment_with_overlay(&[], caller.as_slice()), caller);
}

/// The pair that ends a login prompt at once:
/// an empty askpass program and no terminal prompt.
#[test]
fn never_prompt_overlay_sets_an_empty_askpass_and_no_terminal_prompt() {
    assert_eq!(
        never_prompt_overlay(),
        vec![
            (OsString::from(ASKPASS_VARIABLE), OsString::new()),
            (
                OsString::from(TERMINAL_PROMPT_VARIABLE),
                OsString::from("0")
            ),
        ]
    );
}

/// The value a child's environment must carry for a variable,
/// the last entry winning as an environment block reads it.
fn last_value(
    environment: &[(OsString, OsString)],
    name: &str,
) -> Option<OsString> {
    return environment
        .iter()
        .filter(|(key, _value)| {
            return key == name;
        })
        .next_back()
        .map(|(_key, found)| {
            return found.clone();
        });
}

/// What the commit service adds for its own Git children is the lock PID injection,
/// then the never-prompt pair,
/// then the two variables that leave OpenSSH no program to answer with.
#[test]
fn the_service_overlay_is_the_lockfile_overlay_then_the_never_prompt_pair_then_opensshs() {
    let inherited = environment(&[("HOME", control_home("someone", ""))]);
    let mut expected = lockfile_pid_overlay(inherited.as_slice());
    expected.extend(never_prompt_overlay());
    expected.extend(ssh_no_answer_overlay());
    assert_eq!(service_child_overlay(inherited.as_slice()), expected);
}

/// What:
///  Every child of the wrapper,
/// the service's and one a person typed alike,
///  is given `SSH_ASKPASS=false` and `SSH_ASKPASS_REQUIRE=force`,
///  which is what reaches every question OpenSSH asks at a terminal.
/// Why:
///   The pair of `GIT_ASKPASS` and `GIT_TERMINAL_PROMPT` stops Git and `git-lfs`,
///  and neither is read by OpenSSH,
///  so an `ssh://` endpoint asked a password program through `SSH_ASKPASS` while the owner's decision was
///  "Never prompt" (the audit's reproduction counted two questions).
///   `SSH_ASKPASS_REQUIRE=never` then stopped the program but not OpenSSH's own question from `/dev/tty`,
///  which an integration pass measured at a real terminal,
///  so every child now names a program that answers nothing instead.
///   The owner's answer of 2026-11-19T16:58:00-05:00 widened that decision to every command:
///  "Avoid ever asking for someone to type a username or password.",
///  and an SSH key's passphrase counts too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(envOf(serviceChildOverlay(inherited)).SSH_ASKPASS).toBe('false');
/// expect(envOf(invocationOverlay(inherited, git)).SSH_ASKPASS_REQUIRE).toBe('force')
/// ```
#[test]
fn the_service_overlay_gives_openssh_a_program_that_answers_nothing_and_a_typed_command_does_too() {
    let inherited = environment(&[
        ("SSH_ASKPASS", "/usr/bin/ksshaskpass"),
        ("SSH_ASKPASS_REQUIRE", "prefer"),
    ]);
    let service = environment_with_overlay(
        inherited.as_slice(),
        service_child_overlay(inherited.as_slice()).as_slice(),
    );
    assert_eq!(
        last_value(service.as_slice(), SSH_ASKPASS_VARIABLE),
        Some(OsString::from(NO_ANSWER_PROGRAM))
    );
    assert_eq!(
        last_value(service.as_slice(), ASKPASS_REQUIRE_VARIABLE),
        Some(OsString::from(ASKPASS_REQUIRE_FORCE))
    );
    let typed = environment_with_overlay(
        inherited.as_slice(),
        invocation_overlay(inherited.as_slice(), Path::new("/usr/bin/git")).as_slice(),
    );
    assert_eq!(
        last_value(typed.as_slice(), SSH_ASKPASS_VARIABLE),
        Some(OsString::from(NO_ANSWER_PROGRAM)),
        "a command a person typed is given the same program"
    );
    assert_eq!(
        last_value(typed.as_slice(), ASKPASS_REQUIRE_VARIABLE),
        Some(OsString::from(ASKPASS_REQUIRE_FORCE)),
        "a command a person typed sends its questions there as well"
    );
}

/// What:
///  The child overlay itself holds no part of the no-prompt rule:
///  `invocation_overlay` adds the rule after it,
///  so a caller's `CLI_GIT_CHILD_SET_*` cannot reopen the prompt.
/// Why:
///  The whole rule is added once,
/// in `no_prompt_overlay`,
///  which `every_command_the_wrapper_forwards_never_prompts` pins;
///  this control keeps the base list free of it,
///  so the rule's last entry stays the one that wins.
#[test]
fn the_child_overlay_of_a_forwarded_command_holds_no_part_of_the_no_prompt_rule() {
    let overlay = child_environment_overlay(environment(&[]).as_slice(), Path::new("/usr/bin/git"));
    for (name, _value) in &overlay {
        assert_ne!(name, ASKPASS_VARIABLE);
        assert_ne!(name, TERMINAL_PROMPT_VARIABLE);
        assert_ne!(name, SSH_ASKPASS_VARIABLE);
        assert_ne!(name, ASKPASS_REQUIRE_VARIABLE);
    }
}

/// What:
///  The host's askpass settings do not survive the service overlay:
///  an inherited `GIT_ASKPASS`,
/// `GIT_TERMINAL_PROMPT`,
/// `SSH_ASKPASS` and `SSH_ASKPASS_REQUIRE` are all replaced.
/// Why:
///   The account's own program must not be the one a child of the wrapper asks with,
///  because the owner decided no command it runs or forwards asks a person,
///  and OpenSSH reads its two variables before it reads a terminal.
#[test]
fn the_service_overlay_replaces_every_inherited_prompt_setting() {
    let inherited = environment(&[
        ("GIT_ASKPASS", "/usr/bin/other"),
        ("GIT_TERMINAL_PROMPT", "1"),
        ("SSH_ASKPASS", "/usr/bin/ksshaskpass"),
        ("SSH_ASKPASS_REQUIRE", "prefer"),
    ]);
    let complete = environment_with_overlay(
        inherited.as_slice(),
        service_child_overlay(inherited.as_slice()).as_slice(),
    );
    assert_eq!(
        last_value(complete.as_slice(), "GIT_ASKPASS"),
        Some(OsString::new())
    );
    assert_eq!(
        last_value(complete.as_slice(), "GIT_TERMINAL_PROMPT"),
        Some(OsString::from("0"))
    );
    assert_eq!(
        last_value(complete.as_slice(), "SSH_ASKPASS"),
        Some(OsString::from(NO_ANSWER_PROGRAM))
    );
    assert_eq!(
        last_value(complete.as_slice(), "SSH_ASKPASS_REQUIRE"),
        Some(OsString::from(ASKPASS_REQUIRE_FORCE))
    );
}

/// What:
///  The overlay of every command the wrapper forwards carries the no-prompt rule,
///  whether or not the process has a controlling terminal.
/// Why:
///  The owner's answer of 2026-11-19T16:58:00-05:00 is that no command the wrapper runs or forwards asks a person for
///  a username or a password,
/// terminal or not;
///  that supersedes the earlier rule that a command a person typed keeps Git's own prompting,
///  so the controlling terminal no longer decides anything here.
///  The four variables are what keep a desktop password dialog from opening on a machine whose `SSH_ASKPASS` names one,
///  and what makes a passphrase-protected key that no agent holds fail at once,
///  at a terminal or without one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(invocationOverlay(env, git)).toContainEqual(['GIT_ASKPASS', '']);
/// expect(invocationOverlay(env, git)).toContainEqual(['SSH_ASKPASS', 'false']);
/// ```
#[test]
fn every_command_the_wrapper_forwards_never_prompts() {
    let inherited = environment(&[("HOME", control_home("someone", ""))]);
    let mut expected = child_environment_overlay(inherited.as_slice(), Path::new("/usr/bin/git"));
    expected.extend(never_prompt_overlay());
    expected.extend(ssh_no_answer_overlay());
    assert_eq!(
        invocation_overlay(inherited.as_slice(), Path::new("/usr/bin/git")),
        expected,
        "a command with a terminal at it is given the program that answers nothing as well"
    );
}

/// A variable a caller set for its own Git children cannot reopen the prompt of an unattended command:
/// the never-prompt pair comes after it.
#[test]
fn the_never_prompt_pair_wins_over_a_caller_set_child_variable() {
    let inherited = environment(&[(
        format!("{CHILD_SET_PREFIX}{ASKPASS_VARIABLE}").as_str(),
        "/usr/bin/ksshaskpass",
    )]);
    let overlay = invocation_overlay(inherited.as_slice(), Path::new("/usr/bin/git"));
    let askpass: Vec<&OsString> = overlay
        .iter()
        .filter(|(name, _value)| {
            return name == ASKPASS_VARIABLE;
        })
        .map(|(_name, value)| {
            return value;
        })
        .collect();
    assert_eq!(
        askpass.last(),
        Some(&&OsString::new()),
        "the last entry wins, as an environment block reads it: {askpass:?}"
    );
}

/// What:
///  The whole no-prompt rule is the pair Git and `git-lfs` read followed by the two variables OpenSSH reads,
///  in that order,
///  so one list is what every child of the wrapper gets.
/// Why:
///   The four variables are read by two programs,
///  and a list that carried only the pair left an `ssh://` endpoint asking a passphrase program
///  (the audit's reproduction counted two questions);
///  a list that carried only `SSH_ASKPASS_REQUIRE=never` left OpenSSH reading `/dev/tty` at a terminal
///  (the integration pass's pseudo-terminal probe printed the question).
///  One function owns the order,
/// so no start can carry half of the rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(noPromptOverlay()).toEqual([...neverPromptOverlay(), ...sshNoAnswerOverlay()])
/// ```
#[test]
fn the_no_prompt_rule_is_the_pair_and_opensshs_no_answer_program() {
    let mut expected: Vec<(OsString, OsString)> = never_prompt_overlay();
    expected.extend(ssh_no_answer_overlay());
    assert_eq!(no_prompt_overlay(), expected);
}
