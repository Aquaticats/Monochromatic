//! What:
//!  The ignored-state copy for every form of `git worktree add` that Git itself accepts,
//! through the built executable:
//!  abbreviated long options,
//! `--git-dir` and `--work-tree`,
//! a destination whose parent Git has to create;
//! and no copy,
//! with Git's own error kept,
//! for each form Git rejects.
//! Why:
//!  The owner decided on 2026-11-03 to keep the lock-free copy and read more forms,
//! so that fewer adds skip the copy.
//! The wrapper resolves an abbreviation exactly as Git's `parse_long_opt` does (`parse-options.c` of Git 2.56.0):
//! an exact name wins,
//! a unique prefix is the option,
//! an ambiguous prefix is Git's error,
//! and `--no-` forms negate.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(run(wrappedGit, ['worktree', 'add', '--det', '../one']).stderr).toMatch(/^monochromatic-git-policy-cli: copied /);
//! ```

use super::support::stub_manual_viewer;
use super::worktree_copy::{
    needle,
    repository_with_rules,
};
use crate::support_fixture_directories::{
    fixture,
    remove,
};
use crate::support_fixture_service::Fixture;
use crate::support_observation::Observed;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    run_wrapped,
    stderr_of,
};
#[cfg(target_os = "linux")]
use git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_publication::CleanupFolder;
#[cfg(target_os = "linux")]
use git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_words::{
    ORIGIN_SNAPSHOT_NONCE_DIGITS,
    ORIGIN_SNAPSHOT_PREFIX,
};
use std::path::PathBuf;

/// Where the generated rules file lives,
/// as the repository's configuration names it.
const RULES_FILE: &str = ".cache/forbidden-strings.rules.txt";

/// The text the copy line of a successful add starts with.
const COPIED: &str = "monochromatic-git-policy-cli: copied ";

/// The words of the line the wrapper writes when an add takes longer than it takes on an idle drive.
const STILL_RUNNING: &str = " is still running after ";

/// Git's status for a usage error.
const USAGE_ERROR_STATUS: i32 = 129;

/// The first line of what the wrapper wrote that reports no wait,
/// or nothing when every line does.
/// Why:
///  On a busy drive the wrapper says that the add is still running before it writes its copy line,
///  and these controls are about what else stands there.
fn first_line_that_reports_no_wait(written: &str) -> &str {
    for line in written.lines() {
        if !line.contains(STILL_RUNNING) {
            return line;
        }
    }
    return "";
}

/// An add that succeeded and copied the rules file into the worktree at `destination` (relative to the fixture root).
fn assert_copied(
    fixture: &Fixture,
    observed: &Observed,
    destination: &str,
) {
    assert_eq!(observed.code, Some(0), "{}", stderr_of(observed));
    assert!(
        first_line_that_reports_no_wait(stderr_of(observed).as_str()).starts_with(COPIED),
        "{}",
        stderr_of(observed)
    );
    assert_eq!(
        std::fs::read(fixture.root.join(destination).join(RULES_FILE)).expect("copied rules"),
        format!("{}\n", needle()).into_bytes(),
        "{destination}"
    );
}

/// An add Git rejected:
/// its own error,
/// no worktree,
/// no copy line.
fn assert_rejected(
    fixture: &Fixture,
    observed: &Observed,
    destination: &str,
) {
    assert_ne!(observed.code, Some(0), "{}", stderr_of(observed));
    assert!(
        !stderr_of(observed).contains(COPIED),
        "{}",
        stderr_of(observed)
    );
    assert!(
        !stderr_of(observed).contains("does not read"),
        "Git's error stands alone: {}",
        stderr_of(observed)
    );
    assert!(
        !fixture.root.join(destination).exists(),
        "{destination} must not exist"
    );
}

