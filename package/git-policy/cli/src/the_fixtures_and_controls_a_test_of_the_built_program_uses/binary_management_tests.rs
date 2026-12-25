//! What:
//!  `git monochromatic-git-policy-cli` controls through the built executable.
//! Why:
//!  The management namespace belongs to the wrapper:
//!  help and retired commands answer without Git,
//!  malformed scopes exit 2,
//!  and nothing in the namespace is ever handed to real Git.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(run(wrappedGit, ['monochromatic-git-policy-cli', '--help'])).toMatchObject({ status: 0, stdout: HELP });
//! ```

use super::support::{
    bounded,
    registered_transaction,
    wrapped,
};
use crate::support_fixture_directories::{
    fixture,
    remove,
};
/// Import the shared fixtures and bounded process helpers.
use crate::support_fixture_service::Fixture;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_running_a_command_and_reading_the_answer::repository;
use std::ffi::{
    OsStr,
    OsString,
};
use std::path::{
    Path,
    PathBuf,
};

/// The only configuration file the native wrapper reads.
const CONFIG_FILE_NAME: &str = "monochromatic-git-policy-cli.config.jsonc";

/// Run `git <arguments>` through the wrapper in a directory.
fn run(
    fixture: &Fixture,
    directory: &Path,
    arguments: &[&str],
) -> Observed {
    return observe(wrapped(fixture).current_dir(directory).args(arguments), b"");
}

/// Standard error as text for message assertions.
fn stderr_text(observed: &Observed) -> String {
    return String::from_utf8_lossy(&observed.stderr).into_owned();
}

/// Standard error without the doctor's filesystem section,
/// which depends on the host the controls run on.
fn before_filesystem_section(text: &str) -> &str {
    return text
        .split(git_policy_cli::the_doctor_report_of_your_setup::checking_that_your_setup_works::doctor_filesystem_the_lines_it_prints::SECTION_MARKER)
        .next()
        .unwrap_or("");
}

/// Standard output as text for message assertions.
fn stdout_text(observed: &Observed) -> String {
    return String::from_utf8_lossy(&observed.stdout).into_owned();
}

/// Help is printed on standard output with exit status 0,
///  even when PATH holds no Git at all.
#[test]
fn help_needs_neither_git_nor_a_repository() {
    let fixture: Fixture = fixture("management-help");
    let only_wrapper: OsString = fixture.root.join("bin").into_os_string();
    for arguments in [
        vec!["monochromatic-git-policy-cli", "--help"],
        vec!["-C", "/nonexistent", "monochromatic-git-policy-cli", "-h"],
    ] {
        let observed: Observed = observe(
            bounded(
                &fixture,
                fixture.root.join("bin/git").as_path(),
                only_wrapper.as_os_str(),
            )
            .args(arguments.as_slice()),
            b"",
        );
        assert_eq!(observed.code, Some(0), "{arguments:?}");
        assert_eq!(observed.stderr, Vec::<u8>::new(), "{arguments:?}");
        let help: String = stdout_text(&observed);
        assert!(
            help.starts_with("Usage: git monochromatic-git-policy-cli <command> [options]\n"),
            "{help}"
        );
        assert!(
            help.contains("  check    Check policies over an explicit scope.\n"),
            "{help}"
        );
        assert!(
            help.contains("  fix      Apply policy fixes over an explicit scope.\n"),
            "{help}"
        );
        assert!(
            help.contains("           1 when any other hook is found, 2 outside a repository.\n"),
            "{help}"
        );
    }
    remove(&fixture);
}

/// Malformed invocations exit 2 with their remedy on standard error and nothing on standard output.
#[test]
fn malformed_invocations_exit_two() {
    let fixture: Fixture = fixture("management-refusals");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    for (arguments, message) in [
        (
            vec!["monochromatic-git-policy-cli", "check"],
            "git monochromatic-git-policy-cli check requires exactly one scope: --all or non-empty pathspecs after --.\n",
        ),
        (
            vec![
                "monochromatic-git-policy-cli",
                "check",
                "--all",
                "--",
                "a.txt",
            ],
            "git monochromatic-git-policy-cli check requires exactly one scope: --all or non-empty pathspecs after --.\n",
        ),
        (
            vec!["monochromatic-git-policy-cli", "check", "a.txt"],
            "git monochromatic-git-policy-cli check pathspecs must follow --.\n",
        ),
        (
            vec!["monochromatic-git-policy-cli", "fix", "a.txt", "--all"],
            "git monochromatic-git-policy-cli fix pathspecs must follow --.\n",
        ),
    ] {
        assert_eq!(
            run(&fixture, repo.as_path(), arguments.as_slice()),
            Observed {
                code: Some(2),
                stdout: Vec::<u8>::new(),
                stderr: message.as_bytes().to_vec(),
            },
            "{arguments:?}"
        );
    }
    for arguments in [
        vec!["monochromatic-git-policy-cli"],
        vec!["monochromatic-git-policy-cli", "unknown"],
        vec!["monochromatic-git-policy-cli", "check", "--bogus", "--all"],
        vec!["monochromatic-git-policy-cli", "check", "--policy"],
        vec!["monochromatic-git-policy-cli", "--help", "extra"],
    ] {
        let observed: Observed = run(&fixture, repo.as_path(), arguments.as_slice());
        assert_eq!(observed.code, Some(2), "{arguments:?}");
        assert_eq!(observed.stdout, Vec::<u8>::new(), "{arguments:?}");
        assert!(
            stderr_text(&observed).starts_with(
                "Usage: git monochromatic-git-policy-cli check (--all | -- <pathspec>...) [--policy <id>]...\n"
            ),
            "{arguments:?}"
        );
    }
    remove(&fixture);
}

