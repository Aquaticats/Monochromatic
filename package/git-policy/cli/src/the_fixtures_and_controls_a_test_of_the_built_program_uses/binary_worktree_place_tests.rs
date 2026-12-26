//! What:
//!  The worktree-place policy through the built executable and real Git:
//!  a plain add,
//!  a branch add,
//!  `-C`,
//!  a path through a link,
//!  and `move` outside the place are refused and make nothing,
//!  an add and a move under the place land,
//!  `--no-enforce-worktree-place` skips the refusal for one command,
//!  and a repository that does not list the policy refuses nothing.
//! Why:
//!  The owner's answer of 2026-11-30 makes this an ordinary policy with a JSONL finding and exit status 1,
//!  and the refusal's accepted command is a promise about the program a caller runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(runWrapped(repo, ['worktree', 'add', '/outside/topic']).status).toBe(1);
//! ```

use crate::support_fixture_directories::{
    fixture,
    remove,
};
use crate::support_fixture_service::Fixture;
use crate::support_observation::Observed;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_direct,
    run_wrapped,
    stderr_of,
};
use std::ffi::OsStr;
use std::os::unix::fs::symlink;
use std::path::{
    Path,
    PathBuf,
};

/// The only configuration file the native wrapper reads.
const CONFIG_FILE_NAME: &str = "monochromatic-git-policy-cli.config.jsonc";

/// The configuration that lists the policy at `error`.
const LISTED_AT_ERROR: &str =
    r#"{ "policies": { "worktree-place": ["error", { "place": ".claude/worktrees" }] } }"#;

/// The start of this policy's finding line.
const FINDING_START: &str = "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"finding\",\"trigger\":\"pre-forward\",\"policyId\":\"worktree-place\",\"severity\":\"error\",\"code\":\"worktree-place/outside-the-place\"";

/// Write the listing configuration of one fixture repository.
fn list_the_policy(repo: &Path) {
    std::fs::write(repo.join(CONFIG_FILE_NAME), LISTED_AT_ERROR).expect("configuration");
}

/// The worktree registrations of a repository,
/// one path per line after the main checkout.
fn worktrees(
    fixture: &Fixture,
    repo: &Path,
) -> Vec<String> {
    let output: std::process::Output = git(fixture, repo, &["worktree", "list", "--porcelain"]);
    return String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            return line.strip_prefix("worktree ").map(String::from);
        })
        .collect();
}

/// An add outside the place is refused with a finding,
/// and no branch,
/// worktree directory or registration is made.
#[test]
fn an_add_outside_the_place_is_refused_and_makes_nothing() {
    let fixture: Fixture = fixture("worktree-place-outside");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    list_the_policy(repo.as_path());
    let place: PathBuf = repo.join(".claude/worktrees");
    let outside: PathBuf = fixture.root.join("outside/topic");
    let observed: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "-b",
            "topic",
            outside.to_str().expect("path"),
        ],
    );
    let stderr: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(1), "{stderr}");
    assert_eq!(observed.stdout, Vec::<u8>::new(), "{stderr}");
    assert!(stderr.starts_with(FINDING_START), "{stderr}");
    assert_eq!(stderr.matches('\n').count(), 1, "{stderr}");
    assert!(
        stderr.contains(outside.display().to_string().as_str()),
        "{stderr}"
    );
    assert!(
        stderr.contains(place.display().to_string().as_str()),
        "{stderr}"
    );
    assert!(
        stderr.contains(
            format!(
                "git worktree add -b topic {}",
                place.join("topic").display()
            )
            .as_str()
        ),
        "the accepted command: {stderr}"
    );
    assert!(stderr.contains("--no-enforce-worktree-place"), "{stderr}");
    assert!(!outside.exists(), "the refused folder exists");
    assert_eq!(
        worktrees(&fixture, repo.as_path()).len(),
        1,
        "a worktree is registered"
    );
    let branches: std::process::Output = git(
        &fixture,
        repo.as_path(),
        &["for-each-ref", "--format=%(refname:short)", "refs/heads"],
    );
    assert_eq!(String::from_utf8_lossy(&branches.stdout), "main\n");
    remove(&fixture);
}