/// Abbreviations Git accepts,
/// with the value of an abbreviated valued option in the next token or after `=`,
/// and the negated abbreviation,
/// are copied into like the full spelling.
#[test]
fn an_abbreviated_long_option_gets_the_copy() {
    let fixture: Fixture = fixture("forms-abbreviated");
    let repo: PathBuf = repository_with_rules(&fixture, true);
    for (arguments, destination) in [
        (vec!["worktree", "add", "--quiet", "--det", "../one"], "one"),
        (
            vec![
                "worktree", "add", "--quiet", "--lock", "--reas", "why", "../two",
            ],
            "two",
        ),
        (
            vec![
                "worktree",
                "add",
                "--quiet",
                "--lock",
                "--reas=why",
                "../three",
            ],
            "three",
        ),
        (
            vec!["worktree", "add", "--quiet", "--no-che", "../four"],
            "four",
        ),
        (vec!["worktree", "add", "--qu", "--rel", "../five"], "five"),
        (
            vec!["worktree", "add", "--quiet", "--orp", "-b", "six", "../six"],
            "six",
        ),
    ] {
        let observed: Observed = run_wrapped(&fixture, repo.as_path(), arguments.as_slice());
        assert_copied(&fixture, &observed, destination);
    }
    remove(&fixture);
}

/// What:
///  Git's successful help response must not report a missed copy or prepare a worktree.
/// Why:
///  The absence of a destination is expected for help.
///  Git can reach the help option inside a bundle or after an operand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(run(wrappedGit, ['worktree', 'add', '-h']).stderr).toBe('');
/// ```
#[test]
fn worktree_add_help_keeps_gits_output_without_a_copy_notice() {
    let fixture = fixture("worktree-add-help");
    stub_manual_viewer(&fixture);
    let repo = repository_with_rules(&fixture, true);
    for arguments in [
        vec!["worktree", "-h", "add"],
        vec!["worktree", "--help", "add"],
        vec!["worktree", "--help-all", "add"],
        vec!["worktree", "-hh", "add"],
        vec!["worktree", "add", "-h"],
        vec!["worktree", "add", "--help"],
        vec!["worktree", "add", "--help-all"],
        vec!["worktree", "add", "-qh"],
        vec!["worktree", "add", "../never-created", "--help"],
        vec!["-c", "alias.wta=worktree add", "wta", "-h"],
    ] {
        let observed = run_wrapped(&fixture, repo.as_path(), arguments.as_slice());
        assert_eq!(
            observed.code,
            Some(0),
            "{arguments:?} {}",
            stderr_of(&observed)
        );
        assert!(!observed.stdout.is_empty(), "{arguments:?}");
        assert!(
            observed.stderr.is_empty(),
            "{arguments:?} {}",
            stderr_of(&observed)
        );
        assert!(!fixture.root.join("never-created").exists());
    }
    remove(&fixture);
}

/// What:
///  Keep copying when the help spelling is an option value or a literal destination.
/// Why:
///  Searching the whole argument list for a help word loses a real worktree copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(copyFor(['--detach', '--', '--help'])).toContain(rulesFile);
/// ```
#[test]
fn worktree_add_help_as_a_value_or_after_the_separator_still_copies() {
    let fixture = fixture("worktree-add-help-value");
    stub_manual_viewer(&fixture);
    let repo = repository_with_rules(&fixture, true);
    let reason = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            "--lock",
            "--reason",
            "--help",
            "../locked",
        ],
    );
    assert_copied(&fixture, &reason, "locked");
    let literal = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "--detach", "--", "--help"],
    );
    assert_eq!(literal.code, Some(0), "{}", stderr_of(&literal));
    assert!(
        stderr_of(&literal).starts_with(COPIED),
        "{}",
        stderr_of(&literal)
    );
    assert_eq!(
        std::fs::read(repo.join("--help").join(RULES_FILE)).expect("copied rules"),
        format!("{}\n", needle()).into_bytes(),
    );
    remove(&fixture);
}

/// An exact name wins over longer names it is a prefix of,
/// and a `--no-` form of an abbreviation negates it.
#[test]
fn an_exact_name_wins_and_a_negated_abbreviation_negates() {
    let fixture: Fixture = fixture("forms-exact");
    let repo: PathBuf = repository_with_rules(&fixture, true);
    // `--lock` is a prefix of nothing else here, `--quiet` is exact; `--no-lo` negates the abbreviated `--lock`.
    let observed: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "--lock", "--no-lo", "../one"],
    );
    assert_copied(&fixture, &observed, "one");
    remove(&fixture);
}

