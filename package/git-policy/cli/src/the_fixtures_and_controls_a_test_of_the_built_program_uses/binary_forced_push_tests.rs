//! What:
//!  The forced-push policy through the built executable and real Git:
//!  every force spelling that targets `main` is refused with a JSONL finding,
//!  the opt-out lets it through,
//!  another branch,
//!  a tag and a dry run pass,
//!  and a push without force starts no extra Git process.
//! Why:
//!  The owner decided on 2026-12-16 that only a forced push to `main` is blocked,
//!  and the refusal,
//!  its opt-out and its cost are promises about the program a caller runs as `git`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(runWrapped(repo, ['push', '-f', 'origin', 'main']).code).toBe(1);
//! ```

use crate::support::bounded;
use crate::support_fixture_directories::{
    fixture,
    remove,
};
use crate::support_fixture_service::Fixture;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_program_names_and_time_bound::REAL_GIT;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_direct,
    run_wrapped,
    stderr_of,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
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

/// The configuration that lists the policy at `error`.
const LISTED_AT_ERROR: &str = r#"{ "policies": { "forced-push": "error" } }"#;

/// The configuration that switches the policy off.
const LISTED_OFF: &str = r#"{ "policies": { "forced-push": "off" } }"#;

/// The start of this policy's finding line.
const FINDING_START: &str = "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"finding\",\"trigger\":\"pre-forward\",\"policyId\":\"forced-push\",\"severity\":\"error\",\"code\":\"forced-push/forces-main\"";

/// One repository with `origin` as a bare sibling.
struct RemoteRepository {
    /// The bare remote's path.
    bare: PathBuf,
    /// The working repository.
    repo: PathBuf,
}

/// Write the configuration that lists the policy at `error`.
fn list_the_policy(repo: &Path) {
    std::fs::write(repo.join(CONFIG_FILE_NAME), LISTED_AT_ERROR).expect("configuration");
}

/// Make a repository on `main` with one empty commit and a bare `origin` holding it.
fn remote_repository(
    fixture: &Fixture,
    name: &str,
) -> RemoteRepository {
    let repo: PathBuf = repository(fixture, OsStr::new(name));
    let bare: PathBuf = fixture.root.join(format!("{name}-origin.git"));
    git(
        fixture,
        fixture.root.as_path(),
        &["init", "--quiet", "--bare", bare.to_str().expect("path")],
    );
    git(
        fixture,
        repo.as_path(),
        &["remote", "add", "origin", bare.to_str().expect("path")],
    );
    git(
        fixture,
        repo.as_path(),
        &["push", "--quiet", "-u", "origin", "main"],
    );
    return RemoteRepository {
        bare,
        repo,
    };
}

/// The object name of `refs/heads/main` in the bare remote.
fn remote_main(
    fixture: &Fixture,
    world: &RemoteRepository,
) -> String {
    let output: std::process::Output = git(
        fixture,
        world.bare.as_path(),
        &["rev-parse", "refs/heads/main"],
    );
    return String::from_utf8_lossy(&output.stdout).trim().to_owned();
}

/// The object name of `refs/heads/main` in the working repository.
fn local_main(
    fixture: &Fixture,
    repo: &Path,
) -> String {
    let output: std::process::Output = git(fixture, repo, &["rev-parse", "refs/heads/main"]);
    return String::from_utf8_lossy(&output.stdout).trim().to_owned();
}

/// Advance the remote's `main` by one commit and return `main` to its parent locally,
/// so a forced push would rewrite the remote branch.
fn make_main_diverged(
    fixture: &Fixture,
    world: &RemoteRepository,
) {
    git(
        fixture,
        world.repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message=remote ahead",
        ],
    );
    git(
        fixture,
        world.repo.as_path(),
        &["push", "--quiet", "origin", "main"],
    );
    git(
        fixture,
        world.repo.as_path(),
        &["reset", "--quiet", "--hard", "HEAD~1"],
    );
}

