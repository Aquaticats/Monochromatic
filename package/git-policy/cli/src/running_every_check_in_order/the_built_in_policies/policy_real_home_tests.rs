//! What:
//!  Controls for the real-home check:
//!  a repository whose wrapper state stands under the account's home is refused when this command's home leads elsewhere,
//!  a throwaway repository and a home that already served it are not,
//!  and the refusal names the variable,
//!  its value,
//!  the account's home and both ways out.
//! Why:
//!  The check exists because a throwaway home made the wrapper start a commit service for the real repository
//!  in that home (issue 7386).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const refused = checkRealHomeWith(facts, environment, accountHome);
//! expect(refused.findings[0].message).toContain('HOME is');
//! ```

use super::{
    ACCOUNT_HOME_SWITCH,
    REAL_HOME_CODE,
    check_real_home_with,
};
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::{
    PolicyFinding,
    PolicyOutcome,
};
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_test_support::{
    ScriptedFacts,
    main_worktree,
    outside_worktree,
    scripted_facts,
};
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_files_of_a_stopped_instance_note_beside_socket::note_path;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::FALLBACK_FOLDER;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::{
    SOCKET_DIRECTORY,
    socket_path,
};
use std::ffi::{
    OsString,
};
use std::path::{
    Path,
    PathBuf,
};

/// One repository and the account home that holds its wrapper state.
struct World {
    /// The fixture root.
    root: PathBuf,
    /// The repository root,
    /// whose `.git` directory names the worktree's instance.
    repository: PathBuf,
    /// The account home the check compares against.
    account_home: PathBuf,
    /// The throwaway home the command's environment names.
    throwaway: PathBuf,
}

/// What:
///  A repository of a fixture with wrapper state for its instance under `account-home`.
/// Why:
///  The check refuses only when the repository's wrapper state stands under the account's home,
///  and a control builds that state as the wrapper's start would.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const world = makeWorld('real-home-policy');
/// ```
fn world(name: &str) -> World {
    let root: PathBuf = fixture(name);
    let repository: PathBuf = root.join("repository");
    std::fs::create_dir_all(repository.join(".git")).expect("the repository's Git directory");
    let account_home: PathBuf = root.join("account-home");
    let throwaway: PathBuf = root.join("throwaway");
    std::fs::create_dir_all(throwaway.as_path()).expect("the throwaway home");
    let instance: String = instance_of(repository.join(".git").as_path());
    std::fs::create_dir_all(
        account_home
            .join(".local/state/monochromatic-git-policy-cli/service")
            .join(instance.as_str()),
    )
    .expect("the account's state folder");
    return World {
        root,
        repository,
        account_home,
        throwaway,
    };
}

/// What:
///  A provider whose location is the main worktree at `repository`.
/// Why:
///  The repository of the world is the one the policy asks Git about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const factsAt = (repository) => ({ ...scriptedFacts(), location: mainWorktree(repository, '') });
/// ```
fn facts_at(repository: &Path) -> ScriptedFacts {
    let mut facts: ScriptedFacts = scripted_facts();
    let root: &str = repository.to_str().expect("a text path");
    let location: RepositoryLocation = main_worktree(root, "");
    facts.location = Ok(location);
    return facts;
}

/// What:
///  The one finding's code and message,
///  requiring that there is exactly one finding.
/// Why:
///  The refusal is one finding about the command,
///  and a control reads its words from there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const onlyFinding = (outcome) => { expect(outcome.kind).toBe('findings'); expect(outcome.findings).toHaveLength(1); return outcome.findings[0]; };
/// ```
fn only_finding(outcome: PolicyOutcome) -> PolicyFinding {
    let PolicyOutcome::Findings(findings) = outcome else {
        panic!("expected findings, got {outcome:?}");
    };
    assert_eq!(findings.len(), 1, "{findings:?}");
    return findings.into_iter().next().expect("the one finding");
}

/// What:
///  The environment of a test that names one home and no XDG folder.
/// Why:
///  Only `HOME` can refuse now,
///  and a control names exactly the variable it means.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environmentFor = (home) => [['HOME', home]];
/// ```
fn environment_for(home: &Path) -> Vec<(OsString, OsString)> {
    return vec![(OsString::from("HOME"), home.as_os_str().to_os_string())];
}

