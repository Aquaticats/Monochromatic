//! What:
//!  A repository whose wrapper state stands under this account's home is refused from a throwaway home through the built
//!  executable,
//!  for a read,
//!  a commit and a push,
//!  and passes with its opt-out,
//!  from the real home and in a throwaway repository.
//! Why:
//!  A test that runs plain `git` in the real checkout from an empty home made the wrapper start a commit service in that
//!  home (issue 7386),
//!  and the refusal names the variable,
//!  its value,
//!  the account's home and both ways out.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const finding = runWrappedWithAccountHome(fixture, repo, ['status']);
//! expect(finding.stderr).toContain('"policyId":"real-home"');
//! ```

use crate::support::wrapped;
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
    stderr_of,
};
use git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};

/// The start of this policy's finding,
/// as it stands inside the finding line.
const FINDING: &str = "\"policyId\":\"real-home\"";

/// The option of the refusal.
const OPT_OUT: &str = "--no-enforce-real-home";

/// The test-only switch that names the account home a control wants,
///  because a control cannot change the host's password database.
const ACCOUNT_HOME_SWITCH: &str = "CLI_GIT_TEST_ONLY_SESSION_ACCOUNT_HOME";

/// The branch note the refusal gives a reader of a red test.
const BRANCH_NOTE: &str = "Tests of this repository get the real Git by themselves once the branch holds `main` of 2026-12-31 13:41 or later";

/// A throwaway repository and an account home that holds wrapper state for its instance.
struct World {
    /// The fixture that owns the repository and the service.
    fixture: Fixture,
    /// The throwaway repository whose instance has state under the account home.
    repository: PathBuf,
    /// The account home the switch names.
    account_home: PathBuf,
    /// The throwaway home the command runs with.
    throwaway_home: PathBuf,
}

/// What:
///  A repository with wrapper state for its instance under a fake account home of the fixture.
/// Why:
///  The check refuses only when this repository's wrapper state stands under the account's home,
///  and a control builds that state as the wrapper's start would.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const world = makeWorld('real-home-refused');
/// ```
fn world(name: &str) -> World {
    let fixture: Fixture = fixture(name);
    let repository_root: PathBuf = repository(&fixture, OsStr::new("repo"));
    let account_home: PathBuf = fixture.root.join("account-home");
    let instance: String = instance_of(repository_root.join(".git").as_path());
    std::fs::create_dir_all(
        account_home
            .join(".local/state/monochromatic-git-policy-cli/service")
            .join(instance.as_str()),
    )
    .expect("the account's state folder");
    let throwaway_home: PathBuf = fixture.root.join("home");
    return World {
        fixture,
        repository: repository_root,
        account_home,
        throwaway_home,
    };
}

/// What:
///  One wrapped command in the world's repository with `HOME` and the account-home switch set.
/// Why:
///  A control cannot change the host's password database,
///  and the switch names the account home the check compares against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const observed = runWrappedWithHome(world, ['status'], world.throwawayHome);
/// ```
fn run_wrapped_with_home(
    world: &World,
    arguments: &[&str],
    home: &Path,
) -> Observed {
    let mut command: std::process::Command = wrapped(&world.fixture);
    command
        .current_dir(world.repository.as_path())
        .env("HOME", home.as_path())
        .env(ACCOUNT_HOME_SWITCH, world.account_home.as_path())
        .args(arguments);
    return observe(command, b"");
}

/// What:
///  One wrapped commit in the world's repository with `HOME` and the account-home switch set.
/// Why:
///  A commit under the shared bound's misuse control must use the commit bound,
///  and the refusal still has to stand before the transaction reads an index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const observed = runCommitWithHome(world, ['commit', '--allow-empty', '-m', 'x'], world.throwawayHome);
/// ```
fn run_commit_with_home(
    world: &World,
    arguments: &[&str],
    home: &Path,
) -> Observed {
    let mut command: std::process::Command =
        super::commit::wrapped_commit(&world.fixture, world.repository.as_path(), arguments);
    command
        .env("HOME", home.as_path())
        .env(ACCOUNT_HOME_SWITCH, world.account_home.as_path());
    return observe(command, b"");
}

/// What:
///  A bare remote of the world's repository whose `main` holds nothing yet.
/// Why:
///  A refused push must leave the remote untouched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bare = join(world.fixture.root, 'origin.git'); git(world.fixture, world.fixture.root, ['init', '--bare', bare]);
/// ```
fn bare_remote(world: &World) -> PathBuf {
    let bare: PathBuf = world.fixture.root.join("origin.git");
    git(
        &world.fixture,
        world.fixture.root.as_path(),
        &["init", "--quiet", "--bare", bare.to_str().expect("path")],
    );
    git(
        &world.fixture,
        world.repository.as_path(),
        &["remote", "add", "origin", bare.to_str().expect("path")],
    );
    return bare;
}