/// Assert a wrapper refusal names this policy and its opt-out.
fn assert_refused(observed: &Observed) {
    let stderr: String = stderr_of(observed);
    assert_eq!(observed.code, Some(1), "{stderr}");
    assert_eq!(observed.stdout, Vec::<u8>::new(), "{stderr}");
    assert!(stderr.starts_with(FINDING_START), "{stderr}");
    assert_eq!(stderr.matches('\n').count(), 1, "{stderr}");
    assert!(stderr.contains("--no-enforce-forced-push"), "{stderr}");
    assert!(stderr.contains("refs/heads/main"), "{stderr}");
    assert!(stderr.contains("another branch"), "{stderr}");
    assert!(!stderr.contains("/usr/bin/git"), "{stderr}");
    assert!(!stderr.contains("delete"), "{stderr}");
}

/// Assert a wrapped command passed without this policy's finding.
fn assert_passed(observed: &Observed) {
    let stderr: String = stderr_of(observed);
    assert_eq!(observed.code, Some(0), "{stderr}");
    assert!(!stderr.contains("\"policyId\":\"forced-push\""), "{stderr}");
}

/// A command as owned words,
/// for cases built from object names.
fn owned(values: &[&str]) -> Vec<String> {
    return values
        .iter()
        .map(|value| return String::from(*value))
        .collect();
}

/// Run one wrapped command whose words are owned strings.
fn wrapped_owned(
    fixture: &Fixture,
    directory: &Path,
    arguments: &[String],
) -> Observed {
    let borrowed: Vec<&str> = arguments.iter().map(String::as_str).collect();
    return run_wrapped(fixture, directory, borrowed.as_slice());
}

/// Insert the policy's opt-out after the `push` word.
fn with_opt_out(arguments: &[String]) -> Vec<String> {
    let mut changed: Vec<String> = arguments.to_vec();
    changed.insert(1, String::from("--no-enforce-forced-push"));
    return changed;
}

/// Every force flag,
/// lease spelling,
/// and plus refspec is refused,
/// and the opt-out lets each through.
#[test]
fn every_force_spelling_is_refused_and_its_opt_out_passes() {
    let fixture: Fixture = fixture("forced-push-spellings");
    for index in 0..10 {
        let world: RemoteRepository = remote_repository(&fixture, format!("repo-{index}").as_str());
        list_the_policy(world.repo.as_path());
        make_main_diverged(&fixture, &world);
        let remote_before: String = remote_main(&fixture, &world);
        let local: String = local_main(&fixture, world.repo.as_path());
        let arguments: Vec<String> = match index {
            0 => owned(&["push", "-f", "origin", "main"]),
            1 => owned(&["push", "--force", "origin", "main"]),
            2 => owned(&["push", "--force-with-lease", "origin", "main"]),
            3 => owned(&[
                "push",
                &format!("--force-with-lease=main:{remote_before}"),
                "origin",
                "main",
            ]),
            4 => owned(&[
                "push",
                "--force-with-lease",
                "--force-if-includes",
                "origin",
                "main",
            ]),
            5 => owned(&["push", "-fu", "origin", "main"]),
            6 => owned(&["push", "origin", "+main"]),
            7 => owned(&["push", "origin", "+HEAD:main"]),
            8 => owned(&["push", "origin", "+main:refs/heads/main"]),
            _ => owned(&["push", "origin", "+refs/heads/*:refs/heads/*"]),
        };
        assert_refused(&wrapped_owned(
            &fixture,
            world.repo.as_path(),
            arguments.as_slice(),
        ));
        assert_eq!(
            remote_main(&fixture, &world),
            remote_before,
            "{arguments:?}"
        );
        let escaped: Observed = wrapped_owned(
            &fixture,
            world.repo.as_path(),
            with_opt_out(arguments.as_slice()).as_slice(),
        );
        assert_passed(&escaped);
        assert_eq!(remote_main(&fixture, &world), local, "{arguments:?}");
    }
    remove(&fixture);
}