/// Every add form through the wrapper is refused outside the place:
/// with `-b`,
/// with `-B`,
/// with `-f`,
/// with `-C`,
/// and with a path through a symbolic link.
#[test]
fn every_add_form_through_the_wrapper_is_refused_outside() {
    let fixture: Fixture = fixture("worktree-place-forms");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    list_the_policy(repo.as_path());
    let outside: PathBuf = fixture.root.join("outside");
    std::fs::create_dir(&outside).expect("outside folder");
    symlink(outside.as_path(), repo.join("to-outside")).expect("link outside");
    let outside_text: String = outside.to_str().expect("path").to_owned();
    for arguments in [
        vec!["worktree", "add", outside_text.as_str()],
        vec!["worktree", "add", "-b", "topic", outside_text.as_str()],
        vec!["worktree", "add", "-B", "topic-2", outside_text.as_str()],
        vec![
            "worktree",
            "add",
            "-f",
            "-b",
            "topic-3",
            outside_text.as_str(),
        ],
        vec![
            "-C",
            repo.to_str().expect("path"),
            "worktree",
            "add",
            "../outside/topic",
        ],
        vec!["worktree", "add", "to-outside/topic"],
        vec![
            "worktree",
            "add",
            "--no-worktree-copy",
            outside_text.as_str(),
        ],
    ] {
        let observed: Observed = run_wrapped(&fixture, repo.as_path(), arguments.as_slice());
        let stderr: String = stderr_of(&observed);
        assert_eq!(observed.code, Some(1), "{arguments:?}: {stderr}");
        assert!(stderr.starts_with(FINDING_START), "{arguments:?}: {stderr}");
        assert!(
            !outside.join("topic").exists(),
            "{arguments:?}: a worktree exists"
        );
    }
    assert_eq!(worktrees(&fixture, repo.as_path()).len(), 1);
    remove(&fixture);
}

/// An add under the place lands,
/// and the escape hatch skips the check for one command,
/// including `--no-worktree-copy`.
#[test]
fn an_add_under_the_place_and_the_escape_hatch_land() {
    let fixture: Fixture = fixture("worktree-place-inside");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    list_the_policy(repo.as_path());
    let place: PathBuf = repo.join(".claude/worktrees");
    let inside: PathBuf = place.join("topic-a");
    let observed: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "-b",
            "topic-a",
            inside.to_str().expect("path"),
        ],
    );
    assert_eq!(observed.code, Some(0), "{}", stderr_of(&observed));
    assert!(inside.join(".git").exists(), "the worktree is not there");
    let outside: PathBuf = fixture.root.join("outside/topic-b");
    let escaped: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--no-enforce-worktree-place",
            "--no-worktree-copy",
            "-b",
            "topic-b",
            outside.to_str().expect("path"),
        ],
    );
    assert_eq!(escaped.code, Some(0), "{}", stderr_of(&escaped));
    assert!(
        outside.join(".git").exists(),
        "the escaped worktree is not there"
    );
    remove(&fixture);
}

/// An add typed inside a linked worktree is refused when its destination lies inside that linked worktree,
/// its finding names the place and the accepted command,
/// and the escape flag lets the same add land.
#[test]
fn an_add_inside_a_linked_worktree_is_refused_and_the_escape_flag_lands() {
    let fixture: Fixture = fixture("worktree-place-inside-linked");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    let place: PathBuf = repo.join(".claude/worktrees");
    std::fs::create_dir_all(place.as_path()).expect("the place folder");
    let linked: PathBuf = place.join("linked");
    git(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "linked",
            linked.to_str().expect("path"),
        ],
    );
    list_the_policy(linked.as_path());
    let destination: PathBuf = linked.join(".claude/worktrees/nested");
    let refused: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &[
            "worktree",
            "add",
            "-b",
            "nested",
            destination.to_str().expect("path"),
        ],
    );
    let stderr: String = stderr_of(&refused);
    assert_eq!(refused.code, Some(1), "{stderr}");
    assert!(
        stderr.contains("worktree-place/inside-a-linked-worktree"),
        "{stderr}"
    );
    assert!(stderr.contains("worktrees belong under"), "{stderr}");
    assert!(stderr.contains("git worktree add"), "{stderr}");
    assert!(stderr.contains("--no-enforce-worktree-place"), "{stderr}");
    assert!(!destination.exists(), "the refused destination exists");
    assert_eq!(
        worktrees(&fixture, repo.as_path()).len(),
        2,
        "the refused add made a registration"
    );
    let escaped: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &[
            "worktree",
            "add",
            "--no-enforce-worktree-place",
            "--no-worktree-copy",
            "-b",
            "nested",
            destination.to_str().expect("path"),
        ],
    );
    let escaped_stderr: String = stderr_of(&escaped);
    assert_eq!(escaped.code, Some(0), "{escaped_stderr}");
    assert!(
        destination.join(".git").exists(),
        "the escaped worktree is not there: {escaped_stderr}"
    );
    remove(&fixture);
}