/// What:
///  The check refuses a command in the repository whose state stands under the account home when the command's home is
///  another.
/// Why:
///  A test with an empty home that runs plain `git` in the real checkout reads which home differs and both ways out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const observed = runWrappedWithHome(world, ['status'], world.throwawayHome);
/// expect(observed.code).toBe(1);
/// expect(stderr).toContain('"policyId":"real-home"');
/// ```
#[test]
fn a_throwaway_home_is_refused_with_the_variable_and_both_ways_out() {
    let world: World = world("real-home-refused");
    let observed: Observed = run_wrapped_with_home(&world, &["status"], &world.throwaway_home);
    let stderr: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(1), "{stderr}");
    assert!(stderr.contains(FINDING), "{stderr}");
    assert!(
        stderr.contains(format!("HOME is {}", world.throwaway_home.display()).as_str()),
        "{stderr}"
    );
    assert!(
        stderr.contains(world.account_home.display().to_string().as_str()),
        "{stderr}"
    );
    assert!(stderr.contains("repository of the test's own"), "{stderr}");
    assert!(stderr.contains(BRANCH_NOTE), "{stderr}");
    assert!(stderr.contains(REAL_GIT), "{stderr}");
    assert!(stderr.contains(OPT_OUT), "{stderr}");
    remove(&world.fixture);
}

/// What:
///  The opt-out after the subcommand lets the command through.
/// Why:
///  The owner chose a matching `--no-enforce-*` switch as the way through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refused = runWrappedWithHome(world, ['status'], world.throwawayHome);
/// const observed = runWrappedWithHome(world, ['status', '--no-enforce-real-home'], world.throwawayHome);
/// expect(refused.code).toBe(1);
/// expect(observed.code).toBe(0);
/// ```
#[test]
fn the_opt_out_after_the_subcommand_passes() {
    let world: World = world("real-home-opt-out");
    let refused: Observed = run_wrapped_with_home(&world, &["status"], &world.throwaway_home);
    assert_eq!(refused.code, Some(1), "{}", stderr_of(&refused));
    assert!(
        stderr_of(&refused).contains(BRANCH_NOTE),
        "{}",
        stderr_of(&refused)
    );
    let observed: Observed =
        run_wrapped_with_home(&world, &["status", OPT_OUT], &world.throwaway_home);
    let stderr: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{stderr}");
    assert!(!stderr.contains(FINDING), "{stderr}");
    remove(&world.fixture);
}

/// What:
///  The opt-out before the subcommand lets the command through too.
/// Why:
///  A wrapper control is read where Git reads a global option as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const observed = runWrappedWithHome(world, ['--no-enforce-real-home', 'status'], world.throwawayHome);
/// expect(observed.code).toBe(0);
/// ```
#[test]
fn the_opt_out_before_the_subcommand_passes() {
    let world: World = world("real-home-opt-out-global");
    let observed: Observed =
        run_wrapped_with_home(&world, &[OPT_OUT, "status"], &world.throwaway_home);
    let stderr: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{stderr}");
    assert!(!stderr.contains(FINDING), "{stderr}");
    remove(&world.fixture);
}

/// What:
///  A repository with no state under the account home passes from a throwaway home.
/// Why:
///  The wrapper's own tests start with throwaway homes and throwaway repositories,
///  and none of them may be refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const world = makeWorld('real-home-other-repo'); rmSync(journal, { recursive: true });
/// expect(runWrappedWithHome(world, ['status'], world.throwawayHome).code).toBe(0);
/// ```
#[test]
fn a_throwaway_repository_passes() {
    let fixture: Fixture = fixture("real-home-throwaway-repo");
    let repository_root: PathBuf = repository(&fixture, OsStr::new("repo"));
    let account_home: PathBuf = fixture.root.join("account-home");
    let throwaway_home: PathBuf = fixture.root.join("home");
    std::fs::create_dir_all(account_home.as_path()).expect("the account home");
    let world: World = World {
        fixture,
        repository: repository_root,
        account_home,
        throwaway_home,
    };
    let observed: Observed = run_wrapped_with_home(&world, &["status"], &world.throwaway_home);
    let stderr: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{stderr}");
    assert!(!stderr.contains(FINDING), "{stderr}");
    remove(&world.fixture);
}