/// With no branch named,
/// every `push.default` that sends `main` is refused;
/// `nothing` fails in Git and the wrapper adds no finding.
#[test]
fn bare_pushes_under_every_push_default_are_judged() {
    let fixture: Fixture = fixture("forced-push-defaults");
    for value in ["nothing", "simple", "current", "matching", "upstream"] {
        let world: RemoteRepository = remote_repository(&fixture, format!("repo-{value}").as_str());
        list_the_policy(world.repo.as_path());
        git(
            &fixture,
            world.repo.as_path(),
            &["config", "push.default", value],
        );
        let refused: Observed =
            run_wrapped(&fixture, world.repo.as_path(), &["push", "-f", "origin"]);
        let stderr: String = stderr_of(&refused);
        if value == "nothing" {
            assert_ne!(refused.code, Some(0), "{stderr}");
            assert!(!stderr.contains("\"policyId\":\"forced-push\""), "{stderr}");
        } else {
            assert_refused(&refused);
            let escaped: Observed = run_wrapped(
                &fixture,
                world.repo.as_path(),
                &["push", "--no-enforce-forced-push", "-f", "origin"],
            );
            assert_passed(&escaped);
        }
    }
    let world: RemoteRepository = remote_repository(&fixture, "repo-no-remote");
    list_the_policy(world.repo.as_path());
    git(
        &fixture,
        world.repo.as_path(),
        &["config", "push.default", "current"],
    );
    assert_refused(&run_wrapped(
        &fixture,
        world.repo.as_path(),
        &["push", "-f"],
    ));
    remove(&fixture);
}

/// Configured forced refspecs,
/// the configured merge ref and an upstream branch that names `main` are refused.
#[test]
fn configured_push_targets_of_main_are_refused() {
    let fixture: Fixture = fixture("forced-push-config");
    let world: RemoteRepository = remote_repository(&fixture, "repo");
    list_the_policy(world.repo.as_path());
    git(
        &fixture,
        world.repo.as_path(),
        &[
            "config",
            "remote.origin.push",
            "+refs/heads/main:refs/heads/main",
        ],
    );
    assert_refused(&run_wrapped(
        &fixture,
        world.repo.as_path(),
        &["push", "origin"],
    ));
    assert_passed(&run_wrapped(
        &fixture,
        world.repo.as_path(),
        &["push", "--no-enforce-forced-push", "origin"],
    ));
    git(
        &fixture,
        world.repo.as_path(),
        &["config", "--unset", "remote.origin.push"],
    );
    git(
        &fixture,
        world.repo.as_path(),
        &["config", "branch.main.merge", "refs/heads/main"],
    );
    git(
        &fixture,
        world.repo.as_path(),
        &["config", "branch.main.remote", "origin"],
    );
    git(
        &fixture,
        world.repo.as_path(),
        &["config", "push.default", "upstream"],
    );
    assert_refused(&run_wrapped(
        &fixture,
        world.repo.as_path(),
        &["push", "-f", "origin"],
    ));
    let topic: RemoteRepository = remote_repository(&fixture, "topic-repo");
    list_the_policy(topic.repo.as_path());
    git(
        &fixture,
        topic.repo.as_path(),
        &["checkout", "--quiet", "-b", "topic"],
    );
    git(
        &fixture,
        topic.repo.as_path(),
        &["config", "branch.topic.remote", "origin"],
    );
    git(
        &fixture,
        topic.repo.as_path(),
        &["config", "branch.topic.merge", "refs/heads/main"],
    );
    git(
        &fixture,
        topic.repo.as_path(),
        &["config", "push.default", "upstream"],
    );
    let before: String = remote_main(&fixture, &topic);
    assert_refused(&run_wrapped(
        &fixture,
        topic.repo.as_path(),
        &["push", "-f", "origin"],
    ));
    assert_eq!(remote_main(&fixture, &topic), before);
    assert_passed(&run_wrapped(
        &fixture,
        topic.repo.as_path(),
        &["push", "--no-enforce-forced-push", "-f", "origin"],
    ));
    remove(&fixture);
}