/// A repository that does not list the policy refuses nothing,
/// and a move to a destination outside the place is refused while one under the place lands.
#[test]
fn an_unlisted_repository_and_a_move_are_judged() {
    let fixture: Fixture = fixture("worktree-place-unlisted-move");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    let unlisted_outside: PathBuf = fixture.root.join("unlisted/topic");
    let unlisted: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "add", unlisted_outside.to_str().expect("path")],
    );
    assert_eq!(unlisted.code, Some(0), "{}", stderr_of(&unlisted));
    assert!(unlisted_outside.join(".git").exists());
    list_the_policy(repo.as_path());
    let outside: PathBuf = fixture.root.join("outside/topic");
    let moved: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "move",
            unlisted_outside.to_str().expect("path"),
            outside.to_str().expect("path"),
        ],
    );
    let stderr: String = stderr_of(&moved);
    assert_eq!(moved.code, Some(1), "{stderr}");
    assert!(stderr.starts_with(FINDING_START), "{stderr}");
    assert!(stderr.contains("Nothing was moved"), "{stderr}");
    assert!(!outside.exists(), "the refused destination exists");
    let inside: PathBuf = repo.join(".claude/worktrees/topic");
    std::fs::create_dir_all(inside.parent().expect("place")).expect("place folder");
    let landed: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "move",
            unlisted_outside.to_str().expect("path"),
            inside.to_str().expect("path"),
        ],
    );
    assert_eq!(landed.code, Some(0), "{}", stderr_of(&landed));
    assert!(inside.join(".git").exists());
    // A read-only command is forwarded unchanged.
    for arguments in [vec!["worktree", "list"], vec!["status", "--porcelain=v1"]] {
        assert_eq!(
            run_wrapped(&fixture, repo.as_path(), arguments.as_slice()),
            run_direct(&fixture, repo.as_path(), arguments.as_slice()),
            "{arguments:?}"
        );
    }
    remove(&fixture);
}

/// A registered worktree outside the place is named by `doctor`,
/// its exit status stays 0,
/// and the worktree is left where it is.
#[test]
fn the_doctor_names_an_existing_worktree_outside_the_place_and_moves_nothing() {
    let fixture: Fixture = fixture("worktree-place-doctor");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    let outside_parent: PathBuf = fixture.root.join("outside");
    std::fs::create_dir(outside_parent.as_path()).expect("outside folder");
    let outside: PathBuf = outside_parent.join("topic");
    let made: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "-b",
            "outside-topic",
            outside.to_str().expect("path"),
        ],
    );
    assert_eq!(made.code, Some(0), "{}", stderr_of(&made));
    list_the_policy(repo.as_path());
    let place: PathBuf = repo.join(".claude/worktrees");
    let doctor: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["monochromatic-git-policy-cli", "doctor", "--every-line"],
    );
    let stderr: String = stderr_of(&doctor);
    assert_eq!(doctor.code, Some(0), "{stderr}");
    assert!(
        stderr.contains(outside.display().to_string().as_str()),
        "{stderr}"
    );
    assert!(
        stderr.contains(place.display().to_string().as_str()),
        "{stderr}"
    );
    assert!(stderr.contains("worktree place:"), "{stderr}");
    assert!(
        stderr.contains("Nothing was moved and nothing was refused."),
        "{stderr}"
    );
    assert!(
        outside.join(".git").exists(),
        "the named worktree was moved"
    );
    assert_eq!(worktrees(&fixture, repo.as_path()).len(), 2);
    remove(&fixture);
}