/// A prefix that fits two options is Git's error:
/// the wrapper does not guess,
/// adds nothing and copies nothing.
#[test]
fn an_ambiguous_prefix_is_gits_error_and_gets_no_copy() {
    let fixture: Fixture = fixture("forms-ambiguous");
    let repo: PathBuf = repository_with_rules(&fixture, true);
    for (arguments, destination) in [
        (vec!["worktree", "add", "--quiet", "--re", "../one"], "one"),
        (vec!["worktree", "add", "--quiet", "--n", "../two"], "two"),
        (
            vec!["worktree", "add", "--quiet", "--no-", "../three"],
            "three",
        ),
    ] {
        let observed: Observed = run_wrapped(&fixture, repo.as_path(), arguments.as_slice());
        assert_rejected(&fixture, &observed, destination);
        assert!(
            stderr_of(&observed).contains("ambiguous option")
                || observed.code == Some(USAGE_ERROR_STATUS),
            "{}",
            stderr_of(&observed)
        );
    }
    remove(&fixture);
}

/// Forms Git rejects for another reason keep Git's own error:
/// a value on a flag,
/// a double negation,
/// an unknown option,
/// and an option between `worktree` and `add`.
#[test]
fn forms_git_rejects_keep_gits_error_and_get_no_copy() {
    let fixture: Fixture = fixture("forms-rejected");
    let repo: PathBuf = repository_with_rules(&fixture, true);
    for (arguments, destination) in [
        (
            vec!["worktree", "add", "--quiet", "--detach=yes", "../one"],
            "one",
        ),
        (
            vec!["worktree", "add", "--quiet", "--no-no-checkout", "../two"],
            "two",
        ),
        (
            vec!["worktree", "add", "--quiet", "--nonsense", "../three"],
            "three",
        ),
        (vec!["worktree", "--quiet", "add", "../four"], "four"),
        (
            vec!["worktree", "add", "--quiet", "--reason", "../five"],
            "five",
        ),
    ] {
        let observed: Observed = run_wrapped(&fixture, repo.as_path(), arguments.as_slice());
        assert_rejected(&fixture, &observed, destination);
    }
    remove(&fixture);
}

/// `--git-dir` and `--work-tree` do not move a relative destination:
/// it lies against the working directory,
/// as Git resolves it,
/// from outside the work tree and from inside it,
/// in the attached and the separate spelling.
#[test]
fn git_dir_and_work_tree_globals_get_the_copy() {
    let fixture: Fixture = fixture("forms-git-dir");
    let repo: PathBuf = repository_with_rules(&fixture, true);
    let common: String = repo.join(".git").to_string_lossy().into_owned();
    let work_tree: String = repo.to_string_lossy().into_owned();
    let git_dir_option: String = format!("--git-dir={common}");
    let work_tree_option: String = format!("--work-tree={work_tree}");
    let outside: Observed = run_wrapped(
        &fixture,
        fixture.root.as_path(),
        &[
            git_dir_option.as_str(),
            work_tree_option.as_str(),
            "worktree",
            "add",
            "--quiet",
            "-b",
            "one",
            "one",
        ],
    );
    assert_copied(&fixture, &outside, "one");
    let separate: Observed = run_wrapped(
        &fixture,
        fixture.root.as_path(),
        &[
            "--git-dir",
            common.as_str(),
            "--work-tree",
            work_tree.as_str(),
            "worktree",
            "add",
            "--quiet",
            "-b",
            "two",
            "two",
        ],
    );
    assert_copied(&fixture, &separate, "two");
    let inside: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            git_dir_option.as_str(),
            work_tree_option.as_str(),
            "worktree",
            "add",
            "--quiet",
            "-b",
            "three",
            "../three",
        ],
    );
    assert_copied(&fixture, &inside, "three");
    remove(&fixture);
}

/// A form the ladder does not serve
/// (`-f` is not one of the words the add plan reads),
/// whose branch Git refuses:
/// the wrapper makes the destination before real Git runs,
/// so it must take it away again,
/// because a Git command run in an empty folder inside a repository acts on the enclosing checkout.
#[test]
fn a_refused_add_in_a_form_the_ladder_does_not_serve_leaves_no_destination() {
    let fixture: Fixture = fixture("forms-refused-leftover");
    let repo: PathBuf = repository_with_rules(&fixture, true);
    // The repository's own branch, so `-b main` is the branch Git refuses.
    let observed: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--force", "-b", "main", "../taken"],
    );
    assert_rejected(&fixture, &observed, "taken");
    assert!(
        stderr_of(&observed).contains("a branch named 'main' already exists"),
        "Git's own refusal stands alone: {}",
        stderr_of(&observed)
    );
    remove(&fixture);
}