/// `--mirror`,
/// `--all`,
/// `--branches` are refused and the opt-out lets them through.
#[test]
fn mirror_and_all_branches_are_refused() {
    let fixture: Fixture = fixture("forced-push-wide");
    let world: RemoteRepository = remote_repository(&fixture, "repo");
    list_the_policy(world.repo.as_path());
    git(&fixture, world.repo.as_path(), &["branch", "other", "main"]);
    git(
        &fixture,
        world.repo.as_path(),
        &["push", "--quiet", "origin", "other"],
    );
    let before: String = remote_main(&fixture, &world);
    for arguments in [
        vec!["push", "--mirror", "origin"],
        vec!["push", "-f", "--all", "origin"],
        vec!["push", "-f", "--branches", "origin"],
    ] {
        assert_refused(&run_wrapped(
            &fixture,
            world.repo.as_path(),
            arguments.as_slice(),
        ));
        assert_eq!(remote_main(&fixture, &world), before, "{arguments:?}");
        let mut escaped: Vec<&str> = arguments.clone();
        escaped.insert(1, "--no-enforce-forced-push");
        assert_passed(&run_wrapped(
            &fixture,
            world.repo.as_path(),
            escaped.as_slice(),
        ));
    }
    remove(&fixture);
}

/// Deleting `main`,
/// including through `--prune`,
/// is not this rule's finding.
#[test]
fn deleting_main_is_not_refused() {
    let fixture: Fixture = fixture("forced-push-deletions");
    for (index, arguments) in [
        vec!["push", "--delete", "origin", "main"],
        vec!["push", "origin", ":main"],
        vec!["push", "origin", "+:main"],
    ]
    .into_iter()
    .enumerate()
    {
        let world: RemoteRepository =
            remote_repository(&fixture, format!("repo-delete-{index}").as_str());
        list_the_policy(world.repo.as_path());
        assert_passed(&run_wrapped(
            &fixture,
            world.repo.as_path(),
            arguments.as_slice(),
        ));
        let listing: std::process::Output = git(
            &fixture,
            world.bare.as_path(),
            &["for-each-ref", "--format=%(refname)", "refs/heads/main"],
        );
        assert!(listing.stdout.is_empty(), "{arguments:?}");
    }
    let pruned: RemoteRepository = remote_repository(&fixture, "repo-prune");
    list_the_policy(pruned.repo.as_path());
    git(
        &fixture,
        pruned.repo.as_path(),
        &["checkout", "--quiet", "-b", "topic"],
    );
    git(&fixture, pruned.repo.as_path(), &["branch", "-D", "main"]);
    git(
        &fixture,
        pruned.bare.as_path(),
        &["config", "receive.denyDeleteCurrent", "ignore"],
    );
    assert_passed(&run_wrapped(
        &fixture,
        pruned.repo.as_path(),
        &["push", "--prune", "origin", "refs/heads/*:refs/heads/*"],
    ));
    let pruned_main: std::process::Output = git(
        &fixture,
        pruned.bare.as_path(),
        &["for-each-ref", "--format=%(refname)", "refs/heads/main"],
    );
    assert!(
        pruned_main.stdout.is_empty(),
        "--prune deletes main and is not refused"
    );
    remove(&fixture);
}