/// Retired trust commands explain the retirement,
///  exit 0,
///  and neither read nor write trust records.
#[test]
fn retired_trust_commands_explain_and_change_nothing() {
    let fixture: Fixture = fixture("management-retired");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    // A legacy executable configuration that would fail loudly if anything ran it.
    std::fs::write(repo.join("cli-git.config.mjs"), "process.exit(97);\n").expect("legacy");
    for (arguments, name) in [
        (vec!["monochromatic-git-policy-cli", "trust"], "trust"),
        (
            vec!["monochromatic-git-policy-cli", "trust", "--yes"],
            "trust",
        ),
        (vec!["monochromatic-git-policy-cli", "untrust"], "untrust"),
        (vec!["monochromatic-git-policy-cli", "status"], "status"),
    ] {
        let observed: Observed = run(&fixture, repo.as_path(), arguments.as_slice());
        assert_eq!(
            observed,
            Observed {
                code: Some(0),
                stdout: Vec::<u8>::new(),
                stderr: format!(
                    "git monochromatic-git-policy-cli {name} is retired. monochromatic-git-policy-cli now reads monochromatic-git-policy-cli.config.jsonc as \
                     data and runs no repository-supplied code, so there is no code execution to \
                     approve, revoke or report. Nothing was changed; existing trust records are \
                     left in place and are no longer read.\n"
                )
                .into_bytes(),
            },
            "{arguments:?}"
        );
    }
    let help: Observed = run(
        &fixture,
        repo.as_path(),
        &["monochromatic-git-policy-cli", "trust", "--help"],
    );
    assert_eq!(help.code, Some(0));
    assert_eq!(help.stderr, Vec::<u8>::new());
    assert!(stdout_text(&help).starts_with("git monochromatic-git-policy-cli trust is retired."));
    // The fixture home, where a trust registry would live, is still empty.
    assert_eq!(
        std::fs::read_dir(fixture.root.join("home"))
            .expect("fixture home")
            .count(),
        0
    );
    remove(&fixture);
}

/// The final-newline warning of a direct check about `file.txt`,
///  as event number `sequence`.
fn direct_warning(sequence: u64) -> String {
    return format!(
        "{{\"schemaVersion\":1,\"sequence\":{sequence},\"type\":\"finding\",\"trigger\":\"direct-check\",\"policyId\":\"final-newline\",\"severity\":\"warn\",\"code\":\"final-newline/noncanonical-final-newline\",\"message\":\"Non-empty text file must end with exactly one LF byte.\",\"path\":\"file.txt\",\"fix\":\"none\"}}\n"
    );
}