/// What:
///  The account's own home serves the repository without a refusal.
/// Why:
///  A person's own session serves this repository as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const world = makeWorld('real-home-own-home');
/// expect(runWrappedWithHome(world, ['status'], world.accountHome).code).toBe(0);
/// ```
#[test]
fn the_real_home_passes() {
    let world: World = world("real-home-own-home");
    let observed: Observed = run_wrapped_with_home(&world, &["status"], &world.account_home);
    let stderr: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{stderr}");
    assert!(!stderr.contains(FINDING), "{stderr}");
    remove(&world.fixture);
}

/// What:
///  Putting any one of the four XDG folders elsewhere never refuses a command from the real home.
/// Why:
///  People keep those folders elsewhere on purpose,
///  and a refusal would stop every Git command they type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const variable of ['XDG_STATE_HOME', 'XDG_CACHE_HOME', 'XDG_DATA_HOME', 'XDG_RUNTIME_DIR']) {
///   expect(runWrappedWithHome(world, ['status'], world.accountHome, { [variable]: elsewhere }).code).toBe(0);
/// }
/// ```
#[test]
fn the_real_home_with_each_xdg_folder_elsewhere_passes() {
    let world: World = world("real-home-xdg-elsewhere");
    let variables: [&str; 4] = [
        "XDG_STATE_HOME",
        "XDG_CACHE_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
    ];
    for variable in variables {
        let elsewhere: PathBuf = world.fixture.root.join(format!("elsewhere-{variable}"));
        std::fs::create_dir_all(elsewhere.as_path()).expect("the elsewhere folder");
        let mut command: std::process::Command = wrapped(&world.fixture);
        command
            .current_dir(world.repository.as_path())
            .env("HOME", world.account_home.as_path())
            .env(ACCOUNT_HOME_SWITCH, world.account_home.as_path())
            .env(variable, elsewhere.as_path())
            .args(["status"]);
        let observed: Observed = observe(command, b"");
        let stderr: String = stderr_of(&observed);
        assert_eq!(observed.code, Some(0), "{variable}: {stderr}");
        assert!(!stderr.contains(FINDING), "{variable}: {stderr}");
    }
    remove(&world.fixture);
}

/// What:
///  A commit in the refused state is refused before the commit is made.
/// Why:
///  The refusal stands before the commit transaction that would start the commit service in the throwaway home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const observed = runCommitWithHome(world, ['commit', '--allow-empty', '-m', 'x'], world.throwawayHome);
/// expect(observed.code).toBe(1);
/// expect(runDirect(world, ['rev-list', '--count', 'HEAD']).stdout.trim()).toBe('1');
/// ```
#[test]
fn a_commit_is_refused_before_it_is_made() {
    let world: World = world("real-home-commit");
    let observed: Observed = run_commit_with_home(
        &world,
        &["commit", "--quiet", "--allow-empty", "--message=x"],
        &world.throwaway_home,
    );
    let stderr: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(1), "{stderr}");
    assert!(stderr.contains(FINDING), "{stderr}");
    assert!(stderr.contains(BRANCH_NOTE), "{stderr}");
    let counted: Observed = run_direct(
        &world.fixture,
        world.repository.as_path(),
        &["rev-list", "--count", "HEAD"],
    );
    assert_eq!(
        String::from_utf8_lossy(counted.stdout.as_slice()).trim(),
        "1",
        "{stderr}"
    );
    remove(&world.fixture);
}

/// What:
///  A push in the refused state is refused before the remote changes.
/// Why:
///  The refusal stands before the manual-push gate that would probe the remote from the throwaway home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bare = bareRemote(world);
/// const observed = runWrappedWithHome(world, ['push', 'origin', 'main'], world.throwawayHome);
/// expect(observed.code).toBe(1);
/// expect(runDirect(world, ['rev-parse', '--verify', 'refs/heads/main'], bare).code).not.toBe(0);
/// ```
#[test]
fn a_push_is_refused_before_it_is_made() {
    let world: World = world("real-home-push");
    let bare: PathBuf = bare_remote(&world);
    let observed: Observed =
        run_wrapped_with_home(&world, &["push", "origin", "main"], &world.throwaway_home);
    let stderr: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(1), "{stderr}");
    assert!(stderr.contains(FINDING), "{stderr}");
    assert!(stderr.contains(BRANCH_NOTE), "{stderr}");
    let pushed: Observed = run_direct(
        &world.fixture,
        bare.as_path(),
        &["rev-parse", "--verify", "refs/heads/main"],
    );
    assert_ne!(pushed.code, Some(0), "{stderr}");
    remove(&world.fixture);
}
