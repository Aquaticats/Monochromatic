//! What:
//!  Controls for the real-home check:
//!  a repository whose wrapper state stands under the account's home is refused when this command's home leads elsewhere,
//!  a throwaway repository is not,
//!  and the refusal names the variable that differs and both ways out.
//! Why:
//!  The check exists because a throwaway home made the wrapper start a commit service for the real repository
//!  in that home (issue 7386).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const refused = checkRealHomeWith(facts, environment, accountHome);
//! expect(refused.findings[0].message).toContain('HOME');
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
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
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
///  The environment of a test that starts with an empty throwaway home.
/// Why:
///  This is the shape every isolated test file gives its children,
///  with all the folder variables of the policy pointed into the throwaway folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isolatedEnvironment = (home) => [['HOME', home], ['XDG_STATE_HOME', `${home}/state`], ...];
/// ```
fn isolated_environment(home: &Path) -> Vec<(OsString, OsString)> {
    let text: &str = home.to_str().expect("a text path");
    return [
        ("HOME", text.to_string()),
        ("XDG_STATE_HOME", format!("{text}/state")),
        ("XDG_CACHE_HOME", format!("{text}/cache")),
        ("XDG_DATA_HOME", format!("{text}/data")),
        ("XDG_RUNTIME_DIR", format!("{text}/run")),
    ]
    .iter()
    .map(|(name, value)| {
        return (OsString::from(name), OsString::from(value));
    })
    .collect();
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
///  The check finds nothing when the command's home is the account's home.
/// Why:
///  A person's own session serves this repository as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(checkRealHomeWith(facts, [['HOME', accountHome]], accountHome)).toEqual({ kind: 'findings', findings: [] });
/// ```
#[test]
fn the_accounts_own_home_is_clean() {
    let world: World = world("real-home-policy-own");
    let mut facts: ScriptedFacts = facts_at(world.repository.as_path());
    let environment: Vec<(OsString, OsString)> = vec![
        (OsString::from("HOME"), world.account_home.clone().into_os_string()),
        (
            OsString::from("XDG_STATE_HOME"),
            world
                .account_home
                .join(".local/state")
                .into_os_string(),
        ),
        (
            OsString::from("XDG_RUNTIME_DIR"),
            world.account_home.join(".run").into_os_string(),
        ),
    ];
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
///  The check refuses a throwaway home and names the variables that differ and both ways out.
/// Why:
///  A test that just went red reads which variable made its home throwaway,
///  and what to do instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const finding = onlyFinding(checkRealHomeWith(facts, isolatedEnvironment(throwaway), accountHome));
/// expect(finding.code).toBe('other-home');
/// expect(finding.message).toContain('HOME is');
/// expect(finding.message).toContain('throwaway repository');
/// expect(finding.message).toContain('/usr/bin/git');
/// expect(finding.message).toContain('--no-enforce-real-home');
/// ```
#[test]
fn a_throwaway_home_is_refused_with_the_variable_and_both_ways_out() {
    let world: World = world("real-home-policy-throwaway");
    let mut facts: ScriptedFacts = facts_at(world.repository.as_path());
    let environment: Vec<(OsString, OsString)> = isolated_environment(world.throwaway.as_path());
    let finding: PolicyFinding = only_finding(check_real_home_with(
        &mut facts,
        environment.as_slice(),
        Some(world.account_home.as_path()),
    ));
    assert_eq!(finding.code, REAL_HOME_CODE);
    assert!(finding.message.contains("HOME is"), "{}", finding.message);
    assert!(
        finding.message.contains("XDG_STATE_HOME is"),
        "{}",
        finding.message
    );
    assert!(
        finding.message.contains("XDG_RUNTIME_DIR is"),
        "{}",
        finding.message
    );
    assert!(
        finding.message.contains("throwaway repository"),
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
/// expect(checkRealHomeWith(facts, isolatedEnvironment(throwaway), accountHome).findings).toEqual([]);
/// ```
#[test]
fn a_throwaway_repository_passes() {
    let world: World = world("real-home-policy-other-repository");
    let other_repository: PathBuf = world.root.join("other-repository");
    std::fs::create_dir_all(other_repository.join(".git")).expect("the other repository");
    let mut facts: ScriptedFacts = facts_at(other_repository.as_path());
    let environment: Vec<(OsString, OsString)> = isolated_environment(world.throwaway.as_path());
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
/// expect(checkRealHomeWith(noRepository, isolatedEnvironment(throwaway), accountHome).findings).toEqual([]);
/// ```
#[test]
fn outside_a_repository_passes() {
    let world: World = world("real-home-policy-outside");
    let mut facts: ScriptedFacts = scripted_facts();
    facts.location = Ok(outside_worktree());
    let environment: Vec<(OsString, OsString)> = isolated_environment(world.throwaway.as_path());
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
///  Only a differing variable is named when only the runtime folder differs.
/// Why:
///  The person reads the one variable that made the command leave the account's home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const env = [['HOME', accountHome], ['XDG_RUNTIME_DIR', `${throwaway}/run`]];
/// expect(onlyFinding(checkRealHomeWith(facts, env, accountHome)).message).toContain('XDG_RUNTIME_DIR is');
/// ```
#[test]
fn a_differing_runtime_folder_is_named_alone() {
    let world: World = world("real-home-policy-runtime");
    let mut facts: ScriptedFacts = facts_at(world.repository.as_path());
    let environment: Vec<(OsString, OsString)> = vec![
        (OsString::from("HOME"), world.account_home.clone().into_os_string()),
        (
            OsString::from("XDG_RUNTIME_DIR"),
            world.throwaway.join("run").into_os_string(),
        ),
    ];
    let finding: PolicyFinding = only_finding(check_real_home_with(
        &mut facts,
        environment.as_slice(),
        Some(world.account_home.as_path()),
    ));
    assert!(
        finding.message.contains("XDG_RUNTIME_DIR is"),
        "{}",
        finding.message
    );
    assert!(!finding.message.contains("HOME is"), "{}", finding.message);
}

/// What:
///  The account's standard session runtime folder is not another home.
/// Why:
///  `/run/user/<uid>` is the account's own login session,
///  and a command naming it in its environment is the person's own command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const env = [['HOME', accountHome], ['XDG_RUNTIME_DIR', `/run/user/${uid}`]];
/// expect(checkRealHomeWith(facts, env, accountHome).findings).toEqual([]);
/// ```
#[test]
fn the_accounts_standard_session_runtime_folder_is_clean() {
    let world: World = world("real-home-policy-session");
    let mut facts: ScriptedFacts = facts_at(world.repository.as_path());
    let environment: Vec<(OsString, OsString)> = vec![
        (OsString::from("HOME"), world.account_home.clone().into_os_string()),
        (
            OsString::from("XDG_RUNTIME_DIR"),
            PathBuf::from(format!("/run/user/{}", rustix::process::geteuid().as_raw()))
                .into_os_string(),
        ),
    ];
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
/// expect(onlyFinding(checkRealHomeWith(facts, isolatedEnvironment(throwaway), accountHome)).code).toBe('other-home');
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
    let notes: PathBuf = world.account_home.join(".run/monochromatic-git-policy-cli");
    std::fs::create_dir_all(notes.as_path()).expect("the runtime folder");
    std::fs::write(notes.join(format!("{instance}.git-dir")), b"gitdir=\n")
        .expect("the worktree note");
    let mut facts: ScriptedFacts = facts_at(world.repository.as_path());
    let environment: Vec<(OsString, OsString)> = isolated_environment(world.throwaway.as_path());
    let finding: PolicyFinding = only_finding(check_real_home_with(
        &mut facts,
        environment.as_slice(),
        Some(world.account_home.as_path()),
    ));
    assert_eq!(finding.code, REAL_HOME_CODE);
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