/// A direct command reports configuration problems as events on standard output,
///  runs the ported policies over the selected worktree files,
///  and refuses what it cannot do yet.
#[test]
fn direct_commands_validate_run_ported_policies_and_refuse_the_rest() {
    let fixture: Fixture = fixture("management-direct");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    let nested: PathBuf = repo.join("nested");
    std::fs::create_dir(&nested).expect("nested directory");
    std::fs::write(repo.join("file.txt"), b"no final newline").expect("file");
    // Well-formed, from another directory through the global prefix: the content policy
    // reads the selected worktree file and reports it on standard output.
    let repo_text: String = repo.to_string_lossy().into_owned();
    for arguments in [
        vec![
            "-C",
            repo_text.as_str(),
            "monochromatic-git-policy-cli",
            "check",
            "--all",
        ],
        vec![
            "-C",
            repo_text.as_str(),
            "monochromatic-git-policy-cli",
            "check",
            "--policy",
            "final-newline",
            "--",
            "file.txt",
        ],
    ] {
        assert_eq!(
            run(&fixture, fixture.root.as_path(), arguments.as_slice()),
            Observed {
                code: Some(0),
                stdout: direct_warning(0).into_bytes(),
                stderr: Vec::<u8>::new(),
            },
            "{arguments:?}"
        );
    }
    // A ported policy answers for real: clean at the top level, a finding on standard output below it.
    assert_eq!(
        run(
            &fixture,
            repo.as_path(),
            &[
                "monochromatic-git-policy-cli",
                "check",
                "--all",
                "--policy",
                "require-root"
            ]
        ),
        Observed {
            code: Some(0),
            stdout: Vec::<u8>::new(),
            stderr: Vec::<u8>::new(),
        }
    );
    let finding: String = format!(
        "{{\"schemaVersion\":1,\"sequence\":0,\"type\":\"finding\",\"trigger\":\"direct-check\",\"policyId\":\"require-root\",\"severity\":\"error\",\"code\":\"require-root/not-at-root\",\"message\":\"monochromatic-git-policy-cli: not at the root of the git repository. Repo root is {root} but effective cwd is {root}/nested. This rule exists because agents and humans frequently forget which directory they are in. Tip: cd to {root} or pass -C {root} before the subcommand.\",\"fix\":\"none\"}}\n",
        root = repo.display()
    );
    assert_eq!(
        run(
            &fixture,
            nested.as_path(),
            &[
                "monochromatic-git-policy-cli",
                "check",
                "--all",
                "--policy",
                "require-root"
            ]
        ),
        Observed {
            code: Some(1),
            stdout: finding.clone().into_bytes(),
            stderr: Vec::<u8>::new(),
        }
    );
    // The first error stops the pass; keep-going written before the namespace reaches the
    // content policy, which reports after the finding.
    assert_eq!(
        run(
            &fixture,
            nested.as_path(),
            &["monochromatic-git-policy-cli", "check", "--all"]
        ),
        Observed {
            code: Some(1),
            stdout: finding.clone().into_bytes(),
            stderr: Vec::<u8>::new(),
        }
    );
    assert_eq!(
        run(
            &fixture,
            nested.as_path(),
            &[
                "--cli-git-keep-going",
                "monochromatic-git-policy-cli",
                "check",
                "--all"
            ]
        ),
        Observed {
            code: Some(1),
            stdout: format!("{finding}{}", direct_warning(1)).into_bytes(),
            stderr: Vec::<u8>::new(),
        }
    );
    // An escape written before the namespace skips its policy.
    assert_eq!(
        run(
            &fixture,
            nested.as_path(),
            &[
                "--no-enforce-require-root",
                "monochromatic-git-policy-cli",
                "check",
                "--all",
                "--policy",
                "require-root"
            ]
        ),
        Observed {
            code: Some(0),
            stdout: Vec::<u8>::new(),
            stderr: Vec::<u8>::new(),
        }
    );
    // A direct fix has no command policy to run, so selecting one is refused rather than reported as clean.
    let refused: Observed = run(
        &fixture,
        repo.as_path(),
        &[
            "monochromatic-git-policy-cli",
            "fix",
            "--all",
            "--policy",
            "require-root",
        ],
    );
    let refusal: String = String::from_utf8_lossy(refused.stdout.as_slice()).into_owned();
    assert_eq!(
        (refused.code, refused.stderr.as_slice()),
        (Some(2), &b""[..]),
        "{refusal}"
    );
    assert!(
        refusal.contains("would check nothing and exit clean"),
        "{refusal}"
    );
    // The content policy corrects the worktree file and reports only the summary.
    let index_before: Vec<u8> = std::fs::read(repo.join(".git/index")).expect("index");
    assert_eq!(
        run(&fixture, repo.as_path(), &["monochromatic-git-policy-cli", "fix", "--all"]),
        Observed {
            code: Some(0),
            stdout: b"{\"schemaVersion\":1,\"sequence\":0,\"type\":\"fix-summary\",\"trigger\":\"direct-fix\",\"passes\":1,\"changedPaths\":[\"file.txt\"]}\n".to_vec(),
            stderr: Vec::<u8>::new(),
        }
    );
    assert_eq!(
        std::fs::read(repo.join("file.txt")).expect("fixed file"),
        b"no final newline\n"
    );
    assert_eq!(
        std::fs::read(repo.join(".git/index")).expect("index"),
        index_before,
        "a direct fix changes only the worktree"
    );
    std::fs::write(repo.join("file.txt"), b"no final newline").expect("file again");
    // An unknown selected policy: one config-invalid event on standard output.
    let unknown: Observed = run(
        &fixture,
        repo.as_path(),
        &[
            "monochromatic-git-policy-cli",
            "check",
            "--all",
            "--policy",
            "no-such-policy",
        ],
    );
    assert_eq!(unknown.code, Some(2));
    assert_eq!(unknown.stderr, Vec::<u8>::new());
    assert!(
        stdout_text(&unknown).starts_with(
            "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"engine-failure\",\"code\":\"config-invalid\",\"message\":\"Unknown policy ID: no-such-policy. Shipped policies: require-root, "
        ),
        "{}",
        stdout_text(&unknown)
    );
    assert_eq!(stdout_text(&unknown).matches('\n').count(), 1);
    // Invalid repository configuration: the same event shape, naming the file and key.
    let source: PathBuf = repo.join(CONFIG_FILE_NAME);
    std::fs::write(&source, r#"{ "plugins": {} }"#).expect("invalid config");
    let invalid: Observed = run(
        &fixture,
        repo.as_path(),
        &["monochromatic-git-policy-cli", "fix", "--all"],
    );
    assert_eq!(invalid.code, Some(2));
    assert_eq!(invalid.stderr, Vec::<u8>::new());
    assert!(
        stdout_text(&invalid).starts_with(
            format!(
                "{{\"schemaVersion\":1,\"sequence\":0,\"type\":\"engine-failure\",\"code\":\"config-invalid\",\"message\":\"{}: Configuration key plugins is retired",
                source.display()
            )
            .as_str()
        ),
        "{}",
        stdout_text(&invalid)
    );
    // A commit transaction an earlier release left does not stop a direct command.
    std::fs::write(&source, "{}").expect("valid config");
    let _registry: PathBuf = registered_transaction(repo.as_path());
    let beside_live: Observed = run(
        &fixture,
        repo.as_path(),
        &[
            "monochromatic-git-policy-cli",
            "check",
            "--all",
            "--policy",
            "require-root",
        ],
    );
    assert_eq!(
        beside_live.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&beside_live.stderr).into_owned()
    );
    assert!(
        !String::from_utf8_lossy(&beside_live.stderr)
            .into_owned()
            .contains("recovering or waiting for the commit transactions"),
        "{}",
        String::from_utf8_lossy(&beside_live.stderr).into_owned()
    );
    // Nothing a direct command did changed the file.
    assert_eq!(
        std::fs::read(repo.join("file.txt")).expect("file"),
        b"no final newline"
    );
    remove(&fixture);
}