/// What:
///  The check finds nothing when the command's home is the account's home.
/// Why:
///  A person's own session serves this repository as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(checkRealHomeWith(facts, environmentFor(accountHome), () => accountHome)).toEqual({ kind: 'findings', findings: [] });
/// ```
#[test]
fn the_accounts_own_home_is_clean() {
    let world: World = world("real-home-policy-own");
    let mut facts: ScriptedFacts = facts_at(world.repository.as_path());
    let environment: Vec<(OsString, OsString)> = environment_for(world.account_home.as_path());
    let outcome: PolicyOutcome = check_real_home_with(
        &mut facts,
        environment.as_slice(),
        Some(world.account_home.as_path()),
    );
    assert_eq!(
        outcome,
        PolicyOutcome::Findings(Vec::<PolicyFinding>::new()),
        "{world_root}",
        world_root = world.root.display()
    );
}

/// What:
///  The check refuses a throwaway home and names the variable,
///  its value,
///  the account's home and both ways out.
/// Why:
///  A test that just went red reads which variable made its home throwaway,
///  and what to do instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const finding = onlyFinding(checkRealHomeWith(facts, environmentFor(throwaway), () => accountHome));
/// expect(finding.code).toBe('other-home');
/// expect(finding.message).toContain(`HOME is ${throwaway}`);
/// expect(finding.message).toContain(accountHome);
/// expect(finding.message).toContain('real Git');
/// expect(finding.message).toContain('--no-enforce-real-home');
/// ```
#[test]
fn a_throwaway_home_is_refused_with_the_variable_and_both_ways_out() {
    let world: World = world("real-home-policy-throwaway");
    let mut facts: ScriptedFacts = facts_at(world.repository.as_path());
    let environment: Vec<(OsString, OsString)> = environment_for(world.throwaway.as_path());
    let finding: PolicyFinding = only_finding(check_real_home_with(
        &mut facts,
        environment.as_slice(),
        Some(world.account_home.as_path()),
    ));
    assert_eq!(finding.code, REAL_HOME_CODE);
    assert!(
        finding
            .message
            .contains(format!("HOME is {}", world.throwaway.display()).as_str()),
        "{}",
        finding.message
    );
    assert!(
        finding
            .message
            .contains(world.account_home.display().to_string().as_str()),
        "{}",
        finding.message
    );
    assert!(
        finding.message.contains("repository of the test's own"),
        "{}",
        finding.message
    );
    assert!(
        finding.message.contains("Tests of this repository get the real Git by themselves once the branch holds `main` of 2026-12-31 13:41 or later"),
        "{}",
        finding.message
    );
    assert!(finding.message.contains(REAL_GIT), "{}", finding.message);
    assert!(
        finding.message.contains("--no-enforce-real-home"),
        "{}",
        finding.message
    );
}

/// What:
///  A throwaway repository with no state under the account's home passes.
/// Why:
///  The wrapper's own tests start with throwaway homes and throwaway repositories,
///  and none of them may be refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noState = makeWorld('other'); rmSync(accountJournal, { recursive: true });
/// expect(checkRealHomeWith(facts, environmentFor(throwaway), () => accountHome).findings).toEqual([]);
/// ```
#[test]
fn a_throwaway_repository_passes() {
    let world: World = world("real-home-policy-other-repository");
    let other_repository: PathBuf = world.root.join("other-repository");
    std::fs::create_dir_all(other_repository.join(".git")).expect("the other repository");
    let mut facts: ScriptedFacts = facts_at(other_repository.as_path());
    let environment: Vec<(OsString, OsString)> = environment_for(world.throwaway.as_path());
    let outcome: PolicyOutcome = check_real_home_with(
        &mut facts,
        environment.as_slice(),
        Some(world.account_home.as_path()),
    );
    assert_eq!(
        outcome,
        PolicyOutcome::Findings(Vec::<PolicyFinding>::new())
    );
}

/// What:
///  A command outside a repository passes even when the home differs.
/// Why:
///  No repository of the account is served from that home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noRepository = { ...scriptedFacts(), location: outsideWorktree() };
/// expect(checkRealHomeWith(noRepository, environmentFor(throwaway), () => accountHome).findings).toEqual([]);
/// ```
#[test]
fn outside_a_repository_passes() {
    let world: World = world("real-home-policy-outside");
    let mut facts: ScriptedFacts = scripted_facts();
    facts.location = Ok(outside_worktree());
    let environment: Vec<(OsString, OsString)> = environment_for(world.throwaway.as_path());
    let outcome: PolicyOutcome = check_real_home_with(
        &mut facts,
        environment.as_slice(),
        Some(world.account_home.as_path()),
    );
    assert_eq!(
        outcome,
        PolicyOutcome::Findings(Vec::<PolicyFinding>::new())
    );
}