/// A destination whose parent directories do not exist yet is the destination Git creates them for.
#[test]
fn a_destination_below_missing_directories_gets_the_copy() {
    let fixture: Fixture = fixture("forms-missing-parents");
    let repo: PathBuf = repository_with_rules(&fixture, true);
    let observed: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "deep",
            ".claude/worktrees/deep",
        ],
    );
    assert_eq!(observed.code, Some(0), "{}", stderr_of(&observed));
    assert!(
        stderr_of(&observed).starts_with(COPIED),
        "{}",
        stderr_of(&observed)
    );
    assert!(
        repo.join(".claude/worktrees/deep")
            .join(RULES_FILE)
            .exists()
    );
    remove(&fixture);
}

/// What:
///  A truncated record must survive each command that reads it.
///  The refusal belongs on standard error and must never pollute the porcelain listing.
/// Why:
///  The existing tests exercised the cleanup in isolation.
///  A successful command could still bypass it and leave a snapshot indefinitely.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(wrappedList.stdout).toEqual(gitList.stdout);
/// for (const run of worktreeCommands) expect(run.stderr).toContain(recordName);
/// ```
#[cfg(target_os = "linux")]
#[test]
fn worktree_commands_name_and_keep_an_unreadable_origin_record() {
    let fixture = fixture("worktree-commands-and-origin-record");
    stub_manual_viewer(&fixture);
    let repo = repository_with_rules(&fixture, true);
    let common: PathBuf = repo.join(".git");
    let folder = CleanupFolder::open_or_create(common.as_path()).expect("private cleanup folder");
    let name: String = format!(
        "{ORIGIN_SNAPSHOT_PREFIX}{}",
        "a".repeat(ORIGIN_SNAPSHOT_NONCE_DIGITS)
    );
    let record: PathBuf = folder.path().join(&name);
    let truncated = b"# incomplete origin";
    std::fs::write(&record, truncated).expect("simulate an interrupted write");

    // The report is read-only even with a malformed entry, and gives no command that could destroy a snapshot.
    let report = run_wrapped(
        &fixture,
        repo.as_path(),
        &["monochromatic-git-policy-cli", "doctor", "--every-line"],
    );
    let explanation = stderr_of(&report);
    assert_eq!(report.code, Some(0), "{explanation}");
    assert!(
        explanation.lines().any(|line| {
            return line.contains("origin cleanup")
                && line.contains(name.as_str())
                && !line.contains("zfs destroy");
        }),
        "{explanation}"
    );
    assert_eq!(
        std::fs::read(&record).expect("doctor kept the record"),
        truncated
    );
    let listing = ["worktree", "list", "--porcelain", "-z"];
    let original = git(&fixture, repo.as_path(), &listing);
    let mut missed: Vec<Vec<&str>> = Vec::new();
    for arguments in [
        listing.to_vec(),
        vec!["-c", "alias.wl=worktree list", "wl", "--porcelain", "-z"],
        vec!["worktree", "prune"],
        vec!["worktree", "repair"],
        vec!["worktree", "add", "--detach", "../pending-origin", "HEAD"],
        vec!["worktree", "remove", "../pending-origin"],
    ] {
        let observed: Observed = run_wrapped(&fixture, repo.as_path(), arguments.as_slice());
        let stderr = stderr_of(&observed);
        assert_eq!(observed.code, Some(0), "{arguments:?}: {stderr}");
        if arguments.ends_with(&["--porcelain", "-z"]) {
            assert_eq!(observed.stdout, original.stdout, "{arguments:?}");
        }
        if !stderr.contains(name.as_str()) {
            missed.push(arguments);
        }
        assert_eq!(std::fs::read(&record).expect("kept the record"), truncated);
    }
    for arguments in [
        vec!["status", "--porcelain"],
        vec!["worktree", "prune", "--dry-run"],
        vec!["worktree", "prune", "-nv"],
        vec!["worktree", "list", "--help"],
        vec!["worktree", "-h", "add"],
        vec!["worktree", "add", "-qh"],
        vec!["worktree", "add", "../never-created", "--help"],
        vec!["worktree", "list", "--no-such-option"],
    ] {
        let observed = run_wrapped(&fixture, repo.as_path(), arguments.as_slice());
        assert!(
            !stderr_of(&observed).contains(name.as_str()),
            "{arguments:?}"
        );
        assert_eq!(std::fs::read(&record).expect("kept the record"), truncated);
    }
    remove(&fixture);
    assert!(missed.is_empty(), "did not report the record: {missed:?}");
}