/// Other branches,
/// look-alike names,
/// tags,
/// a dry run,
/// `--no-force` and an alias stay as they were.
#[test]
fn other_refs_and_unforced_commands_still_pass() {
    let fixture: Fixture = fixture("forced-push-allowed");
    let world: RemoteRepository = remote_repository(&fixture, "repo");
    list_the_policy(world.repo.as_path());
    git(
        &fixture,
        world.repo.as_path(),
        &["checkout", "--quiet", "-b", "other"],
    );
    git(
        &fixture,
        world.repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message=other ahead",
        ],
    );
    git(
        &fixture,
        world.repo.as_path(),
        &["push", "--quiet", "origin", "other"],
    );
    git(
        &fixture,
        world.repo.as_path(),
        &["checkout", "--quiet", "main"],
    );
    let other_before: String = {
        let output: std::process::Output = git(
            &fixture,
            world.bare.as_path(),
            &["rev-parse", "refs/heads/other"],
        );
        String::from_utf8_lossy(&output.stdout).trim().to_owned()
    };
    git(
        &fixture,
        world.repo.as_path(),
        &["branch", "--force", "other", "main"],
    );
    assert_passed(&run_wrapped(
        &fixture,
        world.repo.as_path(),
        &["push", "-f", "origin", "other"],
    ));
    let other_after: std::process::Output = git(
        &fixture,
        world.bare.as_path(),
        &["rev-parse", "refs/heads/other"],
    );
    assert_ne!(
        String::from_utf8_lossy(&other_after.stdout).trim(),
        other_before.as_str()
    );
    git(&fixture, world.repo.as_path(), &["tag", "v1", "main"]);
    assert_passed(&run_wrapped(
        &fixture,
        world.repo.as_path(),
        &["push", "-f", "origin", "other", "--tags"],
    ));
    for branch in ["maintenance", "fix/main"] {
        git(&fixture, world.repo.as_path(), &["branch", branch, "main"]);
        assert_passed(&run_wrapped(
            &fixture,
            world.repo.as_path(),
            &["push", "-f", "origin", branch],
        ));
    }
    git(
        &fixture,
        world.repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message=local ahead",
        ],
    );
    let before_dry_run: String = remote_main(&fixture, &world);
    assert_passed(&run_wrapped(
        &fixture,
        world.repo.as_path(),
        &["push", "--dry-run", "-f", "origin", "main"],
    ));
    assert_eq!(remote_main(&fixture, &world), before_dry_run);
    assert_passed(&run_wrapped(
        &fixture,
        world.repo.as_path(),
        &["push", "--force", "--no-force", "origin", "main"],
    ));
    assert_eq!(
        remote_main(&fixture, &world),
        local_main(&fixture, world.repo.as_path())
    );
    assert_passed(&run_wrapped(
        &fixture,
        world.repo.as_path(),
        &["push", "--force-if-includes", "origin", "main"],
    ));
    git(
        &fixture,
        world.repo.as_path(),
        &["config", "alias.fpush", "push -f"],
    );
    let alias: Observed = run_wrapped(&fixture, world.repo.as_path(), &["fpush", "origin", "main"]);
    assert_refused(&alias);
    assert_passed(&run_wrapped(
        &fixture,
        world.repo.as_path(),
        &["fpush", "--no-enforce-forced-push", "origin", "main"],
    ));
    remove(&fixture);
}

/// The same forced push from a linked worktree is refused.
#[test]
fn a_forced_push_from_a_linked_worktree_is_refused() {
    let fixture: Fixture = fixture("forced-push-linked");
    let world: RemoteRepository = remote_repository(&fixture, "repo");
    list_the_policy(world.repo.as_path());
    make_main_diverged(&fixture, &world);
    let linked: PathBuf = fixture.root.join("linked-topic");
    git(
        &fixture,
        world.repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "topic",
            linked.to_str().expect("path"),
        ],
    );
    list_the_policy(linked.as_path());
    assert_refused(&run_wrapped(
        &fixture,
        linked.as_path(),
        &["push", "-f", "origin", "main"],
    ));
    remove(&fixture);
}

/// A repository that does not list the policy refuses nothing.
#[test]
fn an_unlisted_repository_refuses_nothing() {
    let fixture: Fixture = fixture("forced-push-unlisted");
    let world: RemoteRepository = remote_repository(&fixture, "repo");
    make_main_diverged(&fixture, &world);
    let local: String = local_main(&fixture, world.repo.as_path());
    assert_passed(&run_wrapped(
        &fixture,
        world.repo.as_path(),
        &["push", "-f", "origin", "main"],
    ));
    assert_eq!(remote_main(&fixture, &world), local);
    remove(&fixture);
}

