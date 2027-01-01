//! What:
//!  The name-description policy through the built executable and real Git:
//!  a short form is refused and nothing is made,
//!  a descriptive name and a name that repeats a word both land,
//!  the two exempt names pass,
//!  a repository that does not list the policy gets no check,
//!  and a command that only reads a name is forwarded unchanged.
//! Why:
//!  The owner's answer of 2026-12-02 says the command "exits 1 with a finding naming `ccc`;
//!  the same command in a repository that does not list the policy runs",
//!  which is a promise about the program a caller runs and about what the repository holds afterwards.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(run(wrappedGit, ['worktree', 'add', '-b', 'feat/ccc-push', '../ok']).status).toBe(1);
//! ```

use crate::support_fixture_directories::{
    fixture,
    remove,
};
/// Import the shared fixtures and the bounded process helpers.
use crate::support_fixture_service::Fixture;
use crate::support_observation::Observed;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_direct,
    run_wrapped,
    silent_success,
    stderr_of,
};
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};

/// The only configuration file the native wrapper reads.
const CONFIG_FILE_NAME: &str = "monochromatic-git-policy-cli.config.jsonc";

/// The configuration that lists this policy at `error`,
/// which is how this repository lists it.
const LISTED_AT_ERROR: &str = r#"{ "policies": { "name-description": "error" } }"#;

/// The start of the finding line of this policy,
/// which the engine numbers from zero.
const FINDING_START: &str = "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"finding\",\"trigger\":\"pre-forward\",\"policyId\":\"name-description\",\"severity\":\"error\",\"code\":\"name-description/non-descriptive-name\"";

/// Write the configuration of one fixture repository.
fn list_the_policy(repo: &Path) {
    std::fs::write(repo.join(CONFIG_FILE_NAME), LISTED_AT_ERROR).expect("configuration");
}

/// Every local branch of a repository,
/// one name per line.
fn branches(
    fixture: &Fixture,
    repo: &Path,
) -> String {
    let output: std::process::Output = git(
        fixture,
        repo,
        &["for-each-ref", "--format=%(refname:short)", "refs/heads"],
    );
    return String::from_utf8_lossy(&output.stdout).into_owned();
}

/// The control the owner's answer gives an example of:
/// a short form is refused,
/// and nothing is made.
#[test]
fn a_short_worktree_and_branch_name_is_refused_and_makes_nothing() {
    let fixture: Fixture = fixture("name-description-short");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    list_the_policy(repo.as_path());
    let destination: PathBuf = fixture.root.join("feat-ccc-push-retries-on-timeout");
    // The path is a descriptive name of its own, so the refusal is about the branch.
    let observed: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "-b",
            "feat/ccc-push",
            destination.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    let stderr: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(1), "{stderr}");
    assert_eq!(observed.stdout, Vec::<u8>::new(), "{stderr}");
    assert!(stderr.starts_with(FINDING_START), "{stderr}");
    assert_eq!(stderr.matches('\n').count(), 1, "{stderr}");
    // The sentence names the name, says which test refused it in plain words, and shows one that passes.
    assert!(stderr.contains("`feat/ccc-push`"), "{stderr}");
    assert!(
        stderr.contains("what follows its namespace holds fewer than 3 words"),
        "{stderr}"
    );
    assert!(
        stderr.contains("`feat/parse-the-config-file-before-the-merge`"),
        "{stderr}"
    );
    // Nothing was made: no branch, no worktree and no directory.
    assert_eq!(branches(&fixture, repo.as_path()), "main\n");
    assert!(!destination.exists(), "the worktree directory stands");
    let listed: Observed = run_direct(&fixture, repo.as_path(), &["worktree", "list"]);
    assert_eq!(listed.code, Some(0));
    assert_eq!(
        String::from_utf8_lossy(&listed.stdout)
            .matches('\n')
            .count(),
        1,
        "a second worktree is registered"
    );
    remove(&fixture);
}

