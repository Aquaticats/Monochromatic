//! What:
//!  A repository whose wrapper state stands under this account's home is refused from a throwaway home through the built
//!  executable,
//!  and passes with its opt-out and in a throwaway repository.
//! Why:
//!  A test that runs plain `git` in the real checkout from an empty home made the wrapper start a commit service in that
//!  home (issue 7386),
//!  and the refusal names the variable that differs and both ways out.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const finding = runWrappedWithAccountHome(fixture, repo, ['status']);
//! expect(finding.stderr).toContain('"policyId":"real-home"');
//! ```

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
    repository,
    run_direct,
    stderr_of,
};
use crate::support::wrapped;
use git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
use std::ffi::OsStr;
use std::path::PathBuf;

/// The start of this policy's finding,
/// as it stands inside the finding line.
const FINDING: &str = "\"policyId\":\"real-home\"";

/// The option of the refusal.
const OPT_OUT: &str = "--no-enforce-real-home";

/// The test-only switch that names the account home a control wants,
///  because a control cannot change the host's password database.
const ACCOUNT_HOME_SWITCH: &str = "CLI_GIT_TEST_ONLY_SESSION_ACCOUNT_HOME";

/// A throwaway repository and an account home that holds wrapper state for its instance.
struct World {
    /// The fixture that owns the repository and the service.
    fixture: Fixture,
    /// The throwaway repository whose instance has state under the account home.
    repository: PathBuf,
    /// The account home the switch names.
    account_home: PathBuf,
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
    return World {
        fixture,
        repository: repository_root,
        account_home,
    };
}

/// What:
///  Run one wrapped command with the account home switch set to the fixture's fake account home.
/// Why:
///  A control cannot change the host's password database,
///  and the switch names the account home the check compares against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const observed = runWrappedWithAccountHome(world, ['status']);
/// ```
fn run_wrapped_with_account_home(
    world: &World,
    arguments: &[&str],
) -> Observed {
    let mut command: std::process::Command = wrapped(&world.fixture);
    command
        .current_dir(world.repository.as_path())
        .env(ACCOUNT_HOME_SWITCH, world.account_home.as_path())
        .args(arguments);
    return observe(command, b"");
}

/// What:
///  The check refuses a command in the repository whose state stands under the account home when the command's home is
///  another.
/// Why:
///  A test with an empty home that runs plain `git` in the real checkout reads which variable differs and both ways out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const observed = runWrappedWithAccountHome(world, ['status']);
/// expect(observed.code).toBe(1);
/// expect(stderr).toContain('"policyId":"real-home"');
/// ```
#[test]
fn a_throwaway_home_is_refused_with_the_variable_and_both_ways_out() {
    let world: World = world("real-home-refused");
    let observed: Observed = run_wrapped_with_account_home(&world, &["status"]);
    let stderr: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(1), "{stderr}");
    assert!(stderr.contains(FINDING), "{stderr}");
    assert!(stderr.contains("HOME is"), "{stderr}");
    assert!(stderr.contains("throwaway repository"), "{stderr}");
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
/// const observed = runWrappedWithAccountHome(world, ['status', '--no-enforce-real-home']);
/// expect(observed.code).toBe(0);
/// ```
#[test]
fn the_opt_out_after_the_subcommand_passes() {
    let world: World = world("real-home-opt-out");
    let observed: Observed = run_wrapped_with_account_home(&world, &["status", OPT_OUT]);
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
/// const observed = runWrappedWithAccountHome(world, ['--no-enforce-real-home', 'status']);
/// expect(observed.code).toBe(0);
/// ```
#[test]
fn the_opt_out_before_the_subcommand_passes() {
    let world: World = world("real-home-opt-out-global");
    let observed: Observed = run_wrapped_with_account_home(&world, &[OPT_OUT, "status"]);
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
/// expect(runWrappedWithAccountHome(world, ['status']).code).toBe(0);
/// ```
#[test]
fn a_throwaway_repository_passes() {
    let fixture: Fixture = fixture("real-home-throwaway-repo");
    let repository_root: PathBuf = repository(&fixture, OsStr::new("repo"));
    let account_home: PathBuf = fixture.root.join("account-home");
    std::fs::create_dir_all(account_home.as_path()).expect("the account home");
    let mut command: std::process::Command = wrapped(&fixture);
    command
        .current_dir(repository_root.as_path())
        .env(ACCOUNT_HOME_SWITCH, account_home.as_path())
        .args(["status"]);
    let observed: Observed = observe(command, b"");
    let stderr: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{stderr}");
    assert!(!stderr.contains(FINDING), "{stderr}");
    remove(&fixture);
}

/// What:
///  A commit in the refused state is refused before the commit is made.
/// Why:
///  The refusal stands before the commit transaction that would start the commit service in the throwaway home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const observed = runWrappedWithAccountHome(world, ['commit', '--allow-empty', '-m', 'x']);
/// expect(observed.code).toBe(1);
/// expect(runDirect(world, ['rev-list', '--count', 'HEAD']).stdout.trim()).toBe('1');
/// ```
#[test]
fn a_commit_is_refused_before_it_is_made() {
    let world: World = world("real-home-commit");
    let observed: Observed = run_wrapped_with_account_home(
        &world,
        &["commit", "--quiet", "--allow-empty", "--message=x"],
    );
    let stderr: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(1), "{stderr}");
    assert!(stderr.contains(FINDING), "{stderr}");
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