/// Run a wrapped command whose real Git is a shim that logs every start.
fn run_counted(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
) -> (Observed, String) {
    let log: PathBuf = fixture.root.join("spawn.log");
    std::fs::write(&log, b"").expect("empty spawn log");
    let mut path: OsString = fixture.root.join("bin").into_os_string();
    path.push(":");
    path.push(fixture.root.join("shim"));
    let observed: Observed = observe(
        bounded(
            fixture,
            fixture.root.join("bin/git").as_path(),
            path.as_os_str(),
        )
        .env("CLI_GIT_TEST_SPAWN_LOG", &log)
        .current_dir(repo)
        .args(arguments),
        b"",
    );
    let logged: String = std::fs::read_to_string(&log).expect("spawn log");
    return (observed, logged);
}

/// An unforced push starts exactly the same Git processes with the policy on as with it off,
/// and no dry-run probe;
/// a forced push shows the probe in the log.
#[test]
fn an_unforced_push_starts_no_extra_git() {
    let fixture: Fixture = fixture("forced-push-count");
    let world: RemoteRepository = remote_repository(&fixture, "repo");
    std::fs::create_dir(fixture.root.join("shim")).expect("shim directory");
    let script: String = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$CLI_GIT_TEST_SPAWN_LOG\"\nexec {REAL_GIT} \"$@\"\n"
    );
    executable(fixture.root.join("shim/git").as_path(), script.as_bytes());
    list_the_policy(world.repo.as_path());
    let (listed, listed_log) = run_counted(
        &fixture,
        world.repo.as_path(),
        &["push", "--quiet", "origin", "main"],
    );
    assert_passed(&listed);
    std::fs::write(world.repo.join(CONFIG_FILE_NAME), LISTED_OFF).expect("off configuration");
    let (off, off_log) = run_counted(
        &fixture,
        world.repo.as_path(),
        &["push", "--quiet", "origin", "main"],
    );
    assert_passed(&off);
    assert_eq!(listed_log, off_log, "an unforced push paid for the policy");
    list_the_policy(world.repo.as_path());
    let (forced, forced_log) = run_counted(
        &fixture,
        world.repo.as_path(),
        &["push", "--quiet", "-f", "origin", "main"],
    );
    assert_refused(&forced);
    assert!(
        forced_log.contains(
            "push --quiet -f origin main --no-quiet --no-push-option --dry-run --porcelain"
        ),
        "the forced probe did not run: {forced_log}"
    );
    assert!(!forced_log.contains("--atomic"), "{forced_log}");
    assert_ne!(forced_log, listed_log);
    git(
        &fixture,
        world.repo.as_path(),
        &["config", "push.default", "current"],
    );
    let (bare_listed, bare_listed_log) =
        run_counted(&fixture, world.repo.as_path(), &["push", "--quiet"]);
    assert_passed(&bare_listed);
    std::fs::write(world.repo.join(CONFIG_FILE_NAME), LISTED_OFF).expect("off configuration");
    let (bare_off, bare_off_log) =
        run_counted(&fixture, world.repo.as_path(), &["push", "--quiet"]);
    assert_passed(&bare_off);
    assert_eq!(
        bare_listed_log, bare_off_log,
        "a bare unforced push paid for the policy"
    );
    remove(&fixture);
}

/// A wrapper refusal leaves standard output empty and never runs direct Git.
#[test]
fn the_refusal_is_the_wrappers_and_git_writes_nothing() {
    let fixture: Fixture = fixture("forced-push-refusal");
    let world: RemoteRepository = remote_repository(&fixture, "repo");
    list_the_policy(world.repo.as_path());
    let observed: Observed = run_wrapped(
        &fixture,
        world.repo.as_path(),
        &["push", "-f", "origin", "main"],
    );
    assert_refused(&observed);
    let direct_run: Observed = run_direct(
        &fixture,
        world.repo.as_path(),
        &["push", "--dry-run", "origin", "main"],
    );
    assert_eq!(direct_run.code, Some(0));
    remove(&fixture);
}