/// A name of the kind this repository writes lands,
/// and so does a long name that repeats a word.
#[test]
fn a_descriptive_name_and_a_repeating_name_both_land() {
    let fixture: Fixture = fixture("name-description-passes");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    list_the_policy(repo.as_path());
    for branch in [
        "feat/git-policy-cli-btrfs-worktree-add",
        "fix/a-fix-of-the-fix-of-the-parser",
    ] {
        let destination: PathBuf = fixture.root.join(branch.replace('/', "-"));
        let observed: Observed = run_wrapped(
            &fixture,
            repo.as_path(),
            &[
                "worktree",
                "add",
                "-b",
                branch,
                destination.to_str().expect("a UTF-8 fixture path"),
            ],
        );
        assert_eq!(observed.code, Some(0), "{branch}: {}", stderr_of(&observed));
        assert!(destination.join(".git").exists(), "{branch}: no worktree");
        assert!(
            branches(&fixture, repo.as_path()).contains(branch),
            "{branch}"
        );
    }
    remove(&fixture);
}

/// The two names the owner's answer exempts pass by name,
/// `main` and the release bot's branch.
#[test]
fn the_two_exempt_names_pass() {
    let fixture: Fixture = fixture("name-description-exempt");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    list_the_policy(repo.as_path());
    // The exemption names the branch `changeset-release/main`; a folder named after it is another name,
    // so this worktree's own last part is a name that passes on its own.
    let destination: PathBuf = fixture.root.join("the-release-branch-of-the-bot");
    let observed: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "-b",
            "changeset-release/main",
            destination.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    assert_eq!(observed.code, Some(0), "{}", stderr_of(&observed));
    assert!(branches(&fixture, repo.as_path()).contains("changeset-release/main"));
    // `main` is there already and is never judged as a name a command makes; a switch to it is forwarded.
    assert_eq!(
        run_wrapped(&fixture, repo.as_path(), &["switch", "--quiet", "main"]),
        silent_success()
    );
    remove(&fixture);
}

/// The policy is off unless a repository lists it:
/// the same command runs where the file does not name it.
#[test]
fn the_policy_is_off_unless_a_repository_lists_it() {
    let fixture: Fixture = fixture("name-description-unlisted");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    let destination: PathBuf = fixture.root.join("feat-ccc-push-retries-on-timeout");
    let arguments: [&str; 5] = [
        "worktree",
        "add",
        "-b",
        "feat/ccc-push",
        destination.to_str().expect("a UTF-8 fixture path"),
    ];
    // No configuration file at all.
    let unlisted: Observed = run_wrapped(&fixture, repo.as_path(), &arguments);
    assert_eq!(unlisted.code, Some(0), "{}", stderr_of(&unlisted));
    assert!(branches(&fixture, repo.as_path()).contains("feat/ccc-push"));
    std::fs::remove_dir_all(destination.as_path()).expect("remove the worktree directory");
    let _ = git(&fixture, repo.as_path(), &["worktree", "prune"]);
    let _ = git(&fixture, repo.as_path(), &["branch", "-D", "feat/ccc-push"]);
    // The wrapper flag skips the check for one invocation even where the file lists it at error.
    list_the_policy(repo.as_path());
    let escaped: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--no-enforce-name-description",
            "-b",
            "feat/ccc-push",
            destination.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    assert_eq!(escaped.code, Some(0), "{}", stderr_of(&escaped));
    assert!(branches(&fixture, repo.as_path()).contains("feat/ccc-push"));
    remove(&fixture);
}

/// A command that only reads a name is forwarded unchanged,
/// and a name that already exists is not judged.
#[test]
fn a_read_command_is_forwarded_unchanged() {
    let fixture: Fixture = fixture("name-description-reads");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    list_the_policy(repo.as_path());
    git(&fixture, repo.as_path(), &["branch", "feat/ccc-push"]);
    for arguments in [
        vec!["branch", "--list"],
        vec!["worktree", "list"],
        vec!["log", "--oneline"],
        vec!["rev-parse", "HEAD"],
    ] {
        assert_eq!(
            run_wrapped(&fixture, repo.as_path(), arguments.as_slice()),
            run_direct(&fixture, repo.as_path(), arguments.as_slice()),
            "{arguments:?}"
        );
    }
    // The branch that already exists is switched to, never judged.
    assert_eq!(
        run_wrapped(
            &fixture,
            repo.as_path(),
            &["switch", "--quiet", "feat/ccc-push"]
        ),
        silent_success()
    );
    remove(&fixture);
}