/// What:
///  A worktree note under the account's home marks the repository as the account's,
///  even when no journal folder stands there.
/// Why:
///  A start writes the note before the journal folder exists,
///  and the state is the account's from that moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rmSync(journal, { recursive: true }); writeFileSync(note, '');
/// expect(onlyFinding(checkRealHomeWith(facts, environmentFor(throwaway), () => accountHome)).code).toBe('other-home');
/// ```
#[test]
fn a_worktree_note_under_the_account_home_marks_the_repository() {
    let world: World = world("real-home-policy-note");
    let instance: String = instance_of(world.repository.join(".git").as_path());
    std::fs::remove_dir_all(
        world
            .account_home
            .join(".local/state/monochromatic-git-policy-cli/service")
            .join(instance.as_str()),
    )
    .expect("the journal folder goes");
    let notes: PathBuf = world.account_home.join(FALLBACK_FOLDER);
    std::fs::create_dir_all(notes.join(SOCKET_DIRECTORY)).expect("the runtime folder");
    std::fs::write(note_path(notes.as_path(), instance.as_str()), b"gitdir=\n")
        .expect("the worktree note");
    let mut facts: ScriptedFacts = facts_at(world.repository.as_path());
    let environment: Vec<(OsString, OsString)> = environment_for(world.throwaway.as_path());
    let finding: PolicyFinding = only_finding(check_real_home_with(
        &mut facts,
        environment.as_slice(),
        Some(world.account_home.as_path()),
    ));
    assert_eq!(finding.code, REAL_HOME_CODE);
    assert!(
        finding.message.contains("repository of the test's own"),
        "{}",
        finding.message
    );
}

/// What:
///  A socket under the account's home marks the repository as the account's,
///  even when no journal folder or note stands there.
/// Why:
///  A service that has started leaves its socket before its journal is complete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rmSync(journal, { recursive: true }); writeFileSync(socketPath, '');
/// expect(onlyFinding(checkRealHomeWith(facts, environmentFor(throwaway), () => accountHome)).code).toBe('other-home');
/// ```
#[test]
fn a_socket_under_the_account_home_marks_the_repository() {
    let world: World = world("real-home-policy-socket");
    let instance: String = instance_of(world.repository.join(".git").as_path());
    std::fs::remove_dir_all(
        world
            .account_home
            .join(".local/state/monochromatic-git-policy-cli/service")
            .join(instance.as_str()),
    )
    .expect("the journal folder goes");
    let runtime: PathBuf = world.account_home.join(FALLBACK_FOLDER);
    std::fs::create_dir_all(runtime.join(SOCKET_DIRECTORY)).expect("the runtime folder");
    std::fs::write(socket_path(runtime.as_path(), instance.as_str()), b"")
        .expect("the socket file");
    let mut facts: ScriptedFacts = facts_at(world.repository.as_path());
    let environment: Vec<(OsString, OsString)> = environment_for(world.throwaway.as_path());
    let finding: PolicyFinding = only_finding(check_real_home_with(
        &mut facts,
        environment.as_slice(),
        Some(world.account_home.as_path()),
    ));
    assert_eq!(finding.code, REAL_HOME_CODE);
    assert!(
        finding.message.contains("repository of the test's own"),
        "{}",
        finding.message
    );
}

/// What:
///  A journal folder under the command's own home passes the check,
///  also when the account's home has served the same repository.
/// Why:
///  That home has already served the worktree,
///  so a command running there has nothing to refuse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(journalUnder(throwaway, instance), { recursive: true });
/// expect(checkRealHomeWith(facts, environmentFor(throwaway), () => accountHome).findings).toEqual([]);
/// ```
#[test]
fn a_journal_under_the_commands_own_home_passes() {
    let world: World = world("real-home-policy-own-journal");
    let instance: String = instance_of(world.repository.join(".git").as_path());
    std::fs::create_dir_all(
        world
            .throwaway
            .join(".local/state/monochromatic-git-policy-cli/service")
            .join(instance.as_str()),
    )
    .expect("the command home's state folder");
    let mut facts: ScriptedFacts = facts_at(world.repository.as_path());
    let environment: Vec<(OsString, OsString)> = environment_for(world.throwaway.as_path());
    let outcome: PolicyOutcome = check_real_home_with(
        &mut facts,
        environment.as_slice(),
        Some(world.account_home.as_path()),
    );
    assert_eq!(
        outcome,
        PolicyOutcome::Findings(Vec::<PolicyFinding>::new())
    );
}

/// What:
///  The test-only switch names the account home a control wants.
/// Why:
///  A control cannot change the password database of the host its tests run on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(ACCOUNT_HOME_SWITCH).toBe('CLI_GIT_TEST_ONLY_SESSION_ACCOUNT_HOME');
/// ```
#[test]
fn the_account_home_switch_is_the_test_only_name() {
    assert_eq!(
        ACCOUNT_HOME_SWITCH,
        "CLI_GIT_TEST_ONLY_SESSION_ACCOUNT_HOME"
    );
}