/// The namespace word is only a command in the subcommand position;
///  elsewhere it is an ordinary argument.
#[test]
fn namespace_word_elsewhere_is_an_ordinary_argument() {
    let fixture: Fixture = fixture("management-word");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(
        repo.join("monochromatic-git-policy-cli"),
        b"a file named like the namespace\n",
    )
    .expect("file");
    // An inspection command naming the file is forwarded to Git unchanged.
    let listed: Observed = run(
        &fixture,
        repo.as_path(),
        &["ls-files", "--others", "--", "monochromatic-git-policy-cli"],
    );
    assert_eq!(
        listed,
        Observed {
            code: Some(0),
            stdout: b"monochromatic-git-policy-cli\n".to_vec(),
            stderr: Vec::<u8>::new(),
        }
    );
    // `git add monochromatic-git-policy-cli` is an `add`: its content is checked and Git stages the file.
    let add: Observed = run(
        &fixture,
        repo.as_path(),
        &["add", "monochromatic-git-policy-cli"],
    );
    assert_eq!(
        add,
        Observed {
            code: Some(0),
            stdout: Vec::<u8>::new(),
            stderr: Vec::<u8>::new(),
        }
    );
    let staged: Observed = run(
        &fixture,
        repo.as_path(),
        &["ls-files", "--", "monochromatic-git-policy-cli"],
    );
    assert_eq!(staged.stdout, b"monochromatic-git-policy-cli\n".to_vec());
    remove(&fixture);
}

/// `git monochromatic-git-policy-cli doctor` lists the traditional hooks of the default and the configured hooks directory,
/// one path per line,
/// and exits 1 when it finds any and 0 when it finds none;
/// samples are ignored.
#[test]
fn doctor_lists_traditional_hooks_and_exits_by_what_it_finds() {
    let fixture: Fixture = fixture("management-doctor");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        repo.join(".git/hooks/pre-commit.sample").as_path(),
        b"#!/bin/sh\n",
    );
    let clean: Observed = run(
        &fixture,
        repo.as_path(),
        &["monochromatic-git-policy-cli", "doctor", "--every-line"],
    );
    assert_eq!(clean.code, Some(0), "{}", stderr_text(&clean));
    assert_eq!(stdout_text(&clean), "");
    assert_eq!(
        before_filesystem_section(stderr_text(&clean).as_str()),
        git_policy_cli::the_doctor_report_of_your_setup::checking_that_your_setup_works::doctor_fsmonitor::render_fsmonitor(&[]),
        "only the fsmonitor line and the informational filesystem section may be on standard error"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        repo.join(".git/hooks/commit-msg").as_path(),
        b"#!/bin/sh\n",
    );
    std::fs::create_dir(repo.join("custom")).expect("custom hooks");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        repo.join("custom/pre-commit").as_path(),
        b"#!/bin/sh\n",
    );
    crate::support_running_a_command_and_reading_the_answer::git(
        &fixture,
        repo.as_path(),
        &["config", "core.hooksPath", "custom"],
    );
    let found: Observed = run(
        &fixture,
        repo.as_path(),
        &["monochromatic-git-policy-cli", "doctor", "--every-line"],
    );
    assert_eq!(found.code, Some(1), "{}", stderr_text(&found));
    assert_eq!(
        stdout_text(&found),
        format!(
            "{}\n{}\n",
            repo.join(".git/hooks/commit-msg").display(),
            repo.join("custom/pre-commit").display()
        )
    );
    assert!(
        stderr_text(&found).contains("never run through monochromatic-git-policy-cli"),
        "{}",
        stderr_text(&found)
    );
    let refused: Observed = run(
        &fixture,
        repo.as_path(),
        &["monochromatic-git-policy-cli", "doctor", "--all"],
    );
    assert_eq!(refused.code, Some(2), "{}", stderr_text(&refused));
    remove(&fixture);
}

/// What:
///  That each of the two ZFS route words is answered by its own command,
///  and that neither answers the namespace's usage text any more.
/// Why:
///  Before the round that added these words,
///  the binary printed the namespace's usage and exited `2` for each of them,
///  and that is the answer a control has to see gone.
///  Every word here is decided from the arguments alone,
///  so no control of this test reads a record or opens this machine's pool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(run(wrappedGit, ['monochromatic-git-policy-cli', 'cancel-worktree-removal']).stderr).toContain('no slot was named');
/// ```
#[test]
fn the_two_zfs_route_words_answer_their_own_commands() {
    let fixture: Fixture = fixture("management-zfs-words");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    // The namespace's usage refusal is one sentence for every unknown word, and it is the answer these words lost.
    let usage_prefix: &str =
        "Usage: git monochromatic-git-policy-cli check (--all | -- <pathspec>...)";
    let help: Observed = run(
        &fixture,
        repo.as_path(),
        &[
            "monochromatic-git-policy-cli",
            "cancel-worktree-removal",
            "--help",
        ],
    );
    assert_eq!(help.code, Some(0), "--help exits zero");
    assert_eq!(
        help.stderr,
        Vec::<u8>::new(),
        "--help writes nothing on standard error"
    );
    let usage: String = stdout_text(&help);
    assert!(
        usage.starts_with(
            "usage: git monochromatic-git-policy-cli cancel-worktree-removal <slot>\n"
        ),
        "--help prints the command's own usage: {usage}"
    );
    for (arguments, fragment) in [
        (
            vec!["monochromatic-git-policy-cli", "cancel-worktree-removal"],
            "no slot was named",
        ),
        (
            vec![
                "monochromatic-git-policy-cli",
                "cancel-worktree-removal",
                "one",
                "two",
            ],
            "two words were named",
        ),
        (
            vec![
                "monochromatic-git-policy-cli",
                "cancel-worktree-removal",
                "--force",
            ],
            "is an option, and this command takes none",
        ),
        (
            vec![
                "monochromatic-git-policy-cli",
                "settle-worktree-clone-record",
                "one",
            ],
            "--confirm-removal-of",
        ),
        (
            vec![
                "monochromatic-git-policy-cli",
                "settle-worktree-clone-record",
                "--help",
            ],
            "`--help` is no option of this command",
        ),
    ] {
        let observed: Observed = run(&fixture, repo.as_path(), arguments.as_slice());
        assert_eq!(observed.code, Some(2), "{arguments:?}");
        assert_eq!(observed.stdout, Vec::<u8>::new(), "{arguments:?}");
        let said: String = stderr_text(&observed);
        assert!(
            !said.starts_with(usage_prefix),
            "{arguments:?} answers the command's own sentence rather than the namespace's usage: {said}"
        );
        assert!(said.contains(fragment), "{arguments:?} answered: {said}");
    }
    remove(&fixture);
}
